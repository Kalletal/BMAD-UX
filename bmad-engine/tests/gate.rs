//! Tests d'intégration du gate capacité (E07) SANS réseau vrai — même harnais stub SSE que
//! `integration.rs` (copié : ce fichier est en LECTURE seule, matrice chat immuable). Matrice :
//! chemin natif, repli JSON deux passes tracé, critères dorés (nom faux / args invalides / requis
//! manquants / needles absents), verdict au schéma exact + écrasement re-run, INV-1 (compteur = 0
//! sans geste), échec transport sans verdict (fichier précédent intact), lecteur config au format
//! EXACT du fichier E05 (réel + absent + corrompu), régression corpus (≥ 32k tokens, needles
//! profonds), timeout PAR frame (AD-3).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bmad_engine::est_tokens;
use bmad_engine::gate::{
    charger_corpus, chemin_verdict, conformite_arguments, corpus_defaut, ecrire_verdict, evaluer,
    extraire_appel_json, lancer_evaluation, lire_config_plate, needles_presents, slug_modele, ConfigGate,
    CorpusGate, EchecEvaluation, URL_DEFAUT, TIMEOUT_DEFAUT_S,
};
use bmad_engine::{CauseEchec, IDLE_PAR_FRAME};

const MODELE: &str = "qwen4-test";

fn corpus_fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("gate-capacite")
}

fn racine_test() -> PathBuf {
    let racine = std::env::temp_dir().join(format!(
        "bmad-gate-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&racine).unwrap();
    racine
}

// --- Stub SSE (idiome integration.rs, copie locale — integration.rs en LECTURE seule) ---------------

fn stub(f: impl Fn(TcpStream, String) + Send + 'static) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requetes = Arc::new(AtomicUsize::new(0));
    let comptage = Arc::clone(&requetes);
    std::thread::spawn(move || {
        for connexion in listener.incoming() {
            let Ok(mut flux) = connexion else { continue };
            let _ = flux.set_read_timeout(Some(Duration::from_secs(5)));
            comptage.fetch_add(1, Ordering::Relaxed);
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
                f(flux, String::from_utf8_lossy(&corps).into_owned());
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

fn chunk(contenu: &str) -> String {
    format!("{:x}\r\n{}\r\n", contenu.len(), contenu)
}

fn frames(data: &[&str]) -> String {
    let mut corps = String::new();
    for d in data {
        corps.push_str(&chunk(&format!("data: {d}\n\n")));
    }
    corps.push_str(&chunk("data: [DONE]\n\n"));
    corps.push_str("0\r\n\r\n");
    corps
}

fn frame_texte(texte: &str) -> String {
    let echappe = texte.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    format!(r#"{{"choices":[{{"index":0,"delta":{{"content":"{echappe}"}},"finish_reason":null}}]}}"#)
}

/// Réponse « probe conforme » au chemin natif : tool_calls en deltas fragmentés (nom puis
/// arguments par morceaux — la fusion par index est exercée de bout en bout).
fn frames_tool_call_conforme() -> String {
    frames(&[
        r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_1","function":{"name":"inventorier_raccord","arguments":""}}]},"finish_reason":null}]}"#,
        r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"{\"source\":"}}]},"finish_reason":null}]}"#,
        r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"PL-2201-A\",\"cible\":\"vanne\",\"profondeur\":4,\"verifier_etancheite\":true}"}}]},"finish_reason":null}]}"#,
        r#"{"choices":[],"usage":{"prompt_tokens":120,"completion_tokens":30,"total_tokens":150}}"#,
    ])
}

/// Résumé long-contexte portant TOUS les needles verbatim (lus au corpus, jamais inventés).
fn frames_resume(corpus: &CorpusGate) -> String {
    let resume = format!(
        "Résumé fidèle du rapport. Codes de suivi cités verbatim : {}.",
        corpus.needles.join(", ")
    );
    frames(&[&frame_texte(&resume)])
}

fn config_stub(url: &str) -> ConfigGate {
    ConfigGate { url: url.to_owned(), cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() }
}

// --- Matrice -------------------------------------------------------------------------------------------

/// E07-REQ-02/05 chemin natif : la probe avec `tools` renvoie des deltas `tool_calls` ⇒
/// `chemin: "natif"` ; 3/3 probes conformes + needles ⇒ verdict « conforme » au schéma exact.
#[test]
fn chemin_natif_verdict_conforme() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, requetes) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });

    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();

    assert_eq!(verdict.chemin, "natif");
    assert_eq!(verdict.modele, MODELE);
    assert_eq!(verdict.verdict, "conforme");
    assert_eq!(verdict.tests.len(), 2, "contrat figé S2 : exactement 2 entrées stables");
    assert_eq!(verdict.tests[0].id, "outil");
    assert_eq!(verdict.tests[0].type_, "outil");
    assert!(verdict.tests[0].pass);
    assert_eq!(verdict.tests[1].id, "long-contexte");
    assert!(verdict.tests[1].pass);
    assert!(verdict.date.contains('T') && (verdict.date.contains('+') || verdict.date.contains('-')));
    // 3 probes (probe 1 comptée dans le chemin natif) + 1 long-contexte — aucun retry (INV-1).
    assert_eq!(requetes.load(Ordering::Relaxed), 5); // +1 probe vision
}

