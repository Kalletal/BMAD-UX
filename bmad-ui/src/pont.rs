//! E08 S2 (AD-19) — pont moteur↔UI extrait de `main.rs` : la glu devient la frontière testée.
//!
//! Deux responsabilités, toutes pures ou à canaux injectables (rétro E06 : VF-1/VF-2 —
//! « supprimer/inverser un bras ne casse aucune suite ») :
//!
//! 1. [`traduire_gestes_chat`] — gestes chat → bulle utilisateur + commandes moteur
//!    (« Envoyer » pousse la bulle exactement une fois ; « Réessayer » zéro bulle ;
//!    « Annuler » passe le chat en [`chat::Phase::ArretEnCours`]).
//! 2. [`pomper_evenements`] — pompage ORDONNÉ des événements moteur : règle d'or
//!    [`chat::appliquer`] + mapping vivacité ([`rail::mapping_evenement_vivante`, INV-2])
//!    + flag rescan ([`rail::predicat_rescan`], AI-6 fondu — annulation et erreur relues).
//!
//! Chaque commentaire de garantie cite le test qui le garde (AGG-7).

use bmad_engine::{EngineCommand, EngineEvent};

use super::{chat, rail};

/// Port de commandes moteur — canal injectable (AD-19) : la production relaie vers le moteur,
/// les tests collectent. [`PorteeCommandes::emettre`] ne peut pas échouer contractuellement :
/// la mort du moteur (sender mort) est tolérée silencieusement — parité stricte du
/// `let _ = send` du dispatch E06 ; gardé par `portee_moteur_sender_mort_ne_panic_pas`.
pub trait PorteeCommandes {
    fn emettre(&mut self, commande: EngineCommand);
}

/// Port de production : relaie vers le canal std du moteur (`Moteur.commandes`).
pub struct PorteeMoteur<'a>(pub &'a mut std::sync::mpsc::Sender<EngineCommand>);

impl PorteeCommandes for PorteeMoteur<'_> {
    fn emettre(&mut self, commande: EngineCommand) {
        // Moteur mort = sender mort : toléré silencieusement (contrat E06 inchangé — le shell
        // ne survit pas à un moteur mort, mais rien ici ne doit paniquer). Gardé par
        // `portee_moteur_sender_mort_ne_panic_pas` (AGG-7).
        let _ = self.0.send(commande);
    }
}

