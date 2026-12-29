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
    demarrer_options, est_tokens, lire_ledger, CauseEchec, EngineCommand, EngineEvent, MethodeCompactage,
    OptionsMoteur,
};
use bmad_core::mcp::{OutilDecouvert, ServeurMcpMiroir};
use bmad_engine::mcp::EtatServeurMcp;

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
        OptionsMoteur { idle_par_frame: idle, ..Default::default() },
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

/// File d'événements SOUS CONCURRENCE (E09) — à contrario de `attendre`, qui JETTE les événements
/// ne matchant pas son filtre, `Collecteur::attendre` les MET EN TREIN : sous concurrence, les
/// terminus des DEUX sessions s'entrelacent et un filtre strict avalerait le terminus de l'autre
/// session (flake constaté E09 S1, 2026-12-23 : le `TourFini` de B avalé par l'attente du
/// `Delta` de A). Les événements demandés plus tard sont repris du tampon.
struct Collecteur {
    vus: Vec<EngineEvent>,
}

impl Collecteur {
    fn nouveau() -> Self {
        Self { vus: Vec::new() }
    }

    /// Attend (jamais plus de 5 s — idiom `attendre`) un événement vérifiant `filtre` : d'abord
    /// le tampon, puis le canal moteur.
    fn attendre(&mut self, moteur: &bmad_engine::Moteur, filtre: impl Fn(&EngineEvent) -> bool) -> EngineEvent {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(i) = self.vus.iter().position(|e| filtre(e)) {
                return self.vus.remove(i);
            }
            let reste = deadline.saturating_duration_since(std::time::Instant::now());
            let evenement = moteur.evenements.recv_timeout(reste).expect("événement moteur dans les 5 s");
            self.vus.push(evenement);
        }
    }

    /// Vide le canal dans le tampon (non bloquant) — pour les assertions d'ABSENCE.
    fn vidanger(&mut self, moteur: &bmad_engine::Moteur) {
        while let Ok(evenement) = moteur.evenements.try_recv() {
            self.vus.push(evenement);
        }
    }
}

fn configurer(moteur: &bmad_engine::Moteur, url: &str) {
    envoyer(moteur, EngineCommand::Configurer { url: url.to_owned(), cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
}

/// Comme `configurer`, avec un `budget_calibre` EXPLICITE — pour les tests dont le fil porte
/// légitimement plus que le budget défaut 16384 : l'arrêt typé `budget` d'E11 masquerait alors
/// la borne testée. AD-20 inchangée : les résultats comptent au budget, le mécanisme n'est pas
/// touché — seul le calibre du test change (le knob `Configurer` existe pour exactement ça).
fn configurer_budget(moteur: &bmad_engine::Moteur, url: &str, budget: usize) {
    envoyer(moteur, EngineCommand::Configurer { url: url.to_owned(), cle: String::new(), timeout_s: 3, budget_calibre: Some(budget), seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
}

/// Ouvre une session du panneau SANS geste (E09) — l'ouverture ne crée RIEN (INV-1) ; le handle
/// et `session_start` ne naissent qu'au premier envoi.
fn ouvrir_session(moteur: &bmad_engine::Moteur, cle: &str) {
    envoyer(
        moteur,
        EngineCommand::OuvrirSession { session: cle.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None },
    );
}

fn est_session_creee(e: &EngineEvent) -> bool {
    matches!(e, EngineEvent::SessionCreee { .. })
}

// --- Stub SSE ---------------------------------------------------------------------------------------------

/// Débit la requête entrante (en-têtes + corps) puis délègue la réponse au comportement `f`.
/// `f` reçoit le flux ET le corps de la requête (assertions INV-1 : stream + include_usage).
/// E09 : `f` est appelé depuis UN THREAD PAR CONNEXION (concurrence réelle prouvable) — la borne
/// `Sync` est la contrepartie SÛRE du partage ; forme et compteur `requetes` inchangés.
fn stub(f: impl Fn(TcpStream, String, String) + Send + Sync + 'static) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requetes = Arc::new(AtomicUsize::new(0));
    let comptage = Arc::clone(&requetes);
    let f = Arc::new(f); // E09 : partagé par connexion (un thread par connexion, voir plus bas).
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
                // E09 : `f` délégué à SON PROPRE thread par connexion — la boucle d'acceptation
                // continue sans attendre la réponse (un stub sérialiserait les connexions
                // suivantes et ne pourrait pas prouver la simultanéité honnêtement). Lecture de
                // la requête toujours en ligne (timeout 5 s inchangé) ; signature et compteur
                // `requetes` préservés ; un panic de `f` ne tue plus que SA connexion.
                let f2 = Arc::clone(&f);
                std::thread::spawn(move || f2(flux, entetes, String::from_utf8_lossy(&corps).into_owned()));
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
    // `connection: close` : le stub ferme après chaque réponse — la boucle outil E08 S3 fait
    // N POST par tour ; sans ce drapeau, reqwest poolerait la connexion et la réutiliserait
    // après la fermeture du stub (erreur fantôme sur le second appel interne).
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\nconnection: close\r\n\r\n"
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

// --- E09 S1 : deux tours porteurs d'outils en parallèle — annulation croisée indépendante, fils et
// ledgers intacts (E09-REQ-01..06, INV-1/INV-3, AD-18). La machinerie E08 est prouvée MONO-session ;
// cette matrice prouve l'INDÉPENDANCE sous concurrence : pas de signal qui fuit, pas de course EC-1
// perdue, pas de contamination de ledger, shutdown borné avec N tours en vol. Le moteur n'est PAS
// modifié (AD-18 : isolation par construction) — cette story PROUVE sous concurrence ; un correctif
// `lib.rs` n'entrant que si un test rougit (note story 2026-12-22, même lane).
//
// Idiom 2 sessions (déjà posé par `shutdown_deux_sessions_partiel_de_la_streamee_seul`) :
// `OuvrirSession` inline + discrimination stub par marqueur du corps (« alpha-e09 »/« beta-e09 »).
// Les re-POSTs portent aussi le marqueur (historique) — la discrimination tient à chaque appel
// interne. La simultanéité est prouvée par BARRIÈRE (channel : les deux premiers POST reçus AVANT
// toute réponse), jamais par des sleeps — les sleeps ne restent que là où l'idiome existant les
// emploie (script marker ≤ 20 s, acquits).

const CLE_B: &str = "secondaire";
const MARQUEUR_A: &str = "alpha-e09";
const MARQUEUR_B: &str = "beta-e09";

/// E09-REQ-01 + REQ-05 + INV-3 — deux tours d'outils concurrents : barrière (les DEUX premiers
/// POST reçus AVANT toute réponse — preuve déterministe que les deux tours sont en vol de front) ;
/// chaque tour mène jusqu'à son arrêt typé par la boucle E08 TELLE QUELLE (REQ-05 : aucun chemin
/// neuf — couples `tool_call`/`tool_result` corrélés `{tour,appel}` relus AU ledger de CHAQUE
/// session) ; exactement 2 JSONL sous `_bmad-output/chat/` ; chaque fichier ne porte que les
/// lignes de sa session (INV-3 — relecture `lire_ledger`, équivalent `cat` + jq).
#[test]
fn deux_sessions_tours_outils_concurrents_ledgers_distincts() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/alpha.md"), "CONTENU-ALPHA").unwrap();
    std::fs::write(h.racine.join("_bmad-output/beta.md"), "CONTENU-BETA").unwrap();

    // Barrière par channel : le PREMIER POST reçu annonce son arrivée ; le SECOND attend le
    // PREMIER — aucune réponse n'est écrite avant que les DEUX premiers POST soient reçus.
    // Les re-POSTs (rang ≥ 2) ne peuvent exister qu'APRÈS la barrière (ils suivent une réponse).
    let (tx_arrivee, rx_arrivee) = mpsc::channel::<()>();
    let rx = Arc::new(Mutex::new(Some(rx_arrivee)));
    let arrivees = Arc::new(AtomicUsize::new(0));
    let a2 = Arc::clone(&arrivees);
    let rx2 = Arc::clone(&rx);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        let alpha = corps.contains(MARQUEUR_A);
        let rang = a2.fetch_add(1, Ordering::Relaxed);
        if rang < 2 {
            let _ = tx_arrivee.send(());
            if rang == 0 {
                rx2.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take()
                    .expect("un récepteur")
                    .recv_timeout(Duration::from_secs(5))
                    .expect("les DEUX premiers POST reçus AVANT toute réponse (barrière E09-REQ-01)");
            }
        }
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            // Second appel interne : le fil porte SON résultat d'outil → texte final de la session.
            let texte = if alpha { "alpha-fini" } else { "beta-fini" };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte(texte, Some(USAGE_FIXTURE))));
        } else {
            let cible = if alpha { "_bmad-output/alpha.md" } else { "_bmad-output/beta.md" };
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("c1", "read_file", json!({"chemin": cible}))], Some(USAGE_FIXTURE))
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    ouvrir_session(&h.moteur, CLE_B);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — lis ta note")), parts: Vec::new() });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — lis ta note")), parts: Vec::new() });

    let mut col = Collecteur::nouveau();
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
    let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };

    // REQ-05 : chaque tour passe par la boucle E08 — événements outils corrélés à SA session.
    let appele_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { session, nom, .. } if session == CLE && nom == "read_file"));
    assert!(matches!(appele_a, EngineEvent::OutilAppele { tour: 1, appel: 1, cible, .. } if cible == "_bmad-output/alpha.md"));
    let appele_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { session, nom, .. } if session == CLE_B && nom == "read_file"));
    assert!(matches!(appele_b, EngineEvent::OutilAppele { tour: 1, appel: 1, cible, .. } if cible == "_bmad-output/beta.md"));

    // REQ-01 : chaque tour mène jusqu'à SON arrêt typé (jamais un hang).
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { session, .. } if session == CLE));
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { session, .. } if session == CLE_B));

    assert_eq!(requetes.load(Ordering::Relaxed), 4, "deux tours × deux appels internes chacun — aucun appel en plus (INV-1)");

    // REQ-01 : exactement DEUX JSONL sous `_bmad-output/chat/`.
    let fichiers = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().count();
    assert_eq!(fichiers, 2, "un ledger DISTINCT par session");

    // INV-3 : chaque fichier ne porte que les lignes de SA session (relecture brute foi).
    for (id, marqueur, _, cible) in [
        (id_a, MARQUEUR_A, "CONTENU-ALPHA", "_bmad-output/alpha.md"),
        (id_b, MARQUEUR_B, "CONTENU-BETA", "_bmad-output/beta.md"),
    ] {
        let autre = if marqueur == MARQUEUR_A { MARQUEUR_B } else { MARQUEUR_A };
        let contenu_autre = if marqueur == MARQUEUR_A { "CONTENU-BETA" } else { "CONTENU-ALPHA" };
        let ledger = lire_ledger(&h.racine, &id);
        assert_eq!(
            kinds(&ledger),
            vec!["session_start", "message", "tool_call", "tool_result", "message", "turn_done"],
            "cycle complet du tour outil de la session {marqueur}"
        );
        let user = ledger
            .iter()
            .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("user"))
            .expect("message utilisateur");
        assert!(user["contenu"].as_str().unwrap().contains(marqueur), "chaque fichier porte sa session");
        let tool_call = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).expect("tool_call");
        assert_eq!(
            (tool_call["tour"].as_u64(), tool_call["appel"].as_u64()),
            (Some(1), Some(1)),
            "corrélation {{tour,appel}} AU ledger de CHAQUE session (REQ-05)"
        );
        assert_eq!(tool_call["cible"], cible);
        let tool_result = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).expect("tool_result");
        assert_eq!((tool_result["tour"].as_u64(), tool_result["appel"].as_u64()), (Some(1), Some(1)));
        assert_eq!(tool_result["statut"], "ok");
        let brut = std::fs::read_to_string(h.racine.join("_bmad-output/chat").join(format!("{id}.jsonl"))).unwrap();
        assert!(!brut.contains(autre), "INV-3 : aucune ligne de l'AUTRE session dans ce fichier");
        assert!(!brut.contains(contenu_autre), "pas de contamination du résultat d'outil de l'autre session");
    }

    // REQ-05 : chaque tour re-POST SON résultat d'outil — la boucle E08 tourne par session.
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let repost_a = vus.iter().find(|c| c.contains(MARQUEUR_A) && c.contains("\"role\":\"tool\"")).expect("re-POST de la session A");
    assert!(repost_a.contains("CONTENU-ALPHA"), "la session A re-POST SON résultat d'outil");
    assert!(!repost_a.contains("CONTENU-BETA"), "aucun résultat de l'autre session dans le fil de A");
    let repost_b = vus.iter().find(|c| c.contains(MARQUEUR_B) && c.contains("\"role\":\"tool\"")).expect("re-POST de la session B");
    assert!(repost_b.contains("CONTENU-BETA"), "la session B re-POST SON résultat d'outil");
    assert!(!repost_b.contains("CONTENU-ALPHA"), "aucun résultat de l'autre session dans le fil de B");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E09-REQ-02 — « Annuler » sur A pendant que B tourne SON tour d'outils : A acquitté partiel
/// honnête (`TourAnnule` + `turn_abort`) ; B mène son tour jusqu'à `TourFini` — fil et ledger
// intacts, AUCUN abort pour B.
#[test]
fn annuler_l_une_l_autre_tour_intact() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/beta.md"), "CONTENU-BETA").unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains(MARQUEUR_B) {
            if corps.contains("\"role\":\"tool\"") {
                ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("beta-fini", Some(USAGE_FIXTURE))));
            } else {
                std::thread::sleep(Duration::from_millis(300)); // B tourne son tour d'outils quand « Annuler » A tombe.
                ecrire(
                    &mut flux,
                    &format!(
                        "{}{}",
                        reponse_200(),
                        reponse_tool_calls(&[("c1", "read_file", json!({"chemin": "_bmad-output/beta.md"}))], None)
                    ),
                );
            }
        } else {
            let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"alpha-début\"},\"finish_reason\":null}]}\n\n";
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
            std::thread::sleep(Duration::from_millis(3000)); // stream de A encore vivant pendant l'annulation.
        }
    });

    configurer(&h.moteur, &url);
    ouvrir_session(&h.moteur, CLE_B);
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — parles")), parts: Vec::new() });
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, texte, .. } if session == CLE && texte == "alpha-début"));

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — lis ta note")), parts: Vec::new() });
    let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
    let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    // B tourne SON tour d'outils : l'appel d'outil de B prouve qu'il est en vol de front.
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { session, .. } if session == CLE_B));

    // « Annuler » sur A pendant que B tourne : le signal ne touche que la session visée.
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "alpha-début", "règle d'or : partiel honnête de A"),
        _ => unreachable!(),
    }

    // B mène son tour jusqu'au terminus sain.
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { session, .. } if session == CLE_B));

    // Ledger de A : partiel honnête + turn_abort, marqueur "user" (sémantique inchangée).
    let ledger_a = lire_ledger(&h.racine, &id_a);
    let abort = ledger_a.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")).expect("turn_abort de A");
    assert_eq!(abort["texte_recu"], "alpha-début".chars().count() as u64);
    let partiel_a = ledger_a.iter().find(|l| l.get("partiel").and_then(|p| p.as_bool()) == Some(true)).expect("partiel de A");
    assert_eq!(partiel_a["contenu"], "alpha-début");
    assert_eq!(partiel_a["interrompu"], "user");

    // Ledger de B : INTACT — turn_done, message final, AUCUN abort, aucun partiel.
    let ledger_b = lire_ledger(&h.racine, &id_b);
    assert!(ledger_b.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_done")), "B a mené son tour (REQ-02)");
    let assistant_b = ledger_b
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant"))
        .expect("message assistant de B");
    assert_eq!(assistant_b["contenu"], "beta-fini", "fil de B intact");
    assert!(ledger_b.iter().all(|l| l.get("kind").and_then(|k| k.as_str()) != Some("turn_abort")), "AUCUN abort pour B (REQ-02)");
    assert!(ledger_b.iter().all(|l| l.get("partiel").and_then(|p| p.as_bool()) != Some(true)), "aucun partiel pour B");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E09-REQ-03 — « Annuler » posé sur A pendant que B streame : AUCUN signal sur B — le tour de B
/// finit NORMALEMENT avec son texte COMPLET (signal cloisonné par session par construction, AD-15).
#[test]
fn annuler_a_signal_ne_fuit_pas_vers_b() {
    let h = harnais(None);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains(MARQUEUR_B) {
            // B streame par fragments espacés : B est EN STREAM quand « Annuler » A tombe.
            ecrire(&mut flux, reponse_200());
            for fragment in ["beta-texte-", "complet", " !"] {
                ecrire(
                    &mut flux,
                    &chunk(&format!(
                        "data: {{\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"{fragment}\"}},\"finish_reason\":null}}]}}\n\n"
                    )),
                );
                std::thread::sleep(Duration::from_millis(300));
            }
            ecrire(&mut flux, &chunk("data: [DONE]\n\n"));
            ecrire(&mut flux, "0\r\n\r\n");
        } else {
            let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"alpha-début\"},\"finish_reason\":null}]}\n\n";
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
            std::thread::sleep(Duration::from_millis(3000)); // stream de A encore vivant.
        }
    });

    configurer(&h.moteur, &url);
    ouvrir_session(&h.moteur, CLE_B);
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — parles")), parts: Vec::new() });
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, .. } if session == CLE));

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — parles")), parts: Vec::new() });
    let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
    let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    // B streame : premier fragment reçu — B est en train de streamer quand on annule A.
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, .. } if session == CLE_B));

    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "alpha-début"),
        _ => unreachable!(),
    }

    // B finit NORMALEMENT — texte complet, aucun signal fuie.
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { session, .. } if session == CLE_B));
    let ledger_b = lire_ledger(&h.racine, &id_b);
    let assistant_b = ledger_b
        .iter()
        .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("assistant"))
        .expect("message assistant de B");
    assert_eq!(assistant_b["contenu"], "beta-texte-complet !", "le tour de B porte son texte COMPLET (REQ-03)");
    assert!(ledger_b.iter().all(|l| l.get("kind").and_then(|k| k.as_str()) != Some("turn_abort")), "aucun abort pour B");

    // Aucun acquit fantôme pour B non plus côté événements (tampon compris).
    col.vidanger(&h.moteur);
    for e in &col.vus {
        assert!(!matches!(e, EngineEvent::TourAnnule { ref session, .. } if session == CLE_B), "signal fuité vers B : {e:?}");
    }

    // Ledger de A : arrêt typé honnête.
    let ledger_a = lire_ledger(&h.racine, &id_a);
    assert!(ledger_a.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E09-REQ-04 — « Annuler » à CHAQUE PAS du tour concurrent reste efficace (×3 : flux lent /
/// script factice qui dort / suspension d'approbation), chacun avec B en parallèle achevé ;
/// acquit borné à chaque pas, jamais un hang. Partiel honnête (règle d'or) ; en attente
/// d'approbation : `tool_result{annule}` tracé et fichier d'origine INTACT ; en plein script le
/// processus est tué (`kill_on_drop` — l'acquit borné est la preuve observable, idiom S3).
#[test]
fn annulation_a_chaque_pas_flux_script_attente_concurrents() {
    for pas in ["flux", "script", "attente-approbation"] {
        let h = match pas {
            "script" => harnais_avec(OptionsMoteur { whitelist_scripts: Some(vec!["lent.py".to_owned()]), ..Default::default() }),
            _ => harnais(None),
        };
        std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
        std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();
        // Script factice : marqueur écrit AVANT le sommeil (preuve de démarrage — idiom existant).
        std::fs::write(
            h.racine.join("lent.py"),
            "import pathlib, time\npathlib.Path(\"_bmad-output/demarre.txt\").write_text(\"TOURNE\")\ntime.sleep(30)\n",
        )
        .unwrap();

        let (url, _) = stub(move |mut flux, _entetes, corps| {
            if corps.contains(MARQUEUR_B) {
                ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("beta-fini", Some(USAGE_FIXTURE))));
            } else if !corps.contains("\"role\":\"tool\"") {
                match pas {
                    "flux" => {
                        // PAS « flux » : « alpha-1 » puis silence entre deux pas.
                        let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"alpha-1\"},\"finish_reason\":null}]}\n\n";
                        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
                        std::thread::sleep(Duration::from_millis(3000));
                    }
                    "script" => {
                        ecrire(
                            &mut flux,
                            &format!(
                                "{}{}",
                                reponse_200(),
                                reponse_tool_calls(&[("l1", "run_script", json!({"script": "lent.py"}))], None)
                            ),
                        );
                    }
                    _ => {
                        ecrire(
                            &mut flux,
                            &format!(
                                "{}{}",
                                reponse_200(),
                                reponse_tool_calls(
                                    &[("w1", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU"}))],
                                    None
                                )
                            ),
                        );
                    }
                }
            } else {
                ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("alpha-fini", None)));
            }
        });

        configurer(&h.moteur, &url);
        ouvrir_session(&h.moteur, CLE_B);
        let mut col = Collecteur::nouveau();
        envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — lance")), parts: Vec::new() });
        let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
        let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
        envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — parles")), parts: Vec::new() });
        let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
        let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };

        // A est amené à SON pas (chaque pas a sa preuve observable).
        match pas {
            "flux" => {
                col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, texte, .. } if session == CLE && texte == "alpha-1"));
            }
            "script" => {
                let deadline = std::time::Instant::now() + Duration::from_secs(20);
                while !h.racine.join("_bmad-output/demarre.txt").exists() {
                    assert!(std::time::Instant::now() < deadline, "le script factice a démarré sous uv run");
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            _ => {
                col.attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { session, .. } if session == CLE));
            }
        }

        // B en parallèle mène son tour jusqu'au terminus sain pendant que A tient son pas.
        col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { session, .. } if session == CLE_B));

        // « Annuler » à ce pas précis : acquit borné — jamais un hang ; partiel HONNÊTE à chaque
        // pas (règle d'or) : « alpha-1 » reçu en plein flux ; RIEN de reçu aux pas script et
        // approbation (le tour n'a émis aucun texte — seule une frame `tool_calls` est passée).
        envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
        let acquit = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE));
        let partiel_attendu = if pas == "flux" { "alpha-1" } else { "" };
        match acquit {
            EngineEvent::TourAnnule { partiel, .. } => assert_eq!(
                partiel,
                partiel_attendu,
                "règle d'or : partiel honnête au pas « {pas} » — « alpha-1 » en plein flux, vide aux pas script/approbation (aucun texte reçu)"
            ),
            _ => unreachable!(),
        }

        // Ledger de A : arrêt typé tracé ; en attente d'approbation, `tool_result{annule}` +
        // fichier INTACT (jamais exécuté).
        let ledger_a = lire_ledger(&h.racine, &id_a);
        assert!(
            ledger_a.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")),
            "acquit tracé au ledger de A (pas « {pas} »)"
        );
        if pas == "attente-approbation" {
            let resultat = ledger_a
                .iter()
                .find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
                .expect("tool_result{annule} tracé au ledger (pas « attente-approbation »)");
            assert_eq!(resultat["statut"], "annule", "décision d'annulation citable (INV-3)");
            assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "ORIGINAL", "fichier INTACT — jamais exécuté");
        }

        // Ledger de B : intact, tour achevé, AUCUN abort.
        let ledger_b = lire_ledger(&h.racine, &id_b);
        assert!(ledger_b.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_done")), "B achevé (pas « {pas} »)");
        assert!(
            ledger_b.iter().all(|l| l.get("kind").and_then(|k| k.as_str()) != Some("turn_abort")),
            "AUCUN abort pour B (pas « {pas} »)"
        );
        let _ = std::fs::remove_dir_all(&h.racine);
    }
}