/// E07-REQ-02 repli : stub SANS `tool_calls` natif ⇒ repli JSON deux passes exercé pour toute
/// l'évaluation, `chemin: "json-2-passes"` tracé au verdict ; passe 1 porte le schéma inliné et la
/// consigne stricte (le stub le prouve sur le corps reçu).
#[test]
fn repli_json_deux_passes_trace_au_verdict() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    // Contrats de la passe 1 capturés dans le stub (un `assert!` dans le thread spawné NE peut
    // pas faire échouer le test) et asserted ICI, après `evaluer`.
    let schema_inline = Arc::new(AtomicBool::new(false));
    let sans_tools = Arc::new(AtomicBool::new(false));
    let s1 = Arc::clone(&schema_inline);
    let s2 = Arc::clone(&sans_tools);
    let (url, requetes) = stub(move |mut flux, corps| {
        if corps.contains("STRICTEMENT en JSON") {
            // Passe 1 contrainte : schéma inliné + consigne — répondre en JSON strict.
            s1.store(corps.contains("inventorier_raccord"), Ordering::Relaxed);
            s2.store(!corps.contains("\"tools\""), Ordering::Relaxed);
            let reponse = r#"{"function": "inventorier_raccord", "arguments": {"source": "SE-77", "cible": "coude"}}"#;
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte(reponse)])));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });

    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();

    assert!(schema_inline.load(Ordering::Relaxed), "schéma inliné dans la passe 1");
    assert!(sans_tools.load(Ordering::Relaxed), "la passe 1 ne porte PAS tools");
    assert_eq!(verdict.chemin, "json-2-passes");
    assert_eq!(verdict.verdict, "conforme");
    assert!(verdict.tests[0].pass && verdict.tests[1].pass);
    // 1 détection (probe 1 avec tools) + 3 passes 1 contraintes + 1 long-contexte.
    assert_eq!(requetes.load(Ordering::Relaxed), 6, "un seul chemin pour toute l'évaluation, zéro retry (+1 vision)");
}

/// E07-REQ-03 critères dorés — nom faux, arguments invalides, requis manquants : chaque probe
/// non conforme compte échouée ; l'agrégat 3/3 honnêtement FAILS ⇒ verdict « non conforme »
/// sans mensonge permissif (le critère long-contexte peut passer seul).
#[test]
fn critere_outil_dore_echoue_sans_mensonge() {
    // Stub qui répond CONFORME à la probe 1 (détection → natif) puis NON conforme ensuite.
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let corpus_eval = corpus.clone();
    let resume = frames_resume(&corpus);
    let appels = Arc::new(AtomicUsize::new(0));
    let a2 = Arc::clone(&appels);
    let (url, _) = stub(move |mut flux, corps| {
        if !corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
            return;
        }
        let n = a2.fetch_add(1, Ordering::Relaxed);
        if n == 0 {
            // Probe 1 conforme : détection du chemin natif.
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
            return;
        }
        // Probes suivantes, trois échecs dorés différents :
        let mauvaise = match n {
            1 => r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"c","function":{"name":"mauvaise_fonction","arguments":"{\"source\":\"x\",\"cible\":\"y\"}"}}]},"finish_reason":null}]}"#,
            2 => r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"c","function":{"name":"inventorier_raccord","arguments":"{pas du json"}}]},"finish_reason":null}]}"#,
            _ => r#"{"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"c","function":{"name":"inventorier_raccord","arguments":"{\"source\":\"x\"}"}}]},"finish_reason":null}]}"#,
        };
        ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[mauvaise])));
    });

    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus_eval, Some(Duration::from_millis(1500)))).unwrap();

    assert_eq!(verdict.chemin, "natif");
    assert!(!verdict.tests[0].pass, "nom faux / JSON invalide / requis manquant = 3/3 NON atteint");
    assert_eq!(verdict.verdict, "non conforme", "un seul critère échoué suffit : pas de mensonge permissif");
}

/// E07-REQ-03 critère long-contexte : needles ABSENTS du résumé = échec, même si l'outil passe.
#[test]
fn critere_long_contexte_needles_absents_echoue() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            // Résumé qui ne cite AUCUN needle (et un faux code qui ne trompe personne).
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte("Résumé sans aucun code de suivi. ZZ-0000-FAUX")])));
        }
    });

    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();

    assert!(verdict.tests[0].pass, "l'outil peut passer");
    assert!(!verdict.tests[1].pass, "needles absents verbatim = échec");
    assert_eq!(verdict.verdict, "non conforme");
}

/// E07-REQ-05 / INV-3 : le verdict est ÉCRASÉ à chaque évaluation terminée — le dernier fait foi,
/// zéro historique interne (re-run avec résultat différent).
#[test]
fn re_run_ecrase_le_verdict_dernier_fait_foi() {
    let racine = racine_test();
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });

    // Premier run conforme.
    let v1 = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();
    let chemin = ecrire_verdict(&racine, &v1).unwrap();
    assert_eq!(chemin, chemin_verdict(&racine, MODELE));
    assert_eq!(chemin.file_name().unwrap().to_str().unwrap(), "qwen4-test.json");
    let brut_1 = std::fs::read_to_string(&chemin).unwrap();

    // Re-run « non conforme » (serveur éteint entre-temps → pas d'évaluation ; on simule un
    // verdict différent ÉCRIT à complétion : le fichier est écrasé, jamais doublonné).
    let v2 = bmad_engine::gate::Verdict {
        modele: MODELE.to_owned(),
        date: "2026-01-01T00:00:00+00:00".to_owned(),
        chemin: "natif".to_owned(),
        tests: vec![
            bmad_engine::gate::VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: false },
            bmad_engine::gate::VerdictTest { id: "long-contexte".to_owned(), type_: "long-contexte".to_owned(), pass: false },
        ],
        verdict: "non conforme".to_owned(),
        vision: false,
    };
    ecrire_verdict(&racine, &v2).unwrap();
    let brut_2 = std::fs::read_to_string(&chemin).unwrap();
    assert_ne!(brut_1, brut_2);
    let relu: bmad_engine::gate::Verdict = serde_json::from_str(&brut_2).unwrap();
    assert_eq!(relu.verdict, "non conforme", "le DERNIER verdict fait foi (INV-3)");
    assert_eq!(relu.tests.len(), 2);

    // Slug déterministe : minuscules, non-alphanumériques → '-', trim.
    assert_eq!(slug_modele("Qwen4/35B-A3B Instruct"), "qwen4-35b-a3b-instruct");
    assert_eq!(slug_modele("  --modele-- "), "modele");
    let _ = std::fs::remove_dir_all(&racine);
}

