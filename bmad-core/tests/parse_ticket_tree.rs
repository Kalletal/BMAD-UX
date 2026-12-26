//! Tests du parseur d'arbre de tickets — slice E04-REQ-01 : chaque ligne de la matrice I/O du plan,
//! sur fixtures dédiées (`tests/fixtures/ticket-tree-minimal`) + relecture directe prouvée par
//! double load autour d'une édition disque (INV-3) et erreurs typées localisées. Les tests skill
//! existants sont intouchés ; cette suite n'emprunte aucun fichier fixture préexistant.

use bmad_core::ticket_tree::{load_ticket_tree, TicketKind, TicketState, TreeError};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Le mini-arbre fixture du slice, niveau programme complet (`program-mini/`, layout réel :
/// `tickets/tickets.toml` + les dossiers d'initiatives SOUS `tickets/`).
fn chemin_programme() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("ticket-tree-minimal")
        .join("program-mini")
}

/// Le dossier `tickets/` que le loader attend du programme fixture.
fn chemin_fixture() -> PathBuf {
    chemin_programme().join("tickets")
}

/// Copie récursive du programme fixture vers un dossier temporaire unique (std seul, zéro
/// dev-dep) — les cas qui ÉCRIVENT sur disque travaillent sur une copie, jamais la fixture.
fn copier_fixture_vers_temp() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("horloge système").as_nanos();
    let cible = std::env::temp_dir().join(format!("bmad-ticket-tree-test-{}-{nanos}", std::process::id()));
    copier_arbre(&chemin_programme(), &cible);
    cible.join("tickets") // le loader prend le dossier `tickets/` du programme.
}

fn copier_arbre(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("dossier temporaire créable");
    for entree in fs::read_dir(src).expect("fixture lisible") {
        let entree = entree.expect("entrée fixture lisible");
        let dest = dst.join(entree.file_name());
        if entree.file_type().expect("type fixture lisible").is_dir() {
            copier_arbre(&entree.path(), &dest);
        } else {
            fs::copy(entree.path(), &dest).expect("copie fixture");
        }
    }
}

fn remove_tmp(dir: &Path) {
    let _ = fs::remove_dir_all(dir.parent().unwrap_or(dir)); // remonte de `tickets/` au dossier test.
}

/// Chemin d'un fichier dans le dossier `tickets/` d'un epic : `<racine>/<init>/tickets/<epic>/tickets/<fichier>`
/// — exactement le layout du repo que le loader walk. Raccourci des trois cas qui y écrivent.
fn chemin_dans_epic(tickets: &Path, initiative: &str, epic: &str, fichier: &str) -> PathBuf {
    tickets.join(initiative).join("tickets").join(epic).join("tickets").join(fichier)
}

/// Ligne PARSING_FIXTURE_COMPLET — le modèle typé rend l'arbre fixture exactement :
/// ordre des tables respecté, ids/types exacts, titres non-ASCII et dièse littéral intacts.
#[test]
fn parsing_fixture_complet_rend_l_arbre_typed() {
    let arbre = load_ticket_tree(chemin_fixture()).expect("fixture parse");

    // 2 initiatives dans l'ordre du build ; beta n'a pas d'arborescence → epics vides, sans erreur.
    assert_eq!(arbre.initiatives.len(), 2);
    let alpha = &arbre.initiatives[0];
    assert_eq!((alpha.id, alpha.slug.as_str()), (1, "initiative-alpha"));
    assert_eq!(alpha.title, "Initiative alpha — l'àçent et l'apostrophe");
    assert!(arbre.initiatives[1].epics.is_empty(), "folder absent = nœud vide honnête");

    // Epic un : 3 entrées dans l'ordre des tables, types variés.
    assert_eq!(alpha.epics.len(), 2);
    let epic_un = &alpha.epics[0];
    assert_eq!((epic_un.id, epic_un.slug.as_str()), (1, "epic-un"));
    let entrees: Vec<(u32, TicketKind)> = epic_un.entries.iter().map(|e| (e.id, e.kind)).collect();
    assert_eq!(entrees, vec![(1, TicketKind::Story), (2, TicketKind::Spike), (3, TicketKind::Bug)]);

    // Accents, apostrophe et dièse DANS une string : littéraux intacts ; le `#` hors string a
    // été retiré comme commentaire. Covers multiples résolus.
    let story = &epic_un.entries[0];
    assert_eq!(
        story.title,
        "Story avec accents éàc, une apostrophe et un dièse dedans # pas un commentaire"
    );
    assert_eq!(story.covers, vec!["MINI-02".to_owned()]);
    let bug = &epic_un.entries[2];
    assert_eq!(bug.covers, vec!["MINI-01".to_owned(), "MINI-03".to_owned()], "valeur inline `after` sautée proprement à côté");
}