/// Traduction des gestes chat en bulle utilisateur + commandes moteur (E08-REQ-25, AD-19).
///
/// Parité EXACTE avec le dispatch E06 que ce module remplace :
/// - « Envoyer » (`Some(texte)`) : la bulle utilisateur est une PRÉSENCE d'écran — le moteur ne
///   la renvoie jamais — poussée au geste, EXACTEMENT UNE FOIS (gardé par
///   `envoyer_pousse_une_bulle_moi_puis_commande`), puis `Envoyer{Some}`. L'ordre bulle→commande
///   lui-même n'est PAS observable depuis un port injecté (mpsc ne réentre jamais dans l'UI) :
///   le test garde le CONTENU des deux effets, pas leur entrelacement (revue quick S2, finding 3) ;
/// - « Réessayer » : ZÉRO bulle poussée (`texte: None` = même tour, AD-3 — gardé par
///   `reessayer_aucune_bulle_puis_envoyer_none`) ;
/// - « Annuler » : chat en `Phase::ArretEnCours` jusqu'à l'acquit (gardé par
///   `annuler_passe_arret_en_cours_puis_commande`) + `Annuler`.
///
/// Chat fermé (`None`) : aucune bulle ni phase mutée (rien à muter), commande émise quand même —
/// parité stricte avec le dispatch E06 (gardé par `chat_ferme_commande_emise_quand_meme`).
pub fn traduire_gestes_chat(
    gestes: &rail::GestesPile,
    chat: &mut Option<chat::EtatChat>,
    portee: &mut impl PorteeCommandes,
) {
    // Ordre des gestes conservé tel quel du dispatch E06 (envoyer → annuler → réessayer).
    if let Some(texte) = &gestes.envoyer {
        // Bulle poussée exactement une fois — présence d'écran que le moteur ne renvoie jamais
        // (AGG-7 : gardé par `envoyer_pousse_une_bulle_moi_puis_commande`, qui garde le CONTENU
        // des effets ; l'entrelacement bulle→commande n'est pas observable depuis un port —
        // revue quick S2, finding 3). « Réessayer » n'entre JAMAIS ici : geste distinct
        // (`texte: None` côté moteur).
        if let Some(etat) = chat.as_mut() {
            etat.bulles.push(chat::Bulle { moi: true, texte: texte.clone(), note: None });
        }
        portee.emettre(EngineCommand::Envoyer {
            session: chat::SESSION_CLE.to_owned(),
            texte: Some(texte.clone()),
        });
    }
    if gestes.annuler {
        // « Arrêt en cours… » jusqu'à l'acquit `TourAnnule` — la phase ne revert jamais en
        // Streaming avant l'acquit (règle E06, côté consommation). Gardé par
        // `annuler_passe_arret_en_cours_puis_commande`.
        if let Some(etat) = chat.as_mut() {
            etat.phase = chat::Phase::ArretEnCours;
        }
        portee.emettre(EngineCommand::Annuler { session: chat::SESSION_CLE.to_owned() });
    }
    if gestes.reessayer {
        // `texte: None` = MÊME tour, `tentative`+1 (AD-3) : AUCUNE bulle poussée — le message
        // utilisateur n'est jamais dupliqué au ledger ni à l'écran. Gardé par
        // `reessayer_aucune_bulle_puis_envoyer_none`.
        portee.emettre(EngineCommand::Envoyer { session: chat::SESSION_CLE.to_owned(), texte: None });
    }
    // E08 S4 (AD-13/V8) — décisions du bandeau d'approbation : `RepondreApprobation` avec
    // l'id ÉMIS par le moteur (jamais fabriqué ici — INV-2), retrait IMMÉDIAT du bandeau (la
    // décision est faite, le geste est confirmé) et ligne FAINT nommée au refus. Pas de bandeau
    // pendu = ZÉRO commande (le geste n'a plus d'objet — jamais d'exécution fantôme). Gardé par
    // `approbation_decide_commande_id_recu` et `decision_sans_bandeau_zero_commande`.
    if gestes.approuver || gestes.refuser {
        if let Some(etat) = chat.as_mut() {
            if let Some(approb) = etat.approbation.as_ref() {
                let decision = gestes.approuver;
                portee.emettre(EngineCommand::RepondreApprobation {
                    session: chat::SESSION_CLE.to_owned(),
                    approbation: approb.id.clone(),
                    decision,
                });
                etat.approbation = None; // retrait immédiat — la vie du bandeau est l'attente.
                if !decision {
                    // Refus : ligne FAINT nommée dans le fil (figée, VERBATIM) — jamais rouge ;
                    // les détails (nom, cible) vivent au ledger et dans le message du modèle.
                    etat.ligne_refus = Some(chat::W_REFUS_TRANSMIS.to_owned());
                }
            }
        }
    }
}

/// État que le pompage mute — tous ces champs appartiennent au shell (`BmaStudioApp`).
pub struct EtatPompage<'a> {
    /// Panneau chat ouvert ou non (l'application des événements exige un chat ouvert).
    pub chat: Option<&'a mut chat::EtatChat>,
    /// Handle moteur vivant (INV-2 — seul un événement moteur le fait basculer, jamais l'UI).
    pub vivante: &'a mut Option<String>,
    /// Flag rescan du panneau Sessions (levé par `rail::predicat_rescan` et par le bras Tuer).
    pub a_rescanner: &'a mut bool,
}

/// Pompage ORDONNÉ des événements moteur (E06 + AI-6 fondu, AD-19) : chaque événement est
/// appliqué dans l'ordre de la file (le thread de réveil préserve l'ordre moteur) :
/// 1. règle d'or : [`chat::appliquer`] — aucune branche n'efface une bulle (sémantique pure,
///    gardée par sa propre suite ; le pont garde LE CALL SITE réel —
///    `pompage_regle_or_delta_appends_sans_effacer`) ;
/// 2. mapping vivacité : [`rail::mapping_evenement_vivante`] — INV-2, vivacité = handle ouverte,
///    jamais déviée (`pompage_vivacite_sans_cle_tue_et_rescanne`) ;
/// 3. flag rescan : [`rail::predicat_rescan`] — `TourFini`/`SessionCreee` existants +
///    `TourAnnule`/`TourErreur` fondu AI-6 (`pompage_tour_annule_ou_erreur_leve_rescan`).
pub fn pomper_evenements(etat: &mut EtatPompage, evenements: &[EngineEvent]) {
    for evenement in evenements {
        if let Some(etat_chat) = etat.chat.as_mut() {
            chat::appliquer(etat_chat, evenement);
        }
        // E06-REQ-03 (S2) — routage vers l'état Sessions MÊME SANS chat ouvert (INV-2 : la
        // vivacité n'est connue que par les événements moteur, l'UI ne devine jamais).
        match rail::mapping_evenement_vivante(evenement, chat::SESSION_CLE) {
            rail::VivanteApres::Definir(id) => *etat.vivante = Some(id),
            rail::VivanteApres::Tuer => {
                *etat.vivante = None;
                // E5 (Q1a) — un handle vient d'être relâché : son ledger porte désormais
                // `session_end{raison:"user"}` (+ acquit du partiel). Relire le panneau pour
                // que la ligne reflète cet état honnête au lieu du snapshot périmé.
                *etat.a_rescanner = true;
            }
            rail::VivanteApres::Conserver => {}
        }
        // AI-6 fondu (rétro E06 VF-9) : `TourAnnule`/`TourErreur` rejoignent `TourFini` et
        // `SessionCreee` — les comptes du panneau ne restent jamais périmés après annulation
        // ou erreur (le partiel et la ligne d'erreur écrits au ledger sont relus au rescan).
        if rail::predicat_rescan(evenement, chat::SESSION_CLE) {
            *etat.a_rescanner = true;
        }
    }
}