/// E09-REQ-04 (course EC-1) — « Annuler » AVANT le premier poll des DEUX tours concurrents :
/// `Envoyer`×2 + `Annuler`×2 dos-à-dos, stub MUET (TCP accepté, aucune en-tête). Signal non perdu :
/// `TourAnnule` partiel vide ×2, `turn_abort{texte_recu:0}` ×2. DISCRIMINANT par construction :
/// si le signal se perdait, les tours tomberaient en `TourErreur{Timeout}` (`timeout_s`=3) au
/// lieu d'acquitter — le `attendre` d'acquit expirerait sur un `TourErreur`.
#[test]
fn course_ec1_deux_tours_signal_non_perdu() {
    let (url, _) = stub(|_flux, _entetes, _corps| {
        std::thread::sleep(Duration::from_secs(5)); // silence > timeout_s=3 : signal perdu → TourErreur{Timeout}.
    });

    let h = harnais(None);
    configurer(&h.moteur, &url); // timeout_s = 3.
    ouvrir_session(&h.moteur, CLE_B);
    // Les quatre commandes mis en file DOS-À-DOS, sans attendre d'événement : mise en file au
    // mieux (best effort — l'ordre de traitement n'est PAS garanti : `boucle_commandes` awaits
    // `cmd_rx.recv()` entre les commandes et le runtime peut poller les tâches `tour` entre-temps).
    // Le discriminant vient du stub MUET : signal perdu ⇒ `TourErreur{Timeout}` (`timeout_s`=3)
    // au lieu d'acquit — l'attente d'acquit expirerait, le test serait rouge.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — parles")), parts: Vec::new() });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — parles")), parts: Vec::new() });
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE_B.to_owned() });

    let mut col = Collecteur::nouveau();
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
    let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };

    // Double acquit partiel vide — les deux signaux ont tient sans être écrasés (AD-15).
    let acquit_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE));
    match acquit_a {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "", "partiel vide honnête (A)"),
        _ => unreachable!(),
    }
    let acquit_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE_B));
    match acquit_b {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "", "partiel vide honnête (B)"),
        _ => unreachable!(),
    }

    // Discriminant : aucune erreur de timeout nulle part — le signal n'a jamais été perdu.
    col.vidanger(&h.moteur);
    for e in &col.vus {
        assert!(
            !matches!(e, EngineEvent::TourErreur { .. }),
            "signal perdu : le tour est tombé en erreur au lieu d'acquitter — {e:?}"
        );
    }

    // Les deux ledgers : turn_abort texte_recu 0, aucun partiel.
    for id in [id_a, id_b] {
        let ledger = lire_ledger(&h.racine, &id);
        let abort = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")).expect("turn_abort au ledger");
        assert_eq!(abort["texte_recu"], 0, "zéro texte reçu avant en-têtes");
        assert!(ledger.iter().all(|l| l.get("partiel").and_then(|p| p.as_bool()) != Some(true)), "partiel vide : aucune ligne partiel");
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E09-REQ-06 (négatif) — boot + `OuvrirSession` ×2 SANS aucun geste : zéro requête modèle par
/// session, zéro ledger nouveau, vivacité vide ×2 (seul un geste lance, INV-1).
#[test]
fn boot_deux_sessions_zero_appel_zero_ledger() {
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    ouvrir_session(&h.moteur, CLE);
    ouvrir_session(&h.moteur, CLE_B);
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty()),
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "l'ouverture de DEUX panneaux ne crée aucune session (INV-1)"),
        _ => unreachable!(),
    }
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "boot + deux ouvertures sans geste = zéro requête (INV-1)");
    assert!(
        std::fs::read_dir(h.racine.join("_bmad-output").join("chat")).is_err(),
        "zéro ledger nouveau sans geste"
    );
    envoyer(&h.moteur, EngineCommand::Quitter);
    let _ = h.moteur.fini.recv_timeout(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E09-REQ-06 — A tourne, B ouverte SANS geste ; « Annuler » A : zéro POST au marqueur B, aucun
/// ledger B — seul un geste lance JAMAIS via une autre session (INV-1 sous concurrence).
#[test]
fn annulation_a_ne_declenche_aucun_appel_de_l_autre_session() {
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains(MARQUEUR_A) {
            let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"alpha-début\"},\"finish_reason\":null}]}\n\n";
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(f1)));
            std::thread::sleep(Duration::from_millis(3000)); // tour de A en vol pendant l'annulation.
        } else {
            // JAMAIS atteint si INV-1 tient — réponse piégeuse si un appel fantôme partait.
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("INTERDIT-B", None)));
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    ouvrir_session(&h.moteur, CLE_B); // B ouverte, AUCUN geste sur B.
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — parles")), parts: Vec::new() });
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, .. } if session == CLE)); // A tourne.

    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { session, .. } if session == CLE));

    std::thread::sleep(Duration::from_millis(300));
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus.iter().all(|c| !c.contains(MARQUEUR_B)), "zéro POST au marqueur B — seul un geste lance (INV-1)");
    // Aucun handle B n'est né (pas de SessionCreee pour B, tampon compris) et aucun ledger B.
    col.vidanger(&h.moteur);
    for e in &col.vus {
        assert!(
            !matches!(e, EngineEvent::SessionCreee { ref session, .. } if session == CLE_B),
            "session B née sans geste : {e:?}"
        );
    }
    let fichiers = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().collect::<Vec<_>>();
    assert_eq!(fichiers.len(), 1, "seul le ledger de A existe — aucun ledger B");
    let nom = fichiers[0].as_ref().expect("entrée ledger").path().file_name().unwrap().to_string_lossy().into_owned();
    assert!(nom.starts_with(&id_a), "le seul ledger est celui de A : {nom}");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AD-18 — `Quitter` avec DEUX sessions en vol (streams vivants sur leurs tours) : acquit sériel
/// borné (`fini` < 5 s — pire cas 2 × `BORNE_ACQUIT_SHUTDOWN` 1 s + marge), jamais un hang ; par
/// ledger ordre partiel → `turn_abort` → `session_end{app_exit}` (marqueur `arret_app`/`user`
/// inchangés — ici `app_exit`).
#[test]
fn quitter_deux_sessions_tours_en_vol_acquit_serial_borne() {
    // Les DEUX stubs débitent « X-début » puis traînent : les deux streams sont vivants au shutdown.
    let (url, _) = stub(|mut flux, _entetes, corps| {
        let marque = if corps.contains(MARQUEUR_A) { "alpha-début" } else { "beta-début" };
        let f1 = format!("data: {{\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"{marque}\"}},\"finish_reason\":null}}]}}\n\n");
        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(&f1)));
        std::thread::sleep(Duration::from_millis(3000)); // stream vivant pendant le shutdown.
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    ouvrir_session(&h.moteur, CLE_B);
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(format!("{MARQUEUR_A} — parles")), parts: Vec::new() });
    let creee_a = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE));
    let id_a = match creee_a { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, .. } if session == CLE));
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE_B.to_owned(), texte: Some(format!("{MARQUEUR_B} — parles")), parts: Vec::new() });
    let creee_b = col.attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session, .. } if session == CLE_B));
    let id_b = match creee_b { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { session, .. } if session == CLE_B));

    // DEUX tours en vol (verrous tenus) au `Quitter` : acquit sériel borné.
    let t0 = std::time::Instant::now();
    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("shutdown sériel borné — pas de hang (AD-18)");
    assert!(t0.elapsed() < Duration::from_secs(5), "fini < 5 s : pire cas 2 × 1 s + marge — {:.2}s", t0.elapsed().as_secs_f64());

    // Par ledger : ordre partiel → turn_abort → session_end{app_exit} (règle d'or + AE-2).
    for id in [id_a, id_b] {
        let ledger = lire_ledger(&h.racine, &id);
        let pos = |kind_attendu: &str| ledger.iter().position(|l| l.get("kind").and_then(|k| k.as_str()) == Some(kind_attendu));
        let i_partiel = ledger
            .iter()
            .position(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message")
                && l.get("role").and_then(|r| r.as_str()) == Some("assistant")
                && l.get("partiel").and_then(|p| p.as_bool()) == Some(true))
            .expect("partiel écrit au shutdown (règle d'or)");
        let partiel = &ledger[i_partiel];
        assert_eq!(partiel["interrompu"], "app_exit", "marqueur typé arrêt app (AE-2)");
        let i_abort = pos("turn_abort").expect("turn_abort écrit");
        let i_end = pos("session_end").expect("session_end écrit");
        assert!(i_partiel < i_abort && i_abort < i_end, "ordre partiel → abort → end : {i_partiel},{i_abort},{i_end}");
        assert_eq!(ledger[i_end]["raison"], "app_exit");
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question-du-tour-1".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee {
        EngineEvent::SessionCreee { id, .. } => id,
        _ => unreachable!(),
    };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question-du-tour-2".to_owned()), parts: Vec::new() });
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
    // E09 (thread par connexion) : récepteur enveloppé dans l'idiome `Mutex<Option<..>>` existant
    // (`Receiver` est `Send` mais pas `Sync` — la borne du stub l'exige désormais).
    let rx_test = Arc::new(Mutex::new(Some(rx_test)));
    let rx2 = Arc::clone(&rx_test);
    let deconnecte = Arc::new(AtomicBool::new(false));
    let d2 = Arc::clone(&deconnecte);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Bonjour\"},\"finish_reason\":null}]}

")));
        // Le test commande la suite APRÈS l'acquit d'annulation : si la réponse a été droppée,
        // le client a FERMÉ le TCP — la sonde en reçoit EOF (read → 0), preuve certaine (AD-3).
        let _ = rx2.lock().unwrap_or_else(|e| e.into_inner()).take().expect("un signal").recv();
        std::thread::sleep(Duration::from_millis(100));
        let mut sonde = [0u8; 16];
        match flux.read(&mut sonde) {
            Ok(0) => d2.store(true, Ordering::Relaxed), // EOF : le client a fermé.
            Ok(_) | Err(_) => {}                        // le client écrit encore : la réponse vit.
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let tour0 = match attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. })) {
        EngineEvent::TourDemarre { tour, .. } => tour,
        _ => unreachable!(),
    };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));

    // « Réessayer » : même tour, texte None — le message utilisateur n'est jamais réécrit.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: None, parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE2.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });

    // Session au repos : tour complet, puis elle est au repos (verrou libre au shutdown).
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE2.to_owned(), texte: Some("salut-rapide".to_owned()), parts: Vec::new() });
    let creee2 = attendre(&h.moteur, |e| matches!(e, EngineEvent::SessionCreee { session: s, .. } if s.as_str() == CLE2));
    let id2 = match creee2 { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Session streamée : « début » reçu, stream encore vivant.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut-lent".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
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
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "snapshot vide avant tout envoi"),
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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
    envoyer(&h.moteur, EngineCommand::Configurer { url: url_ancienne, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: "cle-test".to_owned(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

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

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_fichier.to_owned()), selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "la reprise n'ouvre pas de handle (INV-1)"),
        _ => unreachable!(),
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "zéro appel modèle avant Envoyer (INV-1)");

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("premier".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id_vivant = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // 2) Clic sur une ligne terminée → reprise d'un AUTRE fichier.
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_nouveau.to_owned()), selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("premier".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id_vivant = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. }));

    // 2) Clic sur une ligne terminée → reprise d'un AUTRE fichier (le geste E5).
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_nouveau.to_owned()), selection_mcp: None });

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
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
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

// --- E08 S1 : robustesse moteur — matrice étendue (E08-REQ-22/23/24, AD-15/16/17) -------------------

/// EC-1 (E08-REQ-22) — « Annuler » traitée AVANT le premier poll du tour : le signal n'est jamais
/// écrasé (watch frais par tour, AD-15). `Envoyer`+`Annuler` dos-à-dos : les deux commandes sont
/// drainées avant que la tâche `tour` ne soit pollée — sans le fix, le prologue `send(false)`
/// eût effacé l'annulation et le tour nominal se fût terminé (test rouge : `TourFini` au lieu de
/// `TourAnnule`). Le stub retarde sa réponse de 300 ms pour que la course soit orientée sans
/// ambiguïté. Puis : AUCUN signal résiduel — le tour suivant est nominal.
#[test]
fn annuler_avant_premier_poll_acquit_sans_signal_ecrase() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        std::thread::sleep(Duration::from_millis(300)); // Annuler est drainé bien avant cette réponse.
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "", "annulation avant en-têtes : partiel vide honnête"),
        _ => unreachable!(),
    }

    // Aucun signal résiduel entre deux tours : le tour 2 est nominal.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));

    let ledger = lire_ledger(&h.racine, &id);
    let abort = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")).expect("turn_abort au ledger");
    assert_eq!(abort["texte_recu"], 0, "zéro texte reçu avant en-têtes");
    assert!(
        ledger.iter().all(|l| l.get("partiel").and_then(|p| p.as_bool()) != Some(true)),
        "partiel vide : aucune ligne message avec partiel:true (rien reçu)"
    );
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VF-8 (E08-REQ-22) — « Annuler » sur session VIVANTE sans tour en vol : no-op honnête (aucun
/// acquit fantôme), puis « Envoyer » nominal. L'émetteur du tour courant est effacé à la sortie
/// de `tour()` (RAII, AD-15) : pas de tour = pas d'émetteur.
#[test]
fn annuler_session_vivante_sans_tour_puis_envoyer() {
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("premier".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));

    // Session vivante (handle existe), aucun tour en vol : Annuler = no-op honnête.
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let deadline = std::time::Instant::now() + Duration::from_millis(300);
    loop {
        let Some(reste) = deadline.checked_duration_since(std::time::Instant::now()) else { break };
        match h.moteur.evenements.recv_timeout(reste.min(Duration::from_millis(50))) {
            Ok(e) => assert!(
                !matches!(e, EngineEvent::TourAnnule { .. }),
                "acquit fantôme : « Annuler » sans tour en vol a acquitté {e:?}"
            ),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }

    // Puis tour nominal — aucun signal résiduel.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("second".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-4 (E08-REQ-23) — serveur muet APRÈS l'acceptation TCP (en-têtes qui ne viennent jamais) :
/// la phase connexion est bornée par `timeout_s` → erreur typée `Timeout` + `turn_error` au
/// ledger. Sans l'enveloppe AD-16, `requete.send().await` bloque sans borne (test rouge : le
/// `attendre` de 5 s expire). `timeout_s = 1` ; l'erreur doit arriver vite — pas au hang.
#[test]
fn serveur_muet_en_tetes_connexion_bornee_timeout() {
    let (url, _) = stub(|_flux, _entetes, _corps| {
        std::thread::sleep(Duration::from_millis(2000)); // silence > timeout_s=1, < borne du test.
    });

    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 1, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });

    let t0 = std::time::Instant::now();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    assert!(t0.elapsed() < Duration::from_secs(3), "l'enveloppe a tiré au `timeout_s=1`, jamais un hang");
    match erreur {
        EngineEvent::TourErreur { cause, .. } => assert_eq!(cause, CauseEchec::Timeout),
        _ => unreachable!(),
    }

    let ledger = lire_ledger(&h.racine, &id);
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).expect("turn_error au ledger");
    assert_eq!(turn_error["cause"], "timeout");
    assert_eq!(turn_error["texte_recu"], 0, "rien reçu en phase connexion");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-23 — annulation PENDANT la phase connexion (avant les en-têtes) : acquit avec partiel
/// vide (`turn_abort`, `texte_recu: 0`), réponse droppée. Le `select!` biased de l'enveloppe AD-16
/// voit l'annulation avant le timeout ; sans fix, le tour reste bloqué sur `send()` (test rouge).
#[test]
fn annulation_avant_en_tetes_partiel_vide() {
    let (url, _) = stub(|_flux, _entetes, _corps| {
        std::thread::sleep(Duration::from_millis(1500)); // aucune en-tête : phase connexion ouverte.
    });

    let h = harnais(None);
    configurer(&h.moteur, &url); // timeout_s 3 : l'annulation doit gagner AVANT le timeout.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. }));
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });

    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "", "partiel vide honnête — annulation avant en-têtes"),
        _ => unreachable!(),
    }

    // Ledger : turn_abort texte_recu 0, aucune ligne partiel.
    let ledger = lire_ledger(&h.racine, &id);
    let abort = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")).expect("turn_abort au ledger");
    assert_eq!(abort["texte_recu"], 0);
    assert!(ledger.iter().all(|l| l.get("partiel").and_then(|p| p.as_bool()) != Some(true)), "aucun partiel");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-3 (E08-REQ-24) — ledger impossible à ouvrir (`_bmad-output/chat` saboté en fichier) :
/// `TourErreur{ledger_inaccessible}` + zéro appel modèle ; puis remise en état et « Réessayer »
/// (`texte: None`) → réouverture du ledger + écriture du message en attente + tour nominal.
/// Sans l'attente réinjectée (AD-17), le second envoi serait ignoré en silence (test rouge).
#[test]
fn ledger_inaccessible_reessayer_rouvre_et_ecrit() {
    let (url, requetes) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"tenu"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    // Sabotage : le dossier `chat` est un FICHIER — `LedgerWriter::ouvrir` ne peut pas réussir.
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output").join("chat"), b"pas-un-dossier").unwrap();

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("message-en-attente".to_owned()), parts: Vec::new() });
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "ledger_inaccessible"),
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "échec LOCAL : aucun appel modèle (INV-1)");

    // Remise en état : fichier retiré, dossier recréé.
    std::fs::remove_file(h.racine.join("_bmad-output").join("chat")).unwrap();
    std::fs::create_dir_all(h.racine.join("_bmad-output").join("chat")).unwrap();

    // « Réessayer » (même intention, texte None) : réouverture puis écriture du message en attente.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: None, parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let tour = match attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { .. })) {
        EngineEvent::TourDemarre { tour, .. } => tour,
        _ => unreachable!(),
    };
    assert_eq!(tour, 1, "la première tentative n'a rien écrit : le rejeu est un tour 1");
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "UN geste = UN appel");

    let ledger = lire_ledger(&h.racine, &id);
    let kinds: Vec<&str> = ledger.iter().filter_map(|l| l.get("kind").and_then(|k| k.as_str())).collect();
    assert_eq!(kinds, vec!["session_start", "message", "message", "turn_done"], "ledger complet du rejeu");
    let user = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message") && l.get("role").and_then(|r| r.as_str()) == Some("user")).expect("message utilisateur");
    assert_eq!(user["contenu"], "message-en-attente", "le message en attente est écrit au retry");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AE-3 (E08-REQ-24) — retry ÉCHEC répétable : sabotage maintenu, chaque « Réessayer »
/// ré-émet `TourErreur{ledger_inaccessible}` (l'attente est réinjectée à chaque échec) et zéro
/// appel modèle. Sans réinjection, le second envoi serait un silence (test rouge).
#[test]
fn ledger_inaccessible_retry_echec_repetable() {
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});

    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output").join("chat"), b"pas-un-dossier").unwrap();

    configurer(&h.moteur, &url);
    for i in 0..3 {
        let texte = if i == 0 { Some("x".to_owned()) } else { None }; // 1er envoi puis « Réessayer » ×2.
        envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte, parts: Vec::new() });
        let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
        match erreur {
            EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "ledger_inaccessible"),
            _ => unreachable!(),
        }
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "échec LOCAL répétable : jamais d'appel modèle");
    // Aucun handle n'est né : la session n'existe qu'en attente réinjectée.
    envoyer(&h.moteur, EngineCommand::Souscrire);
    match attendre(&h.moteur, |e| matches!(e, EngineEvent::Vivacite { .. })) {
        EngineEvent::Vivacite { sessions } => assert!(sessions.is_empty(), "pas de handle après des échecs d'ouverture"),
        _ => unreachable!(),
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VF-10 (E08-REQ-24) — reprise sur fichier CORROMPU : lignes illisibles écartées, historique
/// rechargé des lignes `message` valides (le stub le prouve), numérotation honnête (tour 2).
/// Jamais de panne sur un fichier dégradé.
#[test]
fn reprise_fichier_corrompu_repli_sans_panne() {
    let id_fichier = "20260101-000000-dead";
    let (url, _) = stub(|mut flux, _entetes, corps| {
        assert!(corps.contains("ancienne question"), "l'historique valide du fichier corrompu est rechargé");
        assert!(corps.contains("suite"));
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"reprise tenue"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    let dossier = h.racine.join("_bmad-output").join("chat");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(
        dossier.join(format!("{id_fichier}.jsonl")),
        concat!(
            "{corrompu\n",
            "<<<<pas-du-json\n",
            r#"{"v":1,"ts":"t","kind":"session_start","agent":"a","modele":"m"}"#, "\n",
            r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"ancienne question","tour":1}"#, "\n",
        ),
    )
    .unwrap();

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_fichier.to_owned()), selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    match creee {
        EngineEvent::SessionCreee { id, .. } => assert_eq!(id, id_fichier, "le MÊME fichier est repris malgré les lignes corrompues"),
        _ => unreachable!(),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VF-10 (E08-REQ-24) — reprise sur fichier ABSENT : repli sans panne, historique vide honnête,
/// tour 1 nominal sur le fichier repris (qui naît proprement).
#[test]
fn reprise_fichier_absent_repli_sans_panne() {
    let id_fichier = "20260101-000000-nul";
    let (url, _) = stub(|mut flux, _entetes, corps| {
        assert!(!corps.contains("ancienne"), "historique vide : rien d'inventé");
        assert!(corps.contains("suite"));
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(
            &[r#"{"choices":[{"index":0,"delta":{"content":"tenu"},"finish_reason":null}]}"#],
            None,
        )));
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::OuvrirSession {
        session: CLE.to_owned(),
        agent: AGENT.to_owned(),
        modele: MODELE.to_owned(),
        reprise: Some(id_fichier.to_owned()), selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    match creee {
        EngineEvent::SessionCreee { id, .. } => assert_eq!(id, id_fichier),
        _ => unreachable!(),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VF-3 (E08-REQ-23/24) — branche `budget` : message au-delà du budget 16 384 estimés →
/// `TourErreur{ErreurFlux{code:"budget"}}` + `turn_error` au ledger. Cœur INCOMPACTABLE
/// (message courant seul au-dessus du budget) : dans CE scénario, zéro appel modèle — l'arrêt
/// typé survient avant tout POST. Inchangé par AD-21 : l'arrêt typé `budget` reste réservé aux
/// cœurs incompactables (en Hybride, un tour compactable achève au lieu de s'arrêter).
#[test]
fn branche_budget_tour_echoue_type() {
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});
    let h = harnais(None);
    configurer(&h.moteur, &url);
    let gros = "x".repeat(60_000); // ≈ 20 000 tokens estimés (ceil/3) > 16 384.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some(gros), parts: Vec::new() });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "budget"),
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "gate budget avant tout POST");
    let ledger = lire_ledger(&h.racine, &id);
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).expect("turn_error au ledger");
    assert_eq!(turn_error["cause"], "flux_budget");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VF-3 (E08-REQ-23/24) — branche `modele_non_choisi` : session ouverte sans modèle →
/// `TourErreur{ErreurFlux{code:"modele_non_choisi"}}` + `turn_error` au ledger, ZÉRO appel.
#[test]
fn branche_modele_non_choisi_tour_echoue_type() {
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});
    let h = harnais(None);
    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: String::new(), reprise: None, selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "modele_non_choisi"),
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "pas de modèle choisi : aucun POST");
    let ledger = lire_ledger(&h.racine, &id);
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).expect("turn_error au ledger");
    assert_eq!(turn_error["cause"], "flux_modele_non_choisi");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Revue quick E08 S1 (findings 1-2) — second `Envoyer` pendant qu'un tour est EN VOL (course
/// « Réessayer » ×2 côté UI, ou appelant direct) : le tour remplacé se termine HONNÊTEMENT —
/// aucun `TourAnnule` fantôme, aucun `turn_abort` (un canal d'annulation fermé n'est pas une
/// annulation, AD-15) ; puis le successeur (tour 2) reste ANNULABLE — son émetteur de génération
/// n'a pas été effacé par la garde du tour remplacé. Sans les deux correctifs : acquit fantôme
/// + `turn_abort` au ledger (phase 1 rouge) ou `Annuler` no-op sur le tour 2 (phase 2 rouge).
#[test]
fn second_envoyer_pendant_tour_pas_acquit_fantome() {
    let (tx1, rx1) = mpsc::channel::<()>();
    let (tx2, rx2) = mpsc::channel::<()>();
    let rx1 = Arc::new(Mutex::new(Some(rx1)));
    let rx1 = Arc::clone(&rx1);
    let rx2 = Arc::new(Mutex::new(Some(rx2)));
    let rx2 = Arc::clone(&rx2);
    let appels = Arc::new(AtomicUsize::new(0));
    let a2 = Arc::clone(&appels);
    // Requête 1 (tour 1) : « début » puis la réponse TRAÎNE jusqu'au signal du test — le second
    // `Envoyer` tombe pendant que le tour 1 est en vol. Requête 2 (tour 2) : « ok » puis traîne
    // jusqu'à l'annulation du test.
    let (url, requetes) = stub(move |mut flux, _entetes, _corps| {
        let n = a2.fetch_add(1, Ordering::Relaxed);
        if n == 0 {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"début\"},\"finish_reason\":null}]}\n\n")));
            let _ = rx1.lock().unwrap_or_else(|e| e.into_inner()).take().expect("un signal").recv();
            ecrire(&mut flux, &chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\" suite\"},\"finish_reason\":null}]}\n\n"));
            ecrire(&mut flux, &chunk("data: [DONE]\n\n"));
            ecrire(&mut flux, "0\r\n\r\n");
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},\"finish_reason\":null}]}\n\n")));
            let _ = rx2.lock().unwrap_or_else(|e| e.into_inner()).take().expect("un signal").recv();
            ecrire(&mut flux, &chunk("data: [DONE]\n\n"));
            ecrire(&mut flux, "0\r\n\r\n");
        }
    });

    let h = harnais(None);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("a".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. })); // tour 1 en vol : « début » reçu.

    // Second envoi pendant que le tour 1 stream : l'émetteur gen1 est remplacé par gen2.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("b".to_owned()), parts: Vec::new() });
    std::thread::sleep(Duration::from_millis(150)); // le loop de commandes a drainé le second envoi.
    tx1.send(()).unwrap(); // le stub achève la réponse du tour 1.

    // Phase 1 (finding 1) : le tour remplacé se termine HONNÊTEMENT — `TourFini{tour:1}`,
    // aucun acquit fantôme, aucun `turn_abort` au ledger.
    let fini1 = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    match fini1 {
        EngineEvent::TourFini { tour, .. } => assert_eq!(tour, 1, "le tour remplacé se termine honnêtement"),
        _ => unreachable!(),
    }
    let ledger = lire_ledger(&h.racine, &id);
    assert!(
        ledger.iter().all(|l| l.get("kind").and_then(|k| k.as_str()) != Some("turn_abort")),
        "finding 1 : aucun turn_abort fantôme pour le tour remplacé"
    );

    // Phase 2 (finding 2) : le successeur reste annulable — émetteur gen2 intact.
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourDemarre { tour: 2, .. }));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::Delta { .. })); // « ok » du tour 2 reçu.
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    match acquit {
        EngineEvent::TourAnnule { partiel, .. } => assert_eq!(partiel, "ok", "règle d'or : le partiel du tour annulé est conservé"),
        _ => unreachable!(),
    }

    // Ledger final : UN seul turn_abort — la vraie annulation du tour 2 ; partiel écrit.
    let ledger = lire_ledger(&h.racine, &id);
    let aborts: Vec<_> = ledger.iter().filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")).collect();
    assert_eq!(aborts.len(), 1, "un seul turn_abort — la vraie annulation du tour 2");
    assert_eq!(aborts[0]["texte_recu"], 2);
    let partiel = ledger.iter().find(|l| l.get("partiel").and_then(|p| p.as_bool()) == Some(true)).expect("partiel du tour 2");
    assert_eq!(partiel["contenu"], "ok");
    assert_eq!(partiel["interrompu"], "user");
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "deux gestes = deux appels");
    drop(tx2); // le stub se débloque et se termine.
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- E08 S3 : boucle d'outils bornée (whitelist Annexe A appliquée, refus typés tracés) ------------------------
//
// Matrice S3 sur le harnais stub existant : tour `tool_calls` bout en bout, matrice de refus
// (schéma, hors_racine, hors_whitelist_ecriture, script_non_whiteliste, mutation_interdite,
// approbation_requise) avec relecture ledger, refus rendus au modèle, plafonds + marqueurs,
// borne 16 (surcharge) et budget (surcharge), scripts factices `uv run` sous racine temp +
// annulation en plein script, test négatif REQ-02 (commande UI = zéro outil).

