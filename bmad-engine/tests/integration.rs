//! Tests d'intégration du moteur SANS réseau vrai (E06, matrice de la story) : un stub SSE
//! `TcpListener` 127.0.0.1 joue le serveur OpenAI-compatible — flux nominal + usage, annulation
//! en plein flux (fermeture TCP prouvée), timeout de frame, erreur milieu de flux, HTTP ≠ 200,
//! « Réessayer » même tour (pas de duplication utilisateur), shutdown propre (`session_end`).
//! Chaque cas de la matrice I/O est vérifié au niveau moteur ; le ledger relû fait foi (AD-4).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use bmad_engine::{
    demarrer_options, est_tokens, lire_ledger, CauseEchec, EngineCommand, EngineEvent, OptionsMoteur,
};

const CLE: &str = "principale";
const AGENT: &str = "bmad-agent-architect";
const MODELE: &str = "modele-test";

// --- Harnais --------------------------------------------------------------------------------------------

struct Harnais {
    moteur: bmad_engine::Moteur,
    racine: std::path::PathBuf,
}

fn compteur_test() -> usize {
    use std::sync::atomic::AtomicUsize as A;
    static C: A = A::new(0);
    C.fetch_add(1, Ordering::Relaxed)
}

fn harnais(idle: Option<Duration>) -> Harnais {
    let racine = std::env::temp_dir().join(format!(
        "bmad-engine-it-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        compteur_test()
    ));
    std::fs::create_dir_all(&racine).unwrap();
    let moteur = demarrer_options(
        racine.clone(),
        OptionsMoteur { idle_par_frame: idle },
    );
    Harnais { moteur, racine }
}

/// Attend un événement vérifiant `filtre` (jamais plus de 5 s — un test bloqué est un test mort).
fn attendre(moteur: &bmad_engine::Moteur, filtre: impl Fn(&EngineEvent) -> bool) -> EngineEvent {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let reste = deadline.saturating_duration_since(std::time::Instant::now());
        let evenement = moteur.evenements.recv_timeout(reste).expect("événement moteur dans les 5 s");
        if filtre(&evenement) {
            return evenement;
        }
    }
}

fn envoyer(moteur: &bmad_engine::Moteur, cmd: EngineCommand) {
    moteur.commandes.send(cmd).expect("canal commandes vivant");
}

fn configurer(moteur: &bmad_engine::Moteur, url: &str) {
    envoyer(moteur, EngineCommand::Configurer { url: url.to_owned(), cle: String::new(), timeout_s: 3 });
    envoyer(moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });
}

fn est_session_creee(e: &EngineEvent) -> bool {
    matches!(e, EngineEvent::SessionCreee { .. })
}

// --- Stub SSE ---------------------------------------------------------------------------------------------

/// Débit la requête entrante (en-têtes + corps) puis délègue la réponse au comportement `f`.
/// `f` reçoit le flux ET le corps de la requête (assertions INV-1 : stream + include_usage).
fn stub(f: impl Fn(TcpStream, String, String) + Send + 'static) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requetes = Arc::new(AtomicUsize::new(0));
    let comptage = Arc::clone(&requetes);
    std::thread::spawn(move || {
        for connexion in listener.incoming() {
            let Ok(mut flux) = connexion else { continue };
            let _ = flux.set_read_timeout(Some(Duration::from_secs(5)));
            comptage.fetch_add(1, Ordering::Relaxed);
            // Lecture de la requête : en-têtes puis corps (content-length).
            let mut brut = Vec::new();
            let mut buf = [0u8; 4096];
            while !brut.windows(4).any(|w| w == b"\r\n\r\n") {
                match flux.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => brut.extend_from_slice(&buf[..n]),
                }
            }
            if let Some(pos) = brut.windows(4).position(|w| w == b"\r\n\r\n") {
                let entetes = String::from_utf8_lossy(&brut[..pos]).into_owned();
                let longueur: usize = entetes
                    .lines()
                    .find_map(|l| {
                        if !l.to_ascii_lowercase().starts_with("content-length:") {
                            return None;
                        }
                        l.split(':').nth(1).and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                let mut corps = brut[pos + 4..].to_vec();
                while corps.len() < longueur {
                    match flux.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => corps.extend_from_slice(&buf[..n]),
                    }
                }
                f(flux, entetes, String::from_utf8_lossy(&corps).into_owned());
            }
        }
    });
    (format!("http://127.0.0.1:{port}/v1"), requetes)
}

fn ecrire(flux: &mut TcpStream, texte: &str) {
    let _ = flux.write_all(texte.as_bytes());
    let _ = flux.flush();
}

fn reponse_200() -> &'static str {
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n"
}

/// Corps chunked minimal (reqwest décode) : une frame par chunk HTTP.
fn chunk(contenu: &str) -> String {
    format!("{:x}\r\n{}\r\n", contenu.len(), contenu)
}

fn frames_sse(textes: &[&str], usage: Option<&str>) -> String {
    let mut corps = String::new();
    for t in textes {
        corps.push_str(&chunk(&format!("data: {t}\n\n")));
    }
    if let Some(u) = usage {
        corps.push_str(&chunk(&format!("data: {u}\n\n")));
    }
    corps.push_str(&chunk("data: [DONE]\n\n"));
    corps.push_str("0\r\n\r\n");
    corps
}