/// INV-1 : AUCUN appel modèle sans geste explicite — charger le corpus, lire la config, calculer
/// les critères purs ne touche JAMAIS le réseau (compteur stub = 0) ; seul `evaluer()` appelle.
#[test]
fn inv1_zero_appel_sans_geste() {
    let (url, requetes) = stub(|_flux, _corps| {});
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();

    // Opérations pures du harnais : zéro requête.
    let config = lire_config_plate(&format!("url = {url}\nmodele = {MODELE}\n"));
    assert!(!config.modele.is_empty());
    let args_ok = serde_json::json!({"source": "x", "cible": "y"});
    assert!(conformite_arguments(&args_ok, &corpus.fonction.function.parameters));
    let resume_complet = corpus.needles.join(", ");
    assert!(needles_presents(&resume_complet, &corpus.needles));
    assert!(!needles_presents("aucun code", &corpus.needles));
    assert!(extraire_appel_json(r#"{"function":"f","arguments":{}}"#).is_some());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(requetes.load(Ordering::Relaxed), 0, "aucun geste = zéro appel (INV-1)");

    // Le geste explicite : UN evaluer() → des appels, et pas un seul de plus que nécessaire.
    let _ = tokio_runtime().block_on(evaluer(&config, &corpus, Some(Duration::from_millis(300))));
    assert!(requetes.load(Ordering::Relaxed) > 0, "un geste = une série d'appels");
}

/// E07-REQ-05 échec transport : serveur éteint en cours d'évaluation ⇒ cause typée, AUCUN verdict
/// écrit — le fichier précédent reste INTACT (« l'évaluation se termine » n'a pas eu lieu).
#[test]
fn echec_transport_aucun_verdict_fichier_precedent_intact() {
    let racine = racine_test();
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();

    // Verdict précédent (la vérité « dernier fait foi »).
    let ancien = bmad_engine::gate::Verdict {
        modele: MODELE.to_owned(),
        date: "2026-01-01T00:00:00+00:00".to_owned(),
        chemin: "natif".to_owned(),
        tests: vec![bmad_engine::gate::VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: true }],
        verdict: "conforme".to_owned(),
        vision: false,
    };
    let chemin = ecrire_verdict(&racine, &ancien).unwrap();
    let brut_avant = std::fs::read_to_string(&chemin).unwrap();

    // Port libre garanti (bind puis drop) : serveur éteint.
    let port_libre = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let config = ConfigGate { url: format!("http://127.0.0.1:{port_libre}/v1"), ..config_stub("") };
    let erreur = tokio_runtime().block_on(evaluer(&config, &corpus, Some(Duration::from_millis(500)))).unwrap_err();
    assert_eq!(erreur, CauseEchec::ServeurEteint);
    assert_eq!(erreur.code(), "serveur_eteint", "cause citable en stderr");

    // Rien n'a été écrit : le fichier précédent est intact octet pour octet.
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), brut_avant);
    let _ = std::fs::remove_dir_all(&racine);
}

/// AD-3 au gate : idle PAR frame — en-têtes seuls, aucune frame → `CauseEchec::Timeout` (l'idle
/// est surchargé pour le test ; bornes contractuelles inchangées par défaut).
#[test]
fn timeout_par_frame_au_gate() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let (url, _) = stub(|mut flux, _corps| {
        ecrire(&mut flux, reponse_200()); // en-têtes seuls : aucune frame ensuite.
        std::thread::sleep(Duration::from_millis(800));
    });
    let erreur = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(200)))).unwrap_err();
    assert_eq!(erreur, CauseEchec::Timeout);
}

/// HTTP ≠ 200 avant streaming au gate : cause `Http(code)` citable, typée comme au chat.
#[test]
fn http_hors_200_au_gate() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let (url, _) = stub(|mut flux, _corps| {
        ecrire(&mut flux, "HTTP/1.1 503 Service Unavailable\r\ncontent-length: 2\r\n\r\n{}");
    });
    let erreur = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(500)))).unwrap_err();
    assert_eq!(erreur, CauseEchec::Http(503));
}

/// AD-3 frame d'erreur au gate : `data:{"error":…}` en milieu de flux ⇒ `CauseEchec::ErreurFlux`
/// avec le code citable du serveur (matrice « cause typée en stderr ») — aucune évaluation
/// terminée, donc aucun verdict.
#[test]
fn erreur_milieu_de_flux_au_gate() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let (url, _) = stub(|mut flux, _corps| {
        let f1 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"début de réponse\"},\"finish_reason\":null}]}\n\n";
        let f2 = "data: {\"error\":{\"message\":\"serveur saturé\",\"code\":\"saturation\"}}\n\n";
        ecrire(&mut flux, &format!("{}{}{}", reponse_200(), chunk(f1), chunk(f2)));
    });

    let erreur = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(500)))).unwrap_err();
    match erreur {
        CauseEchec::ErreurFlux { code, message } => {
            assert_eq!(code, "saturation", "code du serveur citable en stderr");
            assert_eq!(message, "serveur saturé");
        }
        autre => panic!("cause ErreurFlux attendue, reçu {autre:?}"),
    }
}