/// Ligne JOIN_PLAN_STATUTS (D2) — états dérivés fidèles à tickets.py : plan `built` → Review,
/// `in-progress` → InProgress, sans plan → Backlog ; le plan orphelin (ticket 99) ne touche personne.
#[test]
fn join_plans_donne_les_etats_deduits() {
    let arbre = load_ticket_tree(chemin_fixture()).expect("fixture parse");
    let alpha = &arbre.initiatives[0];

    let built = &alpha.epics[0].entries[0]; // plan story-avec-accents-plan.md : status built.
    assert_eq!(built.plan_status.as_deref(), Some("built"));
    assert_eq!(built.state, TicketState::Review);

    // E14 : le plan joint porte SON chemin absolu (geste « Voir la story » du dashboard).
    let chemin_plan = chemin_fixture()
        .join("initiative-alpha")
        .join("tickets")
        .join("epic-un")
        .join("tickets")
        .join("story-avec-accents-plan.md");
    assert_eq!(built.plan_chemin.as_deref(), Some(chemin_plan.as_path()));

    let sans_plan = &alpha.epics[0].entries[1];
    assert_eq!(sans_plan.plan_status, None);
    assert_eq!(sans_plan.state, TicketState::Backlog);
    // E14 : un plan orphelin (ticket 99) ne joint personne — son chemin n'apparaît nulle part.
    assert_eq!(sans_plan.plan_chemin, None);

    let bug_sans_plan = &alpha.epics[0].entries[2];
    assert_eq!(bug_sans_plan.state, TicketState::Backlog, "l'orphelin `ticket: 99` (status done) ne doit pas contaminer");

    let en_cours = &alpha.epics[1].entries[0]; // même id d'entrée côté voisin : join péric epic-local.
    assert_eq!(en_cours.plan_status.as_deref(), Some("in-progress"));
    assert_eq!(en_cours.state, TicketState::InProgress);

    let tous_etats: Vec<TicketState> = alpha.epics.iter().flat_map(|e| e.entries.iter()).map(|e| e.state).collect();
    assert!(!tous_etats.contains(&TicketState::Done), "aucun état Done inventé depuis le plan orphelin");

    // E14 : `Epic.description` cite la clé `description` du toml disque ; sans clé ⇒ "".
    assert_eq!(alpha.epics[0].description, "Description du disque pour les cartes du dock (E14)");
    assert_eq!(alpha.epics[1].description, "", "épic sans clé `description` ⇒ chaîne vide honnête");
}

/// Ligne INV-3 — relecture directe : deux loads autour d'une édition sur disque rendent chacun
/// l'état du moment, sans store interne (la fixture épinglée n'est jamais modifiée).
#[test]
fn relecture_directe_depuis_le_disque() {
    let tickets = copier_fixture_vers_temp();

    let avant = load_ticket_tree(&tickets).expect("premier load");
    assert_eq!(avant.initiatives[0].epics[0].entries[1].title, "Spike sans plan — reste Backlog");

    // Édition sur disque entre les deux loads : titre de l'entrée 2 modifié.
    let chemin_edite = chemin_dans_epic(&tickets, "initiative-alpha", "epic-un", "tickets.toml");
    let contenu = fs::read_to_string(&chemin_edite).expect("lecture du tickets.toml copié");
    fs::write(
        &chemin_edite,
        contenu.replace("Spike sans plan — reste Backlog", "Spike retitré sur disque"),
    )
    .expect("écriture de l'édition simulée");

    let apres = load_ticket_tree(&tickets).expect("second load");
    assert_eq!(apres.initiatives[0].epics[0].entries[1].title, "Spike retitré sur disque");
    assert_ne!(avant, apres); // les deux modèles portent chacun l'état du disque de leur instant.

    remove_tmp(&tickets);
}