const USAGE_FIXTURE: &str = r#"{"choices":[],"usage":{"prompt_tokens":27,"completion_tokens":5,"total_tokens":32}}"#;

// --- Cas de la matrice ------------------------------------------------------------------------------------

/// INV-1 / flux nominal : exactement UN POST avec `stream:true` + `include_usage` ; Delta →
/// TourFini avec l'usage serveur ; ledger complet AD-4 (session_start, message user, message
/// assistant, turn_done).
#[test]
fn flux_nominal_avec_usage() {
    let h = harnais(None);
    let (url, requetes) = stub(|mut flux, _entetes, corps| {
        assert!(corps.contains("\"stream\":true"), "requête stream:true — INV-1");
        assert!(corps.contains("\"include_usage\":true"), "stream_options.include_usage — AD-3");
        assert!(corps.contains(MODELE), "modèle effectif porté");
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(&[
            r#"{"choices":[{"index":0,"delta":{"content":"Bonjour"},"finish_reason":null}]}"#,
            r#"{"choices":[{"index":0,"delta":{"content":" le monde"},"finish_reason":null}]}"#,
        ], Some(USAGE_FIXTURE))));
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee {
        EngineEvent::SessionCreee { id, .. } => id,
        _ => unreachable!(),
    };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. }));
    let d1 = attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));
    let d2 = attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));
    let fini = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    match (&d1, &d2) {
        (EngineEvent::Delta { texte: a, .. }, EngineEvent::Delta { texte: b, .. }) => {
            assert_eq!(format!("{a}{b}"), "Bonjour le monde");
        }
        _ => unreachable!(),
    }
    match fini {
        EngineEvent::TourFini { usage, tokens_est, .. } => {
            let u = usage.expect("usage serveur porté par le chunk final (curl vérifié 2026-12-21)");
            assert_eq!(u.total_tokens, 32);
            assert_eq!(tokens_est, est_tokens("Bonjour le monde"));
        }
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "UN geste = UN appel (INV-1)");

    let ledger = lire_ledger(&h.racine, &id);
    let kinds: Vec<&str> = ledger.iter().filter_map(|l| l.get("kind").and_then(|k| k.as_str())).collect();
    assert_eq!(kinds, vec!["session_start", "message", "message", "turn_done"]);
    assert_eq!(ledger[1]["role"], "user");
    assert_eq!(ledger[2]["role"], "assistant");
    assert_eq!(ledger[3]["usage"]["total"], 32);
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// RÉGRESSION AE-1 (bug backlog historique assistant, P1) : deux tours consécutifs sur le MÊME
/// handle — la requête du tour 2 shall porter la réponse assistant du tour 1 (BUG-01/02). Sans
/// le correctif, l'historique live ne contient que des messages utilisateur : le tour 2 part avec
/// [system, user1, user2] et le modèle perd ses propres réponses. Le contenu du ledger relu par
/// le chemin de reprise doit correspondre à l'historique live, sans divergence (BUG-04).
#[test]
fn deux_tours_meme_handle() {
    let h = harnais(None);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps);
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"reponse-du-tour"},"finish_reason":null}]}"#],
            Some(USAGE_FIXTURE),
        )));
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question-du-tour-1".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee {
        EngineEvent::SessionCreee { id, .. } => id,
        _ => unreachable!(),
    };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question-du-tour-2".to_owned()) });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "deux gestes = deux appels (INV-1)");

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // BUG-05 : les requêtes capturées sont imprimées (preuve consignée dans les Notes du plan).
    println!("REQUETE tour 1 : {}", vus[0]);
    println!("REQUETE tour 2 : {}", vus[1]);
    assert!(vus[0].contains("question-du-tour-1"), "le tour 1 porte son message utilisateur");
    assert!(!vus[0].contains("reponse-du-tour"), "le tour 1 n'a pas d'historique assistant pré-existant");
    // BUG-01/BUG-02 : la requête du tour 2 contient la réponse du tour 1, dans l'ordre
    // user → assistant → user (celui du ledger — ce que charger_historique rechargerait).
    assert!(vus[1].contains("question-du-tour-1"), "l'utilisateur du tour 1 tient en contexte");
    assert!(vus[1].contains("reponse-du-tour"), "BUG-01 — la réponse assistant du tour 1 est poussée en historique");
    let p_u1 = vus[1].find("question-du-tour-1").expect("user1 dans la requête du tour 2");
    let p_a1 = vus[1].find("reponse-du-tour").expect("assistant1 dans la requête du tour 2");
    let p_u2 = vus[1].find("question-du-tour-2").expect("user2 dans la requête du tour 2");
    assert!(p_u1 < p_a1 && p_a1 < p_u2, "ordre du contexte : user1 → assistant1 → user2");

    // BUG-04 : le ledger relu par le chemin de reprise porte exactement ces lignes `message` —
    // l'historique live et la relecture ne divergent plus.
    let ledger = lire_ledger(&h.racine, &id);
    let messages: Vec<(String, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message"))
        .map(|l| (
            l.get("role").and_then(|r| r.as_str()).unwrap_or("").to_owned(),
            l.get("contenu").and_then(|c| c.as_str()).unwrap_or("").to_owned(),
        ))
        .collect();
    // Après deux tours sains : user1, assistant1, user2, assistant2 — le prefixe des trois
    // premieres lignes est exactement ce que l'historique live portait au depart du tour 2.
    assert_eq!(messages, vec![
        ("user".to_owned(), "question-du-tour-1".to_owned()),
        ("assistant".to_owned(), "reponse-du-tour".to_owned()),
        ("user".to_owned(), "question-du-tour-2".to_owned()),
        ("assistant".to_owned(), "reponse-du-tour".to_owned()),
    ], "ledger == historique live (BUG-04 : reprise sans divergence)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Annulation en plein flux (AD-3) : « ■ Arrêter » → acquit `TourAnnule` avec le partiel ;
/// ledger `message{partiel:true,interrompu:"user"}` + `turn_abort` ; la réponse TCP est DROPPÉE
/// (le stub le prouve : son écriture suivante échoue).
#[test]
fn annulation_en_plin_flux() {
    let (tx_test, rx_test) = mpsc::channel::<()>();
    let deconnecte = Arc::new(AtomicBool::new(false));
    let d2 = Arc::clone(&deconnecte);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Bonjour\"},\"finish_reason\":null}]}

")));
        // Le test commande la suite APRÈS l'acquit d'annulation : si la réponse a été droppée,
        // le client a FERMÉ le TCP — la sonde en reçoit EOF (read → 0), preuve certaine (AD-3).
        let _ = rx_test.recv();
        std::thread::sleep(Duration::from_millis(100));
        let mut sonde = [0u8; 16];
        match flux.read(&mut sonde) {
            Ok(0) => d2.store(true, Ordering::Relaxed), // EOF : le client a fermé.
            Ok(_) | Err(_) => {}                        // le client écrit encore : la réponse vit.
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });

    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "Bonjour", "règle d'or : le partiel est conservé"),
        _ => unreachable!(),
    }

    // Le stub tente son écriture : elle doit échouer — la réponse a été droppée (ferme le TCP).
    tx_test.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(400));
    assert!(deconnecte.load(Ordering::Relaxed), "drop de la réponse = fermeture du TCP (AD-3)");

    let ledger = lire_ledger(&h.racine, &id);
    let kinds: Vec<&str> = ledger.iter().filter_map(|l| l.get("kind").and_then(|k| k.as_str())).collect();
    assert!(kinds.contains(&"turn_abort"));
    let partiel = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant")).expect("partiel au ledger");
    assert_eq!(partiel["partiel"], true);
    assert_eq!(partiel["interrompu"], "user");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Timeout PAR frame (AD-3) : aucune frame dans l'idle → `TourErreur{Timeout}` ; ledger