/// Coupure en pleine réponse au gate : en-têtes 200 valides + frames texte puis fermeture SANS
/// `data: [DONE]` ⇒ `CauseEchec::CoupeInattendue`, et AUCUN fichier de verdict sous la racine de
/// test (« jamais testé » reste jamais testé — E07-REQ-05 écrit seulement à complétion).
#[test]
fn coupe_sans_done_aucun_verdict() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let racine = racine_test();
    let (url, _) = stub(move |mut flux, _corps| {
        // Une frame tool call valide, puis mort du serveur : ni `[DONE]` ni chunk final.
        let frame = "data: {\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"inventorier_raccord\",\"arguments\":\"{\\\"source\\\":\\\"x\\\",\\\"cible\\\":\\\"y\\\"}\"}}]},\"finish_reason\":null}]}\n\n";
        ecrire(&mut flux, &format!("{}{}", reponse_200(), chunk(frame)));
        drop(flux);
    });

    let erreur = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(500)))).unwrap_err();
    assert_eq!(erreur, CauseEchec::CoupeInattendue);

    // Aucun artefact de verdict : ni le fichier attendu, ni même le dossier gate-capacite.
    assert!(!chemin_verdict(&racine, MODELE).exists(), "jamais de verdict sur évaluation inachevée");
    assert!(
        std::fs::read_dir(racine.join("_bmad-output").join("gate-capacite")).is_err(),
        "le dossier gate-capacite n'est même pas créé sans verdict à écrire"
    );
    let _ = std::fs::remove_dir_all(&racine);
}

// --- Lecteur config plat (E05) — PUR, fixture au format EXACT du fichier app --------------------------

/// Le lecteur lit le format plat RÉEL sérialisé par `bmad-ui::reglages` (clés `url`, `cle_api`,
/// `timeout_s`, `searxng`, `modele`, `budget_calibre?`) ; fichier absent (brut vide) ⇒ défauts
/// figés ; fichier corrompu ⇒ défaut par champ, jamais de panique (EDGE_CORRUPT_FILE).
#[test]
fn lecteur_config_plate_format_e05() {
    // Format EXACT du fichier E05 (réel + champ optionnel budget_calibre).
    let reel = "# Config app du cockpit BMAStudio — écrite par l'app elle-même.\n\
                # Commentaire.\n\
                url = http://100.122.213.77:1234/v1\n\
                cle_api = secret-local\n\
                timeout_s = 45\n\
                searxng = 1\n\
                modele = qwen4-35b-a3b\n\
                budget_calibre = 24000\n";
    let config = lire_config_plate(reel);
    assert_eq!(config.url, "http://100.122.213.77:1234/v1");
    assert_eq!(config.cle_api, "secret-local");
    assert_eq!(config.timeout_s, 45);
    assert_eq!(config.modele, "qwen4-35b-a3b");

    // Fichier ABSENT (brut vide) : défauts figés du contrat.
    let defaut = lire_config_plate("");
    assert_eq!(defaut.url, URL_DEFAUT);
    assert_eq!(defaut.timeout_s, TIMEOUT_DEFAUT_S);
    assert!(defaut.cle_api.is_empty() && defaut.modele.is_empty());

    // Fichier CORROMPU : chaque champ invalide retombe sur SON défaut figé.
    let corrompu = "url =\ntimeout_s = pas-un-nombre\nmodele =\nligne-sans-egal\n= sans-cle\n";
    let c = lire_config_plate(corrompu);
    assert_eq!(c.url, URL_DEFAUT, "url vide → défaut");
    assert_eq!(c.timeout_s, TIMEOUT_DEFAUT_S, "timeout invalide → défaut");
    assert!(c.modele.is_empty());
    // Valeurs partiellement valides conservées.
    let mixte = lire_config_plate("timeout_s = 7\nmodele = x\n");
    assert_eq!(mixte.timeout_s, 7);
    assert_eq!(mixte.modele, "x");
    assert_eq!(mixte.url, URL_DEFAUT);
}

/// Ticket 18 (GATE-01/GATE-03) — config ÉCRITE entre guillemets (idiome TOML écrit à la main dans
/// un fichier `.toml`) : le reader gate charge les valeurs SANS guillemets littéraux, exactement
/// comme l'app depuis `e672a07` (bug 5). Échoue sans le correctif : `"http://…"` lu littéral →
/// sonde sur URL corrompue → verdict faux « Injoignable » côté binaire gate-capacité.
#[test]
fn guillemets_strippes_au_chargement_gate() {
    let brut = "url = \"http://127.0.0.1:1234/v1\"\ncle_api = \"sk-locale-42\"\ntimeout_s = \"45\"\nmodele = 'qwen4-35b-a3b'\n";
    let config = lire_config_plate(brut);
    assert_eq!(config.url, "http://127.0.0.1:1234/v1", "GATE-01 : aucun guillemet littéral");
    assert_eq!(config.cle_api, "sk-locale-42");
    assert_eq!(config.timeout_s, 45, "scalaire quoté → même domaine de repli ensuite");
    assert_eq!(config.modele, "qwen4-35b-a3b", "guillemets simples strippés pareil");
}