/// Ligne (E04-REQ-01) — erreurs typées localisées : tickets.toml malformé nomme fichier+ligne ;
/// frontmatter de plan non clôturé = PlanMalforme cheminporté ; racine absente = Io avec chemin.
#[test]
fn erreurs_typesees_localisees() {
    // Racine absente : Io portant le chemin demandé, pas un panic ni un modèle vide silencieux.
    let absent = std::env::temp_dir().join("bmad-ticket-tree-inexistant-racine");
    match load_ticket_tree(&absent) {
        Err(TreeError::Io { path, .. }) => assert!(path.ends_with("tickets.toml"), "chemin porté : {}", path.display()),
        autre => panic!("racine absente attendue en Io typée, reçu : {autre:?}"),
    }

    let tickets = copier_fixture_vers_temp();
    let mut temps_a_nettoyer = vec![tickets.parent().unwrap().to_path_buf()];

    // tickets.toml corrompu : tableau jamais clos → TomlMalforme nommant le fichier fautif.
    let chemin_corrompu = chemin_dans_epic(&tickets, "initiative-alpha", "epic-un", "tickets.toml");
    fs::write(&chemin_corrompu, "[[entry\nid = 1\ntype = \"story\"\n").expect("corruption simulée");
    match load_ticket_tree(&tickets) {
        Err(TreeError::TomlMalforme { fichier, ligne }) => {
            assert_eq!(fichier, chemin_corrompu);
            assert_eq!(ligne, 1, "la ligne fautif est l'en-tête de table mal close");
        }
        autre => panic!("table mal close attendue en TomlMalforme, reçu : {autre:?}"),
    }

    // Plan malformé : frontmatter non clôturé → PlanMalforme portant SON chemin.
    let tickets = copier_fixture_vers_temp();
    temps_a_nettoyer.push(tickets.parent().unwrap().to_path_buf());
    let plan_casse = chemin_dans_epic(&tickets, "initiative-alpha", "epic-un", "story-avec-accents-plan.md");
    fs::write(&plan_casse, "---\nticket: 1\nstatus: built\ncorps sans clôture\n") .expect("corruption du plan");
    match load_ticket_tree(&tickets) {
        Err(TreeError::PlanMalforme { chemin }) => assert_eq!(chemin, plan_casse),
        autre => panic!("plan non clôturé attendu en PlanMalforme, reçu : {autre:?}"),
    }

    // Statut hors vocabulaire tickets.py → refus typé plutôt qu'état inventé.
    let tickets = copier_fixture_vers_temp();
    temps_a_nettoyer.push(tickets.parent().unwrap().to_path_buf());
    let plan_invente = chemin_dans_epic(&tickets, "initiative-alpha", "epic-deux", "story-en-cours-plan.md");
    fs::write(&plan_invente, "---\nticket: 1\nstatus: fantaisiste\n---\n") .expect("statut hors contrat");
    match load_ticket_tree(&tickets) {
        Err(TreeError::StatutHorsContrat { chemin, statut }) => {
            assert_eq!(chemin, plan_invente);
            assert_eq!(statut, "fantaisiste");
        }
        autre => panic!("statut inventé attendu en StatutHorsContrat, reçu : {autre:?}"),
    }

    for dossier in temps_a_nettoyer {
        remove_tmp(&dossier.join("tickets")); // `remove_tmp` remonte de `tickets/` au dossier test.
    }
}

/// Ligne ARBRE_REEL_REPO — le vrai `_bmad-output/program-bmastudio-cockpit/tickets` du repo parse
/// en lecture directe (INV-3). Structural uniquement, volontairement : les statuts réels évoluent
/// à chaque build de la tree ; la confrontation ponctuelle `tickets.py status` est consignée dans
/// le plan (Implementation Notes), pas épinglée ici comme les 31 fixtures skill.
#[test]
fn arbre_de_tickets_reel_du_repo_parse_en_lecture_directe() {
    let tickets_reels = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent() // racine du repo
        .expect("arborescence inattendue")
        .join("_bmad-output")
        .join("program-bmastudio-cockpit")
        .join("tickets");

    let arbre = load_ticket_tree(&tickets_reels)
        .unwrap_or_else(|e| panic!("arbre réel refusé — {e}"));

    // Les 6 initiatives du programme, panneau-vues présent avec ses ids REQ E04.
    assert!(arbre.initiatives.len() >= 6, "au moins les 6 initiatives connues : {}", arbre.initiatives.len());
    let native = arbre
        .initiatives
        .iter()
        .find(|i| i.slug == "initiative-native-views")
        .expect("initiative-native-views absente du repo réel");
    let panneaux = native.epics.iter().find(|e| e.slug == "epic-panneaux-vues").expect("epic-panneaux-vues absent");
    let s1 = panneaux.entries.iter().find(|e| e.covers.contains(&"E04-REQ-01".to_owned())).expect("story S1 (covers E04-REQ-*) absente");
    assert_eq!(s1.kind, TicketKind::Story);

    // Chaque entrée porte un état dérivé dérivable : aucun statut plan vide accepté tel quel.
    for entree in arbre.initiatives.iter().flat_map(|i| i.epics.iter()).flat_map(|e| e.entries.iter()) {
        assert!(matches!(entree.state, TicketState::Backlog | TicketState::InProgress | TicketState::Review | TicketState::Done | TicketState::Dropped));
    }
}