/// `turn_error{cause:"timeout"}` ; pas de timeout total (idle surchargé pour le test).
#[test]
fn timeout_par_frame() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, reponse_200()); // en-têtes seuls : aucune frame ensuite.
        std::thread::sleep(Duration::from_millis(800));
    });

    let h = harnais(Some(Duration::from_millis(200)));
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause, .. } => assert_eq!(cause, CauseEchec::Timeout),
        _ => unreachable!(),
    }
    let ledger = lire_ledger(&h.racine, &id);
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).expect("turn_error au ledger");
    assert_eq!(turn_error["cause"], "timeout");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Erreur milieu de flux : `data:{"error":…}` après un fragment → `TourErreur{ErreurFlux}` ;
/// le partiel reste au ledger `message{partiel:true,interrompu:"erreur"}` (règle d'or).
#[test]
fn erreur_milieu_de_flux() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"début de réponse\"},\"finish_reason\":null}]}\n\n";
        let f2 = "data: {\"error\":{\"message\":\"serveur saturé\",\"code\":\"saturation\"}}\n\n";
        ecrire(&mut flux, &format!("{}{}{}", reponse_200(), chunk(f1), chunk(f2)));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, message }, .. } => {
            assert_eq!(code, "saturation");
            assert_eq!(message, "serveur saturé");
        }
        _ => unreachable!(),
    }
    let ledger = lire_ledger(&h.racine, &id);
    let partiel = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("partiel").is_some()).expect("partiel conservé");
    assert_eq!(partiel["contenu"], "début de réponse");
    assert_eq!(partiel["interrompu"], "erreur");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// HTTP ≠ 200 avant stream : `TourErreur{Http(500)}` citable ; partiel vide (rien reçu).
#[test]
fn http_hors_200() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, "HTTP/1.1 500 Internal Server Error\r\ncontent-length: 2\r\n\r\n{}");
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    attendre(&h.moteur, est_session_creee);
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause, .. } => assert_eq!(cause, CauseEchec::Http(500)),
        _ => unreachable!(),
    }
}