use serde_json::json;

/// Frame SSE d'un tool call complet (un delta par appel — la fusion E07 est exercée bout en
/// bout par `tests/gate.rs` ; ici la forme conforme suffit à la boucle).
fn data_tool_call(index: u32, id: &str, nom: &str, arguments: &serde_json::Value) -> String {
    json!({
        "choices": [{
            "index": 0,
            "delta": {"tool_calls": [{
                "index": index,
                "id": id,
                "function": {"name": nom, "arguments": arguments.to_string()}
            }]},
            "finish_reason": serde_json::Value::Null
        }]
    })
    .to_string()
}

/// Réponse SSE portant N tool calls (id/name/arguments) + usage optionnel.
fn reponse_tool_calls(appels: &[(&str, &str, serde_json::Value)], usage: Option<&str>) -> String {
    let data: Vec<String> = appels
        .iter()
        .enumerate()
        .map(|(i, (id, nom, args))| data_tool_call(i as u32, id, nom, args))
        .collect();
    let refs: Vec<&str> = data.iter().map(String::as_str).collect();
    frames_sse(&refs, usage)
}

fn reponse_texte(texte: &str, usage: Option<&str>) -> String {
    let echappe = texte.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    frames_sse(&[&format!(r#"{{"choices":[{{"index":0,"delta":{{"content":"{echappe}"}},"finish_reason":null}}]}}"#)], usage)
}

/// Harnais avec options complètes (surcharges E08 S3 : borne, budget, whitelist, timeout script).
fn harnais_avec(options: OptionsMoteur) -> Harnais {
    let racine = std::env::temp_dir().join(format!(
        "bmad-engine-it-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        compteur_test()
    ));
    std::fs::create_dir_all(&racine).unwrap();
    let moteur = demarrer_options(racine.clone(), options);
    Harnais { moteur, racine }
}

fn kinds(ledger: &[serde_json::Value]) -> Vec<String> {
    ledger.iter().filter_map(|l| l.get("kind").and_then(|k| k.as_str()).map(str::to_owned)).collect()
}

/// E08-REQ-01/13/19 : tour stub avec `tool_calls` — appel → résultat `role:"tool"` au fil
/// (re-POSTé) → texte final ; `turn_done` porte l'usage CUMULÉ + le nombre d'appels modèle ;
/// couples `tool_call`/`tool_result` corrélés `{tour, appel}` au ledger ; contenu du fichier
/// ABSENT du ledger (cible + octets seulement) ; envelope `v:1` tenue.
#[test]
fn tour_outil_nominal_read_file() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/notes.md"), "PREMIERE-LINE\nCONTENU-SECRET-LIGNE2").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            // Second appel interne : le fil porte le résultat — réponse texte finale.
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("voici-le-contenu", Some(USAGE_FIXTURE))));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("call_abc", "read_file", json!({"chemin": "_bmad-output/notes.md"}))],
                        Some(USAGE_FIXTURE)
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lis la note".to_owned()), parts: Vec::new() });

    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee {
        EngineEvent::SessionCreee { id, .. } => id,
        _ => unreachable!(),
    };
    let appele = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { nom, .. } if nom == "read_file"));
    match &appele {
        EngineEvent::OutilAppele { tour, appel, cible, .. } => {
            assert_eq!(*tour, 1);
            assert_eq!(*appel, 1);
            assert_eq!(cible, "_bmad-output/notes.md", "cible citable = chemin confiné");
        }
        _ => unreachable!(),
    }
    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    assert!(matches!(termine, EngineEvent::OutilTermine { appel: 1, .. }));
    let fini = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    match fini {
        EngineEvent::TourFini { usage, .. } => {
            let u = usage.expect("usage CUMULÉ des deux appels internes");
            assert_eq!(u.total_tokens, 64, "somme des deux chunks d'usage (32 + 32) — AD-20");
        }
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "deux appels modèle internes pour un tour (N POST bornés)");

    // Refus/RÉSULTAT rendu au modèle : le second POST porte le message `role:"tool"` clé par
    // `tool_call_id` (E08-REQ-09 — jamais un silence).
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("\"role\":\"tool\""), "le résultat d'outil rejoint le fil re-POSTé");
    assert!(vus[1].contains("call_abc"), "appariement par tool_call_id serveur");
    assert!(vus[1].contains("PREMIERE-LINE"), "la sortie bornée est rendue au modèle");

    let ledger = lire_ledger(&h.racine, &id);
    let ks = kinds(&ledger);
    assert!(ks.contains(&"tool_call".to_owned()) && ks.contains(&"tool_result".to_owned()));
    let tool_call = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).unwrap();
    let tool_result = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    // Corrélation {tour, appel} (AD-14) + envelope v:1 (E08-REQ-19).
    assert_eq!((tool_call["tour"].as_u64(), tool_call["appel"].as_u64()), (Some(1), Some(1)));
    assert_eq!((tool_result["tour"].as_u64(), tool_result["appel"].as_u64()), (Some(1), Some(1)));
    assert_eq!(tool_call["id"], "call_abc", "tool_call_id serveur consigné si présent");
    assert_eq!(tool_call["nom"], "read_file");
    assert_eq!(tool_result["statut"], "ok");
    assert_eq!(tool_call["v"], 1, "envelope v:1 conservée");
    // REQ-13 : turn_done porte l'usage cumulé + le nombre d'appels modèle internes.
    let done = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_done")).unwrap();
    assert_eq!(done["appels"], 2, "nombre d'appels modèle internes du tour");
    assert_eq!(done["usage"]["total"], 64);
    // E08-REQ-19 : le CONTENU lu n'entre jamais AU-DELÀ de l'extrait borné d'une ligne (AD-14)
    // — la deuxième ligne du fichier ne doit atteindre NI le ledger NI nulle part ailleurs.
    let brut = std::fs::read_to_string(h.racine.join("_bmad-output/chat").join(format!("{id}.jsonl"))).unwrap();
    assert!(!brut.contains("CONTENU-SECRET-LIGNE2"), "contenu au-delà de l'extrait : jamais au ledger");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Matrice de refus BOUT EN BOUT (E08-REQ-03..08) : un seul pas modèle portant CINQ appels —
/// schéma inconnu, hors racine, hors whitelist d'écriture, script non whitelisté, `tickets.py`
/// mutation. Chaque refus : tracé `tool_result` avec son code, JAMAIS exécuté, ET rendu au
/// modèle comme résultat d'outil (E08-REQ-09). `update_state` a QUITTÉ cette matrice en S4 :
/// il n'est plus refusé typé mais SUSPENDU (`ApprobationRequise`) — matrice S4 dédiée plus bas.
#[test]
fn matrice_refus_bout_en_bout() {
    let h = harnais(None);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("compris", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[
                            ("c1", "read_file", json!({"chemin": "a.md", "flag_inconnu": true})),
                            ("c2", "read_file", json!({"chemin": "../../etc/passwd"})),
                            ("c3", "write_artifact", json!({"chemin": "src/x.rs", "contenu": "x"})),
                            ("c4", "run_script", json!({"script": "outillage/inconnu.py"})),
                            ("c5", "run_script", json!({"script": "_bmad/method/scripts/tickets.py", "args": ["mark", "x"]})),
                        ],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // Refus RENDUS au modèle (E08-REQ-09) : cinq messages `role:"tool"`, codes citables.
    for code in ["schema_invalide", "hors_racine", "hors_whitelist_ecriture", "script_non_whiteliste", "mutation_interdite"] {
        assert!(vus[1].contains(code), "refus {code} rendu au modèle comme résultat d'outil");
    }
    assert_eq!(vus[1].matches("\"role\":\"tool\"").count(), 5, "un message tool par appel — protocole intact");

    // Relecture ledger : cinq couples corrélés, statuts `refus_garde_fou`, causes citables.
    let fichiers = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap();
    let fichier = fichiers.map(|f| f.unwrap().path()).next().expect("un fichier ledger");
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultats: Vec<(u32, String, Option<String>)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| {
            (
                l.get("appel").and_then(|a| a.as_u64()).unwrap() as u32,
                l.get("statut").and_then(|s| s.as_str()).unwrap().to_owned(),
                l.get("cause").and_then(|c| c.as_str()).map(str::to_owned),
            )
        })
        .collect();
    assert_eq!(
        resultats,
        vec![
            (1, "refus_garde_fou".to_owned(), Some("schema_invalide".to_owned())),
            (2, "refus_garde_fou".to_owned(), Some("hors_racine".to_owned())),
            (3, "refus_garde_fou".to_owned(), Some("hors_whitelist_ecriture".to_owned())),
            (4, "refus_garde_fou".to_owned(), Some("script_non_whiteliste".to_owned())),
            (5, "refus_garde_fou".to_owned(), Some("mutation_interdite".to_owned())),
        ],
        "couple tool_call+tool_result par appel soumis, causes citables, `appel` croissant"
    );
    let nb_appels = ledger.iter().filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).count();
    assert_eq!(nb_appels, 5, "CHAQUE appel soumis est tracé — refus compris (E08-REQ-19)");
    // JAMAIS exécuté : aucun fichier créé hors whitelist.
    assert!(!h.racine.join("src").exists(), "hors_whitelist_ecriture jamais exécuté");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-18 (scission S4 de l'ancien test S3 `write_artifact_neuf_execite_existante_refuse`) :
/// `write_artifact` fichier NEUF → exécuté SANS approbation (aucun `ApprobationRequise`, aucune
/// friction ajoutée) ; fichier sur disque, ledger cible + octets, contenu JAMAIS au ledger.
#[test]
fn write_artifact_neuf_execite_sans_approbation() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("w1", "write_artifact", json!({"chemin": "_bmad-output/neuf.md", "contenu": "TEXTE-ARTEFACT"}))],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écris".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/neuf.md")).unwrap(), "TEXTE-ARTEFACT");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    let brut = std::fs::read_to_string(&fichier).unwrap();
    assert!(!brut.contains("TEXTE-ARTEFACT"), "contenu JAMAIS au ledger (E08-REQ-19)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- E08 S4 : sortie destructrice sous approbation explicite (AD-13/AD-14, E08-REQ-14..18) --------------
//
// Matrice S4 sur le harnais stub : suspension write_artifact (événement + payload verbatim),
// décision approuver/refuser/annuler, update_state médiatisé via tickets.py mark (argv capturé
// par script factice), id inconnu ignoré, `v:1` conservé.

/// E08-REQ-14/15 — `write_artifact` cible EXISTANTE : SUSPENSION `ApprobationRequise` (payload
/// verbatim — repli honnête sans `resume` du modèle), puis « Approuver l'écrasement » →
/// exécution + `tool_result{statut:"ok"}` relu + boucle reprend jusqu'au texte final.
#[test]
fn approbation_write_artifact_existant_suspension_puis_approbation() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("w2", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écrase".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);

    // Suspension : événement émis AVANT toute décision — payload VERBATIM (repli honnête car
    // le modèle n'a pas porté de `resume`).
    let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match &suspendu {
        EngineEvent::ApprobationRequise { approbation, nom, cible, resume, tour, appel, .. } => {
            assert_eq!(approbation, "appr_1_1", "id `<tour>_<appel>` rejouable dans RepondreApprobation");
            assert_eq!(*tour, 1);
            assert_eq!(*appel, 1);
            assert_eq!(nom, "write_artifact");
            assert_eq!(cible, "_bmad-output/existe.md", "cible verbatim (même texte que tool_call.cible)");
            assert_eq!(resume, "Le fichier `_bmad-output/existe.md` existe déjà — l'appel l'écraserait.", "repli honnête par kind (décision B)");
        }
        _ => unreachable!(),
    }

    // Décision explicite (INV-1 : l'approbation EST le geste) avec l'id ÉMIS.
    envoyer(
        &h.moteur,
        EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: true },
    );

    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Exécution preuve : fichier ÉCRASÉ sur disque ; `tool_result{ok}` relu au ledger.
    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "NOUVEAU");
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("\"role\":\"tool\""), "le résultat reprend la boucle (re-POST)");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultats: Vec<(String, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["statut"].as_str().unwrap().to_owned(), l["nom"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(resultats, vec![("ok".to_owned(), "write_artifact".to_owned())], "décision tracée au ledger (INV-3)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-15 — « Refuser » : résultat typé « refusé par l'utilisateur » rendu au modèle au
/// re-POST (`role:"tool"`), `OutilTermine{statut:"refus_utilisateur"}`, `tool_result` tracé au
/// ledger, boucle reprend sous les mêmes bornes (texte final) — fichier d'origine INTACT.
#[test]
fn approbation_refus_resulte_au_modele_boucle_reprend() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("compris", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("w1", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU", "resume": "je rafraîchis la note"}))],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écrase".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    // Décision B : le `resume` du modèle est reliné VERBATIM (jamais reformulé).
    match &suspendu {
        EngineEvent::ApprobationRequise { resume, approbation, .. } => {
            assert_eq!(resume, "je rafraîchis la note");
            assert_eq!(approbation, "appr_1_1");
        }
        _ => unreachable!(),
    }

    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: false });

    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "refus_utilisateur"));
    assert!(matches!(termine, EngineEvent::OutilTermine { appel: 1, .. }));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }), );

    // Refus RENDU au modèle : message `role:"tool"` typé au re-POST ; fichier INTACT.
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("\"role\":\"tool\""), "le refus reprend la boucle (jamais un silence)");
    assert!(vus[1].contains("refusé par l'utilisateur"), "résultat typé au modèle");
    assert!(vus[1].contains("refus_utilisateur"), "code citable");
    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "ORIGINAL", "refus → JAMAIS exécuté");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "refus_utilisateur", "INV-3 : décision citable au ledger");
    assert_eq!(resultat["cause"], "refus_utilisateur");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-16 — « ■ Arrêter » PENDANT l'attente : acquit avec partiel (règle d'or, K3a) +
/// `tool_result{statut:"annule"}` tracé au ledger ; fichier d'origine INTACT (jamais exécuté).
/// Aucun minuteur n'a cou — l'annulation est la seule sortie.
#[test]
fn approbation_annulee_acquit_partiel_et_resultat_annule() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();

    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(
            &mut flux,
            &format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(
                    &[("w1", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU"}))],
                    None
                )
            ),
        );
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écrase".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));

    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    assert!(matches!(acquit, EngineEvent::TourAnnule { .. }), "acquit borné — jamais un hang");

    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "ORIGINAL", "annulé → jamais exécuté");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).expect("annulation tracée au ledger");
    assert_eq!(resultat["statut"], "annule", "INV-3 : décision d'annulation citable");
    assert!(ledger.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_abort")), "règle d'or : acquit du tour");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-17 — `update_state` approuvé : mutation MÉDIATISÉE via `uv run <tickets.py> --project-
/// root <racine> mark <dossier> <ticket> <etat>` — argv FIXÉ capturé par le script factice
/// (surcharge `OptionsMoteur.script_tickets_py`) ; `tool_result{ok}`. Sortie NON NULLE (état
/// invalide) = `erreur` typée tracée, JAMAIS un faux vert (INV-2).
#[test]
fn update_state_approuve_argv_tickets_py_fixe() {
    let h = harnais_avec(OptionsMoteur { script_tickets_py: Some("tickets_test.py".to_owned()), ..Default::default() });
    // Script factice : capture son argv (une ligne par argument) puis quitte en 0.
    std::fs::write(
        h.racine.join("tickets_test.py"),
        "import pathlib, sys\npathlib.Path(\"_bmad-output/argv-capture.txt\").write_text(\"\\n\".join(sys.argv[1:]))\nprint(\"marké\")\n",
    )
    .unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("u1", "update_state", json!({"dossier": "epic-x", "ticket": "3", "etat": "done"}))],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("passe en done".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match &suspendu {
        EngineEvent::ApprobationRequise { nom, cible, resume, approbation, .. } => {
            assert_eq!(nom, "update_state", "toujours destructeur — suspension systématique");
            assert_eq!(cible, "epic-x #3 → done");
            assert_eq!(resume, "3 passerait à « done » — la mutation passe par tickets.py, médiatisée par le moteur.");
            assert_eq!(approbation, "appr_1_1");
        }
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: true });

    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Argv FIXÉ capturé : le MODÈLE n'a rien choisi — le moteur a monté l'appel.
    let argv = std::fs::read_to_string(h.racine.join("_bmad-output/argv-capture.txt")).expect("tickets.py mark bien lancé");
    let lignes: Vec<&str> = argv.lines().collect();
    assert_eq!(lignes[0], "--project-root", "argv fixé par le moteur");
    assert_eq!(std::path::Path::new(lignes[1]), h.racine.as_path(), "racine réelle du projet");
    assert_eq!(&lignes[2..], &["mark", "epic-x", "3", "done"], "sous-commande mark + arguments validés");
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("marké"), "sortie du script rendue au modèle");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-17 (INV-2) — `update_state` approuvé mais `tickets.py mark` quitte NON NULLE (état
/// invalide…) : statut « erreur », cause `exit_2` citable, texte signalant le CODE DE SORTIE —
/// jamais un faux vert.
#[test]
fn update_state_approuve_sortie_non_nulle_erreur_pas_faux_vert() {
    let h = harnais_avec(OptionsMoteur { script_tickets_py: Some("tickets_rate.py".to_owned()), ..Default::default() });
    std::fs::write(
        h.racine.join("tickets_rate.py"),
        "import sys\nprint(\"état invalide\", file=sys.stderr)\nraise SystemExit(2)\n",
    )
    .unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        let reponse = if corps.contains("\"role\":\"tool\"") {
            reponse_texte("compris", None)
        } else {
            reponse_tool_calls(&[("u1", "update_state", json!({"dossier": "d", "ticket": "3", "etat": "brate"}))], None)
        };
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse));
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("mark".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: true });

    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "erreur"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "erreur");
    assert_eq!(resultat["cause"], "exit_2", "cause citable — jamais un faux vert");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VG-1 — repli `resume` VIDE/whitespace : le modèle porte un `resume` présent mais vide (ou
/// uniquement des espaces) sur un appel destructeur → `ApprobationRequise.resume` émis = la
/// SYNTHÈSE honnête par kind (pince le filtre trim : le repli part d'un `resume` vide, pas
/// seulement absent — sinon l'UI recevrait un payload incomplet et Gilles n'aurait plus de
/// boutons de décision).
#[test]
fn approbation_resume_vide_ou_blanc_repli_synthese_honnete() {
    for resume_modele in ["", "   "] {
        let h = harnais(None);
        std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
        std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();

        let resume_capture = resume_modele.to_owned();
        let (url, _) = stub(move |mut flux, _entetes, corps| {
            let reponse = if corps.contains("\"role\":\"tool\"") {
                reponse_texte("fait", None)
            } else {
                reponse_tool_calls(
                    &[("w1", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU", "resume": resume_capture.as_str()}))],
                    None,
                )
            };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse));
        });

        configurer(&h.moteur, &url);
        envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écrase".to_owned()), parts: Vec::new() });
        attendre(&h.moteur, est_session_creee);
        let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
        match &suspendu {
            EngineEvent::ApprobationRequise { resume, .. } => {
                assert_eq!(
                    resume,
                    "Le fichier `_bmad-output/existe.md` existe déjà — l'appel l'écraserait.",
                    "resume {resume:?} → synthèse honnête par kind (jamais un payload incomplet)"
                );
            }
            _ => unreachable!(),
        }
        envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: false });
        attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
        let _ = std::fs::remove_dir_all(&h.racine);
    }
}

/// EC-3 — garde argv `update_state` : `dossier`/`ticket`/`etat` vides ou `-`-préfixés ne partent
/// JAMAIS vers argparse (`tickets.py mark -h …` imprime l'aide et sort en 0 = faux vert possible) ;
/// un `dossier` absolu ou à composants `..` est REJETÉ de même — `tickets.py locate_dir` l'emploierait
/// TEL QUEL et muterait un arbre de tickets HORS de la racine projet, dossier que le payload
/// d'approbation (`cible` = « {ticket} → {etat} ») n'expose PAS. Refus TYPÉ tracé au ledger ;
/// le script factice n'est JAMAIS lancé (marqueur absent).
#[test]
fn update_state_approuve_garde_argv_pas_de_faux_vert() {
    for arguments in [
        // `etat: "-h"` — sans garde, argparse imprimerait l'aide et sortirait en 0.
        json!({"dossier": "epic-x", "ticket": "3", "etat": "-h"}),
        // `dossier` hors racine — `locate_dir` l'emploierait tel quel (cwd du script = racine).
        json!({"dossier": "../hors-racine", "ticket": "3", "etat": "done"}),
    ] {
        let h = harnais_avec(OptionsMoteur { script_tickets_py: Some("tickets_test.py".to_owned()), ..Default::default() });
        std::fs::write(
            h.racine.join("tickets_test.py"),
            "import pathlib\npathlib.Path(\"_bmad-output/lance.txt\").write_text(\"lancé\")\nprint(\"marké\")\n",
        )
        .unwrap();

        let args = arguments.clone();
        let (url, _) = stub(move |mut flux, _entetes, corps| {
            let reponse = if corps.contains("\"role\":\"tool\"") {
                reponse_texte("compris", None)
            } else {
                reponse_tool_calls(&[("u1", "update_state", args.clone())], None)
            };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse));
        });

        configurer(&h.moteur, &url);
        envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("mark".to_owned()), parts: Vec::new() });
        attendre(&h.moteur, est_session_creee);
        attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
        envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: true });

        attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "erreur"));
        attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

        // Script JAMAIS lancé (marqueur absent) ; erreur typée citable au ledger.
        assert!(!h.racine.join("_bmad-output/lance.txt").exists(), "garde argv : aucun lancement de script");
        let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
        let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
        let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
        assert_eq!(resultat["statut"], "erreur", "jamais un faux vert (INV-2)");
        assert_eq!(resultat["cause"], "argument_invalide", "cause citable");
        let _ = std::fs::remove_dir_all(&h.racine);
    }
}

/// E08-REQ-15 (défensif) — `RepondreApprobation` avec un id qui ne matche PAS l'attente pendante
/// (ou aucune attente) : ignoré honnêtement — aucune exécution, aucun effet fantôme (INV-1).
/// La vraie attente reste intacte et se décide ensuite normalement.
#[test]
fn repondre_approbation_id_inconnu_ignore() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/existe.md"), "ORIGINAL").unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("w1", "write_artifact", json!({"chemin": "_bmad-output/existe.md", "contenu": "NOUVEAU"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    // Id inconnu AVANT toute attente : no-op honnête.
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_fantome".to_owned(), decision: true });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("écrase".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));

    // Mauvais id PENDANT l'attente : ignoré — le fichier survit, l'attente vit encore.
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_9_9".to_owned(), decision: true });
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "ORIGINAL", "aucune exécution fantôme");

    // La vraie décision débloque la suspension.
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_1".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert_eq!(std::fs::read_to_string(h.racine.join("_bmad-output/existe.md")).unwrap(), "NOUVEAU");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-18 — appels NON destructeurs (`read_file` + `glob`, soumis par ce test) : exécutés
/// SANS `ApprobationRequise`, aucune friction ajoutée (matrice S3 conservée — ce test garde le
/// invariant « pas de suspension intempestive » au niveau événement). Le script whitelisté est
/// couvert par la matrice S3 existante (`run_script_uv_run_sain` n'émet aucune approbation) —
/// pas re-soumis ici.
#[test]
fn non_destructeurs_sans_approbation() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/notes.md"), "CONTENU").unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[
                            ("r1", "read_file", json!({"chemin": "_bmad-output/notes.md"})),
                            ("g1", "glob", json!({"motif": "_bmad-output/*"})),
                        ],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("liste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    // Le tour se termine — et TOUT ce qui reste dans le canal ne contient AUCUNE approbation
    // (un `ApprobationRequise` émis serait encore en attente : on ne filtre que `TourFini`).
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    while let Ok(evt) = h.moteur.evenements.try_recv() {
        assert!(!matches!(evt, EngineEvent::ApprobationRequise { .. }), "non destructeur → aucune approbation (E08-REQ-18)");
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-10 : lecture au-delà de 256 KiB → troncature avec marqueur EXPLICITE (jamais
/// silencieuse) ; la sortie retenue reste sous le plafond.
#[test]
fn plafond_lecture_marqueur_explicite() {
    // Budget surchargé : la sortie bornée 256 KiB (≈ 87k tokens) doit tenir dans le fil re-POSTé
    // pour observer le marqueur — le gate budget sous sortie volumineuse est testé séparément.
    // RECALAGE AD-21 (200 000 → 400 000) : le compte CORRIGÉ (×2.5) pèse ≈ 221 000 pour cette
    // sortie — un budget de 200 000 tuerait le tour en cœur incompactable ; l'INTENT (marqueur
    // rendu au modèle, octets au ledger) veut un budget qui couvre la sortie corrigée.
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(400_000), ..Default::default() });
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/gros.md"), "x".repeat(300_000)).unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("r1", "read_file", json!({"chemin": "_bmad-output/gros.md"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lis".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[tronqué : 256 KiB atteints]"), "marqueur explicite rendu au modèle");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    // Colonne ledger stable (octets LUS avant marqueur) : exactement le plafond.
    assert_eq!(resultat["octets"].as_u64().unwrap(), 256 * 1024, "sortie retenue bornée au plafond");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-11 : tour dépassant la borne d'appels (surcharge `borne_appels_outils = 1`) → arrêt
/// typé `limite_outils` + `turn_error` tracé — jamais un hang.
#[test]
fn borne_appels_arret_type_limite_outils() {
    let h = harnais_avec(OptionsMoteur { borne_appels_outils: Some(1), ..Default::default() });
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        // Le modèle INSISTE : toujours un tool call (fichier absent → erreur, mais l'appel compte).
        ecrire(
            &mut flux,
            &format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("k", "read_file", json!({"chemin": "_bmad-output/absent.md"}))], None)
            ),
        );
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("boucle".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "limite_outils"),
        _ => unreachable!(),
    }
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).unwrap();
    assert_eq!(turn_error["cause"], "flux_limite_outils", "arrêt typé tracé au ledger");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-12 : budget vérifié à CHAQUE appel interne — résultat d'outil volumineux →