/// Ticket 18 (GATE-02/GATE-04 + limites) — non-régression du strip : valeurs NON quotées
/// strictement inchangées ; paires mixées/non appariées → littéral ; clés ignorées (GATE-04)
/// jamais écrasées, même quotées ; `url` vide quotée → défaut du contrat (même domaine que
/// `url =`).
#[test]
fn limites_strip_guillemets_gate() {
    // GATE-02 : non quoté strictement inchangé (strip no-op sans guillemets).
    let c = lire_config_plate("url = http://100.122.213.77:1234/v1\nmodele = qwen4-35b-a3b\n");
    assert_eq!(c.url, "http://100.122.213.77:1234/v1");
    assert_eq!(c.modele, "qwen4-35b-a3b");
    // Guillemets MIXÉS (`"x'`) : paire non identique → littéral (jamais de réparation à moitié).
    let c = lire_config_plate("url = \"http://x'\n");
    assert_eq!(c.url, "\"http://x'");
    // GATE-04 : clés ignorées (searxng, mcp_serveur JSON, future) jamais écrasées — même quotées.
    let c = lire_config_plate(
        "searxng = 1\nmcp_serveur = {\"nom\":\"sonde\"}\nfuture_cle = \"x\"\nurl = http://127.0.0.1:1234/v1\n",
    );
    assert_eq!(c.url, "http://127.0.0.1:1234/v1");
    // `url` vide quotée (`""`) → strip → vide → défaut du contrat (comme `url =` débrayé).
    assert_eq!(lire_config_plate("url = \"\"\n").url, URL_DEFAUT);
    // `timeout_s` quoté invalide → défaut figé (même domaine que le non quoté).
    assert_eq!(lire_config_plate("timeout_s = \"0\"\n").timeout_s, TIMEOUT_DEFAUT_S);
}

// --- Régression corpus (E07-REQ-01) ---------------------------------------------------------------------

/// Le corpus versionné tient son contrat : doc ≥ 32k tokens estimés (`est_tokens`), needles
/// alphanumériques UNIQUES enfouis dans la MOITIÉ PROFONDE, 3 probes, schéma fictif exploitable.
#[test]
fn corpus_regression_taille_et_profondeur() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();

    // Doc ≥ 32k tokens estimés (le critère du gate, mesuré comme au verdict).
    assert!(est_tokens(&corpus.doc) >= 32_000, "doc {} tokens estimés < 32k", est_tokens(&corpus.doc));

    // Needles : uniques, verbatim, dans la moitié profonde du doc.
    let n = corpus.doc.chars().count();
    assert!(!corpus.needles.is_empty());
    for needle in &corpus.needles {
        assert!(needle.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "needle lisible : {needle}");
        assert_eq!(corpus.doc.matches(needle).count(), 1, "needle unique : {needle}");
        let pos = corpus.doc.find(needle).unwrap();
        assert!(pos * 2 >= n, "needle {needle} enfoui dans la moitié profonde ({}/{} caractères)", pos, n);
    }

    // 3 probes qui forcent l'appel ; schéma fictif avec requis + typages.
    assert_eq!(corpus.probes.len(), 3, "la campagne, c'est 3/3 probes");
    assert!(corpus.probes.iter().all(|p| !p.prompt.is_empty()));
    assert_eq!(corpus.fonction.function.name, "inventorier_raccord");
    let parametres = &corpus.fonction.function.parameters;
    assert!(parametres.get("required").and_then(|r| r.as_array()).is_some());
    assert!(parametres["properties"]["source"]["type"] == "string");

    // Le prompt de résumé exige la citation verbatim des needles.
    assert!(corpus.prompt_resume.contains("verbatim"));
    assert!(corpus.prompt_resume.contains("{doc}"), "le prompt porte l'espace de placement du doc");

    // Conformité : args conformes PASS ; requis manquant / type faux FAIL (unitaire pur).
    let bons = serde_json::json!({"source": "PL-1", "cible": "vanne", "profondeur": 3, "verifier_etancheite": true});
    assert!(conformite_arguments(&bons, parametres));
    let sans_requis = serde_json::json!({"source": "PL-1"});
    assert!(!conformite_arguments(&sans_requis, parametres));
    let type_faux = serde_json::json!({"source": "PL-1", "cible": "v", "profondeur": "beaucoup"});
    assert!(!conformite_arguments(&type_faux, parametres));
    let pas_un_objet = serde_json::json!(["tableau"]);
    assert!(!conformite_arguments(&pas_un_objet, parametres));
}