/// « Réessayer » même tour (AD-3) : premier appel en 503, second nominal — MÊME `tour`,
/// `tentative`+1, message utilisateur JAMAIS dupliqué au ledger (exactement un `message{user}`).
#[test]
fn reessayer_meme_tour_sans_duplication() {
    let appels = Arc::new(AtomicUsize::new(0));
    let a2 = Arc::clone(&appels);
    let (url, requetes) = stub(move |mut flux, _entetes, _corps| {
        let n = a2.fetch_add(1, Ordering::Relaxed);
        if n == 0 {
            ecrire(&mut flux, "HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\n\r\n");
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
                &[r#"{"choices":[{"index":0,"delta":{"content":"tenu"},"finish_reason":null}]}"#],
                None,
            )));
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let tour0 = match attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. })) {
        EngineEvent::TourDemarre { tour, .. } => tour,
        _ => unreachable!(),
    };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));

    // « Réessayer » : même tour, texte None — le message utilisateur n'est jamais réécrit.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: None });
    let tour1 = match attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. })) {
        EngineEvent::TourDemarre { tour, .. } => tour,
        _ => unreachable!(),
    };
    assert_eq!(tour0, tour1, "même tour relancé");
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "deux gestes = deux appels, aucun retry auto");

    let ledger = lire_ledger(&h.racine, &id);
    let messages_user: Vec<_> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("user"))
        .collect();
    assert_eq!(messages_user.len(), 1, "message utilisateur JAMAIS dupliqué au « Réessayer »");
    let done = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_done")).expect("turn_done");
    assert!(done.get("usage").is_none(), "estimation-seule : jamais de faux usage (AD-6)");
    assert_eq!(done["tokens_est"], est_tokens("tenu"));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Shutdown propre (E06-REQ-02 / AD-5) : `Quitter` → `session_end{raison:"app_exit"}` écrit
/// AVANT l'arrêt (l'acquit `fini` ne se déclenche qu'après), puis plus de handle (vivacité vide).
#[test]
fn shutdown_ecrire_session_end_avant_arret() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            Some(USAGE_FIXTURE),
        )));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("moteur arrêté proprement");

    let ledger = lire_ledger(&h.racine, &id);
    let fin = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end")).expect("session_end écrit");
    assert_eq!(fin["raison"], "app_exit");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-2 (BUG-01/02/03) — Quitter en PLEIN STREAM : le partiel reçu est écrit au ledger AVANT
/// `session_end{raison:"app_exit"}` (règle d'or : « le texte partiel ne disparaît jamais »).
/// Ordre attendu : `message{partiel:true,interrompu:"app_exit"}` → `turn_abort` →
/// `session_end`. Sans le correctif, le runtime est droppé avec la tâche `tour` en vol et le
/// partiel DISPARAIT (test rouge — BUG-03).
#[test]
fn shutdown_en_plin_stream_ecrire_partiel_avant_session_end() {
    // Le stub débite « début » puis TRAÎNE sans `[DONE]` : le stream est encore vivant quand
    // `Quitter` arrive (tour en vol certain, verrou détenu).
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"début\"},\"finish_reason\":null}]}\n\n";
        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
        std::thread::sleep(Duration::from_millis(2000)); // le stream reste ouvert pendant le shutdown.
        ecrire(&mut flux, &chunk("data: [DONE]\n\n")); // trop tard si le correctif tient : TCP déjà fermé.
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. })); // « début » reçu : partiel accumulé.

    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("moteur arrêté proprement — pas de hang de fermeture");

    let ledger = lire_ledger(&h.racine, &id);
    let pos = |kind_attendu: &str| ledger.iter().position(|l| l.get("kind").and_then(|k| k.as_str()) == Some(kind_attendu));

    // BUG-01 : le partiel est ÉCRIT (règle d'or) — contenu intact, marqueur typé `app_exit`.
    let partiel = ledger
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant"))
        .expect("le partiel reçu est écrit au ledger avant le drop du runtime (BUG-01)");
    assert_eq!(partiel["contenu"], "début", "texte partiel intact — règle d'or");
    assert_eq!(partiel["partiel"], true);
    assert_eq!(partiel["interrompu"], "app_exit", "marqueur typé arrêt app (BUG-02)");

    // Ordre ledger garanti : partiel → turn_abort → session_end. `i_partiel` pinne LA ligne
    // partiel elle-même (pas le premier `message`, qui est celui de l'utilisateur).
    let i_partiel = ledger
        .iter()
        .position(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message")
            && l.get("role").and_then(|r| r.as_str()) == Some("assistant")
            && l.get("partiel").and_then(|p| p.as_bool()) == Some(true))
        .expect("message partiel présent");
    let i_abort = pos("turn_abort").expect("turn_abort écrit par l'acquit d'annulation");
    let i_end = pos("session_end").expect("session_end écrit");
    assert!(i_partiel < i_abort && i_abort < i_end, "ordre partiel → abort → end : {i_partiel},{i_abort},{i_end}");
    assert_eq!(ledger[i_end]["raison"], "app_exit");

    // BUG-02 : la relecture du ledger du run interrompu montre le partiel + note dédiée.
    let fil = bmad_core::relire_fil(&ledger);
    let ligne = fil.iter().find(|l| l.role == "assistant").expect("partiel relu");
    assert_eq!(ligne.texte, "début");
    assert_eq!(ligne.note, Some(bmad_core::NoteRelecture::Fermeture), "note FAINT dédiée fermeture");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-2 (EDGE-1) — spawn puis `Quitter` IMMÉDIATS, avant que la tâche `tour` ait reçu un token