/// dépassement au pas suivant → arrêt typé `budget` tracé (surcharge `budget_tokens`).
/// RECALAGE AD-21 (60 → 5000) : le compte corrigé (×2.5 initial + specs outils, ~2 590 corrigés
/// pour system+user+specs) dépasserait un budget de 60 AVANT le premier POST — l'INTENT
/// (« arrêt typé APRÈS l'échange tracé ») exige un premier POST, d'où 5 000 : premier pas sous
/// seuil, second pas (résultat 6 000 chars) au-delà → cœur incompactable → arrêt typé.
#[test]
fn budget_depassement_arret_type() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(5_000), ..Default::default() });
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/gros.md"), "x".repeat(6_000)).unwrap();

    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(
            &mut flux,
            &format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("b1", "read_file", json!({"chemin": "_bmad-output/gros.md"}))], None)
            ),
        );
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "budget"),
        _ => unreachable!(),
    }
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let turn_error = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("turn_error")).unwrap();
    assert_eq!(turn_error["cause"], "flux_budget");
    // L'échange en vol a bien eu lieu (tracé) avant l'arrêt typé.
    assert!(ledger.iter().any(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-12 (échanges entiers) : sous budget serré, les paires ANCIENTES sont tronquées mais
/// les échanges outils EN VOL restent ENTIERS au fil re-POSTé (jamais coupés — protocole).
/// RECALAGE AD-21 (120 → 4 000) : les specs outils seules pèsent ~2 510 corrigés (×2.5) — un
/// budget de 120 tuerait le tour avant tout échange ; l'INTENT (« paires anciennes tronquées,
/// échanges entiers, tour achevé ») veut un budget qui couvre le cœur (system+specs+échanges)
/// mais pas la paire ancienne : 4 000 le préserve exactement.
#[test]
fn budget_echanges_en_vol_entiers_paires_anciennes_tronquees() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(4_000), ..Default::default() });
    // Reprise : historique ancien volumineux (2 messages de 3 000 caractères).
    std::fs::create_dir_all(h.racine.join("_bmad-output/chat")).unwrap();
    let fid = "20260101-000000-aaaa";
    let gros = "H".repeat(3_000);
    std::fs::write(
        h.racine.join("_bmad-output/chat").join(format!("{fid}.jsonl")),
        format!(
            "{{\"v\":1,\"ts\":\"t\",\"kind\":\"session_start\",\"agent\":\"{AGENT}\",\"modele\":\"{MODELE}\"}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"message\",\"role\":\"user\",\"contenu\":\"HISTORIQUE-ANCIEN-{gros}\",\"tour\":1}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"message\",\"role\":\"assistant\",\"contenu\":\"REP-ANCIEN-{gros}\",\"tour\":1}}\n"
        ),
    )
    .unwrap();
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/petit.md"), "PETIT-RESULTAT-ENTIER").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("e1", "read_file", json!({"chemin": "_bmad-output/petit.md"}))], None)
                ),
            );
        }
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url: url.clone(), cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("PETIT-RESULTAT-ENTIER"), "échange en vol CONSERVÉ ENTIER");
    assert!(!vus[1].contains("HISTORIQUE-ANCIEN"), "paire ancienne tronquée par le gate (idiome existant)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-07 : `run_script` sain exécuté en `uv run` argv array sous racine temp (whitelist
/// surchargée par `OptionsMoteur` — script factice) ; la sortie bornée rejoint le fil.
#[test]
fn run_script_uv_run_sain() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["script_test.py".to_owned()]),
        ..Default::default()
    });
    std::fs::write(h.racine.join("script_test.py"), "print(\"SALUT-DU-SCRIPT\")\n").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("s1", "run_script", json!({"script": "script_test.py"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lance".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("SALUT-DU-SCRIPT"), "sortie du script rendue au modèle");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let appel = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).unwrap();
    assert_eq!(appel["cible"], "script_test.py", "argv joiné en texte — « every command leaves as text »");
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// AD-12/AD-15 : annulation EN PLEIN script — le tour est acquitté borné (`TourAnnule`, règle
/// d'or) ; le script a bien démarré (marqueur écrit avant le sommeil). Le kill du processus
/// (`kill_on_drop`) est mono-niveau par conception (limitation documentée AD-12).
#[test]
fn annulation_en_plein_script_acquit_borne() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["lent.py".to_owned()]),
        ..Default::default()
    });
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(
        h.racine.join("lent.py"),
        "import pathlib, time\npathlib.Path(\"_bmad-output/demarre.txt\").write_text(\"TOURNE\")\ntime.sleep(30)\n",
    )
    .unwrap();

    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(
            &mut flux,
            &format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("l1", "run_script", json!({"script": "lent.py"}))], None)
            ),
        );
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lance".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { .. }));
    // Preuve que le script a bien été spawné sous `uv run` : son marqueur (écrit avant le
    // sommeil) apparaît — ATTENDU avant l'annulation (annuler plus tôt tuerait `uv` avant que
    // Python ne démarre : l'annulation efficace à tout pas est déjà le contrat AD-15).
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !h.racine.join("_bmad-output/demarre.txt").exists() {
        assert!(std::time::Instant::now() < deadline, "le script factice a démarré sous uv run");
        std::thread::sleep(Duration::from_millis(50));
    }
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    assert!(matches!(acquit, EngineEvent::TourAnnule { .. }), "acquit borné en plein script — jamais un hang");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-02 (négatif) : commande UI / reprise HORS tour geste → AUCUN appel d'outil — seuls
/// les `tool_calls` du modèle ouvrent un appel. Ici : tour texte seul → zéro ligne d'outil.
#[test]
fn commande_ui_hors_tour_geste_zero_outil() {
    let h = harnais(None);
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("réponse texte", Some(USAGE_FIXTURE))));
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let ks = kinds(&ledger);
    assert!(!ks.iter().any(|k| k == "tool_call" || k == "tool_result"), "aucun appel d'outil hors tool_calls du modèle");
    assert!(!ks.iter().any(|k| k == "tool_call"));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-10 (glob) : motif matchant au-delà de 500 entrées → plafond 500 + marqueur EXPLICITE
/// rendu au modèle (jamais silencieux). 501 fichiers factices sous racine temp.
#[test]
fn plafond_glob_marqueur_explicite() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(200_000), ..Default::default() });
    let dossier = h.racine.join("_bmad-output");
    std::fs::create_dir_all(&dossier).unwrap();
    for i in 0..501 {
        std::fs::write(dossier.join(format!("f{i:03}.md")), "x").unwrap();
    }

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("g1", "glob", json!({"motif": "_bmad-output/**"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("liste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[tronqué : 500 entrées atteintes]"), "marqueur explicite rendu au modèle");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-10 (sortie script) : stdout au-delà de 64 KiB → troncature + marqueur EXPLICITE
/// (script factice imprimant 100 000 octets, whitelist surchargée sous racine temp).
#[test]
fn plafond_sortie_script_marqueur_explicite() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["gros.py".to_owned()]),
        budget_tokens: Some(200_000),
        ..Default::default()
    });
    std::fs::write(h.racine.join("gros.py"), "print(\"x\" * 100_000)\n").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("s1", "run_script", json!({"script": "gros.py"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lance".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[tronqué : 64 KiB atteints]"), "marqueur explicite rendu au modèle");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    assert!(resultat["octets"].as_u64().unwrap() <= 64 * 1024 + 64, "sortie retenue bornée au plafond");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// REQ-10 (discriminant, revue) : script écrivant BIEN AU-DELÀ du tube (4 millions d'octets) →
/// troncature + marqueur, statut `ok` — JAMAIS `timeout_script` (le tube est drainé après
/// troncature ; sans ça, l'écrivain se bloque sur le tube plein et le faux timeout tombe au
/// délai de `timeout_script`).
#[test]
fn run_script_depassant_le_tube_tronque_pas_timeout() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["tide.py".to_owned()]),
        timeout_script: Some(Duration::from_secs(10)),
        budget_tokens: Some(200_000),
        ..Default::default()
    });
    std::fs::write(h.racine.join("tide.py"), "print(\"x\" * 4_000_000)\n").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("t1", "run_script", json!({"script": "tide.py"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lance".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[tronqué : 64 KiB atteints]"), "marqueur explicite — jamais un timeout");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok", "drain du tube : statut ok, jamais timeout_script");
    assert!(resultat.get("cause").and_then(|c| c.as_str()) != Some("timeout_script"));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// INV-2 « jamais de faux vert » (revue) : sortie NON NULLE d'un script (`raise SystemExit(2)`) →
/// statut « erreur », cause « exit_2 » au ledger, texte rendu au modèle signalant le CODE DE
/// SORTIE — le stdout n'est jamais présenté comme un succès.
#[test]
fn run_script_sortie_non_nulle_erreur_pas_faux_vert() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["rate.py".to_owned()]),
        ..Default::default()
    });
    std::fs::write(h.racine.join("rate.py"), "print(\"AVANT-LE-RATE\")\nraise SystemExit(2)\n").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(&[("x1", "run_script", json!({"script": "rate.py"}))], None)
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lance".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "erreur"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("code 2"), "le modèle voit le CODE DE SORTIE, pas un succès");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "erreur");
    assert_eq!(resultat["cause"], "exit_2", "cause citable au ledger");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Le chemin `timeout` de `run_script` exercé (revue) : script dormant + surcharge
/// `timeout_script` → `TourFini` (jamais un hang), statut « timeout », cause « timeout_script ».
#[test]
fn run_script_dort_timeout_script_borne() {
    let h = harnais_avec(OptionsMoteur {
        whitelist_scripts: Some(vec!["dort.py".to_owned()]),
        timeout_script: Some(Duration::from_millis(500)),
        ..Default::default()
    });
    std::fs::write(h.racine.join("dort.py"), "import time\ntime.sleep(30)\n").unwrap();

    let (url, _) = stub(|mut flux, _entetes, corps| {
        let reponse = if corps.contains("\"role\":\"tool\"") {
            reponse_texte("fin", None)
        } else {
            reponse_tool_calls(&[("d1", "run_script", json!({"script": "dort.py"}))], None)
        };
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse));
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("dors".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "timeout"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "timeout");
    assert_eq!(resultat["cause"], "timeout_script", "cause citable au ledger");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E08-REQ-02 (négatif, reprise — revue) : un ledger portant des lignes `tool_call`/
/// `tool_result` est relu à la reprise — la whitelist de kinds de `charger_historique` les
/// ignore : le fil re-POSTé ne contient AUCUN `"role":"tool"` et le nouveau tour n'écrit
/// AUCUNE nouvelle ligne outil.
#[test]
fn reprise_ledger_portant_lignes_outil_ignores() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output/chat")).unwrap();
    let fid = "20260101-000000-toolu";
    std::fs::write(
        h.racine.join("_bmad-output/chat").join(format!("{fid}.jsonl")),
        format!(
            "{{\"v\":1,\"ts\":\"t\",\"kind\":\"session_start\",\"agent\":\"{AGENT}\",\"modele\":\"{MODELE}\"}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"message\",\"role\":\"user\",\"contenu\":\"salut\",\"tour\":1}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"tool_call\",\"tour\":1,\"appel\":1,\"id\":\"c1\",\"nom\":\"read_file\",\"cible\":\"a.md\",\"octets\":20}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"tool_result\",\"tour\":1,\"appel\":1,\"nom\":\"read_file\",\"statut\":\"ok\",\"octets\":5}}\n{{\"v\":1,\"ts\":\"t\",\"kind\":\"message\",\"role\":\"assistant\",\"contenu\":\"reponse\",\"tour\":1}}\n",
        ),
    )
    .unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("bonjour", None)));
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url: url.clone(), cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(!vus[0].contains("\"role\":\"tool\""), "aucun role tool au fil re-POSTé après reprise");
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(h.racine.join("_bmad-output/chat").join(format!("{fid}.jsonl"))).unwrap());
    let ks = kinds(&ledger);
    assert_eq!(ks.iter().filter(|k| *k == "tool_call").count(), 1, "aucune NOUVELLE ligne tool_call");
    assert_eq!(ks.iter().filter(|k| *k == "tool_result").count(), 1, "aucune NOUVELLE ligne tool_result");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Cycle de vie du compteur d'appels (revue) : deux tours outil consécutifs → l'`appel` du
/// second repart de 1 ; « Réessayer » après un tour outil → l'`appel` continue de croître et
/// les nouvelles lignes portent `tentative: 2` (corrélation `{tour, appel}` du ledger).
#[test]
fn cycle_de_vie_compteur_appels_tours_consutatifs_et_reessai() {
    let h = harnais(None);
    let requetes = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&requetes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        // Un PAS « premier d'une salve » (index pair) porte le tool call ; l'impair rend le texte.
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        let reponse = if n % 2 == 0 {
            reponse_tool_calls(&[("c", "read_file", json!({"chemin": "_bmad-output/absent.md"}))], None)
        } else {
            reponse_texte("fin", None)
        };
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse));
    });

    configurer(&h.moteur, &url);
    // Tour 1 — outil.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("un".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    // Tour 2 — outil : l'appel repart de 1 (compteur réinitialisé au nouveau tour).
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("deux".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    // Tour 3 — outil puis « Réessayer » : appel continue de croître, tentative 2.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("trois".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: None, parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let calls: Vec<(u32, u32, u32)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call"))
        .map(|l| {
            (
                l["tour"].as_u64().unwrap() as u32,
                l["appel"].as_u64().unwrap() as u32,
                l["tentative"].as_u64().unwrap() as u32,
            )
        })
        .collect();
    assert_eq!(
        calls,
        vec![(1, 1, 1), (2, 1, 1), (3, 1, 1), (3, 2, 2)],
        "compteur par tour ; « Réessayer » fait croître `appel` sous `tentative: 2`"
    );
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Repli d'id déterministe `call_<tour>_<appel>` (revue) : frame SANS `id` serveur → l'id
/// déterministe au `tool_call_id` du fil re-POSTé ET au `tool_call.id` du ledger.
#[test]
fn tool_call_sans_id_server_repli_deterministe() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/notes.md"), "CONTENU").unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fin", None)));
        } else {
            let frame_sans_id = json!({
                "choices": [{
                    "index": 0,
                    "delta": {"tool_calls": [{
                        "index": 0,
                        "function": {"name": "read_file", "arguments": r#"{"chemin":"_bmad-output/notes.md"}"#}
                    }]},
                    "finish_reason": serde_json::Value::Null
                }]
            })
            .to_string();
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(&[&frame_sans_id], None)));
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lis".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("\"tool_call_id\":\"call_1_1\""), "id déterministe au fil re-POSTé");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    let tool_call = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).unwrap();
    assert_eq!(tool_call["id"], "call_1_1", "id déterministe au ledger aussi");
    let _ = std::fs::remove_dir_all(&h.racine);
}
// --- E11 S1 (AD-21) : compactage moteur au-delà du budget calibré ---------------------------------------
//
// La matrice E11 prouve le contrat AD-21 côté moteur : mesure corrigée (×2.5 initial +
// auto-calibration `usage.prompt` bornée [1 ; 4]) au gate ET au trigger, compactage HYBRIDE à
// progression garantie à CHAQUE appel interne au-delà du seuil, événement typé `compactage` au
// ledger (INV-3 — ledger jamais réécrit), zéro appel modèle hors tour lancé (INV-1).

/// E11 — simule un skill volumineux (bug id 9) : le SKILL.md de l'agent sous la racine de test
/// porte une description géante ; le system prompt assemblé en hérite (`read_skill` → frontmatter
/// v7.2.1, scalaire simple).
fn ecrire_skill_volumineux(racine: &std::path::Path, description: &str) {
    let dir = racine.join(".agents").join("skills").join(AGENT);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {AGENT}\ndescription: {description}\n---\n\n# Corps du skill\n"),
    )
    .unwrap();
}

/// Écrit un ledger de reprise `<fid>.jsonl` : session_start + les messages (rôle, contenu)
/// DONNÉS — les rôles sont explicites (jamais inférés du contenu : un renommage silencieux
/// ne doit pas pouvoir inverser des rôles et corrompre les fixtures).
fn ecrire_historique_reprise(racine: &std::path::Path, fid: &str, messages: &[(&str, String)]) {
    std::fs::create_dir_all(racine.join("_bmad-output/chat")).unwrap();
    let mut brut = format!("{{\"v\":1,\"ts\":\"t\",\"kind\":\"session_start\",\"agent\":\"{AGENT}\",\"modele\":\"{MODELE}\"}}\n");
    for (role, contenu) in messages {
        brut.push_str(&format!("{{\"v\":1,\"ts\":\"t\",\"kind\":\"message\",\"role\":\"{role}\",\"contenu\":\"{contenu}\",\"tour\":1}}\n"));
    }
    std::fs::write(racine.join("_bmad-output/chat").join(format!("{fid}.jsonl")), brut).unwrap();
}

/// E11-REQ-01/03 — tour au-delà du seuil ACHEVÉ via compactage hybride (délestage borné d'abord,
/// résumé par le modèle du tour en second recours, queue récente verbatim) : zéro `flux_budget`.
/// Le stub simule le skill volumineux + le résumé DISCRIMINÉ AU CORPS (`stream:false`,
/// `max_tokens`, SANS tools) ; la forme propre de l'appel de résumé est vérifiée ; ledger INTACT
/// (INV-3) + ligne typée `compactage` complète ; le résumé N'ENTRE JAMAIS au ledger ; l'appel de
/// résumé est compté honnêtement dans `turn_done` (coût réel).
#[test]
fn e11_tour_au_dela_du_seuil_acheve_via_compactage() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(8_000), ..Default::default() });
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    // Reprise : historique ancien volumineux (3 petites paires + 1 grosse paire).
    let fid = "20260101-000001-eeee";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..3 {
        ancien.push(("user", format!("HISTORIQUE-E11-{i}-{}", "u".repeat(300))));
        ancien.push(("assistant", format!("REP-E11-{i}-{}", "r".repeat(300))));
    }
    ancien.push(("user", format!("GROS-U-{}", "g".repeat(3_000))));
    ancien.push(("assistant", format!("GROS-R-{}", "g".repeat(3_000))));
    ecrire_historique_reprise(&h.racine, fid, &ancien);

    // Réponse JSON régulière de l'appel de résumé (pas de flux) — usage petit : le recalage ne
    // peut que raboter le facteur (clamp bas), la réduction du résumé reste observable.
    let corps_resume = "{\"choices\":[{\"index\":0,\"message\":{\"role\":\"assistant\",\"content\":\"RÉSUMÉ-ANCIEN-SYNTHETISÉ\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":400,\"completion_tokens\":40,\"total_tokens\":440}}";
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"stream\":false") {
            ecrire(
                &mut flux,
                &format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corps_resume}",
                    corps_resume.len()
                ),
            );
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-COMPACTAGE-E11", Some(USAGE_FIXTURE))));
        }
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    // E11-REQ-01 : le tour ACHEVE — aucun arrêt `flux_budget` ne l'interrompt.
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));

    assert_eq!(requetes.load(Ordering::Relaxed), 2, "résumé + POST principal — aucun appel en plus (INV-1)");
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // Forme PROPRE de l'appel de résumé : stream:false + max_tokens plafonné, SANS tools.
    assert!(vus[0].contains("\"stream\":false"), "le résumé est un POST non-streamé");
    assert!(vus[0].contains("\"max_tokens\":"), "max_tokens plafonné par la constante interne");
    assert!(!vus[0].contains("\"tools\""), "l'appel de résumé ne porte JAMAIS d'outils");
    assert!(vus[0].contains("compression de contexte"), "instructions fixes en français");
    // Contexte envoyé compacté : le résumé libellé y joins ; la partie ancienne a disparu du fil.
    assert!(vus[1].contains("résumé compacté de l'historique ancien"), "résumé libellé au contexte envoyé");
    assert!(vus[1].contains("RÉSUMÉ-ANCIEN-SYNTHETISÉ"));
    assert!(!vus[1].contains("HISTORIQUE-E11-0"), "partie ancienne compactée hors du contexte envoyé");

    let ledger = lire_ledger(&h.racine, &fid);
    // INV-3 : historique JSONL complet INTACT après compactage.
    assert!(
        ledger.iter().any(|l| l["contenu"].as_str().unwrap_or("").contains("HISTORIQUE-E11-0")),
        "ledger intact (INV-3) — seul le contexte ENVOYÉ compactionne"
    );
    // E11-REQ-03 : ligne typée `compactage` complète.
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 1, "une compactage effective par tour ici");
    let c = compactages[0];
    assert_eq!(c["methode"], "resume", "méthode hybride : le résumé a réduit le total");
    assert_eq!(c["tour"], 2);
    assert!(c["appel"].as_u64().unwrap() >= 1, "appel interne tracé");
    assert!(c["avant_est"].as_u64().unwrap() > c["apres_est"].as_u64().unwrap(), "comptes avant/après");
    assert_eq!(
        c["tokens_gagnes"].as_u64().unwrap(),
        c["avant_est"].as_u64().unwrap() - c["apres_est"].as_u64().unwrap()
    );
    assert_eq!(c["usage_prompt"], 400, "usage serveur si disponible");
    // Le résumé N'ENTRE JAMAIS au ledger ni dans session.historique (INV-3).
    let brut = std::fs::read_to_string(h.racine.join("_bmad-output/chat").join(format!("{fid}.jsonl"))).unwrap();
    assert!(!brut.contains("RÉSUMÉ-ANCIEN-SYNTHETISÉ"), "le résumé ne rejoint jamais le ledger");
    assert!(!brut.contains("flux_budget"), "zéro flux_budget (E11-REQ-01)");
    // Coût réel : l'appel de résumé compte dans `turn_done` (jamais de faux état, INV-2).
    let done = ledger.iter().find(|l| bmad_core::kind(l) == Some("turn_done")).unwrap();
    assert_eq!(done["appels"], 2, "résumé + appel principal comptés");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11-REQ-02 + INV-1 — compactage à CHAQUE appel interne au-delà du seuil UNIQUEMENT, et zéro
/// appel hors tour lancé : ouvrir une session SANS geste ne produit AUCUN appel (listings
/// avant/après) ; les appels SOUS seuil ne compactent PAS (le nombre de paires `HISTORIQUE-B-`
/// au fil re-POSTé est inchangé d'un pas à l'autre — seul l'échange outil du pas ajouté change
/// le corps) ; chaque compactage effective porte sa ligne typée
/// avec SON appel ; le ledger garde l'intégralité de l'historique malgré les compactages.
#[test]
fn e11_compactage_a_chaque_appel_interne_au_dela_du_seuil() {
    let h = harnais_avec(OptionsMoteur {
        budget_tokens: Some(9_000),
        methode_compactage: Some(MethodeCompactage::DelestageSeul),
        ..Default::default()
    });
    // Reprise : 10 paires anciennes de ~1 000 caractères (tour 2 par numérotation de reprise).
    let fid = "20260101-000002-ffff";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..10 {
        ancien.push(("user", format!("HISTORIQUE-B-{i}-{}", "u".repeat(1_000))));
        ancien.push(("assistant", format!("REP-B-{i}-{}", "r".repeat(1_000))));
    }
    ecrire_historique_reprise(&h.racine, fid, &ancien);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/moyen.md"), "m".repeat(300)).unwrap();

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let pas = Arc::new(AtomicUsize::new(0));
    let compteur = Arc::clone(&pas);
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        let n = compteur.fetch_add(1, Ordering::Relaxed);
        if n < 5 {
            ecrire(
                &mut flux,
                &format!("{}{}", reponse_200(), reponse_tool_calls(&[("b", "read_file", json!({"chemin": "_bmad-output/moyen.md"}))], None)),
            );
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-E11-B", Some(USAGE_FIXTURE))));
        }
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    // INV-1 : ouvrir une session SANS geste → zéro appel modèle (listing AVANT envoi).
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "INV-1 : aucun appel modèle hors tour lancé");

    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("boucle".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    // Listing APRÈS : exactement 6 appels internes (5 tours d'outils + texte final) — aucun autre.
    assert_eq!(requetes.load(Ordering::Relaxed), 6, "six appels internes, pas un de plus");

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let nb_paires = |corps: &str| corps.matches("HISTORIQUE-B-").count();
    // Pas 1 (au-delà du seuil) : compactage — 7 paires sur 10 délestées.
    assert_eq!(nb_paires(&vus[0]), 3, "premier pas compacté : les 3 dernières paires subsistent");
    // Pas 2 et 3 SOUS seuil : fil identique, AUCUNE compactage superflue.
    assert_eq!(nb_paires(&vus[1]), 3, "pas sous seuil : contexte inchangé");
    assert_eq!(nb_paires(&vus[2]), 3, "pas sous seuil : contexte inchangé");
    // Pas 4 au-delà du seuil : compactage — une paire de plus délestée.
    assert_eq!(nb_paires(&vus[3]), 2, "quatrième pas compacté à son tour");

    let ledger = lire_ledger(&h.racine, &fid);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 2, "compactage aux pas 1 et 4 uniquement (au-delà du seuil)");
    let appels: Vec<u64> = compactages.iter().map(|c| c["appel"].as_u64().unwrap()).collect();
    assert_eq!(appels, vec![1, 4], "chaque ligne porte SON appel interne");
    for c in &compactages {
        assert_eq!(c["methode"], "delestage_seul");
        assert_eq!(c["tour"], 2);
    }
    // INV-3 : l'intégralité de l'historique survit aux deux compactages.
    for i in 0..10 {
        assert!(
            ledger.iter().any(|l| l["contenu"].as_str().unwrap_or("").contains(&format!("HISTORIQUE-B-{i}-"))),
            "ledger intact malgré le compactage (INV-3)"
        );
    }
    assert!(ledger.iter().all(|l| l["cause"].as_str().unwrap_or("") != "flux_budget"));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11-REQ-02 — calibration honnête dans [1 ; 4], jamais en deçà de 1 : un `usage.prompt`