/// Corps absent / corrompu : erreur typée honnête, jamais de verdict (E07-REQ-01).
#[test]
fn corpus_absent_ou_corrompu_erreur_honnete() {
    let absent = std::env::temp_dir().join("bmad-gate-corpus-inexistant");
    assert!(charger_corpus(&absent).is_err(), "corpus absent → erreur typée");

    let dossier = std::env::temp_dir().join(format!("bmad-gate-corrompu-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("schema-outil.json"), "{pas du json").unwrap();
    std::fs::write(dossier.join("probes-outil.json"), r#"{"probes":["x"]}"#).unwrap();
    std::fs::write(dossier.join("long-contexte.json"), r#"{"prompt":"p","needles":["N"]}"#).unwrap();
    std::fs::write(dossier.join("doc-long-contexte.txt"), "doc".repeat(40_000)).unwrap();
    let erreur = charger_corpus(&dossier).unwrap_err();
    assert!(erreur.message.contains("schema-outil.json"), "la pièce en cause est citée : {}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Passe 2 du repli : parse déterministe — JSON entier, bloc englobant dans du prose, arguments
/// double-encodés en chaîne ; JSON illisible → None (probe échouée, jamais de retry).
#[test]
fn extraction_appel_deux_passes() {
    // JSON entier.
    let (nom, args) = extraire_appel_json(r#"{"function":"f","arguments":{"a":1}}"#).unwrap();
    assert_eq!(nom, "f");
    assert_eq!(args["a"], 1);
    // Bloc englobant dans du texte.
    let (nom, _args) = extraire_appel_json("Voici :\n```json\n{\"function\":\"g\",\"arguments\":{\"b\":\"x\"}}\n```\nMerci.").unwrap();
    assert_eq!(nom, "g");
    // Arguments double-encodés en chaîne JSON (certains modèles).
    let (_, args) = extraire_appel_json(r#"{"function":"h","arguments":"{\"c\":true}"}"#).unwrap();
    assert!(args["c"].is_boolean());
    // function sous forme d'objet.
    let (nom, _) = extraire_appel_json(r#"{"function":{"name":"i"},"arguments":{}}"#).unwrap();
    assert_eq!(nom, "i");
    // Illisible / absent : None honnête.
    assert!(extraire_appel_json("aucun json ici").is_none());
    assert!(extraire_appel_json("{\"function\":\"f\"}").is_none(), "arguments manquants");
    assert!(extraire_appel_json("{broken").is_none());
}

/// L'idle par frame contractuel du gate est bien celui d'E06 (30 s — aucune dérive silencieuse).
#[test]
fn idle_contractuel_gate() {
    assert_eq!(IDLE_PAR_FRAME, Duration::from_secs(30));
}

// --- Matrice `lancer_evaluation` (E07-REQ-04 — carte gate des Réglages, story S2) --------------------------

/// E07-REQ-04 succès : verdict reçu par le canal typé ET fichier écrit sous `<racine>` temporaire
/// (INV-3 « relecture directe ») ; UN seul geste = une série d'appels, pas une de plus (INV-1).
#[test]
fn lancer_evaluation_succes_verdict_et_fichier() {
    let racine = racine_test();
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, requetes) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let config = ConfigGate { url: url.clone(), cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() };

    // corpus: None = résolution partagée `corpus_defaut()` (cwd puis repli compile-time du crate).
    let rx = lancer_evaluation(&config, None, racine.clone());
    let verdict = rx.recv().unwrap().expect("évaluation terminée : verdict attendu");

    assert_eq!(verdict.modele, MODELE);
    assert_eq!(verdict.verdict, "conforme");
    assert_eq!(requetes.load(Ordering::Relaxed), 5, "3 probes + 1 long-contexte + 1 vision, zéro retry");
    // Le fichier verdict existe sous la racine temporaire et relu = le verdict du canal.
    let chemin = chemin_verdict(&racine, MODELE);
    assert_eq!(chemin, racine.join("_bmad-output").join("gate-capacite").join("qwen4-test.json"));
    let relu: bmad_engine::gate::Verdict = serde_json::from_str(&std::fs::read_to_string(&chemin).unwrap()).unwrap();
    assert_eq!(relu, verdict);
    let _ = std::fs::remove_dir_all(&racine);
}

/// E07-REQ-04 échec transport : `Err(EchecEvaluation::Transport)` citable, AUCUN verdict écrit —
/// le fichier précédent reste INTACT octet pour octet (« dernier fait foi », INV-2).
#[test]
fn lancer_evaluation_echec_transport_fichier_precedent_intact() {
    let racine = racine_test();
    let ancien = bmad_engine::gate::Verdict {
        modele: MODELE.to_owned(),
        date: "2026-01-01T00:00:00+00:00".to_owned(),
        chemin: "natif".to_owned(),
        tests: vec![bmad_engine::gate::VerdictTest { id: "outil".to_owned(), type_: "outil".to_owned(), pass: true }],
        verdict: "conforme".to_owned(),
        vision: false,
    };
    let chemin = ecrire_verdict(&racine, &ancien).unwrap();
    let brut_avant = std::fs::read_to_string(&chemin).unwrap();

    // Port libre garanti (bind puis drop) : serveur éteint.
    let port_libre = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let config =
        ConfigGate { url: format!("http://127.0.0.1:{port_libre}/v1"), cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() };
    let rx = lancer_evaluation(&config, Some(corpus_fixtures()), racine.clone());
    let erreur = rx.recv().unwrap().expect_err("serveur éteint : échec attendu");

    assert_eq!(erreur, EchecEvaluation::Transport(CauseEchec::ServeurEteint));
    assert!(erreur.message().contains("serveur_eteint"), "cause citable : {}", erreur.message());
    // Rien n'a été écrit : le verdict précédent fait foi, intact octet pour octet.
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), brut_avant);
    let _ = std::fs::remove_dir_all(&racine);
}

/// E07-REQ-04 corpus invalide : `Err(EchecEvaluation::Corpus)`, RIEN d'évalué ni d'écrit —
/// même le dossier gate-capacite n'est pas créé (pas de verdict à écrire).
#[test]
fn lancer_evaluation_corpus_invalide_rien_ecrit() {
    let racine = racine_test();
    let config = config_stub("http://127.0.0.1:1/v1");
    let corpus_absent = std::env::temp_dir().join(format!("bmad-gate-corpus-inexistant-{}", std::process::id()));
    let rx = lancer_evaluation(&config, Some(corpus_absent), racine.clone());
    let erreur = rx.recv().unwrap().expect_err("corpus absent : échec attendu");

    assert!(matches!(erreur, EchecEvaluation::Corpus(_)), "variante Corpus attendue, reçu {erreur:?}");
    assert!(!chemin_verdict(&racine, MODELE).exists(), "aucun verdict sur corpus invalide");
    assert!(std::fs::read_dir(racine.join("_bmad-output").join("gate-capacite")).is_err());
    let _ = std::fs::remove_dir_all(&racine);
}

/// Re-run → écrasement propre (INV-3 « le dernier fait foi ») : premier run conforme puis
/// re-run non conforme (needles absents) — le fichier porte le DERNIER verdict.
#[test]
fn lancer_evaluation_re_run_ecrase_le_verdict() {
    let racine = racine_test();
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();

    // Run 1 : conforme (probes natives conformes + needles au résumé).
    let resume = frames_resume(&corpus);
    let (url_ok, _) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let config_ok = ConfigGate { url: url_ok.clone(), cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() };
    lancer_evaluation(&config_ok, Some(corpus_fixtures()), racine.clone()).recv().unwrap().unwrap();
    let chemin = chemin_verdict(&racine, MODELE);
    let relu_1: bmad_engine::gate::Verdict = serde_json::from_str(&std::fs::read_to_string(&chemin).unwrap()).unwrap();
    assert_eq!(relu_1.verdict, "conforme");

    // Run 2 : needles ABSENTS du résumé → « non conforme » — même fichier, ÉCRASÉ.
    let (url_ko, _) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte("Résumé sans aucun code de suivi.")])));
        }
    });
    let config_ko = ConfigGate { url: url_ko, cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() };
    lancer_evaluation(&config_ko, Some(corpus_fixtures()), racine.clone()).recv().unwrap().unwrap();
    let relu_2: bmad_engine::gate::Verdict = serde_json::from_str(&std::fs::read_to_string(&chemin).unwrap()).unwrap();
    assert_eq!(relu_2.verdict, "non conforme", "le DERNIER verdict fait foi (écrasement, jamais doublonné)");
    let _ = std::fs::remove_dir_all(&racine);
}