#[cfg(test)]
mod tests_pont {
    use super::*;

    /// Port de test : collecte les commandes au lieu de les émettre (canal injectable, AD-19).
    #[derive(Default)]
    struct PorteeTest {
        envoyees: Vec<EngineCommand>,
    }

    impl PorteeCommandes for PorteeTest {
        fn emettre(&mut self, commande: EngineCommand) {
            self.envoyees.push(commande);
        }
    }

    fn chat_ouvert() -> Option<chat::EtatChat> {
        Some(chat::EtatChat::nouveau("agent-x", "Agent X", "rôle", true))
    }

    fn gestes(envoyer: Option<String>, annuler: bool, reessayer: bool) -> rail::GestesPile {
        rail::GestesPile { envoyer, annuler, reessayer, ..Default::default() }
    }

    /// E08-REQ-25 — « Envoyer » : bulle utilisateur poussée EXACTEMENT UNE FOIS (présence
    /// d'écran — le moteur ne la renvoie jamais) PUIS commande `Envoyer{Some}` ; une frame sans
    /// geste n'ajoute rien.
    #[test]
    fn envoyer_pousse_une_bulle_moi_puis_commande() {
        let mut chat = chat_ouvert();
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(Some("salut".into()), false, false), &mut chat, &mut portee);
        let etat = chat.as_ref().unwrap();
        assert_eq!(etat.bulles.len(), 1, "bulle utilisateur attendue, reçu : {}", etat.bulles.len());
        assert!(etat.bulles[0].moi);
        assert_eq!(etat.bulles[0].texte, "salut");
        assert_eq!(portee.envoyees.len(), 1);
        match &portee.envoyees[0] {
            EngineCommand::Envoyer { session, texte } => {
                assert_eq!(session, chat::SESSION_CLE);
                assert_eq!(texte.as_deref(), Some("salut"));
            }
            autre => panic!("commande attendue Envoyer, reçu : {autre:?}"),
        }
        traduire_gestes_chat(&gestes(None, false, false), &mut chat, &mut portee);
        assert_eq!(chat.as_ref().unwrap().bulles.len(), 1, "aucun geste = aucune bulle");
        assert_eq!(portee.envoyees.len(), 1, "aucun geste = aucune commande");
    }

    /// E08-REQ-25 — « Réessayer » : ZÉRO bulle poussée (même tour, AD-3) + `Envoyer{None}`.
    #[test]
    fn reessayer_aucune_bulle_puis_envoyer_none() {
        let mut chat = chat_ouvert();
        chat.as_mut().unwrap().bulles.push(chat::Bulle { moi: true, texte: "salut".into(), note: None });
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(None, false, true), &mut chat, &mut portee);
        assert_eq!(chat.as_ref().unwrap().bulles.len(), 1, "réessayer ne pousse aucune bulle");
        assert_eq!(portee.envoyees.len(), 1);
        match &portee.envoyees[0] {
            EngineCommand::Envoyer { texte, .. } => {
                assert!(texte.is_none(), "`texte: None` = même tour (AD-3)");
            }
            autre => panic!("commande attendue Envoyer, reçu : {autre:?}"),
        }
    }

    /// E08-REQ-25 — « Annuler » : chat en `Phase::ArretEnCours` jusqu'à l'acquit + `Annuler`.
    #[test]
    fn annuler_passe_arret_en_cours_puis_commande() {
        let mut chat = chat_ouvert();
        chat.as_mut().unwrap().phase = chat::Phase::Streaming;
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(None, true, false), &mut chat, &mut portee);
        assert_eq!(chat.as_ref().unwrap().phase, chat::Phase::ArretEnCours);
        assert_eq!(portee.envoyees.len(), 1);
        assert!(matches!(portee.envoyees[0], EngineCommand::Annuler { .. }));
    }

    /// Parité dispatch E06 — chat fermé : rien à muter (pas de panic), les trois commandes sont
    /// émises quand même, dans l'ordre envoyer → annuler → réessayer.
    #[test]
    fn chat_ferme_commande_emise_quand_meme() {
        let mut chat = None;
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(Some("salut".into()), true, true), &mut chat, &mut portee);
        assert!(chat.is_none());
        assert_eq!(portee.envoyees.len(), 3, "envoyer + annuler + réessayer");
        assert!(matches!(portee.envoyees[0], EngineCommand::Envoyer { .. }));
        assert!(matches!(portee.envoyees[1], EngineCommand::Annuler { .. }));
        assert!(matches!(portee.envoyees[2], EngineCommand::Envoyer { texte: None, .. }));
    }

    // --- E08 S4 : décisions du bandeau d'approbation (AD-13/V8) ---------------------------------------

    fn gestes_decision(approuver: bool, refuser: bool) -> rail::GestesPile {
        rail::GestesPile { approuver, refuser, ..Default::default() }
    }

    fn chat_avec_approbation(id: &str) -> Option<chat::EtatChat> {
        let mut chat = chat_ouvert();
        chat.as_mut().unwrap().approbation = Some(chat::DonneesApprobation {
            id: id.to_owned(),
            nom: "write_artifact".to_owned(),
            cible: "_bmad-output/a.md".to_owned(),
            resume: "écrase la note".to_owned(),
            complet: true,
        });
        chat
    }

    /// AD-13 — « Approuver » : commande EXACTE `RepondreApprobation` avec l'id ÉMIS (jamais
    /// fabriqué), bandeau retiré IMMÉDIATEMENT, aucune ligne de refus.
    #[test]
    fn approbation_decide_commande_id_recu() {
        let mut chat = chat_avec_approbation("appr_1_2");
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes_decision(true, false), &mut chat, &mut portee);
        assert_eq!(portee.envoyees.len(), 1);
        match &portee.envoyees[0] {
            EngineCommand::RepondreApprobation { session, approbation, decision } => {
                assert_eq!(session, chat::SESSION_CLE);
                assert_eq!(approbation, "appr_1_2", "l'id émis par `ApprobationRequise` rejoué tel quel");
                assert!(*decision);
            }
            autre => panic!("commande attendue RepondreApprobation, reçu : {autre:?}"),
        }
        let etat = chat.as_ref().unwrap();
        assert!(etat.approbation.is_none(), "bandeau retiré immédiatement");
        assert!(etat.ligne_refus.is_none(), "approbation : aucune ligne de refus");
    }

    /// AD-13 — « Refuser » : commande `decision: false`, bandeau retiré, ligne FAINT nommée
    /// (figée, VERBATIM — jamais rouge).
    #[test]
    fn refus_decision_fausse_ligne_fige() {
        let mut chat = chat_avec_approbation("appr_1_2");
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes_decision(false, true), &mut chat, &mut portee);
        match &portee.envoyees[0] {
            EngineCommand::RepondreApprobation { approbation, decision, .. } => {
                assert_eq!(approbation, "appr_1_2");
                assert!(!*decision);
            }
            autre => panic!("commande attendue RepondreApprobation, reçu : {autre:?}"),
        }
        let etat = chat.as_ref().unwrap();
        assert!(etat.approbation.is_none());
        assert_eq!(etat.ligne_refus.as_deref(), Some(chat::W_REFUS_TRANSMIS));
    }

    /// Pas de bandeau pendu = ZÉRO commande (le geste n'a plus d'objet — jamais d'exécution
    /// fantôme) ; chat fermé = rien à muter, pas de panic.
    #[test]
    fn decision_sans_bandeau_zero_commande() {
        let mut chat = chat_ouvert();
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes_decision(true, false), &mut chat, &mut portee);
        assert!(portee.envoyees.is_empty(), "aucun bandeau → aucune commande");
        let mut chat_ferme = None;
        traduire_gestes_chat(&gestes_decision(false, true), &mut chat_ferme, &mut portee);
        assert!(chat_ferme.is_none());
        assert!(portee.envoyees.is_empty(), "chat fermé → toujours aucune commande");
    }

    // --- pompage (E06 + AI-6 au call site réel du pont) -----------------------------------------

    fn etat_pompage<'a>(
        chat: Option<&'a mut chat::EtatChat>,
        vivante: &'a mut Option<String>,
        a_rescanner: &'a mut bool,
    ) -> EtatPompage<'a> {
        EtatPompage { chat, vivante, a_rescanner }
    }

    /// Règle d'or au CALL SITE réel du pompage : `Delta` append à la bulle assistant et ne fait
    /// jamais disparaître le texte (la sémantique pure vit dans `chat::appliquer` — ici on garde
    /// que le pont appelle bien cette sémantique, dans l'ordre de la file).
    #[test]
    fn pompage_regle_or_delta_appends_sans_effacer() {
        let mut chat = chat_ouvert();
        let mut vivante = None;
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivante, &mut rescan),
            &[
                EngineEvent::Delta { session: chat::SESSION_CLE.to_owned(), texte: "bon".into() },
                EngineEvent::Delta { session: chat::SESSION_CLE.to_owned(), texte: "jour".into() },
            ],
        );
        assert_eq!(chat.as_ref().unwrap().bulles.len(), 1);
        assert_eq!(chat.as_ref().unwrap().bulles[0].texte, "bonjour");
        assert_eq!(chat.as_ref().unwrap().phase, chat::Phase::Streaming);
    }

    /// INV-2 au call site réel : `SessionCreee` pilote installe le handle ; une snapshot
    /// `Vivacite` qui ne porte plus la clé tue le handle ET lève le rescan (E5/Q1a) ; une snapshot
    /// qui la porte encore le conserve.
    #[test]
    fn pompage_vivacite_sans_cle_tue_et_rescanne() {
        let mut chat = chat_ouvert();
        let mut vivante = None;
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivante, &mut rescan),
            &[EngineEvent::SessionCreee {
                session: chat::SESSION_CLE.to_owned(),
                id: "20261222-1".into(),
                agent: "a".into(),
            }],
        );
        assert_eq!(vivante.as_deref(), Some("20261222-1"));
        // Le `SessionCreee` précédent a levé le flag rescan par lui-même ; on l'efface pour que
        // la suite ne garde QUE l'effet du bras Tuer (mutation M6 de la revue quick S2 : sans ce
        // reset, retirer le flag du bras Tuer ne rendait aucune suite rouge).
        rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivante, &mut rescan),
            &[EngineEvent::Vivacite { sessions: vec!["autre".into()] }],
        );
        assert!(vivante.is_none());
        assert!(rescan, "un handle relâché impose de relire le panneau (E5/Q1a)");
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivante, &mut rescan),
            &[EngineEvent::Vivacite { sessions: vec![chat::SESSION_CLE.to_owned()] }],
        );
        assert!(vivante.is_none(), "une snapshot portant la clé ne réinstalle JAMAIS un handle");
    }

    /// AI-6 fondu au call site réel : `TourAnnule` et `TourErreur` lèvent le flag rescan — les
    /// comptes du panneau ne restent jamais périmés après annulation ou erreur.
    #[test]
    fn pompage_tour_annule_ou_erreur_leve_rescan() {
        let cas = [
            EngineEvent::TourAnnule { session: chat::SESSION_CLE.to_owned(), partiel: String::new() },
            EngineEvent::TourErreur {
                session: chat::SESSION_CLE.to_owned(),
                tour: 1,
                cause: bmad_engine::CauseEchec::Timeout,
            },
        ];
        for evenement in cas {
            let mut chat = chat_ouvert();
            let mut vivante = None;
            let mut rescan = false;
            pomper_evenements(&mut etat_pompage(chat.as_mut(), &mut vivante, &mut rescan), &[evenement]);
            assert!(rescan, "rescan attendu après un événement d'annulation/erreur");
        }
    }

    /// AGG-7 — le port de PRODUCTION tolère silencieusement un moteur mort : sender sans
    /// receiver, `emettre` ne panique jamais (la commande est simplement perdue, comme le
    /// `let _ = send` du dispatch E06). Ce test garde le claim du port de production — les
    /// autres tests injectent `PorteeTest`, qui ne peut pas échouer (revue quick S2, finding 1).
    #[test]
    fn portee_moteur_sender_mort_ne_panic_pas() {
        let (mut tx, rx) = std::sync::mpsc::channel::<EngineCommand>();
        drop(rx);
        let mut portee = PorteeMoteur(&mut tx);
        portee.emettre(EngineCommand::Quitter); // aucun panic attendue.
    }
}