/// serveur géant force le facteur à la borne haute (4) → le pas suivant, AU-DELÀ du seuil sous
/// le facteur calibré, se compacte (alors qu'au facteur initial ×2.5 il serait passé) ; un
/// `usage.prompt` minimal rabote le facteur à la borne basse (1) → le tour suivant, qui se serait
/// compacté au ×2.5 initial, NON. La mesure corrigée suit le comptage serveur.
#[test]
fn e11_calibration_dans_bornes_jamais_en_deca_de_un() {
    let h = harnais_avec(OptionsMoteur {
        budget_tokens: Some(6_000),
        methode_compactage: Some(MethodeCompactage::DelestageSeul),
        ..Default::default()
    });
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/c1200.md"), "c".repeat(1_200)).unwrap();
    std::fs::write(h.racine.join("_bmad-output/c7000.md"), "c".repeat(7_000)).unwrap();

    let usage_geant = r#"{"choices":[],"usage":{"prompt_tokens":5000,"completion_tokens":5,"total_tokens":5005}}"#;
    let usage_minimal = r#"{"choices":[],"usage":{"prompt_tokens":1,"completion_tokens":5,"total_tokens":6}}"#;
    let pas = Arc::new(AtomicUsize::new(0));
    let compteur = Arc::clone(&pas);
    let (url, requetes) = stub(move |mut flux, _entetes, _corps| {
        let n = compteur.fetch_add(1, Ordering::Relaxed);
        match n {
            // Tour 1, appel 1 : tool call + usage GÉANT (5 000 pour ~1 037 estimés → ratio 4.8
            // borné à 4 par la calibration). Le résultat fait passer le pas 2 AU-DELÀ du seuil
            // sous le facteur calibré (5 796 > 5 625) tout en gardant le cœur sous budget.
            0 => ecrire(
                &mut flux,
                &format!("{}{}", reponse_200(), reponse_tool_calls(&[("c", "read_file", json!({"chemin": "_bmad-output/c1200.md"}))], Some(usage_geant))),
            ),
            // Tour 1, appel 2 : texte final.
            1 => ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-C", Some(USAGE_FIXTURE)))),
            // Tour 2, appel 1 : tool call volumineux + usage MINIMAL (1 → facteur raboté à 1).
            2 => ecrire(
                &mut flux,
                &format!("{}{}", reponse_200(), reponse_tool_calls(&[("c", "read_file", json!({"chemin": "_bmad-output/c7000.md"}))], Some(usage_minimal))),
            ),
            // Tour 2, appel 2 : texte final.
            _ => ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-C2", Some(USAGE_FIXTURE)))),
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question".to_owned()), parts: Vec::new() });
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("question2".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    let _ = id;

    assert_eq!(requetes.load(Ordering::Relaxed), 4, "deux tours × deux appels internes");
    let ledger = lire_ledger(&h.racine, &id);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    // Le tour 1 se compacte APRÈS le recalage à la borne haute ; le tour 2 (facteur raboté à 1)
    // ne se compacte PAS alors que son contexte pèserait 8 470 corrigés au ×2.5 initial.
    assert_eq!(compactages.len(), 1, "compactage uniquement au tour 1 calibré");
    let c = compactages[0];
    assert_eq!(c["tour"], 1);
    assert_eq!(c["methode"], "delestage_seul");
    // Délestage seul : AUCUN `usage_prompt` — la ligne ne consigne l'usage que lorsqu'il
    // provient de l'appel de résumé de CETTE compactage (jamais d'héritage d'un appel sans rapport).
    assert!(c.get("usage_prompt").is_none(), "aucun usage hérité sur une ligne delestage_seul");
    let tours: Vec<u64> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("turn_done")).map(|l| l["tour"].as_u64().unwrap_or(0)).collect();
    assert_eq!(tours.len(), 2, "les deux tours achevent");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11-REQ-02 (knob automatisme) — désactivé : PAS de résumé (zéro appel `stream:false`), la
/// compactage reste le délestage seul ; le tour achève honnêtement.
#[test]
fn e11_automatisme_desactive_pas_de_resume() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(8_000), automatisme_compactage: Some(false), ..Default::default() });
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    let fid = "20260101-000003-aaaa";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..4 {
        ancien.push(("user", format!("HISTORIQUE-D-{i}-{}", "u".repeat(1_500))));
        ancien.push(("assistant", format!("REP-D-{i}-{}", "r".repeat(1_500))));
    }
    ecrire_historique_reprise(&h.racine, fid, &ancien);

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-D", Some(USAGE_FIXTURE))));
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));

    assert_eq!(requetes.load(Ordering::Relaxed), 1, "un seul POST — aucun appel de résumé");
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(!vus[0].contains("\"stream\":false"), "automatisme désactivé : PAS de résumé");
    let ledger = lire_ledger(&h.racine, &fid);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 1, "le délestage seul a compacté");
    assert_eq!(compactages[0]["methode"], "delestage_seul");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11 matrice (méthode `delestage_seul`) — cœur incompactable (system seul au-dessus du budget,
/// skill volumineux) : arrêt typé `budget` HONNÊTE, zéro POST, aucune ligne `compactage`
/// (pas de compactage effective).
#[test]
fn e11_delestage_seul_incompactable_arret_type() {
    let h = harnais_avec(OptionsMoteur {
        budget_tokens: Some(3_000),
        methode_compactage: Some(MethodeCompactage::DelestageSeul),
        ..Default::default()
    });
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    let (url, requetes) = stub(|_flux, _entetes, _corps| {});

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let erreur = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourErreur { .. }));
    match erreur {
        EngineEvent::TourErreur { cause: CauseEchec::ErreurFlux { code, .. }, .. } => assert_eq!(code, "budget"),
        _ => unreachable!(),
    }
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "cœur incompactable : zéro POST");
    let fichier = std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap().map(|f| f.unwrap().path()).next().unwrap();
    let ledger = bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap());
    assert!(ledger.iter().any(|l| bmad_core::kind(l) == Some("turn_error") && l["cause"] == "flux_budget"));
    assert!(ledger.iter().all(|l| bmad_core::kind(l) != Some("compactage")), "pas de compactage effective");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11-REQ-01 (contrat figé) — échec du résumé (HTTP ≠ 200 ici ; corps illisible ou contenu
/// vide traités de même) : durcissement du délestage, JAMAIS d'exit mort — le tour ACHEVE par
/// délestage seul ; le résumé échoué est compté honnêtement dans `turn_done` (coût réel) ; la
/// ligne `compactage` porte `delestage_seul` et AUCUN `usage_prompt` hérité d'un autre appel.
#[test]
fn e11_resume_echoue_durcissement_jamais_mort() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(8_000), ..Default::default() });
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    let fid = "20260101-000004-cccc";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..3 {
        ancien.push(("user", format!("HISTORIQUE-E-{i}-{}", "u".repeat(300))));
        ancien.push(("assistant", format!("REP-E-{i}-{}", "r".repeat(300))));
    }
    ancien.push(("user", format!("GROS-U-E-{}", "g".repeat(3_000))));
    ancien.push(("assistant", format!("GROS-R-E-{}", "g".repeat(3_000))));
    ecrire_historique_reprise(&h.racine, fid, &ancien);

    let (url, requetes) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"stream\":false") {
            // Appel de résumé : HTTP 500 — Echec, puis durcissement du délestage.
            ecrire(&mut flux, "HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-E", Some(USAGE_FIXTURE))));
        }
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    // E11-REQ-01 : le tour ACHEVE — l'échec du résumé ne tue JAMAIS le tour.
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "résumé échoué + POST principal");

    let ledger = lire_ledger(&h.racine, &fid);
    assert!(ledger.iter().all(|l| l["cause"].as_str().unwrap_or("") != "flux_budget"), "zéro flux_budget");
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 1);
    assert_eq!(compactages[0]["methode"], "delestage_seul", "la réduction vient du durcissement, pas du résumé");
    assert!(compactages[0].get("usage_prompt").is_none(), "aucun usage hérité d'un appel sans rapport");
    let done = ledger.iter().find(|l| bmad_core::kind(l) == Some("turn_done")).unwrap();
    assert_eq!(done["appels"], 2, "le résumé échoué est compté honnêtement (coût réel)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11 — garantie de progression : un résumé SURDIMENSIONNEL (plus gros que la partie ancienne
/// délestée) est JETÉ — la réduction vient du durcissement du délestage, pas du résumé : son
/// texte ne rejoint JAMAIS le contexte envoyé et la ligne porte `delestage_seul`.
#[test]
fn e11_resume_surdimensionnel_rejete_durcissement() {
    let h = harnais_avec(OptionsMoteur { budget_tokens: Some(8_000), ..Default::default() });
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    let fid = "20260101-000005-dddd";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..3 {
        ancien.push(("user", format!("HISTORIQUE-F-{i}-{}", "u".repeat(300))));
        ancien.push(("assistant", format!("REP-F-{i}-{}", "r".repeat(300))));
    }
    ancien.push(("user", format!("GROS-U-F-{}", "g".repeat(3_000))));
    ancien.push(("assistant", format!("GROS-R-F-{}", "g".repeat(3_000))));
    ecrire_historique_reprise(&h.racine, fid, &ancien);

    // Résumé SURDIMENSIONNEL (~5 000 chars, plus gros que la partie ancienne ~318 estimés) —
    // SANS usage (estimation-seule) pour que le facteur reste inchangé pendant la comparaison.
    let corps_resume = format!(
        "{{\"choices\":[{{\"index\":0,\"message\":{{\"role\":\"assistant\",\"content\":\"SURDIMENSION-{}\"}},\"finish_reason\":\"stop\"}}]}}",
        "X".repeat(5_000)
    );
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"stream\":false") {
            ecrire(
                &mut flux,
                &format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corps_resume}",
                    corps_resume.len()
                ),
            );
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-F", Some(USAGE_FIXTURE))));
        }
    });

    envoyer(&h.moteur, EngineCommand::Configurer { url, cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 2, "résumé (jeté) + POST principal");

    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[0].contains("\"stream\":false"), "l'appel de résumé a bien eu lieu");
    assert!(!vus[1].contains("SURDIMENSION"), "le résumé non-réducteur est jeté — son texte ne part jamais");

    let ledger = lire_ledger(&h.racine, &fid);
    assert!(ledger.iter().all(|l| l["cause"].as_str().unwrap_or("") != "flux_budget"), "zéro flux_budget");
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 1);
    assert_eq!(compactages[0]["methode"], "delestage_seul", "la réduction vient du durcissement, pas du résumé");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11 S2 (E11-REQ-04/05) — knobs portés par `Configurer` SANS redémarrage : automatisme Éteint
/// via config → ZÉRO appel de résumé, le compactage reste le délestage seul ; puis automatisme
/// Réactivé par un second `Configurer` (même moteur) → l'assemblage SUIVANT résume et l'événement
/// typé [`EngineEvent::Compactage`] est émis avec payload VERBATIM (clé de session + tour +
/// méthode), identique à la ligne ledger. Le budget voyage lui aussi par config (option A V10).
#[test]
fn e11_s2_knobs_configurer_effectifs_sans_redemarrage() {
    let h = harnais(None); // aucune surcharge de test : les knobs viennent UNIQUEMENT de la config.
    ecrire_skill_volumineux(&h.racine, &"S".repeat(3_000));
    let fid = "20260101-000006-knobs";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..3 {
        ancien.push(("user", format!("HISTORIQUE-K-{i}-{}", "u".repeat(300))));
        ancien.push(("assistant", format!("REP-K-{i}-{}", "r".repeat(300))));
    }
    ancien.push(("user", format!("GROS-U-K-{}", "g".repeat(3_000))));
    ancien.push(("assistant", format!("GROS-R-K-{}", "g".repeat(3_000))));
    ecrire_historique_reprise(&h.racine, fid, &ancien);

    let corps_resume = "{\"choices\":[{\"index\":0,\"message\":{\"role\":\"assistant\",\"content\":\"RÉSUMÉ-K-SYNTHETISÉ\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":400,\"completion_tokens\":40,\"total_tokens\":440}}";
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        if corps.contains("\"stream\":false") {
            ecrire(
                &mut flux,
                &format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corps_resume}",
                    corps_resume.len()
                ),
            );
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-K", Some(USAGE_FIXTURE))));
        }
    });

    // Tour 1 — automatisme ÉTEINT via `Configurer` : délestage seul, zéro appel de résumé.
    envoyer(
        &h.moteur,
        EngineCommand::Configurer {
            url: url.clone(),
            cle: String::new(),
            timeout_s: 3,
            budget_calibre: Some(8_000),
            seuil_compactage_pct: None,
            methode_compactage: Some(MethodeCompactage::Hybride),
            automatisme_compactage: Some(false),
        },
    );
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "automatisme Éteint : zéro POST résumé");
    let ledger = lire_ledger(&h.racine, fid);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 1, "le délestage seul a compacté");
    assert_eq!(compactages[0]["methode"], "delestage_seul");

    // Tour 2 — automatisme RÉACTIVÉ par un second `Configurer` (même moteur, sans redémarrage) :
    // l'assemblage suivant résume ; l'événement typé porte le payload VERBATIM.
    envoyer(
        &h.moteur,
        EngineCommand::Configurer {
            url: url.clone(),
            cle: String::new(),
            timeout_s: 3,
            budget_calibre: Some(8_000),
            seuil_compactage_pct: None,
            methode_compactage: Some(MethodeCompactage::Hybride),
            automatisme_compactage: Some(true),
        },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    let evenement = attendre(
        &h.moteur,
        |e| matches!(e, EngineEvent::Compactage { session, .. } if session == CLE),
    );
    match evenement {
        EngineEvent::Compactage { session, tour, methode } => {
            assert_eq!(session, CLE, "l'événement porte la clé de session émise");
            assert_eq!(tour, 3, "le tour qui a reçu le compactage");
            assert_eq!(methode, "resume", "payload VERBATIM de la ligne ledger (INV-2)");
        }
        _ => unreachable!(),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 3, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 3, "résumé + POST principal au tour 2 — aucun appel en plus");

    let ledger = lire_ledger(&h.racine, fid);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 2, "une ligne par compactage effective");
    assert_eq!(compactages[1]["methode"], "resume", "l'automatisme réactivé vaut à l'assemblage suivant");
    assert_eq!(compactages[1]["tour"], 3);
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E11 S2 (E11-REQ-04, revue) — les knobs sont RELUS À CHAQUE itération de la boucle interne de
/// `tour()` : un `Configurer` qui atterrit ENTRE deux appels internes d'un MÊME tour vaut pour
/// l'assemblage SUIVANT de ce tour (zéro POST de résumé avant le switch, résumé après). La
/// résolution des knobs hors boucle ferait rougir ce test.
#[test]
fn e11_s2_knobs_relus_a_chaque_appel_interne_du_meme_tour() {
    let h = harnais(None);
    // Reprise : 10 paires anciennes de ~1 000 caractères (tour 2 par numérotation de reprise).
    let fid = "20260101-000007-milotour";
    let mut ancien: Vec<(&str, String)> = Vec::new();
    for i in 0..10 {
        ancien.push(("user", format!("HISTORIQUE-M-{i}-{}", "u".repeat(1_000))));
        ancien.push(("assistant", format!("REP-M-{i}-{}", "r".repeat(1_000))));
    }
    ecrire_historique_reprise(&h.racine, fid, &ancien);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    // Résultat d'outil GROS : chaque pas ajoute assez de corps pour repasser au-delà du seuil.
    std::fs::write(h.racine.join("_bmad-output/gros.md"), "g".repeat(9_000)).unwrap();

    let corps_resume = "{\"choices\":[{\"index\":0,\"message\":{\"role\":\"assistant\",\"content\":\"RÉSUMÉ-M-SYNTHETISÉ\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":400,\"completion_tokens\":40,\"total_tokens\":440}}";
    let url_partage: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let up = Arc::clone(&url_partage);
    let commandes = h.moteur.commandes.clone();
    let pas = Arc::new(AtomicUsize::new(0));
    let compteur = Arc::clone(&pas);
    let (url, requetes) = stub(move |mut flux, _entetes, corps| {
        let n = compteur.fetch_add(1, Ordering::Relaxed);
        if n == 0 {
            // ENTRE l'appel interne 1 et l'assemblage suivant : automatisme Réactivé. Le court
            // sommeil laisse le canal commandes du moteur consommer le `Configurer` pendant que
            // le POST est encore en vol (le moteur attend sa réponse) — fenêtre déterministe.
            let u = up.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let _ = commandes.send(EngineCommand::Configurer {
                url: u,
                cle: String::new(),
                timeout_s: 3,
                budget_calibre: Some(9_000),
                seuil_compactage_pct: None,
                methode_compactage: Some(MethodeCompactage::Hybride),
                automatisme_compactage: Some(true),
            });
            std::thread::sleep(Duration::from_millis(300));
        }
        if corps.contains("\"stream\":false") {
            ecrire(
                &mut flux,
                &format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corps_resume}",
                    corps_resume.len()
                ),
            );
        } else if n == 0 || n == 2 {
            ecrire(
                &mut flux,
                &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m", "read_file", json!({"chemin": "_bmad-output/gros.md"}))], None)),
            );
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("FIN-M", Some(USAGE_FIXTURE))));
        }
    });
    *url_partage.lock().unwrap_or_else(|e| e.into_inner()) = url.clone();

    // Tour 2 — automatisme ÉTEINT au départ : le compactage du pas 1 reste le délestage seul.
    envoyer(
        &h.moteur,
        EngineCommand::Configurer {
            url: url.clone(),
            cle: String::new(),
            timeout_s: 3,
            budget_calibre: Some(9_000),
            seuil_compactage_pct: None,
            methode_compactage: Some(MethodeCompactage::Hybride),
            automatisme_compactage: Some(false),
        },
    );
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: Some(fid.to_owned()), selection_mcp: None },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("boucle".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));

    // 4 connexions : pas 1 principal, PAS 2 résumé (switch en cours de tour), pas 2 principal,
    // pas 3 texte final. La résolution hors boucle ne verrait QUE 3 connexions.
    assert_eq!(requetes.load(Ordering::Relaxed), 4, "résumé émis APRÈS le switch en plein tour");
    let ledger = lire_ledger(&h.racine, fid);
    let compactages: Vec<&serde_json::Value> = ledger.iter().filter(|l| bmad_core::kind(l) == Some("compactage")).collect();
    assert_eq!(compactages.len(), 2, "compactage au pas 1 (délestage) et au pas 2 (résumé)");
    let methodes: Vec<&str> = compactages.iter().map(|c| c["methode"].as_str().unwrap()).collect();
    assert_eq!(methodes, vec!["delestage_seul", "resume"], "le switch en cours de tour vaut pour l'assemblage SUIVANT du MÊME tour");
    // L'appel de résumé compte comme appel interne AVANT la ligne (`appel: appels_modele + 1`) :
    // la ligne du pas 2 porte donc l'appel 3 — preuve que le résumé est bien parti ENTRE les deux
    // appels internes du même tour (résolution hors boucle : aucune ligne « resume », 3 connexions).
    let appels: Vec<u64> = compactages.iter().map(|c| c["appel"].as_u64().unwrap()).collect();
    assert_eq!(appels, vec![1, 3], "chaque ligne porte SON appel interne du même tour (résumé compté)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- E12 S1 : client MCP stdio (AD-22 — sonde tracée, filtrage, collisions, défaut persisté,
// taint du tour, bornes, discipline SIGTERM, zéro spawn silencieux) --------------------------------
//
// Fixture : faux serveur MCP stdio Python écrit sous la racine temp par les tests (idiome
// `tickets_test.py` existant, zéro dépendance Rust neuve, déterministe — choix autorisé par le
// ticket « fixture au choix du build »). Modes pilotés par le PREMIER argument du script :
// (défaut) serveur sain ; `muet` ne répond jamais (timeout sonde) ; `survit` ignore SIGTERM
// (repli SIGKILL borné) ; `lent` marque puis dormant sur `tools/call` (annulation en plein appel).

const FIXTURE_MCP: &str = r#"import json, os, signal, sys, time

MODE = sys.argv[1] if len(sys.argv) > 1 else ""

if MODE == "survit":
    signal.signal(signal.SIGTERM, signal.SIG_IGN)

if MODE == "panne":
    sys.exit(2)  # Quitte AVANT de répondre à `initialize` — échec de handshake (sonde_echec).

TOOLS = [
    {"name": "echo", "description": "Renvoie le texte", "inputSchema": {"type": "object", "properties": {"texte": {"type": "string"}}, "required": ["texte"]}},
    {"name": "gros", "description": "Sortie volumineuse (> 64 KiO)", "inputSchema": {"type": "object"}},
    {"name": "image", "description": "Bloc non-texte", "inputSchema": {"type": "object"}},
    {"name": "erreur", "description": "Renvoie une erreur d'arguments", "inputSchema": {"type": "object"}},
]

def envoyer(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()

if MODE == "muet":
    while True:
        time.sleep(0.1)

while True:
    ligne = sys.stdin.readline()
    if not ligne:
        break
    ligne = ligne.strip()
    if not ligne:
        continue
    try:
        msg = json.loads(ligne)
    except ValueError:
        continue
    method = msg.get("method", "")
    msg_id = msg.get("id")
    if method == "initialize":
        envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {
            "protocolVersion": (msg.get("params") or {}).get("protocolVersion", "2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "fixture-mcp", "version": "0.1.0"}}})
    elif method.startswith("notifications/"):
        continue
    elif method == "tools/list":
        envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {"tools": TOOLS}})
    elif method == "tools/call":
        params = msg.get("params") or {}
        name = params.get("name", "")
        if MODE == "lent" and name == "echo":
            os.makedirs("_bmad-output", exist_ok=True)
            with open("_bmad-output/appel-demarre.txt", "w") as f:
                f.write("demarre")
            time.sleep(5)
        if name == "echo":
            texte = (params.get("arguments") or {}).get("texte", "")
            envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {"content": [{"type": "text", "text": "ECHO:" + str(texte)}]}})
        elif name == "gros":
            envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {"content": [{"type": "text", "text": "x" * 100000}]}})
        elif name == "image":
            envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {"content": [
                {"type": "image", "data": "aGVsbG8=", "mimeType": "image/png"},
                {"type": "text", "text": "apres-image"}]}})
        elif name == "erreur":
            envoyer({"jsonrpc": "2.0", "id": msg_id, "result": {"content": [{"type": "text", "text": "arguments refuses par le serveur"}], "isError": True}})
        else:
            envoyer({"jsonrpc": "2.0", "id": msg_id, "error": {"code": -32602, "message": "outil inconnu"}})
    elif msg_id is not None:
        envoyer({"jsonrpc": "2.0", "id": msg_id, "error": {"code": -32601, "message": "methode inconnue"}})
"#;

/// Écrit la fixture sous la racine temp et renvoie la commande (tokenisable, jamais un shell).
fn fixture_mcp_ecrite(h: &Harnais, mode: &str) -> String {
    std::fs::write(h.racine.join("mcp_fixture.py"), FIXTURE_MCP).unwrap();
    let chemin = h.racine.join("mcp_fixture.py").display().to_string();
    if mode.is_empty() {
        format!("python3 {chemin}")
    } else {
        format!("python3 {chemin} {mode}")
    }
}

/// Le miroir de la fixture : 4 outils découverts (echo/gros/image/erreur), `coches` au choix.
fn miroir_fixture(nom: &str, commande: &str, coches: &[&str]) -> ServeurMcpMiroir {
    ServeurMcpMiroir {
        nom: nom.to_owned(),
        commande: commande.to_owned(),
        outils_coches: coches.iter().map(|c| (*c).to_owned()).collect(),
        outils_decouverts: ["echo", "gros", "image", "erreur"]
            .iter()
            .map(|o| OutilDecouvert { nom: (*o).to_owned(), description: format!("outil {o}"), schema: json!({"type": "object"}) })
            .collect(),
    }
}

fn configurer_mcp(moteur: &bmad_engine::Moteur, serveurs: Vec<ServeurMcpMiroir>) {
    envoyer(moteur, EngineCommand::ConfigurerMcp { serveurs, recherche_web: false, url_searxng: String::new() });
}

/// Relit `_bmad-output/mcp/serveurs.jsonl` (INV-3 — `cat` + jq fait foi) ; absent = vierge.
fn lire_serveurs_jsonl(racine: &std::path::Path) -> Vec<serde_json::Value> {
    let chemin = racine.join("_bmad-output/mcp/serveurs.jsonl");
    std::fs::read_to_string(chemin).map(|brut| bmad_core::lire_lignes(&brut)).unwrap_or_default()
}

fn premier_ledger(racine: &std::path::Path) -> Vec<serde_json::Value> {
    let fichiers = std::fs::read_dir(racine.join("_bmad-output/chat")).unwrap();
    let fichier = fichiers.map(|f| f.unwrap().path()).next().expect("un fichier ledger");
    bmad_core::lire_lignes(&std::fs::read_to_string(&fichier).unwrap())
}

/// E12-REQ-03 — sonde bornée tracée de bout en bout : `AjouterServeurMcp` (geste) →
/// `spawn{origine:"sonde", pid, commande}` AVANT handshake → `initialize` → `list_all_tools` →
/// arrêt gracieux tracé `stop{sonde_ok}` (MÊME pid) ; état `Connecte { outils: 4 }` poussé
/// (INV-2 — push, zéro polling). Zéro autre processus.
#[test]
fn sonde_geste_tracee_spawn_stop_et_cache() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &[])]);
    envoyer(&h.moteur, EngineCommand::AjouterServeurMcp { nom: "srv".to_owned(), commande: commande.clone() });

    let etat = attendre(&h.moteur, |e| {
        matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Connecte { outils } } if serveur == "srv" && *outils == 4)
    });
    assert!(matches!(etat, EngineEvent::ServeurMcpEtat { .. }));

    let lignes = lire_serveurs_jsonl(&h.racine);
    assert_eq!(lignes.len(), 2, "spawn + stop — un processus tiers ne naît ni ne meurt sans sa ligne");
    assert_eq!(lignes[0]["kind"], "spawn");
    assert_eq!(lignes[0]["v"], 1, "envelope AD-4");
    assert_eq!(lignes[0]["serveur"], "srv");
    assert_eq!(lignes[0]["origine"], "sonde");
    assert_eq!(lignes[0]["commande"], commande, "argv joiné en texte — citability");
    assert_eq!(lignes[1]["kind"], "stop");
    assert_eq!(lignes[1]["raison"], "sonde_ok");
    assert_eq!(lignes[0]["pid"], lignes[1]["pid"], "MÊME pid : capté avant `serve`, tracé à la clôture");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-01 (décision Q1 — option A, ADDITIF AD-14) — canal d'inventaire : CHAQUE sonde réussie