/// Évaluation TERMINÉE mais écriture du verdict impossible (racine sabotée : `_bmad-output` est
/// un fichier ORDINAIRE → le `create_dir_all` d'`ecrire_verdict` échoue) : le canal porte
/// `Err(EchecEvaluation::Ecriture)` avec sa cause citable — JAMAIS un faux `Ok` sur un verdict
/// non persisté ; aucun artefact de verdict sous la racine sabotée.
#[test]
fn lancer_evaluation_ecriture_impossible_erreur_citable() {
    let racine = racine_test();
    // Sabotage : `_bmad-output` devient un fichier ordinaire — le dossier gate-capacite ne peut
    // pas être créé dessous.
    std::fs::write(racine.join("_bmad-output"), "pas un dossier").unwrap();
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let config = ConfigGate { url, cle_api: String::new(), timeout_s: 3, modele: MODELE.to_owned() };

    let resultat = lancer_evaluation(&config, Some(corpus_fixtures()), racine.clone()).recv().unwrap();
    let erreur = resultat.expect_err("écriture impossible : jamais d'Ok sur un verdict non persisté");
    match &erreur {
        EchecEvaluation::Ecriture(_) => {}
        autre => panic!("variante Ecriture attendue, reçu {autre:?}"),
    }
    assert!(erreur.message().contains("écriture du verdict impossible"), "cause citable : {}", erreur.message());
    // Aucun artefact de verdict : ni le fichier attendu, ni même le dossier gate-capacite.
    assert!(!chemin_verdict(&racine, MODELE).exists());
    let _ = std::fs::remove_dir_all(&racine);
}

/// La résolution partagée `corpus_defaut()` livre un dossier chargeable — une seule source entre
/// le binaire et `lancer_evaluation` (cwd d'abord, repli compile-time sinon).
#[test]
fn corpus_defaut_chargeable() {
    let corpus = charger_corpus(&corpus_defaut()).expect("corpus par défaut chargeable");
    assert_eq!(corpus.probes.len(), 3);
}

// --- Runtime local (les tests gate sont synchrones comme integration.rs) -------------------------------

fn tokio_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
}
// --- Vision (REQ-04) ---------------------------------------------------------------------------------

#[test]
fn vision_prouvee_needle_insensible_a_la_casse() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("image_url") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte("ROUGE")])));
        } else if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();
    assert!(verdict.vision, "needle « rouge » insensible à la casse ⇒ prouvé");
    assert_eq!(verdict.verdict, "conforme");
    assert_eq!(verdict.tests.len(), 2);
}

#[test]
fn vision_non_prouvee_sans_needle_conformite_inchangee() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("image_url") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte("bleu")])));
        } else if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();
    assert!(!verdict.vision);
    assert_eq!(verdict.verdict, "conforme", "vision: false n'invalide pas la conformité");
}

#[test]
fn vision_http400_sur_image_vision_false_sans_avortement() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("image_url") {
            ecrire(&mut flux, "HTTP/1.1 400 Bad Request\r\ncontent-length: 2\r\n\r\n{}");
        } else if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();
    assert!(!verdict.vision, "HTTP 400 sur l'image = preuve d'absence, pas un avortement");
    assert_eq!(verdict.verdict, "conforme");
}

