//! E08 S2 (AD-19) — pont moteur↔UI extrait de `main.rs` : la glu devient la frontière testée.
//! E09 S2 — généralisation à N sessions : la glu route par clé d'événement (`maj_vivantes`,
//! `predicat_rescan`) et le chat porte SA clé (`chat.session_cle` — V8 généralisée).
//!
//! Deux responsabilités, toutes pures ou à canaux injectables (rétro E06 : VF-1/VF-2 —
//! « supprimer/inverser un bras ne casse aucune suite ») :
//!
//! 1. [`traduire_gestes_chat`] — gestes chat → bulle utilisateur + commandes moteur
//!    (« Envoyer » pousse la bulle exactement une fois ; « Réessayer » zéro bulle ;
//!    « Annuler » passe le chat en [`chat::Phase::ArretEnCours`]). Chat fermé (`None`) :
//!    ZÉRO commande — sans panneau il n'y a pas de clé (E09-REQ-12, Design Notes du plan).
//! 2. [`pomper_evenements`] — pompage ORDONNÉ des événements moteur : règle d'or
//!    [`chat::appliquer`] (filtrée par `etat.session_cle`) + vivacité à N ([`rail::maj_vivantes`,
//!    INV-2] par clé d'événement) + flag rescan ([`rail::predicat_rescan`], AI-6 fondu —
//!    annulation et erreur relues ; retrait d'une clé → rescan imposé, E5/Q1a par clé).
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