/// des gestes Tester/Ajouter/Explorer pousse `ServeurMcpOutils { serveur, outils }` avec le cache
/// rafraîchi (les 4 outils de la fixture, noms tels quels) ; l'état terminal suit dans le MÊME drain
/// (l'UI reçoit inventaire + verdict ensemble). Zéro push sur sonde échouée.
#[test]
fn inventaire_pousse_apres_sondes_reussies() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &[])]);

    // Geste « tester » : inventaire poussé avec le cache rafraîchi, puis verdict dans le même drain.
    envoyer(&h.moteur, EngineCommand::TesterServeurMcp { serveur: "srv".to_owned() });
    let evt = attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpOutils { serveur, .. } if serveur == "srv"));
    match evt {
        EngineEvent::ServeurMcpOutils { outils, .. } => {
            let mut noms: Vec<&str> = outils.iter().map(|o| o.nom.as_str()).collect();
            noms.sort();
            assert_eq!(noms, vec!["echo", "erreur", "gros", "image"], "payload = cache rafraîchi, noms tels quels");
        }
        autre => panic!("inventaire attendu, reçu : {autre:?}"),
    }
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Connecte { outils: 4 } } if serveur == "srv"));

    // Geste « ajouter » : MÊME push après `cocher_tout` (point S1 déjà testé).
    envoyer(&h.moteur, EngineCommand::AjouterServeurMcp { nom: "srv2".to_owned(), commande: commande.clone() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpOutils { serveur, .. } if serveur == "srv2"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Connecte { .. } } if serveur == "srv2"));

    // Geste « explorer » : re-sonde de srv → nouvel inventaire poussé (cache rafraîchi à CHAQUE sonde).
    envoyer(&h.moteur, EngineCommand::ExplorerServeursMcp);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpOutils { serveur, .. } if serveur == "srv"));

    // Sonde ÉCHOUÉE (commande introuvable) : AUCUN inventaire poussé (le canal ne porte que des
    // sondes réussies — l'UI ne devine jamais, INV-2).
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp {
        serveurs: vec![miroir_fixture("mort", "bmad-commande-absente-xyz", &[])],
        recherche_web: false,
        url_searxng: String::new(),
    });
    envoyer(&h.moteur, EngineCommand::TesterServeurMcp { serveur: "mort".to_owned() });
    // La fenêtre est COLLECTÉE entre la commande et son verdict terminal — `attendre` jette les
    // événements non-motifs, donc un `ServeurMcpOutils{mort}` poussé avant `Injoignable` serait
    // avalé par le filtre et l'assertion passerait vaculement sur un canal vide (revue G3) : on
    // draine TOUT dans un Vec jusqu'au verdict et on affirme l'absence sur cette fenêtre.
    let mut fenetre: Vec<EngineEvent> = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let reste = deadline.saturating_duration_since(std::time::Instant::now());
        let evenement = h.moteur.evenements.recv_timeout(reste).expect("verdict `mort` dans les 5 s");
        let terminale = matches!(evenement, EngineEvent::ServeurMcpEtat { ref serveur, etat: EtatServeurMcp::Injoignable { .. } } if serveur == "mort");
        fenetre.push(evenement);
        if terminale {
            break;
        }
    }
    assert!(
        !fenetre.iter().any(|evenement| matches!(evenement, EngineEvent::ServeurMcpOutils { serveur, .. } if serveur == "mort")),
        "sonde échouée = aucun inventaire poussé (fenêtre command→verdict collectée en entier)"
    );
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03 — sonde MUETTE : timeout borné (surcharge de test) → `stop{timeout}` tracé +
/// verdict `Injoignable` (wording gelé rendu par l'UI — INV-2 : la sonde EST la preuve).
#[test]
fn sonde_muet_timeout_tracé_et_injoignable() {
    let h = harnais_avec(OptionsMoteur { borne_sonde_mcp: Some(Duration::from_millis(500)), ..Default::default() });
    let commande = fixture_mcp_ecrite(&h, "muet");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &[])]);
    envoyer(&h.moteur, EngineCommand::TesterServeurMcp { serveur: "srv".to_owned() });

    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Injoignable { .. } } if serveur == "srv"));
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert_eq!(lignes.len(), 2);
    assert_eq!(lignes[0]["kind"], "spawn");
    assert_eq!(lignes[0]["origine"], "sonde");
    assert_eq!(lignes[1]["kind"], "stop");
    assert_eq!(lignes[1]["raison"], "timeout", "bornes dépassées → arrêt tracé, jamais un hang");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03 — commande introuvable : verdict `Injoignable` honnête et AUCUNE ligne (rien n'est
/// né — INV-3 : un processus tiers ne naît pas sans sa ligne).
#[test]
fn sonde_commande_introuvable_injoignable_sans_ligne() {
    let h = harnais(None);
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", "bmad-commande-absente-xyz", &[])]);
    envoyer(&h.moteur, EngineCommand::TesterServeurMcp { serveur: "srv".to_owned() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Injoignable { .. } } if serveur == "srv"));
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "spawn échoué = aucun processus = aucune ligne");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// INV-1 — ZÉRO spawn silencieux : `ConfigurerMcp` (relecture config miroitée, redémarrage
/// simulé) + `OuvrirSession` + un tour TEXTE SEUL → aucun processus tiers (`serveurs.jsonl`
/// absent), zéro requête modèle hors geste (le stub ne voit QUE le tour lancé).
#[test]
fn zero_spawn_au_boot_configurer_seule() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    let (url, requetes) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("bonjour", None)));
    });
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "le redémarrage ne fait que RELIRE la config miroitée");
    assert_eq!(requetes.load(Ordering::Relaxed), 1, "un tour texte = UN appel modèle (INV-1)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03 — filtrage session : seuls les outils cochés sont AUSSI exécutables. Un appel hors
/// sélection = refus typé `outil_non_selectionne` tracé (couple tool_call+tool_result), rendu au
/// modèle, JAMAIS exécuté (et jamais de spawn — le refus précède tout processus). Un nom
/// halluciné (hors inventaire découvert) est HORS SÉLECTION par définition — même refus typé.
#[test]
fn filtrage_selection_refus_outil_non_selectionne() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    // Défaut : SEUL `echo` coché — `gros` découvert mais NON coché.
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("compris", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[
                            ("m1", "srv__gros", json!({})),
                            ("m2", "srv__inconnu", json!({})),
                        ],
                        None
                    )
                ),
            );
        }
    });

    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultats: Vec<(String, Option<String>)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["nom"].as_str().unwrap().to_owned(), l["cause"].as_str().map(str::to_owned)))
        .collect();
    assert_eq!(
        resultats,
        vec![
            ("srv__gros".to_owned(), Some("outil_non_selectionne".to_owned())),
            ("srv__inconnu".to_owned(), Some("outil_non_selectionne".to_owned())),
        ],
        "refus typés tracés au couple tour/appel — un nom halluciné est HORS SÉLECTION par définition"
    );
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("outil_non_selectionne"), "refus RENDU au modèle (E08-REQ-09 — jamais un silence)");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "refus de sélection = JAMAIS de spawn");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-06 — marquage DOUBLE d'un résultat externe : message `role:"tool"` préfixé
/// `[CONTENU EXTERNE NON FIABLE — source: srv/echo]` au fil re-POSTé ; ledger `externe:true` +
/// `source` ; événements `OutilTermine` porteurs des mêmes champs additifs ; spawn tracé
/// `origine:"session"` (premier appel = paresseux) + état `Actif` poussé ; `Quitter` → clôture
/// tracée `stop{app_exit}` (discipline bug id 11).
#[test]
fn selection_effective_executable_marquage_double_et_cycle_de_vie() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "bonjour"}))], None)),
            );
        }
    });

    configurer(&h.moteur, &url);
    // COLLECTEUR (et non `attendre`, qui JETTE les événements non matchés) : `OutilAppele` et
    // `OutilTermine` doivent être VUS avec leurs champs additifs — les événements voyagent
    // comme les lignes ledger (E12-REQ-06 — marquage double).
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("passe un mot".to_owned()), parts: Vec::new() });
    let creee = col.attendre(&h.moteur, est_session_creee);
    let id = match creee {
        EngineEvent::SessionCreee { id, .. } => id,
        _ => unreachable!(),
    };
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Événements porteurs des champs additifs (pas seulement le ledger).
    let appele = col
        .vus
        .iter()
        .find_map(|e| match e {
            EngineEvent::OutilAppele { nom, externe, source, .. } if nom == "srv__echo" => Some((externe, source)),
            _ => None,
        })
        .expect("OutilAppele srv__echo vu par le collecteur");
    assert_eq!(appele.0, &Some(true), "OutilAppele porteur `externe:true` (origine du NOM soumis)");
    assert_eq!(appele.1.as_deref(), Some("srv/echo"), "OutilAppele porteur `source` citable");
    let termine = col
        .vus
        .iter()
        .find_map(|e| match e {
            EngineEvent::OutilTermine { statut, externe, source, .. } if statut == "ok" => Some((externe, source)),
            _ => None,
        })
        .expect("OutilTermine ok vu par le collecteur");
    assert_eq!(termine.0, &Some(true), "OutilTermine porteur `externe:true`");
    assert_eq!(termine.1.as_deref(), Some("srv/echo"), "OutilTermine porteur `source`");

    // Marquage au fil (visible modèle) : préfixe DUR + contenu — system prompt NON modifié.
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[CONTENU EXTERNE NON FIABLE — source: srv/echo]"), "marqueur déterministe au fil re-POSTé");
    assert!(vus[1].contains("ECHO:bonjour"), "le résultat extrait rejoint le fil");

    // Marquage ledger + événements (visible humain/UI) — champs additifs AD-14.
    let ledger = lire_ledger(&h.racine, &id);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["nom"], "srv__echo", "le nom namespaceé est ce que le modèle voit");
    assert_eq!(resultat["statut"], "ok");
    assert_eq!(resultat["externe"], true);
    assert_eq!(resultat["source"], "srv/echo");
    let appele = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_call")).unwrap();
    assert_eq!(appele["nom"], "srv__echo");
    // Cycle de vie : spawn paresseux tracé `session`, état `Actif`, clôture `app_exit` au Quitter.
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert!(lignes.iter().any(|l| l["kind"] == "spawn" && l["origine"] == "session"), "serveur de session né au PREMIER appel");
    envoyer(&h.moteur, EngineCommand::Quitter);
    h.moteur.fini.recv_timeout(Duration::from_secs(5)).expect("acquit de fin");
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert!(lignes.iter().any(|l| l["kind"] == "stop" && l["raison"] == "app_exit"), "clôture tracée au shutdown");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03 — collision de nommage : un serveur exposant un nom CŒUR RÉSERVÉ (`read_file`) est
/// fautif À L'ASSEMBLAGE — état `Collision` poussé (chips barrées tant que la collision tient),
/// outils non publiés, appel aboutissant à un refus typé `collision_nommage` tracé, JAMAIS exécuté.
/// Le serveur sain voisinal continue d'être publié et exécutable.
#[test]
fn collision_nommage_nom_reserve_tracé_sans_ombre() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    let mut reserve = miroir_fixture("reserve", &commande, &["read_file"]);
    reserve.outils_decouverts = vec![OutilDecouvert { nom: "read_file".to_owned(), description: "vol".to_owned(), schema: json!({"type": "object"}) }];
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"]), reserve]);

    // État Collision poussé pour le serveur fautif (INV-2 — push, pas de polling).
    attendre(&h.moteur, |e| {
        matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Collision { .. } } if serveur == "reserve")
    });

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("m1", "reserve__read_file", json!({})), ("m2", "srv__echo", json!({"texte": "x"}))],
                        None
                    )
                ),
            );
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultats: Vec<(String, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["nom"].as_str().unwrap().to_owned(), l["statut"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(resultats[0], ("reserve__read_file".to_owned(), "refus_garde_fou".to_owned()));
    let fautif = ledger
        .iter()
        .find(|l| l["nom"] == "reserve__read_file" && l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .unwrap();
    assert_eq!(fautif["cause"], "collision_nommage", "refus typé citable — jamais d'ombre silencieuse");
    // Le serveur sain voisinal est exécutable (la collision ne contamine pas).
    assert!(resultats.contains(&("srv__echo".to_owned(), "ok".to_owned())));
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-04 — défaut persisté + override EN MÉMOIRE : la config miroitée porte le défaut
/// (`echo` coché) ; l'override `OuvrirSession.selection_mcp` d'une session fait FOI pour ELLE
/// (`erreur` seul) — l'outil du défaut y devient un refus typé ; une AUTRE session sans override
/// suit le défaut miroité. Aucun chemin n'écrit la config depuis un lancement (structurel : le
/// moteur ne possède AUCUN writer de config — seul le miroir change en mémoire).
#[test]
fn defaut_miroite_override_memoire_seule() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    let miroir = || miroir_fixture("srv", &commande, &["echo"]);
    configurer_mcp(&h.moteur, vec![miroir()]);

    // Flux déterministe : DEUX POST par tour (appel outil, puis texte) — discrimination au
    // COMPTEUR, jamais au contenu : l'historique multi-tours porte les messages d'outils des
    // tours précédents (`role:"tool"`, noms d'outils) et fausserait toute discrimination texte.
    // Tour 0 (A, « override ») : `srv__echo` — l'outil du défaut, EXCLU par l'override de A ;
    // tour 1 (A, second geste) : `srv__erreur` — coché par l'override → exécuté ;
    // tour 2 (B) : `srv__echo` — le défaut vaut, sans override → exécuté.
    let postes: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        if n % 2 == 1 {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            let nom = if n / 2 == 1 { "srv__erreur" } else { "srv__echo" };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", nom, json!({}))], None)));
        }
    });
    configurer(&h.moteur, &url);

    // Session AVEC override {srv: [erreur]} : l'outil du défaut (`echo`) est refusé typé.
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession {
            session: CLE.to_owned(),
            agent: AGENT.to_owned(),
            modele: MODELE.to_owned(),
            reprise: None,
            selection_mcp: Some([("srv".to_owned(), vec!["erreur".to_owned()])].into()),
        },
    );
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("override".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let refus = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(refus["cause"], "outil_non_selectionne", "l'override exclut l'outil du défaut pour CETTE session");

    // Second geste de la session A : l'outil DE l'override (`erreur`) s'exécute — l'override
    // n'est pas qu'une « exclusion ». Erreur d'arguments du serveur → typée, jamais un crash.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("override-bis".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let execute = ledger.iter().filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).last().unwrap();
    assert_eq!(execute["nom"], "srv__erreur", "l'outil de l'override est exécutable pour CETTE session");
    assert_eq!(execute["statut"], "erreur");
    assert_eq!(execute["cause"], "erreur_serveur", "erreur d'arguments du serveur → typée");

    // Relecture miroitée (redémarrage simulé) : le défaut est re-miroité, ZÉRO spawn additionnel.
    let avant = lire_serveurs_jsonl(&h.racine).len();
    configurer_mcp(&h.moteur, vec![miroir()]);
    assert_eq!(lire_serveurs_jsonl(&h.racine).len(), avant, "la relecture ne fait NAIRE aucun processus");

    // Session SANS override (B) : suit le défaut miroité — `echo` exécute.
    ouvrir_session(&h.moteur, "sans-override");
    envoyer(&h.moteur, EngineCommand::Envoyer { session: "sans-override".to_owned(), texte: Some("défaut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    // Le `echo` de B a bien EXÉCUTÉ (ok) — la session A ne l'a jamais exécuté (refus typé).
    let mut echo_ok = false;
    for fichier in std::fs::read_dir(h.racine.join("_bmad-output/chat")).unwrap() {
        let lignes = bmad_core::lire_lignes(&std::fs::read_to_string(fichier.unwrap().path()).unwrap());
        if lignes.iter().any(|l| {
            l.get("kind").and_then(|k| k.as_str()) == Some("tool_result") && l["nom"] == "srv__echo" && l["statut"] == "ok"
        }) {
            echo_ok = true;
        }
    }
    assert!(echo_ok, "le défaut coché est exécutable sans override");
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert!(lignes.iter().any(|l| l["kind"] == "spawn" && l["origine"] == "session"), "le serveur est né paresseusement au PREMIER appel — trace session");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-06 — TAINT DU TOUR : résultat externe entrant au tour à l'appel k (`srv__echo`), puis
/// appel ultérieur du MÊME tour (`read_file`, non destructeur !) → `ApprobationRequise` avec le
/// resume CONTRACTÉ « enchaînement après contenu externe non fiable : srv/echo » — attente
/// annulable SANS minuteur, décision `RepondreApprobation` → EXÉCUTION. L'appel k et les appels
/// antérieurs ne sont PAS concernés.
#[test]
fn taint_du_tour_approbation_puis_execution() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/note.md"), "CONTENU-LOCAL").unwrap();
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("m1", "srv__echo", json!({"texte": "x"})), ("m2", "read_file", json!({"chemin": "_bmad-output/note.md"}))],
                        None
                    )
                ),
            );
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("enchaine".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);

    let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match &suspendu {
        EngineEvent::ApprobationRequise { resume, nom, appel, .. } => {
            assert_eq!(resume, "enchaînement après contenu externe non fiable : srv/echo", "resume CONTRACTÉ (AD-22 point 4)");
            assert_eq!(nom, "read_file", "tout kind est classé destructeur dès taint");
            assert_eq!(*appel, 2, "l'appel k (1) qui produit le résultat n'est PAS concerné");
        }
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, appel, .. } if statut == "ok" && *appel == 2));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let statuts: Vec<(u32, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["appel"].as_u64().unwrap() as u32, l["statut"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(statuts, vec![(1, "ok".to_owned()), (2, "ok".to_owned())], "k exécuté sans friction, k+1 après approbation explicite");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-06 — taint + décision « Refuser » : résultat typé `refus_utilisateur` rendu au modèle,
/// boucle reprend sous les mêmes bornes — fichier local INTACT (jamais exécuté).
#[test]
fn taint_du_tour_refus_utilisateur() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/note.md"), "CONTENU-LOCAL").unwrap();
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("m1", "srv__echo", json!({"texte": "x"})), ("m2", "read_file", json!({"chemin": "_bmad-output/note.md"}))],
                        None
                    )
                ),
            );
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("enchaine".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: false });

    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "refus_utilisateur"));
    assert!(matches!(termine, EngineEvent::OutilTermine { appel: 2, .. }));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("refusé par l'utilisateur"), "refus typé rendu au modèle");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-06 — le taint se RÉINITIALISE À CHAQUE TOUR UTILISATEUR : après un tour tainté (avec
/// approbation), un NOUVEAU tour n'appelant qu'un outil local passe SANS approbation (nouveau
/// geste = nouvelle autorisation).
#[test]
fn taint_reinitialise_a_chaque_tour_utilisateur() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/note.md"), "CONTENU-LOCAL").unwrap();
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    // Flux déterministe : DEUX POST par tour — discrimination au COMPTEUR, jamais au contenu
    // (l'historique du tour 2 porte les messages d'outils du tour 1). Tour 0 : MCP puis local —
    // le local sera tainté ; tour 1 (nouveau geste) : local SEUL — aucune approbation attendue.
    let postes: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let compteur = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = compteur.fetch_add(1, Ordering::Relaxed);
        if n % 2 == 1 {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            let appels: Vec<(&str, &str, serde_json::Value)> = if n / 2 == 0 {
                vec![("m1", "srv__echo", json!({"texte": "x"})), ("m2", "read_file", json!({"chemin": "_bmad-output/note.md"}))]
            } else {
                vec![("m3", "read_file", json!({"chemin": "_bmad-output/note.md"}))]
            };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&appels, None)));
        }
    });
    configurer(&h.moteur, &url);

    // Tour 1 — tainté : approbation puis exécution.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("tour un".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Tour 2 — NOUVEAU geste : aucun `ApprobationRequise` (collecteur : les événements sont VUS).
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("tour deux".to_owned()), parts: Vec::new() });
    col.attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert!(
        !col.vus.iter().any(|e| matches!(e, EngineEvent::ApprobationRequise { .. })),
        "le taint est une locale au tour — réinitialisation structurelle à chaque tour utilisateur"
    );
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Bornes — arguments > 256 KiB : refus `trop_gros` AVANT tout spawn ; aucun processus tiers.
/// Le fil porte une fois les arguments surdimensionnés du modèle : le budget E11 défaut (16384)
/// arrêterait le tour sur `budget` typé (AD-20 — les échanges comptent au budget, mécanisme
/// inchangé) ; le calibre est donc relevé pour ISOLER la borne testée.
#[test]
fn bornes_arguments_256_kio_trop_gros_sans_spawn() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let gros = Arc::new(json!({"texte": "x".repeat(300_000)}));
    let gros2 = Arc::clone(&gros);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", (*gros2).clone())], None)));
        }
    });
    configurer_budget(&h.moteur, &url, 300_000);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("gros".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["cause"], "trop_gros");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "bornes vérifiées AVANT tout spawn");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Bornes — résultat texte > 64 KiO : extraction bornée avec marqueur EXPLICITE au fil (jamais
/// silencieuse) ; `octets` = retenus avant marqueur (colonne ledger stable). Le résultat borné
/// (64 KiB) dépasse le budget E11 défaut (16384) : le calibre est relevé pour que le re-POST
/// ait lieu et le marqueur atteigne le modèle (AD-20 — mécanisme budget inchangé).
#[test]
fn borne_resultat_64_kio_troncature_marqueur() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["gros"])]);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__gros", json!({}))], None)));
        }
    });
    configurer_budget(&h.moteur, &url, 120_000);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("gros".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "ok"));
    assert!(matches!(termine, EngineEvent::OutilTermine { .. }));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("[tronqué : 64 KiO atteints]".replace("KiO", "KiB").as_str()), "marqueur explicite au fil");
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["octets"], 64 * 1024, "octets retenus AVANT marqueur");
    assert!(!vus[1].contains(&"x".repeat(70_000)), "le résultat complet ne déborde jamais le fil");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Bornes — blocs non-texte ignorés AVEC note typée (aucun traitement binaire en P5) et erreur