/// (le stub ne débite rien) : verrou libre ⇒ rien à écrire, pas d'attente ; ou tour déjà pollé à
/// vide ⇒ acquit sans message partiel. Dans les deux cas : AUCUN partiel (rien reçu),
/// `session_end{raison:"app_exit"}` écrit, fermeture bornée — pas de hang.
#[test]
fn shutdown_apres_spawn_immediat_ecrire_session_end_sans_partiel() {
    // Stub muet (aucun octet pendant 2 s) : aucun token ne peut avoir été reçu au `Quitter`.
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        std::thread::sleep(Duration::from_millis(2000));
        ecrire(&mut flux, &chunk("data: [DONE]\n\n"));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    // Envoyer et Quitter envoyés dos-à-dos, sans attendre d'événement : la tâche `tour` est soit
    // pas encore pollée (verrou libre → aucune attente), soit en vol sans token (l'acquit écrit
    // au plus un `turn_abort`, jamais un message partiel).
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });
    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("fermeture bornée — pas de hang (EDGE-1)");

    // Id de session : vider les événements déjà reçus (le canal vit au-delà de `fini`).
    let mut id = None;
    while let Ok(evt) = h.moteur.evenements.try_recv() {
        if let EngineEvent::SessionCreee { id: i, .. } = evt { id = Some(i); }
    }
    let id = id.expect("SessionCreee émis avant la fermeture");

    let ledger = lire_ledger(&h.racine, &id);
    assert!(
        ledger.iter().all(|l| !(l.get("kind").and_then(|k| k.as_str()) == Some("message")
            && l.get("role").and_then(|r| r.as_str()) == Some("assistant"))),
        "aucun partiel : rien reçu au shutdown (EDGE-1)"
    );
    let fin = ledger
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end"))
        .expect("session_end écrit (EDGE-1)");
    assert_eq!(fin["raison"], "app_exit");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-2 (EDGE-2) — deux sessions, une en stream : `Quitter` écrit le partiel de la session