/// Traduction des gestes chat en bulle utilisateur + commandes moteur (E08-REQ-25, AD-19 →
/// E09-REQ-12 : V8 généralisée — TOUTES les commandes portent LA clé du panneau
/// (`chat.session_cle`), jamais [`chat::SESSION_CLE`] figé : le geste et le bandeau appartiennent
/// à la session qui les regarde).
///
/// Parité avec le dispatch E06 que ce module remplace, SUR TOUTES les clés :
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
/// Chat fermé (`None`) : ZÉRO commande (E09 — change la parité E08 S2 testée
/// `chat_ferme_commande_emise_quand_meme`, voir Design Notes du plan) : sans panneau il n'y a
/// pas de clé — émettre sur `SESSION_CLE` agirait sur une session que personne ne regarde
/// (contre REQ-12 « ni y agir »). Inatteignable en production (les gestes chat naissent de la
/// peinture du panneau) ; idiome « jamais d'exécution fantôme » déjà posé
/// (`decision_sans_bandeau_zero_commande`). Gardé par `chat_ferme_zero_commande`.
pub fn traduire_gestes_chat(
    gestes: &rail::GestesPile,
    chat: &mut Option<chat::EtatChat>,
    portee: &mut impl PorteeCommandes,
) {
    // Pas de panneau = pas de clé = ZÉRO commande (E09-REQ-12).
    let Some(etat) = chat.as_mut() else { return };
    // Ordre des gestes conservé tel quel du dispatch E06 (envoyer → annuler → réessayer).
    if let Some(texte) = &gestes.envoyer {
        // Bulle poussée exactement une fois — présence d'écran que le moteur ne renvoie jamais
        // (AGG-7 : gardé par `envoyer_pousse_une_bulle_moi_puis_commande`, qui garde le CONTENU
        // des effets ; l'entrelacement bulle→commande n'est pas observable depuis un port —
        // revue quick S2, finding 3). « Réessayer » n'entre JAMAIS ici : geste distinct
        // (`texte: None` côté moteur).
        etat.bulles.push(chat::Bulle { moi: true, texte: texte.clone(), note: None, note_resume: false, images: gestes.envoyer_images.clone(), images_perdues: 0 });
        portee.emettre(EngineCommand::Envoyer {
            session: etat.session_cle.clone(),
            texte: Some(texte.clone()),
            parts: gestes.envoyer_parts.clone(),
        });
    }
    if gestes.annuler {
        // « Arrêt en cours… » jusqu'à l'acquit `TourAnnule` — la phase ne revert jamais en
        // Streaming avant l'acquit (règle E06, côté consommation). Gardé par
        // `annuler_passe_arret_en_cours_puis_commande`.
        etat.phase = chat::Phase::ArretEnCours;
        portee.emettre(EngineCommand::Annuler { session: etat.session_cle.clone() });
    }
    if gestes.reessayer {
        // `texte: None` = MÊME tour, `tentative`+1 (AD-3) : AUCUNE bulle poussée — le message
        // utilisateur n'est jamais dupliqué au ledger ni à l'écran. Gardé par
        // `reessayer_aucune_bulle_puis_envoyer_none`.
        portee.emettre(EngineCommand::Envoyer { session: etat.session_cle.clone(), texte: None, parts: Vec::new() });
    }
    // E08 S4 (AD-13/V8) — décisions du bandeau d'approbation : `RepondreApprobation` avec
    // l'id ÉMIS par le moteur (jamais fabriqué ici — INV-2) et LA clé du panneau (V8
    // généralisée : le bandeau appartient à la session qui l'a émis), retrait IMMÉDIAT du
    // bandeau (la décision est faite, le geste est confirmé) et ligne FAINT nommée au refus.
    // Pas de bandeau pendu = ZÉRO commande (le geste n'a plus d'objet — jamais d'exécution
    // fantôme). Gardé par `approbation_decide_commande_id_recu` et
    // `decision_sans_bandeau_zero_commande`.
    if gestes.approuver || gestes.refuser {
        if let Some(approb) = etat.approbation.as_ref() {
            let decision = gestes.approuver;
            portee.emettre(EngineCommand::RepondreApprobation {
                session: etat.session_cle.clone(),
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

/// État que le pompage mute — tous ces champs appartiennent au shell (`BmaStudioApp`).
pub struct EtatPompage<'a> {
    /// Panneau chat ouvert ou non (l'application des événements exige un chat ouvert — et le
    /// filtre par clé de panneau vit dans `chat::appliquer`, E09-REQ-12).
    pub chat: Option<&'a mut chat::EtatChat>,
    /// Les N sessions vivantes à preuve (E09-REQ-07 — INV-2 : seul un événement moteur les
    /// installe ou les retire, jamais l'UI ; `rail::maj_vivantes` par clé d'événement).
    pub vivantes: &'a mut Vec<rail::SessionVivante>,
    /// Flag rescan du panneau Sessions (levé par `rail::predicat_rescan`, par le retrait d'une
    /// clé dans `maj_vivantes`, et par le bras Tuer).
    pub a_rescanner: &'a mut bool,
    /// E12 S2 — état Réglages (onglet « Serveurs MCP ») : les événements MCP poussés
    /// (`ServeurMcpEtat`/`ServeurMcpOutils`) y sont consommés par la fonction PURE
    /// [`super::reglages::appliquer_evt_mcp`] (zéro polling, ordre de la file préservé).
    pub mcp: Option<&'a mut super::reglages::EtatReglages>,
}

/// Pompage ORDONNÉ des événements moteur (E06 + AI-6 fondu, AD-19 — généralisé E09) : chaque
/// événement est appliqué dans l'ordre de la file (le thread de réveil préserve l'ordre moteur) :
/// 1. règle d'or : [`chat::appliquer`] — aucune branche n'efface une bulle, et chaque branche ne
///    consomme QUE les événements de LA clé du panneau (sémantique pure gardée par sa propre
///    suite ; le pont garde LE CALL SITE réel — `pompage_regle_or_delta_appends_sans_effacer`,
///    REQ-12 gardé par `pompage_aucun_evenement_croise_au_panneau`) ;
/// 2. vivacité à N : [`rail::maj_vivantes`] — E09-REQ-07/08, INV-2 : `SessionCreee` toute clé
///    installe le handle ; une snapshot `Vivacite` qui ne porte plus une clé RETIRE son entrée
///    (jamais de décrément optimiste) — le retrait impose le rescan (E5/Q1a par clé) ;
/// 3. flag rescan : [`rail::predicat_rescan`] — `TourFini`/`SessionCreee` existants +
///    `TourAnnule`/`TourErreur` fondu AI-6 (`pompage_tour_annule_ou_erreur_leve_rescan`).
pub fn pomper_evenements(etat: &mut EtatPompage, evenements: &[EngineEvent]) {
    for evenement in evenements {
        if let Some(etat_chat) = etat.chat.as_mut() {
            chat::appliquer(etat_chat, evenement);
        }
        // E06-REQ-03 (S2) → E09-REQ-07/08 — routage vers l'état Sessions MÊME SANS chat ouvert
        // (INV-2 : la vivacité n'est connue que par les événements moteur, l'UI ne devine jamais,
        // et ne décrémente jamais sans preuve). `maj_vivantes` retourne true au relâchement
        // d'une clé → son ledger porte désormais `session_end{raison:"user"}` (+ acquit du
        // partiel) : relire le panneau pour que la ligne reflète cet état honnête (E5/Q1a).
        if rail::maj_vivantes(etat.vivantes, evenement) {
            *etat.a_rescanner = true;
        }
        // AI-6 fondu (rétro E06 VF-9) : `TourAnnule`/`TourErreur` rejoignent `TourFini` et
        // `SessionCreee` (toute clé, E09-REQ-10) — les comptes du panneau ne restent jamais
        // périmés après annulation ou erreur (le partiel et la ligne d'erreur écrits au ledger
        // sont relus au rescan).
        if rail::predicat_rescan(evenement) {
            *etat.a_rescanner = true;
        }
        // E12 S2 — bras MCP : événements poussés consommés par la sémantique PURE testée
        // (`reglages::appliquer_evt_mcp`) — verdicts/états des cartes, cache d'inventaire, coches
        // au geste d'ajout ; ordre de la file préservé (inventaire avant verdict terminal).
        if let Some(etat_reglages) = etat.mcp.as_deref_mut() {
            super::reglages::appliquer_evt_mcp(etat_reglages, evenement);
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
        Some(chat::EtatChat::nouveau("agent-x", "Agent X", "rôle", true, chat::SESSION_CLE))
    }

    /// Chat lié à UNE AUTRE clé (ligne reprise — E09-REQ-11/12) : les commandes doivent porter
    /// SA clé, jamais [`chat::SESSION_CLE`] figé (mutation AD-19 M4).
    fn chat_ouvert_sur_cle(cle: &str) -> Option<chat::EtatChat> {
        Some(chat::EtatChat::nouveau("agent-x", "Agent X", "rôle", true, cle))
    }

    fn gestes(envoyer: Option<String>, annuler: bool, reessayer: bool) -> rail::GestesPile {
        rail::GestesPile { envoyer, annuler, reessayer, ..Default::default() }
    }

    /// E08-REQ-25 — « Envoyer » : bulle utilisateur poussée EXACTEMENT UNE FOIS (présence
    /// d'écran — le moteur ne la renvoie jamais) PUIS commande `Envoyer{Some}` ; une frame sans
    /// geste n'ajoute rien. E09 : la commande porte LA clé du panneau.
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
            EngineCommand::Envoyer { session, texte, .. } => {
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
        chat.as_mut().unwrap().bulles.push(chat::Bulle { moi: true, texte: "salut".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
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

    /// E09-REQ-12 (Design Notes du plan) — chat fermé : ZÉRO commande. Change la parité E08 S2
    /// (`chat_ferme_commande_emise_quand_meme`) : sans panneau il n'y a pas de clé, et émettre
    /// sur `SESSION_CLE` agirait sur une session que personne ne regarde. Inatteignable en
    /// production (les gestes naissent de la peinture du panneau) — garde de l'idiome « jamais
    /// d'exécution fantôme ».
    #[test]
    fn chat_ferme_zero_commande() {
        let mut chat = None;
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(Some("salut".into()), true, true), &mut chat, &mut portee);
        assert!(chat.is_none());
        assert!(portee.envoyees.is_empty(), "chat fermé → ZÉRO commande (REQ-12)");
    }

    /// E09-REQ-12 — commandes à LA clé du panneau : un chat lié à la clé d'une ligne reprise
    /// n'émet QUE sur cette clé (les trois gestes + l'approbation), jamais `SESSION_CLE`.
    #[test]
    fn commandes_a_la_cle_du_panneau() {
        let cle = "20261222-090000-b0b0";
        let mut chat = chat_ouvert_sur_cle(cle);
        chat.as_mut().unwrap().approbation = Some(chat::DonneesApprobation {
            id: "appr_b".to_owned(),
            nom: "write_artifact".to_owned(),
            cible: "_bmad-output/a.md".to_owned(),
            resume: "écrase la note".to_owned(),
            complet: true,
        });
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(Some("salut".into()), false, false), &mut chat, &mut portee);
        traduire_gestes_chat(&gestes(None, false, true), &mut chat, &mut portee);
        traduire_gestes_chat(&rail::GestesPile { approuver: true, ..Default::default() }, &mut chat, &mut portee);
        assert_eq!(portee.envoyees.len(), 3);
        match &portee.envoyees[0] {
            EngineCommand::Envoyer { session, texte, .. } => {
                assert_eq!(session, cle, "Envoyer sur LA clé du panneau");
                assert_eq!(texte.as_deref(), Some("salut"));
            }
            autre => panic!("commande attendue Envoyer, reçu : {autre:?}"),
        }
        match &portee.envoyees[1] {
            EngineCommand::Envoyer { session, texte, .. } => {
                assert_eq!(session, cle);
                assert!(texte.is_none());
            }
            autre => panic!("commande attendue Envoyer, reçu : {autre:?}"),
        }
        match &portee.envoyees[2] {
            EngineCommand::RepondreApprobation { session, approbation, decision } => {
                assert_eq!(session, cle, "le bandeau appartient à la session qui l'a émis (V8)");
                assert_eq!(approbation, "appr_b");
                assert!(*decision);
            }
            autre => panic!("commande attendue RepondreApprobation, reçu : {autre:?}"),
        }
        // Annuler également à sa clé.
        let mut portee = PorteeTest::default();
        traduire_gestes_chat(&gestes(None, true, false), &mut chat, &mut portee);
        match &portee.envoyees[0] {
            EngineCommand::Annuler { session } => assert_eq!(session, cle),
            autre => panic!("commande attendue Annuler, reçu : {autre:?}"),
        }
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
    /// fantôme) ; chat fermé = ZÉRO commande aussi (E09-REQ-12).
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
        vivantes: &'a mut Vec<rail::SessionVivante>,
        a_rescanner: &'a mut bool,
    ) -> EtatPompage<'a> {
        EtatPompage { chat, vivantes, a_rescanner, mcp: None }
    }

    /// E12 S2 au call site réel du pompage : les événements MCP alimentent l'état Réglages
    /// (verdicts + cache + coches au geste d'ajout), dans l'ordre de la file — la règle d'or chat
    /// et la vivacité restent intactes à côté (mêmes événements, bras indépendants).
    #[test]
    fn pompage_bras_mcp_verdicts_cache_et_garde_retrait() {
        use bmad_core::mcp::{OutilDecouvert, ServeurMcpMiroir};
        use bmad_engine::mcp::EtatServeurMcp;

        let mut reglages = super::super::reglages::EtatReglages::default();
        reglages.serveurs.push(ServeurMcpMiroir {
            nom: "srv".to_owned(),
            commande: "c".to_owned(),
            outils_coches: Vec::new(),
            outils_decouverts: Vec::new(),
        });
        reglages.mcp_ajouts_en_cours.push("srv".to_owned());
        let mut chat = chat_ouvert();
        let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
        let mut rescan = false;

        // Drain réel : inventaire PUIS verdict terminal (ordre que le moteur pousse).
        pomper_evenements(
            &mut EtatPompage { chat: chat.as_mut(), vivantes: &mut vivantes, a_rescanner: &mut rescan, mcp: Some(&mut reglages) },
            &[
                EngineEvent::ServeurMcpOutils {
                    serveur: "srv".to_owned(),
                    outils: vec![OutilDecouvert { nom: "lire".to_owned(), description: String::new(), schema: serde_json::json!({}) }],
                },
                EngineEvent::ServeurMcpEtat { serveur: "srv".to_owned(), etat: EtatServeurMcp::Connecte { outils: 1 } },
                // Serveur absent de la config → ignoré (retrait gagne).
                EngineEvent::ServeurMcpEtat { serveur: "inconnu".to_owned(), etat: EtatServeurMcp::SondeEnCours },
            ],
        );
        assert_eq!(reglages.serveurs[0].outils_coches, vec!["lire"], "coche-tout au geste d'ajout");
        assert_eq!(reglages.mcp_verdicts["srv"], bmad_engine::mcp::VerdictSonde::Connecte { outils: 1 });
        assert!(!reglages.mcp_etats.contains_key("inconnu"), "garde retrait : poussée ignorée");
        // La règle d'or chat n'est pas affectée par les événements MCP (bras indépendants).
        assert!(chat.as_ref().unwrap().bulles.is_empty());
        assert!(!rescan);
    }

    /// Règle d'or au CALL SITE réel du pompage : `Delta` append à la bulle assistant et ne fait
    /// jamais disparaître le texte (la sémantique pure vit dans `chat::appliquer` — ici on garde
    /// que le pont appelle bien cette sémantique, dans l'ordre de la file).
    #[test]
    fn pompage_regle_or_delta_appends_sans_effacer() {
        let mut chat = chat_ouvert();
        let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[
                EngineEvent::Delta { session: chat::SESSION_CLE.to_owned(), texte: "bon".into() },
                EngineEvent::Delta { session: chat::SESSION_CLE.to_owned(), texte: "jour".into() },
            ],
        );
        assert_eq!(chat.as_ref().unwrap().bulles.len(), 1);
        assert_eq!(chat.as_ref().unwrap().bulles[0].texte, "bonjour");
        assert_eq!(chat.as_ref().unwrap().phase, chat::Phase::Streaming);
    }

    /// E09-REQ-07 au call site réel : deux clés injectées par `SessionCreee` → les DEUX suivies,
    /// aucune clé pilote dans l'état ; l'annulation de l'une n'éteint QUE la sienne (retrait sur
    /// preuve `Vivacite`, rescan levé), l'autre reste allumée.
    #[test]
    fn pompage_deux_cles_vivantes_annulation_n_exteint_que_le_sien() {
        let cle_a = chat::SESSION_CLE.to_owned();
        let cle_b = "20261223-090000-b0b0".to_owned();
        let mut chat = chat_ouvert();
        let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[
                EngineEvent::SessionCreee { session: cle_a.clone(), id: "20261221-100000-10f7".into(), agent: "a".into() },
                EngineEvent::SessionCreee { session: cle_b.clone(), id: cle_b.clone(), agent: "a".into() },
            ],
        );
        assert_eq!(vivantes.len(), 2, "deux clés vivantes suivies (REQ-07)");
        // Annulation de A puis snapshot qui ne porte plus QUE B : A s'éteint SUR PREUVE (retrait
        // → rescan imposé) ; B reste allumée, badge = 1 (REQ-08/09 — jamais de décrément avant preuve).
        rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[
                EngineEvent::TourAnnule { session: cle_a.clone(), partiel: String::new() },
                EngineEvent::Vivacite { sessions: vec![cle_b.clone()] },
            ],
        );
        assert_eq!(
            vivantes,
            vec![rail::SessionVivante { cle: cle_b.clone(), id: cle_b.clone() }],
            "A s'éteint sur preuve (retrait de clé), B reste allumée"
        );
        assert!(rescan, "le retrait impose la relecture du panneau (E5/Q1a par clé)");
    }

    /// INV-2 au call site réel : `SessionCreee` installe le handle à SA clé ; une snapshot
    /// `Vivacite` qui ne porte plus la clé retire l'entrée ET lève le rescan (E5/Q1a) ; une
    /// snapshot qui la porte encore la conserve ; une snapshot ne réinstalle JAMAIS un handle
    /// retiré (la preuve seule ajoute).
    #[test]
    fn pompage_vivacite_sans_cle_tue_et_rescanne() {
        let mut chat = chat_ouvert();
        let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[EngineEvent::SessionCreee {
                session: chat::SESSION_CLE.to_owned(),
                id: "20261222-1".into(),
                agent: "a".into(),
            }],
        );
        assert_eq!(vivantes, vec![rail::SessionVivante { cle: chat::SESSION_CLE.to_owned(), id: "20261222-1".into() }]);
        // Le `SessionCreee` précédent a levé le flag rescan par lui-même ; on l'efface pour que
        // la suite ne garde QUE l'effet du retrait (mutation AD-19 : sans ce reset, retirer le
        // flag du bras retrait ne rendait aucune suite rouge).
        rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[EngineEvent::Vivacite { sessions: vec!["autre".into()] }],
        );
        assert!(vivantes.is_empty());
        assert!(rescan, "un handle relâché impose de relire le panneau (E5/Q1a)");
        rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[EngineEvent::Vivacite { sessions: vec![chat::SESSION_CLE.to_owned()] }],
        );
        assert!(vivantes.is_empty(), "une snapshot portant la clé ne réinstalle JAMAIS un handle");
        assert!(!rescan, "conserver n'est pas un retrait — aucun rescan imposé");
    }

    /// E09-REQ-12 au call site réel : les événements d'UNE AUTRE clé (Delta/TourDemarre/
    /// ApprobationRequise de B) n'ont AUCUN effet sur le panneau de A (bulles, phase, bandeau) ;
    /// les siens de A s'appliquent — test négatif du filtre par clé.
    #[test]
    fn pompage_aucun_evenement_croise_au_panneau() {
        let cle_a = chat::SESSION_CLE.to_owned();
        let cle_b = "20261223-090000-b0b0".to_owned();
        let mut chat = chat_ouvert();
        let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
        let mut rescan = false;
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[
                EngineEvent::Delta { session: cle_b.clone(), texte: "bruit de B".into() },
                EngineEvent::TourDemarre { session: cle_b.clone(), tour: 1 },
                EngineEvent::ApprobationRequise {
                    session: cle_b.clone(),
                    tour: 1,
                    appel: 1,
                    approbation: "appr_b".into(),
                    nom: "write_artifact".into(),
                    cible: "c".into(),
                    resume: "r".into(),
                },
            ],
        );
        let etat = chat.as_ref().unwrap();
        assert!(etat.bulles.is_empty(), "un Delta de B ne touche pas le panneau de A");
        assert_eq!(etat.phase, chat::Phase::Repos, "TourDemarre de B : phase intacte");
        assert!(etat.approbation.is_none(), "le bandeau de B appartient à SA session (V8)");
        // Les événements de LA clé de A, eux, s'appliquent.
        pomper_evenements(
            &mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan),
            &[EngineEvent::Delta { session: cle_a, texte: "bonjour".into() }],
        );
        assert_eq!(chat.as_ref().unwrap().bulles.len(), 1);
        assert_eq!(chat.as_ref().unwrap().bulles[0].texte, "bonjour");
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
            let mut vivantes: Vec<rail::SessionVivante> = Vec::new();
            let mut rescan = false;
            pomper_evenements(&mut etat_pompage(chat.as_mut(), &mut vivantes, &mut rescan), &[evenement]);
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