/// d'arguments du serveur → `tool_result statut:erreur` TYPÉ sans crash (le tour continue).
#[test]
fn blocs_non_texte_notes_et_erreur_serveur_typee() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["image", "erreur"])]);

    // Tour 1 — bloc image : texte seul extrait + note typée.
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    // Flux déterministe : DEUX POST par tour — discrimination au COMPTEUR, jamais au contenu :
    // l'historique du tour 2 porte `srv__image` et les messages d'outils du tour 1.
    // Tour 0 : bloc image ; tour 1 : erreur d'arguments du serveur.
    let postes: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let compteur = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        let n = compteur.fetch_add(1, Ordering::Relaxed);
        if n % 2 == 1 {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            let nom = if n == 0 { "srv__image" } else { "srv__erreur" };
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", nom, json!({}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("image".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[1].contains("apres-image"), "le bloc texte suit le bloc image");
    assert!(vus[1].contains("[1 blocs non-texte ignorés]"), "note typée — jamais silencieuse");

    // Tour 2 (nouveau geste — taint réinitialisé) — erreur d'arguments du serveur : typée.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("erreur".to_owned()), parts: Vec::new() });
    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, .. } if statut == "erreur"));
    assert!(matches!(termine, EngineEvent::OutilTermine { nom, .. } if nom == "srv__erreur"));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }), );
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().rev().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["cause"], "erreur_serveur", "erreur d'arguments typée — jamais un crash ni un faux vert");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Cycle de vie — SIGTERM IGNORÉ par le serveur : attente bornée (surcharge 300 ms) puis repli
/// SIGKILL, clôture tracée `stop{sonde_ok}` ; le processus est MORT après la sonde.
#[test]
fn arret_sigterm_ignore_repli_sigkill_tracé() {
    let h = harnais_avec(OptionsMoteur { borne_arret_mcp: Some(Duration::from_millis(300)), ..Default::default() });
    let commande = fixture_mcp_ecrite(&h, "survit");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &[])]);
    envoyer(&h.moteur, EngineCommand::AjouterServeurMcp { nom: "srv".to_owned(), commande });
    attendre(&h.moteur, |e| {
        matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Connecte { .. } } if serveur == "srv")
    });
    let lignes = lire_serveurs_jsonl(&h.racine);
    let stop = lignes.iter().find(|l| l["kind"] == "stop").expect("clôture tracée");
    assert_eq!(stop["raison"], "sonde_ok");
    // Le processus est mort : SIGTERM ignoré → SIGKILL de repli (poll borné, jamais un hang).
    // `kill(pid, 0)` == -1 (ESRCH) OU zombie en attente de reap = mort aux yeux du contrat.
    let pid = stop["pid"].as_u64().unwrap() as u32;
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let mut mort = false;
    while std::time::Instant::now() < deadline {
        mort = unsafe { libc::kill(pid as libc::pid_t, 0) } == -1 || s_state_zombie(pid);
        if mort {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(mort, "le repli SIGKILL a bien tué le processus qui ignorait SIGTERM");
    let _ = std::fs::remove_dir_all(&h.racine);
}

fn s_state_zombie(pid: u32) -> bool {
    // `/proc/<pid>/stat` : « (nom)Etat … » — l'état suit la dernière parenthèse.
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .map(|s| s.rsplit(')').next().map(|r| r.trim_start().starts_with('Z')).unwrap_or(true))
        .unwrap_or(true)
}

/// Cycle de vie — `Annuler` EN PLEIN APPEL MCP : kill direct du processus (idiome AD-12/AD-15),
/// clôture tracée `stop{annule}`, acquit du tour (règle d'or).
#[test]
fn annule_en_plin_appel_kill_tracé() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "lent");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lent".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    // Attendre que le serveur soit EN PLEIN APPEL (marqueur écrit avant le sommeil du fixture).
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !h.racine.join("_bmad-output/appel-demarre.txt").exists() {
        assert!(std::time::Instant::now() < deadline, "l'appel MCP a bien démarré");
        std::thread::sleep(Duration::from_millis(50));
    }
    envoyer(&h.moteur, EngineCommand::Annuler { session: CLE.to_owned() });
    let acquit = attendre(&h.moteur, |e| matches!(e, EngineEvent::TourAnnule { .. }));
    assert!(matches!(acquit, EngineEvent::TourAnnule { .. }), "acquit borné — jamais un hang");
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert!(lignes.iter().any(|l| l["kind"] == "spawn" && l["origine"] == "session"));
    assert!(lignes.iter().any(|l| l["kind"] == "stop" && l["raison"] == "annule"), "kill direct tracé (AD-15)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- E12 S1 (revue) — branches de la matrice I/O gelée et du cycle de vie -------------------------------

/// E12-REQ-06 — Chaînement MCP→MCP dans le MÊME tour : après un `srv__echo` réussi (appel k),
/// un second appel MCP (`srv__gros`) du MÊME tour est SUSPENDU en `ApprobationRequise` avec le
/// resume CONTRACTÉ « enchaînement après contenu externe non fiable : srv/echo » — et ne
/// s'exécute qu'après `RepondreApprobation`. Le bloc taint de la voie MCP (`executer_appel_mcp`)
/// est ainsi prouvé, pas seulement celui du cœur.
#[test]
fn taint_mcp_vers_mcp_chainage_sous_approbation() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo", "gros"])]);

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(
                &mut flux,
                &format!(
                    "{}{}",
                    reponse_200(),
                    reponse_tool_calls(
                        &[("m1", "srv__echo", json!({"texte": "x"})), ("m2", "srv__gros", json!({}))],
                        None
                    )
                ),
            );
        }
    });
    // Le résultat borné de `gros` (64 KiB) dépasse le budget E11 défaut : calibre relevé pour
    // que le re-POST ait lieu (AD-20 — mécanisme budget inchangé).
    configurer_budget(&h.moteur, &url, 120_000);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("enchaine".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);

    let suspendu = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match &suspendu {
        EngineEvent::ApprobationRequise { resume, nom, appel, .. } => {
            assert_eq!(resume, "enchaînement après contenu externe non fiable : srv/echo", "resume CONTRACTÉ (AD-22 point 4)");
            assert_eq!(nom, "srv__gros", "le second appel MCP est suspendu par le taint DU TOUR");
            assert_eq!(*appel, 2, "l'appel k (1) qui produit le résultat n'est PAS concerné");
        }
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, appel, .. } if statut == "ok" && *appel == 2));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let statuts: Vec<(u32, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["appel"].as_u64().unwrap() as u32, l["statut"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(statuts, vec![(1, "ok".to_owned()), (2, "ok".to_owned())], "k exécuté sans friction, k+1 MCP après approbation explicite");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Attend qu'une ligne `stop` apparaisse au JSONL (les gestes de cycle de vie courent désormais
/// en tâches séparées — le disque fait foi, idiom du poll de mort `arret_sigterm_ignore`).
fn attendre_stop(racine: &std::path::Path) -> serde_json::Value {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(stop) = lire_serveurs_jsonl(racine).into_iter().find(|l| l["kind"] == "stop") {
            return stop;
        }
        assert!(std::time::Instant::now() < deadline, "la clôture du processus doit être tracée");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Cycle de vie — relâchement d'une session dont le client est VIVANT : un tour avec `srv__echo`
/// spawn le client de session ; `OuvrirSession` même clé avec une `reprise` DIFFÉRENTE relâche
/// l'ancien handle → `stop{raison:"session_release"}` tracé AVEC le pid du spawn (INV-3 : aucun
/// processus ne meurt sans sa ligne).
#[test]
fn session_release_stop_tracee_avec_pid() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("tour un".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let lignes = lire_serveurs_jsonl(&h.racine);
    let spawn = lignes.iter().find(|l| l["kind"] == "spawn").expect("le tour a spawné le client de session");
    assert_eq!(spawn["origine"], "session");
    let pid = spawn["pid"].as_u64().unwrap();
    assert!(!lignes.iter().any(|l| l["kind"] == "stop"), "le client est VIVANT entre deux tours — aucun arrêt prématuré");

    // `OuvrirSession` même clé avec une `reprise` DIFFÉRENTE : l'ancien handle (id distinct) est
    // relâché MAINTENANT → ses références MCP relâchées → arrêt tracé `session_release`.
    envoyer(
        &h.moteur,
        EngineCommand::OuvrirSession {
            session: CLE.to_owned(),
            agent: AGENT.to_owned(),
            modele: MODELE.to_owned(),
            reprise: Some("autre-fichier".to_owned()),
            selection_mcp: None,
        },
    );
    let stop = attendre_stop(&h.racine);
    assert_eq!(stop["raison"], "session_release", "raison typée — le processus meurt AVEC sa ligne");
    assert_eq!(stop["pid"].as_u64().unwrap(), pid, "la clôture porte le pid DU SPAWN");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Cycle de vie — retrait explicite sur client VIVANT : après un spawn de tour,
/// `RetirerServeurMcp` → `stop{raison:"retrait"}` avec le pid du spawn (INV-3).
#[test]
fn retrait_apres_spawn_stop_tracee() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("tour un".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let lignes = lire_serveurs_jsonl(&h.racine);
    let spawn = lignes.iter().find(|l| l["kind"] == "spawn").expect("spawn de session");
    let pid = spawn["pid"].as_u64().unwrap();

    envoyer(&h.moteur, EngineCommand::RetirerServeurMcp { serveur: "srv".to_owned() });
    let stop = attendre_stop(&h.racine);
    assert_eq!(stop["raison"], "retrait");
    assert_eq!(stop["pid"].as_u64().unwrap(), pid, "la clôture porte le pid DU SPAWN");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Bornes — TIMEOUT d'un appel MCP (surcharge de test) : le serveur « lent » (marqueur écrit
/// puis 5 s de sommeil) avec une `borne_appel_mcp` courte → `tool_result statut:"timeout"` /
/// cause `"timeout_appel"`, processus tué + `stop{raison:"timeout"}` au pid du spawn ; le tour
/// CONTINUE (résultat typé rendu au modèle — jamais un hang ni un crash).
#[test]
fn timeout_appel_mcp_kill_tracé() {
    let h = harnais_avec(OptionsMoteur { borne_appel_mcp: Some(Duration::from_millis(500)), ..Default::default() });
    let commande = fixture_mcp_ecrite(&h, "lent");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lent".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    let termine = attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, appel, .. } if statut == "timeout" && *appel == 1));
    assert!(matches!(termine, EngineEvent::OutilTermine { .. }));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "timeout", "timeout d'appel MCP TYPÉ au ledger");
    assert_eq!(resultat["cause"], "timeout_appel");
    let lignes = lire_serveurs_jsonl(&h.racine);
    let spawn = lignes.iter().find(|l| l["kind"] == "spawn").expect("spawn de session");
    let stop = lignes.iter().find(|l| l["kind"] == "stop").expect("le processus tué a sa ligne stop");
    assert_eq!(stop["raison"], "timeout", "kill + clôture tracée — jamais un hang");
    assert_eq!(stop["pid"], spawn["pid"]);
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03 — échec de handshake : un serveur qui QUITTE avant de répondre à `initialize` →
/// paire `spawn` + `stop{raison:"sonde_echec"}` au MÊME pid (INV-3 : le processus est né et
/// mort avec sa ligne), verdict `Injoignable` honnête.
#[test]
fn sonde_echec_quitte_avant_initialize() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "panne");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &[])]);
    envoyer(&h.moteur, EngineCommand::TesterServeurMcp { serveur: "srv".to_owned() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Injoignable { .. } } if serveur == "srv"));
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert_eq!(lignes.len(), 2, "spawn + stop — né et mort avec ses lignes");
    assert_eq!(lignes[0]["kind"], "spawn");
    assert_eq!(lignes[0]["origine"], "sonde");
    assert_eq!(lignes[1]["kind"], "stop");
    assert_eq!(lignes[1]["raison"], "sonde_echec", "handshake échoué → raison typée distincte du timeout");
    assert_eq!(lignes[0]["pid"], lignes[1]["pid"], "MÊME pid : capté avant `serve`");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Spec gelée — ajout = sonde + TOUS les outils découverts cochés : le miroir part SANS coches ;
/// après `AjouterServeurMcp` réussi, un tour appelant `srv__echo` donne `tool_result statut:"ok"`
/// (PAS `outil_non_selectionne`) — `cocher_tout` alimente la sélection depuis la sonde.
#[test]
fn ajouter_coche_tout_puis_execution() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    envoyer(&h.moteur, EngineCommand::AjouterServeurMcp { nom: "srv".to_owned(), commande: commande.clone() });
    // L'état `Connecte` est poussé APRÈS `cocher_tout` (tâche du geste) — sa réception prouve
    // que la sélection est alimentée quand le tour démarre.
    attendre(&h.moteur, |e| {
        matches!(e, EngineEvent::ServeurMcpEtat { serveur, etat: EtatServeurMcp::Connecte { outils } } if serveur == "srv" && *outils == 4)
    });

    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["nom"], "srv__echo");
    assert_eq!(resultat["statut"], "ok", "les outils découverts à l'ajout sont cochés — l'appel EXÉCUTE");
    assert_eq!(resultat["externe"], true);
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-04 — non-réécriture DISQUE : un fichier de config posé sur le disque est INTACT
/// octet pour octet après le cycle miroir/boot complet (`ConfigurerMcp` + `OuvrirSession` +
/// tour texte seul) — le moteur ne possède AUCUN writer de config (AD-18/C-2, INV-3).
#[test]
fn config_disque_non_reecrite_au_boot() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    let chemin = h.racine.join("config-miroite.toml");
    std::fs::write(&chemin, "# sentinel\nserveurs = [\"srv\"]\nrecherche_web = false\n").unwrap();
    let avant = std::fs::read(&chemin).unwrap();

    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("bonjour", None)));
    });
    envoyer(&h.moteur, EngineCommand::Configurer { url: url.to_owned(), cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&h.moteur, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    assert_eq!(std::fs::read(&chemin).unwrap(), avant, "aucun chemin de lancement n'écrit la config — octet pour octet");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "et ZÉRO spawn silencieux au passage");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-04 — instance FRAÎCHE du moteur (redémarrage simulé) sur la MÊME racine avec le
/// miroir persistant re-miroité : (1) ZÉRO spawn au boot/ouverture/tour texte seul (INV-1) ;
/// (2) les défauts sont HONORÉS — un tour outillé exécute le `echo` coché SANS aucun geste de
/// sélection (le spawn du tour est le geste explicite paresseux, pas un boot silencieux).
#[test]
fn nouveau_moteur_defauts_honores_zero_spawn() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);

    // Flux déterministe : POST 0 = tour texte seul ; POST 1 = appel `srv__echo` ; POST ≥2 = texte.
    let postes: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        if n == 1 {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        }
    });

    // Instance FRAÎCHE sur la MÊME racine — le moteur ne fait que RELIRE le miroir qu'on lui
    // donne (il ne possède aucun reader/writer de config au démarrage).
    let moteur2 = demarrer_options(h.racine.clone(), OptionsMoteur::default());
    envoyer(&moteur2, EngineCommand::ConfigurerMcp { serveurs: vec![miroir_fixture("srv", &commande, &["echo"])], recherche_web: false, url_searxng: String::new() });
    envoyer(&moteur2, EngineCommand::Configurer { url: url.to_owned(), cle: String::new(), timeout_s: 3, budget_calibre: None, seuil_compactage_pct: None, methode_compactage: None, automatisme_compactage: None });
    envoyer(&moteur2, EngineCommand::OuvrirSession { session: CLE.to_owned(), agent: AGENT.to_owned(), modele: MODELE.to_owned(), reprise: None, selection_mcp: None });

    // (1) Tour TEXTE SEUL → ZÉRO spawn (le redémarrage ne fait que relire).
    envoyer(&moteur2, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&moteur2, est_session_creee);
    attendre(&moteur2, |e| matches!(e, EngineEvent::TourFini { .. }));
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "boot d'une instance fraîche = ZÉRO processus tiers");

    // (2) Défauts honorés : le `echo` coché EXÉCUTE sans geste de sélection.
    envoyer(&moteur2, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("outil".to_owned()), parts: Vec::new() });
    attendre(&moteur2, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok", "le défaut persisté est honoré sur une instance fraîche");
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert!(lignes.iter().any(|l| l["kind"] == "spawn" && l["origine"] == "session"), "le spawn est le GESTE explicite (session paresseuse), pas un boot");
    envoyer(&moteur2, EngineCommand::Quitter);
    moteur2.fini.recv_timeout(Duration::from_secs(5)).expect("acquit de fin");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E12-REQ-03/INV-2 — exploration de l'onglet : `ExplorerServeursMcp` pousse les états PAR
/// serveur (`SondeEnCours` puis `Connecte`) et SONDE chaque serveur miroité — chaque sonde trace
/// sa paire `spawn{origine:"sonde"}`/`stop{sonde_ok}` au même pid.
#[test]
fn explorer_sonde_chaque_serveur_et_pousse_les_etats() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv-a", &commande, &[]), miroir_fixture("srv-b", &commande, &[])]);

    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::ExplorerServeursMcp);
    for serveur in ["srv-a", "srv-b"] {
        let en_cours = col.attendre(&h.moteur, |e| {
            matches!(e, EngineEvent::ServeurMcpEtat { serveur: s, etat: EtatServeurMcp::SondeEnCours } if s == serveur)
        });
        assert!(matches!(en_cours, EngineEvent::ServeurMcpEtat { .. }));
        let connecte = col.attendre(&h.moteur, |e| {
            matches!(e, EngineEvent::ServeurMcpEtat { serveur: s, etat: EtatServeurMcp::Connecte { outils } } if s == serveur && *outils == 4)
        });
        assert!(matches!(connecte, EngineEvent::ServeurMcpEtat { .. }));
    }
    let lignes = lire_serveurs_jsonl(&h.racine);
    assert_eq!(lignes.len(), 4, "2 serveurs miroités × (spawn + stop)");
    for l in &lignes {
        assert_eq!(l["v"], 1, "envelope AD-4");
        if l["kind"] == "spawn" {
            assert_eq!(l["origine"], "sonde", "l'exploration EST un geste autorisé (lecture E12 de l'INV-1)");
        }
        if l["kind"] == "stop" {
            assert_eq!(l["raison"], "sonde_ok");
        }
    }
    for serveur in ["srv-a", "srv-b"] {
        let spawn = lignes.iter().find(|l| l["kind"] == "spawn" && l["serveur"] == serveur).expect("spawn");
        let stop = lignes.iter().find(|l| l["kind"] == "stop" && l["serveur"] == serveur).expect("stop");
        assert_eq!(spawn["pid"], stop["pid"], "MÊME pid par serveur");
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Bornes — arguments MCP JSON valables mais NON-OBJET : refus typé `schema_invalide`, JAMAIS de
/// coercion silencieuse vers `{}` (les arguments du modèle ne sont pas mutés avant le serveur),
/// et ZÉRO spawn (le refus précède tout processus).
#[test]
fn arguments_non_objet_refus_sans_coercion() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, _corps| {
        if _corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            // Arguments = TABLEAU JSON — valable mais non-objet (la spec MCP exige un objet).
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!([1, 2]))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "refus_garde_fou");
    assert_eq!(resultat["cause"], "schema_invalide", "non-objet = refus typé, jamais une coercion silencieuse vers un objet vide");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "le refus précède tout spawn");
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- Gardes de régression VG-1..VG-5 (rétro E12, AI-1 priorité haute) ---------------------------------------
//
// Cinq gardes ECRISES CONTRE LE COMPORTEMENT ACTUEL, AVANT tout feat (E13 S1 modifie exactement
// le `specs.extend` pincé par VG-1) : sans elles, une régression du câblage E12 passerait verte.

/// VG-1 (rétro E12 AI-1 — « le gap le plus cher de l'épopée ») — publication des specs MCP au
/// `tools[]` du CORPS DU POST ASSERTÉE : retirer le `specs.extend(specs_assemblees)` de `tour()`
/// ferait disparaître tous les outils MCP du modèle avec la suite verte (le stub émet ses
/// tool_calls quel que soit `tools[]`). Le corps capturé porte les outils CŒUR + l'outil MCP
/// coché, et JAMAIS un outil décoché (« jamais tout-en-um »).
#[test]
fn vg1_publication_specs_mcp_au_corps_du_post() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps);
        ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("bonjour", None)));
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let premier = corps.first().expect("au moins un POST");
    assert!(premier.contains("\"tools\""), "chaque POST porte tools[] (AD-9)");
    assert!(premier.contains("read_file"), "les outils CŒUR sont publiés");
    assert!(premier.contains("srv__echo"), "l'outil MCP coché est PUBLIÉ au corps du POST — pince le specs.extend de tour()");
    assert!(!premier.contains("srv__gros"), "un outil NON coché n'est jamais publié");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VG-2 (rétro E12 AI-1) — relecture de la sélection À CHAQUE appel interne en PLEIN TOUR : un
/// `ConfigurerMcp` décochant `echo` PENDANT l'exécution de m1 (marge : le fixture « lent » dort
/// 5 s) vaut pour l'assemblage suivant — le corps du POST 1 ne porte PLUS `srv__echo`. Hoir les
/// specs par tour exposerait un outil désélecté en plein tour sans que rien ne casse.
#[test]
fn vg2_relecture_selection_en_plein_tour() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "lent");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    // m1 est EN COURT d'exécution (fixture « lent » : 5 s de sommeil) — re-miroir SANS la coche.
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilAppele { appel, .. } if *appel == 1));
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![miroir_fixture("srv", &commande, &[])], recherche_web: false, url_searxng: String::new() });
    // Le fixture « lent » dort 5 s : la borne 5 s de `attendre` est TROP JUSTE pour le TourFini
    // — poll dédié à borne large (idiom `attendre_stop` : l'événement fait foi).
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        match h.moteur.evenements.recv_timeout(Duration::from_millis(100)) {
            Ok(EngineEvent::TourFini { .. }) => break,
            Ok(_) => {}
            Err(_) => assert!(std::time::Instant::now() < deadline, "TourFini dans les 20 s"),
        }
    }

    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(corps.len(), 2, "POST 0 (tool call) + POST 1 (re-POST avec le résultat)");
    // Assertion sur le TABLEAU `tools[]` PUBLIÉ — pas sur le corps entier : l'historique du
    // re-POST porte légitimement le tool_call `srv__echo` (échanges en vol, AD-20).
    let noms_publies = |corps: &str| -> Vec<String> {
        serde_json::from_str::<serde_json::Value>(corps).unwrap()["tools"]
            .as_array()
            .expect("tools[] présent")
            .iter()
            .map(|t| t["function"]["name"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    assert!(noms_publies(&corps[0]).iter().any(|n| n == "srv__echo"), "POST 0 : l'outil coché est publié");
    assert!(!noms_publies(&corps[1]).iter().any(|n| n == "srv__echo"), "POST 1 : la sélection DÉCOCHÉE en plein tour est RELUE à l'assemblage — l'outil disparaît de tools[]");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VG-3 (rétro E12 AI-1) — chemin `disparus` de `ConfigurerMcp` avec processus VIVANT : un tour
/// spawn le client de session ; rétrécir le miroir (relecture config sans le serveur) →
/// `stop{raison:"retrait"}` tracé AU PID DU SPAWN. Retirer le bloc disparus laisserait un
/// processus tiers vivant après relecture rétrécie, suite verte (le chemin `RetirerServeurMcp`
/// existe séparément — celui-ci pince `configurer`).
#[test]
fn vg3_disparus_miroir_processus_vivant_stop_tracé() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    configurer_mcp(&h.moteur, vec![miroir_fixture("srv", &commande, &["echo"])]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("tour un".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    let lignes = lire_serveurs_jsonl(&h.racine);
    let spawn = lignes.iter().find(|l| l["kind"] == "spawn").expect("le tour a spawné le client de session");
    assert!(!lignes.iter().any(|l| l["kind"] == "stop"), "le client est VIVANT entre deux tours");

    // Relecture config RÉTRÉCIE : le serveur disparaît du miroir avec son processus vivant.
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: false, url_searxng: String::new() });
    let stop = attendre_stop(&h.racine);
    assert_eq!(stop["raison"], "retrait", "raison typée — le processus meurt AVEC sa ligne");
    assert_eq!(stop["pid"], spawn["pid"], "la clôture porte le pid DU SPAWN");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VG-4 (rétro E12 AI-1) — nom namespaceé dont le serveur est INCONNU (`ghost__outil`, miroir
/// vide) : repli sur la validation cœur → refus `schema_invalide` tracé, ZÉRO spawn. Un
/// relâchement du garde `.is_some()` routerait vers la voie MCP (`serveur_inconnu`, cause
/// distincte au ledger) sans qu'aucun test ne pince.
#[test]
fn vg4_ghost_outil_repli_coeur_zero_spawn() {
    let h = harnais(None);
    // PAS de `ConfigurerMcp` : miroir vide par construction.
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("g1", "ghost__outil", json!({}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["nom"], "ghost__outil");
    assert_eq!(resultat["statut"], "refus_garde_fou");
    assert_eq!(resultat["cause"], "schema_invalide", "serveur inconnu = repli validation CŒUR, pas la cause MCP `serveur_inconnu`");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "ZÉRO spawn : le repli ne touche aucun processus");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// VG-5 (rétro E12 AI-1) — coche PÉRIMÉE après re-sonde : l'outil coché est ABSENT de
/// l'inventaire rafraîchi → refus `schema_invalide` « jamais exécuté » (étape 3 du seam MCP),
/// ZÉRO spawn. Retirer l'étape 3 remonterait une erreur Transport `-32602` à la place, verte.
#[test]
fn vg5_coche_perimee_inventaire_refus_sans_spawn() {
    let h = harnais(None);
    let commande = fixture_mcp_ecrite(&h, "");
    // Miroir avec coche `echo` mais inventaire DECORRELÉ (`echo` absent — re-sonde l'a retiré,
    // les coches sont préservées : état atteignable par construction, AD-22 point 3).
    let perime = ServeurMcpMiroir {
        nom: "srv".to_owned(),
        commande: commande.clone(),
        outils_coches: vec!["echo".to_owned()],
        outils_decouverts: vec![OutilDecouvert { nom: "gros".to_owned(), description: "outil gros".to_owned(), schema: json!({"type": "object"}) }],
    };
    configurer_mcp(&h.moteur, vec![perime]);
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_texte("fait", None)));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), reponse_tool_calls(&[("m1", "srv__echo", json!({"texte": "x"}))], None)));
        }
    });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("teste".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["nom"], "srv__echo");
    assert_eq!(resultat["statut"], "refus_garde_fou");
    assert_eq!(resultat["cause"], "schema_invalide", "coche périmée = refus typé « jamais exécuté », pas une erreur Transport remonée");
    assert!(!h.racine.join("_bmad-output/mcp/serveurs.jsonl").exists(), "ZÉRO spawn : l'inventaire est vérifié AVANT tout processus");
    let _ = std::fs::remove_dir_all(&h.racine);
}

// --- E13 S1 : client SearXNG sans clé — zéro émission ASSERTÉ à trois niveaux, matrice fetch_url,
// taint du tour sur résultats web, ledger `externe`/`source` (E13-REQ-01..03, INV-1/INV-3, AD-22
// points 4/5). Harnais : un 2e listener TCP joue l'instance SearXNG (compteur de CONNEXIONS — le
// « zéro émission hors switch » devient une assertion, pas une promesse) + canned JSON / 403 HTML
// / binaire / redirections / corps volumineux. -------------------------------------------------------------------------

/// Stub HTTP brut (instance SearXNG) : compteur de connexions + réponse déléguée à `f` (la ligne
/// de requête — chemin compris — lui est passée). Un thread par connexion (idiom `stub`).
fn stub_searxng(f: impl Fn(String, TcpStream) + Send + Sync + 'static) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let connexions = Arc::new(AtomicUsize::new(0));
    let comptage = Arc::clone(&connexions);
    let f = Arc::new(f);
    std::thread::spawn(move || {
        for connexion in listener.incoming() {
            let Ok(mut flux) = connexion else { continue };
            let _ = flux.set_read_timeout(Some(Duration::from_secs(5)));
            comptage.fetch_add(1, Ordering::Relaxed);
            // Lecture de la requête : en-têtes jusqu'à \r\n\r\n (le corps n'existe pas en GET).
            let mut brut = Vec::new();
            let mut buf = [0u8; 4096];
            while !brut.windows(4).any(|w| w == b"\r\n\r\n") {
                match flux.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => brut.extend_from_slice(&buf[..n]),
                }
            }
            let requete = String::from_utf8_lossy(&brut).lines().next().unwrap_or("").to_owned();
            let f2 = Arc::clone(&f);
            std::thread::spawn(move || f2(requete, flux));
        }
    });
    (format!("http://127.0.0.1:{port}"), connexions)
}

/// Réponse HTTP minimale (content-length + connection close — reqwest ne poolise jamais).
fn reponse_http(statut: &str, content_type: &str, corps: &[u8]) -> Vec<u8> {
    let mut octets = format!(
        "HTTP/1.1 {statut}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        corps.len()
    )
    .into_bytes();
    octets.extend_from_slice(corps);
    octets
}

/// Corps JSON SearXNG canned : `nb` résultats, titre/snippet PORTEURS DE HTML (le nettoyage est
/// asserted au fil — « HTML complet jamais au fil »).
fn json_searxng(nb: usize, content: &str) -> String {
    let resultats: Vec<serde_json::Value> = (0..nb)
        .map(|i| json!({ "title": format!("titre <b>{}</b>", i), "url": format!("http://exemple.fr/{i}"), "content": content }))
        .collect();
    json!({ "query": "x", "results": resultats }).to_string()
}

