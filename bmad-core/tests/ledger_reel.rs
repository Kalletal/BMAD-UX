//! E06-REQ-03 (story « sessions honnêtes et coût visible ») — le résumé pur du ledger relu sur
//! les VRAIS fichiers des démos S1 : copies épinglées sous `tests/fixtures/chat/` (le dossier
//! runtime `_bmad-output/chat/` vit et change ; la fixture ne bouge plus).
//!
//! Preuve du contrat : `session_end` APRÈS le dernier `session_start` → terminée, sinon non
//! clôturée ; totaux par ligne (`usage.completion` sinon `tokens_est`) ; fil relu sans panic sur
//! ledger corrompu (EDGE_CORRUPT isolé). Zéro réseau, zéro moteur — lecture directe du disque
//! (INV-3), parsers purs de `bmad-core`.

use std::path::PathBuf;

use bmad_core::{relire_fil, resume_session, lire_lignes, Cloture};

fn fixtures_chat() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("chat")
}

/// Les 5 fichiers réels des démos S1 (copie épinglée du 2026-12-22) : 3 sans `session_end`
/// (non clôturées — FAINT) et 2 avec (terminées — vert). Le plan S1 citait 4 fichiers (3+1) ;
/// la 5e démo (20261221-225930-3197) a rejoint le dossier avant le figeage des fixtures.
#[test]
fn resumes_ledgers_reels_figes() {
    let dossier = fixtures_chat();
    let mut entrees: Vec<(String, bmad_core::ResumeSession)> = Vec::new();
    for fichier in std::fs::read_dir(&dossier).expect("fixture chat lisible") {
        let fichier = fichier.expect("entrée fixture lisible");
        let chemin = fichier.path();
        // E10 : filtrer .jsonl explicitement (comme la production).
        if chemin.extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        let id = chemin.file_stem().expect("nom de fichier").to_string_lossy().into_owned();
        let brut = std::fs::read_to_string(&chemin).expect("fixture lue");
        entrees.push((id.clone(), resume_session(&id, &lire_lignes(&brut))));
    }
    entrees.sort_by(|a, b| a.0.cmp(&b.0));

    // (id, clôture, nb messages, tour chiffré ?) — 4af0 est une annulation pure (`turn_abort`,
    // aucun `turn_done`) : son cumul honnêtement 0 (AD-6 : aucune invention).
    let attends: [(&str, Cloture, usize, bool); 5] = [
        ("20261221-211848-10f7", Cloture::NonCloturee, 2, true),
        ("20261221-211932-af94", Cloture::NonCloturee, 10, true),
        ("20261221-212325-031a", Cloture::NonCloturee, 4, true),
        ("20261221-212639-4af0", Cloture::Terminee, 2, false),
        ("20261221-225930-3197", Cloture::Terminee, 2, true),
    ];
    assert_eq!(entrees.len(), attends.len(), "5 fichiers épinglés");
    for ((id, resume), (attendu_id, cloture, messages, chiffre)) in entrees.iter().zip(attends) {
        assert_eq!(id, attendu_id);
        assert_eq!(resume.close, cloture, "{id}");
        assert_eq!(resume.nb_messages, messages, "{id}");
        assert!(!resume.agent.is_empty() && !resume.date.is_empty(), "{id} : naissance lue");
        assert_eq!(resume.tokens > 0, chiffre, "{id} : cumul honnête du ledger");
        // Le fil se relit toujours, sans panic (règle d'or à la relecture).
        let brut = std::fs::read_to_string(dossier.join(format!("{id}.jsonl"))).unwrap();
        assert!(!relire_fil(&lire_lignes(&brut)).is_empty(), "{id} : fil relu");
    }
}

/// EDGE_CORRUPT : un fichier pollué (garbage intercalé) se relit honnêtement — les lignes valides
/// tiennent, le résumé reste cohérent, jamais de panic.
#[test]
fn resume_ledger_corrompu_isole() {
    let id = "20990101-000000-0000";
    let brut = concat!(
        r#"{"v":1,"ts":"2099-01-01T00:00:00+01:00","kind":"session_start","agent":"a","modele":"m"}"#, "\n",
        "{corps interrompu\n",
        r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut","tour":1}"#, "\n",
        r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":4,"ttft_ms":0,"budget":16384}"#, "\n",
    );
    let lignes = lire_lignes(brut);
    assert_eq!(lignes.len(), 3, "le garbage est écarté isolément");
    let resume = resume_session(id, &lignes);
    assert_eq!(resume.close, Cloture::NonCloturee);
    assert_eq!(resume.nb_messages, 1);
    assert_eq!(resume.tokens, 4);
}