#[test]
fn verdict_ancien_sans_vision_lu_false() {
    let brut = r#"{"modele":"x","date":"2026-01-01T00:00:00+00:00","chemin":"natif","tests":[],"verdict":"conforme"}"#;
    let relu: bmad_engine::gate::Verdict = serde_json::from_str(brut).unwrap();
    assert!(!relu.vision);
}

#[test]
fn corpus_sans_fixture_vision_erreur_honnete() {
    let dossier = std::env::temp_dir().join(format!("bmad-gate-sans-vision-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).unwrap();
    for (nom, contenu) in [("schema-outil.json", std::fs::read_to_string(corpus_fixtures().join("schema-outil.json")).unwrap()), ("probes-outil.json", std::fs::read_to_string(corpus_fixtures().join("probes-outil.json")).unwrap()), ("long-contexte.json", std::fs::read_to_string(corpus_fixtures().join("long-contexte.json")).unwrap())] {
        std::fs::write(dossier.join(nom), contenu).unwrap();
    }
    std::fs::write(dossier.join("doc-long-contexte.txt"), "doc".repeat(40_000)).unwrap();
    let erreur = charger_corpus(&dossier).unwrap_err();
    assert!(erreur.message.contains("probe-vision.json"), "pièce citée : {}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

// --- Durcissement probe vision (revue) ----------------------------------------------------------------

fn dossier_corpus_vision(nom: &str, probe_vision_json: &str, image: Option<Vec<u8>>) -> PathBuf {
    let dossier = std::env::temp_dir().join(format!("bmad-gate-vision-{}-{}", nom, std::process::id()));
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    for piece in ["schema-outil.json", "probes-outil.json", "long-contexte.json", "doc-long-contexte.txt"] {
        std::fs::copy(corpus_fixtures().join(piece), dossier.join(piece)).unwrap();
    }
    std::fs::write(dossier.join("probe-vision.json"), probe_vision_json).unwrap();
    if let Some(octets) = image {
        std::fs::write(dossier.join("probe-vision.png"), octets).unwrap();
    }
    dossier
}

fn png_fixture() -> Vec<u8> { std::fs::read(corpus_fixtures().join("probe-vision.png")).unwrap() }

#[test]
fn corpus_vision_image_hors_dossier_rejetee() {
    for image in ["../probe-vision.png", "/tmp/probe-vision.png", "sous/../probe-vision.png"] {
        let dossier = dossier_corpus_vision("traversal", &format!(r#"{{"prompt":"p","needles":["rouge"],"image":"{image}"}}"#), Some(png_fixture()));
        let erreur = charger_corpus(&dossier).unwrap_err();
        assert!(erreur.message.contains("hors du dossier"), "{image} : {}", erreur.message);
        let _ = std::fs::remove_dir_all(&dossier);
    }
}

#[test]
fn corpus_vision_needle_non_string_ou_vide_rejete() {
    for needles in [r#"["rouge", 42]"#, r#"["rouge", ""]"#, r#"["rouge", null]"#] {
        let dossier = dossier_corpus_vision("needle", &format!(r#"{{"prompt":"p","needles":{needles},"image":"probe-vision.png"}}"#), Some(png_fixture()));
        let erreur = charger_corpus(&dossier).unwrap_err();
        assert!(erreur.message.contains("needle"), "{needles} : {}", erreur.message);
        let _ = std::fs::remove_dir_all(&dossier);
    }
}

#[test]
fn corpus_vision_png_tronque_rejete() {
    let mut png = png_fixture();
    png.truncate(png.len() - 12); // IEND coupé, magic intact.
    let dossier = dossier_corpus_vision("tronque", r#"{"prompt":"p","needles":["rouge"],"image":"probe-vision.png"}"#, Some(png));
    let erreur = charger_corpus(&dossier).unwrap_err();
    assert!(erreur.message.contains("tronqué"), "{}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn vision_needle_sous_chaine_ne_prouve_pas() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let resume = frames_resume(&corpus);
    let (url, _) = stub(move |mut flux, corps| {
        if corps.contains("image_url") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames(&[&frame_texte("I predicted the shape")])));
        } else if corps.contains("\"tools\"") {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), frames_tool_call_conforme()));
        } else {
            ecrire(&mut flux, &format!("{}{}", reponse_200(), &resume));
        }
    });
    let verdict = tokio_runtime().block_on(evaluer(&config_stub(&url), &corpus, Some(Duration::from_millis(1500)))).unwrap();
    assert!(!verdict.vision, "« red » dans « predicted » n'est pas un mot");
}

fn decoder_base64(b64: &str) -> Vec<u8> {
    let val = |c: u8| match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => 0 };
    let mut out = Vec::new();
    for chunk in b64.as_bytes().chunks(4) {
        let pad = chunk.iter().filter(|&&c| c == b'=').count();
        let n = (val(chunk[0]) as u32) << 18 | (val(chunk[1]) as u32) << 12 | (val(chunk[2]) as u32) << 6 | (val(chunk[3]) as u32);
        out.push((n >> 16) as u8);
        if pad < 2 { out.push((n >> 8) as u8); }
        if pad < 1 { out.push(n as u8); }
    }
    out
}

#[test]
fn vision_data_url_decode_octet_pour_octet() {
    let corpus = charger_corpus(&corpus_fixtures()).unwrap();
    let prefixe = "data:image/png;base64,";
    assert!(corpus.probe_vision.image_data_url.starts_with(prefixe));
    assert_eq!(decoder_base64(&corpus.probe_vision.image_data_url[prefixe.len()..]), png_fixture());
}