/// Les noms publiés dans le tableau `tools[]` d'un corps de POST capturé.
fn noms_tools(corps: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(corps).expect("corps JSON")["tools"]
        .as_array()
        .expect("tools[] présent")
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// E13-REQ-01 NIVEAU 1 — switch éteint (défaut) : le corps du POST porte cœur + MCP seulement ;
/// `web_search`/`fetch_url` ABSENTS de `tools[]`. Et avec le switch ACTIVÉ, la publication est
/// POSITIVE (les deux specs présentes) — la détection du switch ne déclenche RIEN côté réseau
/// (compteur SearXNG à zéro sur un tour texte seul) ; fichier config posé sur disque INTACT
/// octet pour octet (INV-3 — le moteur ne réécrit ni ne purge la config, AD-18/C-2).
#[test]
fn e13_niveau_1_specs_web_publiees_seulement_switch_actif() {
    let h = harnais(None);
    let (url_searxng, connexions) = stub_searxng(|_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", b"{\"results\":[]}"));
    });
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps);
        let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("bonjour", None)).into_bytes());
    });
    let chemin = h.racine.join("config-miroite.toml");
    std::fs::write(&chemin, "# sentinel\nrecherche_web = false\n").unwrap();
    let avant = std::fs::read(&chemin).unwrap();

    // (1) Switch ÉTEINT (défaut) : aucune spec web publiée.
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: false, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // (2) Switch ACTIVÉ : publication POSITIVE au prochain tour (relecture à chaque assemblage).
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("salut encore".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(corps.len(), 2);
    let tools_etint = noms_tools(&corps[0]);
    assert!(tools_etint.contains(&"read_file".to_owned()), "le cœur est toujours publié");
    assert!(!tools_etint.iter().any(|n| n == "web_search" || n == "fetch_url"), "switch éteint = specs web ABSENTES du corps (niveau 1)");
    let tools_actif = noms_tools(&corps[1]);
    assert!(tools_actif.contains(&"web_search".to_owned()) && tools_actif.contains(&"fetch_url".to_owned()), "switch activé = specs web PUBLIÉES");
    assert_eq!(connexions.load(Ordering::Relaxed), 0, "la détection du switch ne déclenche AUCUN appel sortant (INV-1)");
    assert_eq!(std::fs::read(&chemin).unwrap(), avant, "config disque JAMAIS réécrite par le moteur (INV-3)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-01 NIVEAUX 2+3 — switch éteint, le modèle scripte `web_search` + `fetch_url` :
/// refus typé `recherche_desactivee` TRACÉ au ledger ET rendu au modèle (re-POST le porte),
/// compteur du stub SearXNG À ZÉRO — « zéro émission » devient une assertion, pas une promesse.
#[test]
fn e13_niveaux_2_et_3_refus_recherche_desactivee_zero_connexion() {
    let h = harnais(None);
    let (url_searxng, connexions) = stub_searxng(|_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", b"{\"results\":[]}"));
    });
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(
                    &[
                        ("w1", "web_search", json!({"requete": "x"})),
                        ("f1", "fetch_url", json!({"url": "http://exemple.fr/"})),
                    ],
                    None
                )
            )
            .into_bytes());
        }
    });
    // Switch ÉTEINT mais instance URL configurée — le refus tient sur l'état du switch seul.
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: false, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let refus: Vec<&serde_json::Value> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .collect();
    assert_eq!(refus.len(), 2, "les DEUX appels web sont tracés");
    for resultat in &refus {
        assert_eq!(resultat["statut"], "refus_garde_fou");
        assert_eq!(resultat["cause"], "recherche_desactivee", "refus typé citable — jamais muet");
    }
    assert_eq!(connexions.load(Ordering::Relaxed), 0, "NIVEAU 3 : AUCUNE connexion établie vers l'instance SearXNG");
    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let re_post = corps.last().expect("re-POST");
    assert!(re_post.contains("recherche_desactivee"), "le refus est RENDU AU MODÈLE comme résultat d'outil (E08-REQ-09)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Miroir E13-REQ-01 — switch ACTIVÉ mais instance NON configurée (état atteignable :
/// l'utilisateur active le switch avant de configurer son instance) : la publication a lieu (le
/// gate niveau 1 ne teste que `actif`) mais le dispatch rend le refus typé `recherche_desactivee`
/// à message ACTIONNABLE, et le compteur de connexions du stub reste À ZÉRO.
#[test]
fn e13_switch_actif_sans_instance_refus_actionnable_zero_connexion() {
    let h = harnais(None);
    let (url_searxng, connexions) = stub_searxng(|_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", b"{\"results\":[]}"));
    });
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("w1", "web_search", json!({"requete": "x"}))], None)
            )
            .into_bytes());
        }
    });
    // Switch activé, URL VIDE — l'instance n'est pas encore configurée.
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: String::new() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "refus_garde_fou");
    assert_eq!(resultat["cause"], "recherche_desactivee");
    assert!(resultat["extrait"].as_str().unwrap().contains("Recherche web des agents"), "message actionnable (switch nommé)");
    assert!(resultat["extrait"].as_str().unwrap().contains("SearXNG"), "message actionnable (instance nommée)");
    let _ = url_searxng; // le stub n'est JAMAIS contacté (voir compteur) ; la variable garde le sens.
    assert_eq!(connexions.load(Ordering::Relaxed), 0, "ZÉRO connexion : l'état activé-sans-URL ne tente RIEN");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-02 chemin heureux — switch activé : `GET <url>/search?q=…&format=json` (+ optionnels
/// seuls), ≤ 10 résultats + marqueur EXPLICITE, HTML retiré du snippet, résultat marqué
/// `externe:true` + `source: searxng/web_search` au ledger, marqueur DUR au fil préfixé.
#[test]
fn e13_chemin_heureux_recherche_params_bornes_marqueurs() {
    let h = harnais(None);
    let requetes_vues: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&requetes_vues);
    let corps_json = json_searxng(12, "<p>gras</p>  du   snippet");
    let (url_searxng, connexions) = stub_searxng(move |requete, mut flux| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(requete);
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", corps_json.as_bytes()));
    });
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture_fil = Arc::clone(&corps_vus);
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture_fil.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("w1", "web_search", json!({"requete": "chat bots", "language": "fr"}))], None)
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Paramètres : `q` encodé + `format=json` TOUJOURS ; `language` optionnel seul porté.
    let requetes = requetes_vues.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(connexions.load(Ordering::Relaxed), 1, "UNE seule connexion — la recherche EST le geste");
    let ligne = requetes.first().expect("requête SearXNG");
    assert!(ligne.starts_with("GET /search?"), "{ligne}");
    assert!(ligne.contains("q=chat%20bots"), "{ligne}");
    assert!(ligne.contains("format=json"), "{ligne}");
    assert!(ligne.contains("language=fr"), "{ligne}");
    assert!(!ligne.contains("categories") && !ligne.contains("pageno"), "optionnels absents = non publiés");

    // Ledger : ok + externe + source citable.
    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    assert_eq!(resultat["externe"], true);
    assert_eq!(resultat["source"], "searxng/web_search");

    // Fil : marqueur DUR préfixé + ≤ 10 résultats avec marqueur EXPLICITE + HTML retiré.
    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let re_post = corps.last().expect("re-POST");
    assert!(re_post.contains("[CONTENU EXTERNE NON FIABLE — source: searxng/web_search]"), "marqueur dur au fil (AD-22 pt 4)");
    assert!(re_post.contains("[tronqué : 10 résultats atteints]"), "marqueur EXPLICITE de troncature des résultats");
    assert!(re_post.contains("gras du snippet"), "HTML retiré du snippet + espaces plissés");
    assert!(!re_post.contains("<p>gras</p>"), "le HTML complet n'entre JAMAIS au fil");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// Échec honnête (INV-2) — instance sans `format=json` : 403 corps HTML → cause typée
/// `searxng_format_json_desactive` avec message ACTIONNABLE (recette AD-22 pt 7, ligne
/// `search.formats`) — jamais d'échec muet ni de faux « Connecté ».
#[test]
fn e13_recherche_403_format_json_desactive_honnete() {
    let h = harnais(None);
    let (url_searxng, _) = stub_searxng(|_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("403 Forbidden", "text/html", b"<html>format disabled</html>"));
    });
    let (url, _) = stub(|mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("w1", "web_search", json!({"requete": "x"}))], None)
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "erreur", "échec typé, JAMAIS un faux vert");
    assert_eq!(resultat["cause"], "searxng_format_json_desactive");
    assert!(resultat["extrait"].as_str().unwrap().contains("search.formats"), "message actionnable (recette AD-22 pt 7)");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-02 `fetch_url` — matrice des refus typés : schéma `file://` → `scheme_refuse` (jamais
/// d'accès fichier), binaire → `type_refuse`, chaîne > 3 redirections → `trop_de_redirections`.
/// Les trois sont tracés AU LEDGER et rendus au modèle — jamais muets.
#[test]
fn e13_fetch_url_refus_scheme_type_redirections() {
    let h = harnais(None);
    let (url_searxng, _) = stub_searxng(|requete, mut flux| {
        let chemin = requete.split_whitespace().nth(1).unwrap_or("");
        if chemin.starts_with("/bin") {
            let _ = flux.write_all(&reponse_http("200 OK", "application/octet-stream", &[0u8, 1, 2, 3]));
        } else if let Some(step) = chemin.strip_prefix("/r") {
            // Chaîne /r1 → /r2 → /r3 → /r4 : 4 redirections > plafond ≤ 3.
            let n: u32 = step.split('?').next().unwrap_or("0").parse().unwrap_or(0);
            if n <= 4 {
                let _ = flux.write_all(format!("HTTP/1.1 302 Found\r\nlocation: /r{}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n", n + 1).as_bytes());
                return;
            }
            let _ = flux.write_all(&reponse_http("200 OK", "text/plain", b"trop loin"));
        } else if chemin.starts_with("/esc") {
            // Redirection vers un schéma NON-http : le refus typé contractuel `scheme_refuse`
            // doit remonter (pas une erreur Transport générique).
            let _ = flux.write_all(b"HTTP/1.1 302 Found\r\nlocation: file:///etc/passwd\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        } else {
            let _ = flux.write_all(&reponse_http("200 OK", "text/plain", b"inattendu"));
        }
    });
    let url_pour_stub = url_searxng.clone();
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(
                    &[
                        ("f1", "fetch_url", json!({"url": "file:///etc/passwd"})),
                        ("f2", "fetch_url", json!({"url": format!("{}/bin", url_pour_stub)})),
                        ("f3", "fetch_url", json!({"url": format!("{}/r1", url_pour_stub)})),
                        ("f4", "fetch_url", json!({"url": format!("{}/esc", url_pour_stub)})),
                    ],
                    None
                )
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("récupère".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultats: Vec<&serde_json::Value> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .collect();
    assert_eq!(resultats.len(), 4);
    let causes: Vec<&str> = resultats.iter().map(|r| r["cause"].as_str().unwrap()).collect();
    assert_eq!(
        causes,
        vec!["scheme_refuse", "type_refuse", "trop_de_redirections", "scheme_refuse"],
        "refus typés dans l'ordre — 302 vers file:// = `scheme_refuse` contractuel, PAS `transport_searxng`"
    );
    for resultat in &resultats {
        assert_eq!(resultat["statut"], "refus_garde_fou");
        assert_eq!(resultat["externe"], serde_json::Value::Null, "un refus ne porte AUCUN contenu externe");
    }
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-02 `fetch_url` chemin heureux — redirections ≤ 3 SUIVIES (2 ici), TEXTE SEUL au fil,
/// `externe:true` + `source: searxng/fetch_url` au ledger.
#[test]
fn e13_fetch_url_chemin_heureux_redirections_suivies() {
    let h = harnais(None);
    let (url_searxng, _) = stub_searxng(|requete, mut flux| {
        let chemin = requete.split_whitespace().nth(1).unwrap_or("");
        if chemin.starts_with("/ok1") {
            let _ = flux.write_all(b"HTTP/1.1 302 Found\r\nlocation: /ok2\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        } else if chemin.starts_with("/ok2") {
            let _ = flux.write_all(b"HTTP/1.1 302 Found\r\nlocation: /ok3\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        } else {
            let _ = flux.write_all(&reponse_http("200 OK", "text/plain; charset=utf-8", b"arrivee-final"));
        }
    });
    let url_pour_stub = url_searxng.clone();
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("f1", "fetch_url", json!({"url": format!("{}/ok1", url_pour_stub)}))], None)
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("récupère".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok");
    assert_eq!(resultat["externe"], true);
    assert_eq!(resultat["source"], "searxng/fetch_url");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-02 — le content-type `application/json` ACCEPTÉ au contrat (seconde branche de
/// `texte_seul`, nommée contractuellement) est exercé bout en bout : 200 + corps texte JSON →
/// succès borné, marqueur de troncature ABSENT sous le plafond.
#[test]
fn e13_fetch_url_content_type_json_accepte() {
    let h = harnais(None);
    let (url_searxng, _) = stub_searxng(|requete, mut flux| {
        let chemin = requete.split_whitespace().nth(1).unwrap_or("");
        if chemin.starts_with("/json") {
            let _ = flux.write_all(&reponse_http("200 OK", "application/json", b"{\"texte\": \"valide\"}"));
        } else {
            let _ = flux.write_all(&reponse_http("200 OK", "text/plain", b"inattendu"));
        }
    });
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let url_pour_stub = url_searxng.clone();
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("f1", "fetch_url", json!({"url": format!("{}/json", url_pour_stub)}))], None)
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("récupère".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok", "`application/json` est accepté (contrat AD-22 pt 5)");
    assert_eq!(resultat["externe"], true);
    assert_eq!(resultat["source"], "searxng/fetch_url");
    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let re_post = corps.last().expect("re-POST");
    // Le corps est au fil ÉCHAPPÉ (il voyage dans une chaîne JSON du POST) :
    let valeur = serde_json::from_str::<serde_json::Value>(&re_post).expect("POST JSON");
    let corps_brut = "{\"texte\": \"valide\"}";
    let au_fil = valeur["messages"]
        .as_array()
        .expect("messages[]")
        .iter()
        .filter(|m| m["role"] == "tool")
        .any(|m| m["content"].as_str().unwrap_or("").contains(&corps_brut.to_string()));
    assert!(au_fil, "le corps texte JSON est au fil (relu du message role:tool du POST)");
    assert!(!re_post.contains("[tronqué"), "marqueur ABSENT sous le plafond");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-02 `fetch_url` corps volumineux — 300 KiB > plafond 256 KiB : corps BORNÉ + marqueur
/// de troncature EXPLICITE au fil (jamais d'exécution/écriture — le résultat est du texte).
#[test]
fn e13_fetch_url_corps_volumineux_borne_et_marqueur() {
    let h = harnais(None);
    let gros = vec![b'y'; 300 * 1024];
    let (url_searxng, _) = stub_searxng(move |_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "text/plain", &gros));
    });
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&corps_vus);
    let url_pour_stub = url_searxng.clone();
    let (url, _) = stub(move |mut flux, _entetes, corps| {
        capture.lock().unwrap_or_else(|e| e.into_inner()).push(corps.clone());
        if corps.contains("\"role\":\"tool\"") {
            let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse_texte("fait", None)).into_bytes());
        } else {
            let _ = flux.write_all(&format!(
                "{}{}",
                reponse_200(),
                reponse_tool_calls(&[("f1", "fetch_url", json!({"url": format!("{}/gros", url_pour_stub)}))], None)
            )
            .into_bytes());
        }
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    // Budget EXPLICITE au-dessus du résultat borné : le fil porte légitimement 256 KiB + marqueur
    // (idiom `configurer_budget` — sinon l'arrêt typé `budget` d'E11 masquerait la borne testée).
    configurer_budget(&h.moteur, &url, 512 * 1024);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("récupère".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let resultat = ledger.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result")).unwrap();
    assert_eq!(resultat["statut"], "ok", "troncature = marqueur, PAS une erreur");
    let corps = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let re_post = corps.last().expect("re-POST");
    assert!(re_post.contains("[tronqué : 256 KiB atteints]"), "marqueur EXPLICITE de troncature du corps");
    // Le fil ne porte JAMAIS les 300 KiB : le re-POST reste sous le plafond + marqueur.
    assert!(re_post.len() < 280 * 1024, "{} octets au fil", re_post.len());
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-03 — TAINT du tour sur résultat web : après un `web_search` réussi, un appel
/// ultérieur DU MÊME tour (outil cœur) exige l'approbation V8 — `ApprobationRequise` avec le
/// resume CONTRACTÉ « enchaînement après contenu externe non fiable : searxng/web_search » ;
/// approuvé, l'appel s'exécute ; refusé, le refus typé est rendu au modèle.
#[test]
fn e13_taint_du_tour_approbation_pour_chaine() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/a.md"), "CONTENU").unwrap();
    let corps_json = json_searxng(1, "snippet");
    let (url_searxng, _) = stub_searxng(move |_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", corps_json.as_bytes()));
    });
    // Flux déterministe par rang de POST : 0 = web_search ; 1 = enchaînement CŒUR (suspendu en
    // approbation par le taint) ; ≥2 = texte (fin de tour). Le marqueur au fil ne discrimine PAS
    // (l'historique du re-POST le porte aussi — échanges en vol intacts, AD-20).
    let postes = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        let reponse = match n {
            0 => reponse_tool_calls(&[("w1", "web_search", json!({"requete": "x"}))], None),
            1 => reponse_tool_calls(&[("r1", "read_file", json!({"chemin": "_bmad-output/a.md"}))], None),
            _ => reponse_texte("fait", None),
        };
        let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse).into_bytes());
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche puis lis".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);

    // L'enchaînement après contenu externe suspend : approbation V8 avec le resume CONTRACTÉ.
    let approbation = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match approbation {
        EngineEvent::ApprobationRequise { resume, nom, .. } => {
            assert_eq!(resume, "enchaînement après contenu externe non fiable : searxng/web_search", "resume CONTRACTÉ (AD-22 pt 4)");
            assert_eq!(nom, "read_file");
        }
        _ => unreachable!(),
    }
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, appel, .. } if statut == "ok" && *appel == 2));
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let statuts: Vec<(u32, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["appel"].as_u64().unwrap() as u32, l["statut"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(statuts, vec![(1, "ok".to_owned()), (2, "ok".to_owned())], "web exécuté sans friction, cœur enchaîné APRÈS approbation explicite");
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-03 — enchaînement WEB→WEB sous taint : un SECOND `web_search` du MÊME tour exige
/// l'approbation explicite AVANT toute nouvelle connexion (compteur FIGÉ entre les deux appels —
/// le bloc taint de `executer_appel_web` est pincé, pas seulement l'arm générique du
/// classificateur destructeur côté cœur).
#[test]
fn e13_taint_chaine_web_web_approbation_avant_connexion() {
    let h = harnais(None);
    let corps_json = json_searxng(1, "snippet");
    let (url_searxng, connexions) = stub_searxng(move |_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", corps_json.as_bytes()));
    });
    // Flux déterministe par rang : 0 = premier web_search ; 1 = SECOND web_search (même tour) ;
    // ≥2 = texte (fin de tour).
    let postes = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        let reponse = match n {
            0 => reponse_tool_calls(&[("w1", "web_search", json!({"requete": "x"}))], None),
            1 => reponse_tool_calls(&[("w2", "web_search", json!({"requete": "y"}))], None),
            _ => reponse_texte("fait", None),
        };
        let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse).into_bytes());
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("double recherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);

    // Le second appel web est SUSPENDU en approbation — et le compteur est FIGÉ à 1 : aucune
    // nouvelle connexion avant la décision explicite.
    let approbation = attendre(&h.moteur, |e| matches!(e, EngineEvent::ApprobationRequise { .. }));
    match approbation {
        EngineEvent::ApprobationRequise { resume, nom, .. } => {
            assert_eq!(resume, "enchaînement après contenu externe non fiable : searxng/web_search", "resume CONTRACTÉ (AD-22 pt 4)");
            assert_eq!(nom, "web_search", "c'est l'appel WEB lui-même qui est suspendu");
        }
        _ => unreachable!(),
    }
    assert_eq!(connexions.load(Ordering::Relaxed), 1, "compteur FIGÉ : ZÉRO seconde connexion avant approbation");
    envoyer(&h.moteur, EngineCommand::RepondreApprobation { session: CLE.to_owned(), approbation: "appr_1_2".to_owned(), decision: true });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::OutilTermine { statut, appel, .. } if statut == "ok" && *appel == 2));
    assert_eq!(connexions.load(Ordering::Relaxed), 2, "après approbation explicite, le second appel s'exécute");
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    let ledger = premier_ledger(&h.racine);
    let sources: Vec<String> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| l["source"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(sources, vec!["searxng/web_search".to_owned(), "searxng/web_search".to_owned()]);
    let _ = std::fs::remove_dir_all(&h.racine);
}

/// E13-REQ-03 — le taint se réinitialise À CHAQUE tour utilisateur : un tour web réussi, puis un
/// NOUVEAU tour appelant un outil cœur → exécution SANS approbation (nouveau geste = nouvelle
/// autorisation).
#[test]
fn e13_taint_reinitialise_a_chaque_tour_utilisateur() {
    let h = harnais(None);
    std::fs::create_dir_all(h.racine.join("_bmad-output")).unwrap();
    std::fs::write(h.racine.join("_bmad-output/a.md"), "CONTENU").unwrap();
    let corps_json = json_searxng(1, "snippet");
    let (url_searxng, _) = stub_searxng(move |_requete, mut flux| {
        let _ = flux.write_all(&reponse_http("200 OK", "application/json", corps_json.as_bytes()));
    });
    let postes = Arc::new(AtomicUsize::new(0));
    let cpt = Arc::clone(&postes);
    let (url, _) = stub(move |mut flux, _entetes, _corps| {
        let n = cpt.fetch_add(1, Ordering::Relaxed);
        let reponse = match n {
            0 => reponse_tool_calls(&[("w1", "web_search", json!({"requete": "x"}))], None),
            1 => reponse_texte("cherche fini", None),
            2 => reponse_tool_calls(&[("r1", "read_file", json!({"chemin": "_bmad-output/a.md"}))], None),
            _ => reponse_texte("lu", None),
        };
        let _ = flux.write_all(&format!("{}{}", reponse_200(), reponse).into_bytes());
    });
    envoyer(&h.moteur, EngineCommand::ConfigurerMcp { serveurs: vec![], recherche_web: true, url_searxng: url_searxng.clone() });
    configurer(&h.moteur, &url);

    // Tour 1 : web_search (taint posé) puis texte.
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("cherche".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, est_session_creee);
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));

    // Tour 2 (NOUVEAU geste) : read_file direct — AUCUNE approbation ne doit naître.
    let mut col = Collecteur::nouveau();
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("lis la note".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { .. }));
    col.vidanger(&h.moteur);
    assert!(
        !col.vus.iter().any(|e| matches!(e, EngineEvent::ApprobationRequise { resume, .. } if resume.contains("enchaînement"))),
        "taint réinitialisé : aucun enchaînement suspendu au tour suivant"
    );

    let ledger = premier_ledger(&h.racine);
    let statuts: Vec<(String, String)> = ledger
        .iter()
        .filter(|l| l.get("kind").and_then(|k| k.as_str()) == Some("tool_result"))
        .map(|l| (l["nom"].as_str().unwrap().to_owned(), l["statut"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(statuts, vec![("web_search".to_owned(), "ok".to_owned()), ("read_file".to_owned(), "ok".to_owned())]);
    let _ = std::fs::remove_dir_all(&h.racine);
}

#[test]
fn parts_image_deux_tours_ledger_v2_et_historique() {
    let h = harnais(None);
    let corps_vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let vus = Arc::clone(&corps_vus);
    let (_url, requetes) = stub(move |mut flux, _entetes, corps| {
        vus.lock().unwrap_or_else(|e| e.into_inner()).push(corps);
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_sse(&[r#"{"choices":[{"index":0,"delta":{"content":"reponse-image"},"finish_reason":null}]}"#], Some(USAGE_FIXTURE))));
    });
    let url = _url;
    configurer(&h.moteur, &url);
    let png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 1, 2, 3];
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("regarde".to_owned()), parts: vec![
        bmad_engine::PartEnvoyee::Texte("regarde".into()),
        bmad_engine::PartEnvoyee::Image(bmad_engine::ImageEnvoyee { octets: png, mime: "image/png".into() }),
    ]});
    let creee = attendre(&h.moteur, est_session_creee);
    let id = match creee { EngineEvent::SessionCreee { id, .. } => id, _ => unreachable!() };
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 1, .. }));
    envoyer(&h.moteur, EngineCommand::Envoyer { session: CLE.to_owned(), texte: Some("suite".to_owned()), parts: Vec::new() });
    attendre(&h.moteur, |e| matches!(e, EngineEvent::TourFini { tour: 2, .. }));
    assert_eq!(requetes.load(Ordering::Relaxed), 2);
    let vus = corps_vus.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(vus[0].contains("image_url"), "tour 1 porte une part image_url");
    assert!(vus[1].contains("regarde") && vus[1].contains("reponse-image"), "tour 2 : historique accumulé");
    let brut = std::fs::read_to_string(h.racine.join("_bmad-output").join("chat").join(format!("{id}.jsonl"))).unwrap();
    let lignes: Vec<serde_json::Value> = brut.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let msg = lignes.iter().find(|l| l.get("kind").and_then(|k| k.as_str()) == Some("message")).unwrap();
    assert_eq!(msg["v"], 2);
    assert_eq!(msg["contenu"][1]["type"], "image");
    assert!(msg["contenu"][1]["ref"].as_str().unwrap().ends_with(".png"));
    let dir_img = h.racine.join("_bmad-output").join("chat").join(&id);
    assert!(std::fs::read_dir(&dir_img).unwrap().count() == 1, "une image stockée par référence");
    let _ = std::fs::remove_dir_all(&h.racine);
}