/// streamée (`message{partiel:true,interrompu:"app_exit"}` + `turn_abort` avant `session_end`),
/// et `session_end` SEUL pour l'autre (au repos, tour déjà terminé) — les deux sessions sont
/// traitées indépendamment.
#[test]
fn shutdown_deux_sessions_partiel_de_la_streamee_seul() {
    const CLE2: &str = "secondaire";
    // Stub branché sur le corps : « salut-rapide » reçoit une réponse complète (session au repos),
    // « salut-lent » débite « début » puis traîne (stream encore vivant au shutdown).
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("salut-rapide") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
                &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null]}"#],
                None,
            )));
        } else {
            let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"début\"},\"finish_reason\":null}]}\n\n";
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
            std::thread::sleep(Duration::from_millis(2000)); // le stream reste ouvert pendant le shutdown.
            ecrire(&mut flux, &chunk("data: [DONE]\n\n"));
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url); // ouvre CLE (principale)
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE2.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });

    // Session au repos : tour complet, puis elle est au repos (verrou libre au shutdown).
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE2.to_owned(), texte: Some("salut-rapide".to_owned()) });
    let creee2 = attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session: s, .. } if s.as_str() == CLE2));
    let id2 = match creee2 { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Session streamée : « début » reçu, stream encore vivant.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut-lent".to_owned()) });
    let creee1 = attendre(&h.moteur, est_session_creee);
    let id1 = match creee1 { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));

    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("fermeture bornée — pas de hang (EDGE-2)");

    // Session streamée : partiel intact + marqueur typé, ordre partiel → turn_abort → session_end.
    let ledger1 = lire_ledger(&h.racine, &id1);
    let partiel = ledger1
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant"))
        .expect("partiel de la session streamée écrit (EDGE-2)");
    assert_eq!(partiel["contenu"], "début");
    assert_eq!(partiel["interrompu"], "app_exit");
    let pos = |kind_attendu: &str| ledger1.iter().position(|l| l.get("kind").and_then(|k| k.as_str()) == Some(kind_attendu));
    // `i_partiel` pinne LA ligne partiel elle-même (pas le premier `message`, qui est celui de
    // l'utilisateur).
    let i_partiel = ledger1
        .iter()
        .position(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message")
            && l.get("role").and_then(|r| r.as_str()) == Some("assistant")
            && l.get("partiel").and_then(|p| p.as_bool()) == Some(true))
        .expect("message partiel présent (EDGE-2)");
    let i_abort = pos("turn_abort").expect("turn_abort écrit (EDGE-2)");
    let i_end = pos("session_end").expect("session_end écrit (EDGE-2)");
    assert!(i_partiel < i_abort && i_abort < i_end, "ordre partiel → abort → end : {i_partiel},{i_abort},{i_end}");
    assert_eq!(ledger1[i_end]["raison"], "app_exit");

    // Session au repos : `session_end` seul — tour terminé normalement, aucun partiel, aucun abort.
    let ledger2 = lire_ledger(&h.racine, &id2);
    let fin2 = ledger2
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end"))
        .expect("session_end de la session au repos (EDGE-2)");
    assert_eq!(fin2["raison"], "app_exit");
    assert!(ledger2.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_done")), "la session au repos a terminé normalement");
    assert!(ledger2.iter().all(|l| l.get("kind").and_then(|k| k.as_str()) != Some("turn_abort")), "pas d'abort pour la session au repos (EDGE-2)");
    assert!(ledger2.iter().all(|l| l.get("partiel").and_then(|p| p.as_bool()) != Some(true)), "pas de partiel pour la session au repos (EDGE-2)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-2 (EDGE-hang) — le serveur qui a accepté le TCP ne répond JAMAIS : `tour` est bloqué sur
/// `requete.send().await` (avant le `select!` de `'flux` ; `connect_timeout` ne couvre que
/// l'établissement TCP) tout en détenant le verrou, et IGNORE l'annulation. Le shutdown doit
/// rester borné : attente du verrou sous borne (`BORNE_ACQUIT_SHUTDOWN` = 1 s), puis
/// `session_end{app_exit}` écrit quand même — le `Drop` de l'app ne se bloque pas.
/// Echoue sans l'enveloppe `tokio::time::timeout` : `fini` n'arriverait qu'à la fin du blocage.
#[test]
fn shutdown_serveur_muet_fermeture_bornee() {
    let (tx_arrivee, rx_arrivee) = mpsc::channel::<()>();
    let (url, _) = stub(move |_flux, _entetes, _corps| {
        // Requête reçue : le tour a passé le spawn et DÉTIENT le verrou (`verrou_tour`).
        let _ = tx_arrivee.send(());
        std::thread::sleep(Duration::from_secs(8)); // aucune en-tête : `requete.send().await` bloquée.
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });
    rx_arrivee.recv_timeout(Duration::from_secs(5)).expect("stub a reçu la requête — tour en vol");

    envoyer(&h.moteur, EngineCommand::Quitter);
    // Borne 1 s < 3 s << stall 8 s : `fini` doit arriver même si le serveur ne répond jamais.
    h.moteur.fini
        .recv_timeout(Duration::from_secs(3))
        .expect("shutdown borné malgré le silence serveur — pas de hang (EDGE-hang)");

    // Id de session : vider les événements déjà reçus (le canal vit au-delà de `fini`).
    let mut id = None;
    while let Ok(evt) = h.moteur.evenements.try_recv() {
        if let EngineEvent::SessionCreee { id: i, .. } = evt { id = Some(i); }
    }
    let id = id.expect("SessionCreee émis avant la fermeture");
    let ledger = lire_ledger(&h.racine, &id);
    let fin = ledger
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end"))
        .expect("session_end écrit malgré le silence serveur (EDGE-hang)");
    assert_eq!(fin["raison"], "app_exit");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// INV-1 au boot : `Souscrire` seul ne produit QUE le snapshot de vivacité (vide) — aucun appel,
/// aucun artefact, aucune session (l'ouverture ne crée rien).
#[test]
fn boot_et_ouverture_ne_produisent_rien() {
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Souscrire);
    let vivacite = attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. }));
    match vivacite {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty()),
        _ => unreachable!(),
    }
    // OuvrirSession ne crée RIEN (pas de session_start, pas de handle) : seul le souscrire suivant
    // répond, avec une vivacité toujours vide.
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    let vivacite = attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. }));
    match vivacite {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "l'ouverture du panneau ne crée aucune session (INV-1)"),
        _ => unreachable!(),
    }
    assert!(std::fs::read_dir(h.racine.join("_bmad-output").join("chat")).is_err(), "aucun artefact au boot ni à l'ouverture");
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Connexion refusée (port fermé) : `TourErreur{ServeurEteint}` — classé proprement, jamais de panic.
#[test]
fn serveur_eteint() {
    // Port libre garanti : bind puis drop immédiat.
    let port_libre = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let h = harnais(None);
    configurer(&h.moteur, &format!("http://127.0.0.1:{port_libre}/v1"));
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });
    attendre(&h.moteur, est_session_creee);
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause, .. } => assert_eq!(cause, CauseEchec::ServeurEteint),
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
}

/// Coupure milieu de flux : le serveur s'arrête en plein `data:` (EOF sans `[DONE]`) →
/// `TourErreur{CoupeInattendue}` + partiel conservé (règle d'or).
#[test]
fn coupe_milieu_de_flux() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!(
            "{}{}",
            reponse_200(),
            chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"moitié\"},\"finish_reason\":null}]}\n\n")
        ));
        // Puis mort du serveur sans [DONE] ni chunk final : coupure inattendue.
        drop(flux);
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause, .. } => assert_eq!(cause, CauseEchec::CoupeInattendue),
        _ => unreachable!(),
    }
    let ledger = lire_ledger(&h.racine, &id);
    let partiel = ledger.iter().find(|l| l.get("partiel").is_some()).expect("partiel conservé");
    assert_eq!(partiel["contenu"], "moitié");
    let _ = std::fs::remove_dir_all(&h.racine);
}
/// INV-1 au boot : `Configurer` + `OuvrirSession` + `Souscrire` SANS geste = zéro requête —
/// le stub attend un peu pour s'assurer que rien ne fuit.
#[test]
fn ouverture_sans_geste_zero_requete() {
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3 });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. }));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "boot/ouverture sans geste = zéro requête (INV-1)");
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Transitions de vivacité (AD-5/INV-2) : `Souscrire` → snapshot vide ; après `Envoyer`,
/// `SessionCreee` puis une `Vivacite` portant la clé de session.
#[test]
fn vivacite_transitions_apres_session_creee() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3 });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "snapshot vide avant tout envoi"),
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });
    attendre(&h.moteur, est_session_creee);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert_eq!(sessions, vec![CLE.to_owned()], "vivacité après SessionCreee"),
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// `Annuler` sans tour en vol (sessions inconnues) : silence honnête — pas de panic, pas
/// d'acquit fantôme ; le tour nominal suivant ne produit AUCUN `TourAnnule`.
#[test]
fn annuler_sans_tour_pas_acquit_fantome() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Annuler { session: "inconnue".to_owned() });
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut vu_annule = false;
    loop {
        let reste = deadline.saturating_duration_since(std::time::Instant::now());
        let e = h.moteur.evenements.recv_timeout(reste).expect("événement moteur dans les 5 s");
        if matches!(e, EngineEvent::TourAnnule { .. }) {
            vu_annule = true;
        }
        if matches!(e, EngineEvent::TourFini { .. }) {
            break;
        }
    }
    assert!(!vu_annule, "« Annuler » sans tour en vol = aucun acquit fantôme");
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// `Configurer` appliqué au tour suivant : la NOUVELLE url reçoit la requête, la clé bearer est
/// portée en en-têtes ; l'ANCIENNE url n'est plus ciblée.
#[test]
fn configurer_url_et_bearer_appliques_au_tour_suivant() {
    let bearer = Arc::new(AtomicBool::new(false));
    let b2 = Arc::clone(&bearer);
    let (url, requetes) = stub(move |mut flux, entetes, _corps| {
        if entetes.to_lowercase().contains("authorization: bearer cle-test") {
            b2.store(true, Ordering::Relaxed);
        }
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });
    let (url_ancienne, requetes_anciennes) = stub(|_flux, _entetes, _corps| {});

    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url: url_ancienne, cle: String::new(), timeout_s: 3 });
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: "cle-test".to_owned(), timeout_s: 3 });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()) });

    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "la nouvelle url reçoit le tour suivant");
    assert_eq!(requetes_anciennes.load(Ordering::Relaxed), 0, "l'ancienne url n'est plus ciblée");
    assert!(bearer.load(Ordering::Relaxed), "clé bearer portée en en-têtes");
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- S2 « Reprendre » : reprise d'un ledger existant (contrat Q1, AD-5) -------------------------------

/// Reprise (S2) : `OuvrirSession{reprise}` ne crée RIEN (zéro requête, zéro écriture avant
/// `Envoyer` — INV-1) ; le premier envoi CONTINUE le MÊME fichier : historique chargé des lignes
/// `message` (le stub le prouve), `session_start` réécrit à la renaissance du handle, message
/// utilisateur appendu sans duplication des lignes précédentes.
#[test]
fn reprise_meme_fichier_historique_charge() {
    let id_fichier = "20260101-000000-abcd";
    let (url, requetes) = stub(|mut flux, _entetes, corps| {
        // L'historique relu du ledger doit voyager dans la requête (system prompt exclu, mais
        // les lignes `message` comprises — contrat Assemblage arch-epic).
        assert!(corps.contains("salut initial"), "historique chargé des lignes message");
        assert!(corps.contains("réponse initiale"));
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"suite tenue"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    let dossier = h.racine.join("_bmad-output").join("chat");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(
        dossier.join(format!("{id_fichier}.jsonl")),
        concat!(
            r#"{"v":1,"ts":"2026-01-01T00:00:00+01:00","kind":"session_start","agent":"bmad-agent-architect","modele":"ancien"}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut initial","tour":1}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"message","role":"assistant","contenu":"réponse initiale","tour":1}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"session_end","raison":"app_exit"}"#, "\n",
        ),
    )
    .unwrap();

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3 });
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_fichier.to_owned()),
    });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "la reprise n'ouvre pas de handle (INV-1)"),
        _ => unreachable!(),
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "zéro appel modèle avant Envoyer (INV-1)");

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    match creee {
        EngineEvent::SessionCreee { id, .. } => assert_eq!(id, id_fichier, "le MÊME fichier est repris"),
        _ => unreachable!(),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "UN geste = UN appel");

    let ledger = lire_ledger(&h.racine, id_fichier);
    let starts: Vec<_> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_start"))
        .collect();
    assert_eq!(starts.len(), 2, "session_start réécrit à la renaissance du handle (AD-5)");
    let messages_user: Vec<_> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("user"))
        .collect();
    assert_eq!(messages_user.len(), 2, "aucune duplication : les lignes précédentes tiennent, « suite » est appendu");
    assert_eq!(messages_user[1]["contenu"], "suite");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Reprise sur un fichier DIFFÉRENT du handle vivant : le geste relâche l'ancien handle avec
/// `session_end{raison:"user"}` honnête (le ledger garde la trace), puis le nouveau fichier est
/// repris ; la vivacité suit la transition.
#[test]
fn reprise_sur_fichier_différent_relache_l_ancien() {
    let id_nouveau = "20260101-000000-bbbb";
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    let dossier = h.racine.join("_bmad-output").join("chat");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(
        dossier.join(format!("{id_nouveau}.jsonl")),
        concat!(
            r#"{"v":1,"ts":"2026-01-01T00:00:00+01:00","kind":"session_start","agent":"a","modele":"m"}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"question du fichier repris","tour":1}"#, "\n",
        ),
    )
    .unwrap();

    // 1) Session vivante sur un fichier NEUF (handle ouvert).
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("premier".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    let id_vivant = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // 2) Clic sur une ligne terminée → reprise d'un AUTRE fichier.
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_nouveau.to_owned()),
    });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    match creee {
        EngineEvent::SessionCreee { id, .. } => assert_eq!(id, id_nouveau),
        _ => unreachable!(),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // 3) L'ancien fichier porte un session_end honnête ; le nouveau un second session_start.
    let ancien = lire_ledger(&h.racine, &id_vivant);
    let fin = ancien.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end"));
    assert_eq!(fin.expect("session_end écrit sur l'ancien fichier")["raison"], "user");
    let nouveau = lire_ledger(&h.racine, id_nouveau);
    let starts = nouveau
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_start"))
        .count();
    assert_eq!(starts, 2, "renaissance du handle sur le fichier repris");
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E5 (décision Gilles Q1a 2026-12-22) — reprise PENDANT qu'un autre handle vit et stream :
/// le clic relâche l'ancien (annulation du tour en vol + `session_end{raison:"user"}`), le
/// partiel est écrit au vieux ledger (règle d'or), et le handle relâché n'émet PLUS AUCUN
/// événement UI (garde de contamination : ni Delta, ni TourAnnule, ni TourFini/TourErreur).
/// Le premier envoi ré-attache ensuite le fichier repris (Q1 : MÊME ledger).
#[test]
fn reprise_pendant_tour_vivant_annule_sans_contamination() {
    let id_nouveau = "20260101-000000-cccc";
    // Serveur lent : UNE frame puis silence — le tour est encore en vol au relâchement.
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!(
            "{}{}",
            reponse_200(),
            chunk(&format!(
                "data: {}\n\n",
                r#"{"choices":[{"index":0,"delta":{"content":"premier fragment"},"finish_reason":null}]}"#
            ))
        ));
        std::thread::sleep(Duration::from_millis(1500)); // le tour attend une frame qui ne viendra pas.
    });

    let h = harnais(None);
    let dossier = h.racine.join("_bmad-output").join("chat");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(
        dossier.join(format!("{id_nouveau}.jsonl")),
        concat!(
            r#"{"v":1,"ts":"2026-01-01T00:00:00+01:00","kind":"session_start","agent":"a","modele":"m"}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"question du fichier repris","tour":1}"#, "\n",
        ),
    )
    .unwrap();

    // 1) Session vivante sur un fichier NEUF ; le tour stream (Delta observé = preuve).
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("premier".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    let id_vivant = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));

    // 2) Clic sur une ligne terminée → reprise d'un AUTRE fichier (le geste E5).
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_nouveau.to_owned()),
    });

    // 3) Garde de contamination : le snapshot de relâchement part, puis SILENCE — tout événement
    //    de cycle de tour dans les 300 ms suivantes serait un Delta/acquit d'un handle mort.
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { sessions } if sessions.is_empty()));
    let deadline = std::time::Instant::now() + Duration::from_millis(300);
    loop {
        let Some(reste) = deadline.checked_duration_since(std::time::Instant::now()) else { break };
        match h.moteur.evenements.recv_timeout(reste.min(Duration::from_millis(50))) {
            Ok(e) => assert!(
                !matches!(
                    e,
                    EngineEvent::Delta { .. }
                        | EngineEvent::TourDemarre { .. }
                        | EngineEvent::TourAnnule { .. }
                        | EngineEvent::TourFini { .. }
                        | EngineEvent::TourErreur { .. }
                        | EngineEvent::SessionCreee { .. }
                ),
                "contamination : le handle relâché a émis {e:?}"
            ),
            Err(mpsc::RecvTimeoutError::Timeout) => continue, // le deadline decide.
            Err(_) => break, // canal fermé : plus rien à surveiller.
        }
    }

    // 4) Le vieux ledger garde la trace honnête : `session_end{raison:"user"}` + partiel écrit
    //    (règle d'or — le texte reçu avant relâchement ne disparaît jamais).
    let ancien = lire_ledger(&h.racine, &id_vivant);
    let fin = ancien.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("session_end"));
    assert_eq!(fin.expect("session_end{raison:\"user\"} sur l'ancien fichier")["raison"], "user");
    let partiel = ancien.iter().find(|l| {
        l.get("kind").and_then(|k| k.as_str()) == Some("message")
            && l.get("partiel").and_then(|p| p.as_bool()) == Some(true)
    });
    assert!(partiel.is_some(), "le partiel du tour en vol est écrit au vieux ledger (règle d'or)");
    assert_eq!(partiel.expect("partiel")["interrompu"], "user", "interruption imputée à l'user");

    // 5) Le premier envoi ré-attache le fichier repris (Q1 : MÊME ledger, pas un nouveau).
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()) });
    let creee = attendre(&h.moteur, est_session_creee);
    match creee {
        EngineEvent::SessionCreee { id, .. } => assert_eq!(id, id_nouveau, "le fichier repris renaît"),
        _ => unreachable!(),
    }
    // Le tour repris se termine comme le stub le laisse prévoir (EOF sans [DONE] → erreur typée).
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. } | EngineEvent::TourErreur { .. }));
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}
