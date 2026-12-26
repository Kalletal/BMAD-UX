//! BMAStudio — shell eframe du cockpit natif.
//!
//! E01-REQ-01 : fenêtre unique, sans décoration du gestionnaire de fenêtres ;
//! le chrome est dessiné par l'app (titlebar app-drawn dans ce slice).
//! E02-REQ-05 : catalogue écran — la liste affiche le scan réel du `.agents/skills/` du projet
//! ouvert (lecture directe du disque au démarrage, INV-3), plus de lignes placeholder.
//! E02-REQ-06 : rendu au style transplanté verrouillé à l'échelle du contexte egui — un VISUALS
//! UNIQUE nourri exclusivement des tokens DESIGN.md (`transplanted_visuals`, posé une fois au
//! démarrage dans la closure `run_native`) ; frameless, aucun chrome web (renderer wgpu natif).

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};
// E02-REQ-05 : surface publique de bmad-core consommée telle quelle (parser/scan figés REQ-03/04).
use bmad_core::{EntryScan, ParseError};

// E03-REQ-04..06 : rail d'activités + pile overlay Esc + navigation clavier. Le module porte la
// sémantique testable (pile/focus/sélection) ; le shell ci-dessous ne fait que câbler les touches,
// les panneaux et le rendu — dans la même famille visuelle app-drawn validée au gate P1.
mod rail;

// Slice E04-REQ-02 : vue Sprint drill-down paginée (comp sprint-panel-drilldown.html validé Gilles
// 2026-12-20) + second watcher des arbres de tickets sur `_bmad-output/` — même discipline :
// sémantique testable dans le module, shell câblé et branché sur la pile overlay E03.
mod tickets_view;

// Slice S2 (E04-REQ-03) : vue Documents — listing `_bmad-output/` en direct du disque, troisième
// watcher dédié même contrat de fraîcheur vN que les arbres (D3 S1). La sémantique testable vit
// dans le module ; le shell câblage + pompage identiques au chemin Arbres.
mod documents_view;

// Slice S1 (E05-REQ-01/02/06/07) : fenêtre flottante Réglages — config inférence au contrat
// Sally figé, bandeau SearXNG inerte jusqu'à P5, et premier writer runtime du cockpit (config
// documentée hors `_bmad/` — décision Gilles 2026-12-20). La sémantique testable vit dans le module.
mod reglages;

// Slice S2 (E05-REQ-03/04/05) : ping `GET /v1/models` — SEUL appel réseau du P2 (INV-1 zéro
// token). Le module porte la sémantique testable (classification des cas figés, parse défensif
// `data[].id`, thread std + canal mpsc typé) ; le shell ne fait que câbler clic → ping → pompage.
mod ping;

// E10 (epic surfaces P4, story « markdown rendu et cliquable ») : parseur markdown PUR du
// sous-ensemble contracté (titres, graisse/italique, listes, citation, hr, code, liens, tables)
// + résolution des cibles de liens (projet / hors projet / externe / ancre). Sémantique PURE
// testable sans egui ; la peinture vit dans `md_peinture`.
mod markdown;

// E10 — peinture egui du `DocMd` (deux échelles : preview Documents / bulle chat), tokens
// DESIGN.md exclusivement, liens accent soulignés (fichiers) ou accent seul (externes sans geste).
mod md_peinture;

// E06 (epic chat streaming fenêtre, story « conversation live ») : panneau chat natif — état et
// sémantique testables dans le module (états K0–K4, wordings figés, règle d'or) ; le shell spawn
// le moteur au boot (AUCUN appel réseau au boot, INV-1), pompe ses événements chaque frame et
// transmet des intentions (EngineCommand/EngineEvent — logique métier interdite dans bmad-ui).
mod chat;

// E08 S2 (AD-19) : pont moteur↔UI extrait de ce fichier — pompage ordonné des événements et
// traduction gestes chat → commandes, à canaux injectables ; chaque garantie du pont est gardée
// par un test de `pont.rs` (la suite garde LE call site réel, pas une copie — VF-1/VF-2).
mod pont;

// E10-REQ-03 (epic surfaces P4) : palette Ctrl+K sur données réelles — fuzzy/dédup/ordre purs et
// wordings figés dans le module ; la couche `Couche::Palette` délègue sa peinture à `palette`.
mod palette;

// E06 : contrats mpsc typés UI↔moteur (AD-2) — zéro sérialisation intra-process.
use bmad_engine::{EngineCommand, EngineEvent};

// Tokens transplantés tels quels depuis `_bmad-output/prototypes/bmad-studio/DESIGN.md`
// (valeurs confirmées par le comp v2 `dashboard-native.html`).
const BG_DARK: Color32 = Color32::from_rgb(0x0f, 0x11, 0x15); // --bg
const SOFT: Color32 = Color32::from_rgb(0x14, 0x17, 0x1d); // --soft (fond titlebar)
const LINE: Color32 = Color32::from_rgb(0x2a, 0x2f, 0x3b); // --line (bordure basse ; thumb scrollbar au slice suivant)
const P2: Color32 = Color32::from_rgb(0x20, 0x24, 0x2e); // --p2 (hover boutons fenêtre)
const TEXT: Color32 = Color32::from_rgb(0xe8, 0xeb, 0xf0); // --text
const FAINT: Color32 = Color32::from_rgb(0x5f, 0x68, 0x78); // --faint (icônes au repos)
const ACCENT: Color32 = Color32::from_rgb(0x5a, 0xa2, 0xff); // --accent (halo du mark)
// E10-REQ-04 — token DESIGN.md `--accent-deep` (début du dégradé réservé primary actions et
// progress fills) : transposé pour la barre de budget du chat ; AUCUN nouveau token inventé.
const ACCENT_DEEP: Color32 = Color32::from_rgb(0x3d, 0x7f, 0xe8); // --accent-deep (DESIGN.md)
const PANEL: Color32 = Color32::from_rgb(0x1a, 0x1e, 0x26); // --panel (fond du panneau face-pop)
// Slice E03-REQ-03 — tokens de la barre de statut basse, transplantés tels quels.
const GREEN: Color32 = Color32::from_rgb(0x7e, 0xcf, 0x8e); // --green (comp `.sdot` sain : « available »)
const MUTED: Color32 = Color32::from_rgb(0x9a, 0xa3, 0xb2); // --muted (texte statusbar + chips `.key`)
// Cause typée de la ligne d'erreur du catalogue (E02-REQ-05) : aucun token erreur dédié dans
// DESIGN.md — composition avec les tokens existants (OQ2, tranché Gilles 2026-12-19). Le statut
// « à risque » (data display) porte le signal ; la convention DESIGN.md garde le rouge au
// destructif et les statuts aux données.
const RISK: Color32 = Color32::from_rgb(0xe5, 0xc0, 0x7b); // --yellow-risk
// Slice S2 (E05-REQ-04) — dot rouge « Injoignable » : DESIGN.md réserve le rouge au destructif,
// mais la microcopy FIGÉE de la table « States and microcopy » l'exige pour l'état échec — le
// contrat gagne ; même commentaire de composition documentée que RISK (décision du plan).
const RED: Color32 = Color32::from_rgb(0xe0, 0x7a, 0x7a); // red (DESIGN.md)

// Hover du bouton close : `.wbtn.close:hover` du comp.
const CLOSE_HOVER_BG: Color32 = Color32::from_rgb(0x5a, 0x2b, 0x2b);
const CLOSE_HOVER_TEXT: Color32 = Color32::from_rgb(0xff, 0xd9, 0xd9);

// Scrollbar overlay contractuelle (comp `::-webkit-scrollbar`) : fente 8 px,
// rail transparent, thumb pilule `--line` (= LINE) avec la bordure 2 px `--bg`
// du comp retirée des deux côtés — bande ~4 px centrée dans la fente.
const SB_SLOT: f32 = 8.0;
const SB_BORDER: f32 = 2.0;
/// Longueur minimale (points) du thumb pour rester saisissable quand le contenu déborde beaucoup.
const SB_THUMB_MIN_LEN: f32 = 32.0;

/// Hauteur contractuelle de la titlebar (comp : `.titlebar{height:40px}`).
const TITLEBAR_HEIGHT: f32 = 40.0;

/// Hauteur contractuelle de la barre de statut basse — EXPERIENCE.md v2 et comp
/// `.statusbar{height:26px}` (slice E03-REQ-03).
const STATUSBAR_HEIGHT: f32 = 26.0;

/// Délai de survol avant affichage du tooltip custom (EXPERIENCE.md : « popup custom
/// 150 ms » — le comp CSS affiche son `::before` sans délai ; le contrat UX tranche
/// pour les ~150 ms), en secondes.
const TOOLTIP_DELAY_S: f64 = 0.15;

/// E06-REQ-01 — tween d'ouverture du panneau chat : 150 ms (dans la fenêtre contractuelle
/// 120–180 ms), SANS face-pop (le radius 20 + overshoot .58s reste la signature des profils).
const CHAT_TWEEN_S: f32 = 0.15;

// --- E01-REQ-06 : la signature face-pop en tween immediate-mode -------------------------
// Track dwPop complète (.58 s, pic overshoot scale 1.075 @52 %, settle .982@72 % puis
// 1.012@88 %) — chiffres figés de EARS E01-REQ-06 et tokens motion.face-pop-open de
// DESIGN.md ; détail des poses intermédiaires repris du prototype v1 (source documentée,
// cf. memlog de l'epic). Pas d'API d'animation egui : c'est volontairement un échantillonnage
// manuel par frame — le tween EST la mécanique immediate-mode que le gate sensoriel valide.

/// Durée de l'ouverture signature (DESIGN.md motion.face-pop-open : .58 s).
const FACEPOP_OPEN_S: f32 = 0.58;
/// Sortie « reverse » sans élasticité (DESIGN.md : close en 200 ms ease-out), en secondes.
const FACEPOP_CLOSE_S: f32 = 0.20;

// Tracks dwPop du prototype v1 — [(fraction de la durée, valeur)]. Unités CSS :
// translate en % de la boîte du panneau, rotateY en degrés.
const FP_KEYS_SCALE: [(f32, f32); 5] =
    [(0.0, 0.6), (0.52, 1.075), (0.72, 0.982), (0.88, 1.012), (1.0, 1.0)];
const FP_KEYS_ROT: [(f32, f32); 5] = [
    (0.0, -18.0),
    (0.52, 4.0),
    (0.72, -1.4),
    (0.88, 0.5),
    (1.0, 0.0),
];
const FP_KEYS_TX: [(f32, f32); 5] = [
    (0.0, -40.0),
    (0.52, -51.2),
    (0.72, -49.5),
    (0.88, -50.3),
    (1.0, -50.0),
];
const FP_KEYS_TY: [(f32, f32); 5] = [
    (0.0, -45.0),
    (0.52, -50.6),
    (0.72, -49.8),
    (0.88, -50.1),
    (1.0, -50.0),
];
/// Opacité : keys CSS dwPop (0 % invisible → 30 % opaque), puis tenue à 1.
const FP_KEYS_ALPHA: [(f32, f32); 2] = [(0.0, 0.0), (0.3, 1.0)];
/// Pose cachée de la fermeture : base CSS `.agent-drawer` du comp v1 (scale .64,
/// rotateY −18°…−14°, recentré, opacity 0).
const FP_HIDDEN: FacePopPose = FacePopPose {
    scale: 0.64,
    ry_deg: -14.0,
    tx_pct: -50.0,
    ty_pct: -50.0,
    opacity: 0.0,
};

/// Le style/Visuals eframe UNIQUE du cockpit — E02-REQ-06 (OQ1 slice 6, tranché Gilles
/// 2026-12-19) : chaque champ posé ici est nourri EXCLUSIVEMENT des tokens transplantés
/// DESIGN.md ci-dessus (mapping champ par champ documenté en place). Le verrou couvre le texte
/// rendu par défaut (override_text_color), les liens, la sélection, les warnings et les fonds
/// fenêtre/panneau/en retrait ; il ne prétend PAS couvrir les champs non posés — états de
/// `widgets`, strokes — qui restent au défaut epaint pour l'instant.
///
/// Les états de `widgets` restent volontairement au défaut : aucun widget egui n'est rendu au
/// style par défaut aujourd'hui (tout est peint à la main), et mapper les quatre états sans le
/// premier widget consommateur serait de la structure spéculative — ce sera fait au slice qui
/// introduira le premier widget native-views.
fn transplanted_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();

    // --bg (#0F1115) : l'encre bleue la plus sombre — fond fenêtre, sol le plus en retrait.
    visuals.window_fill = BG_DARK;
    // Fonds d'édition (champs URL / clé API / timeout) : le comp regfloat.png donne aux champs
    // --soft (#14171d, échantillonné pixel le 2026-12-21) + contour 1 px --line — un cran plus
    // clair que la carte, plus sombre que le panneau. extreme_bg est le token « fond d'édition »
    // d'egui → SOFT (champs signalés non conformes au comp par Gilles le 2026-12-21).
    visuals.extreme_bg_color = SOFT;
    // Règle DESIGN.md « panels always sit one step lighter » : --panel est littéralement
    // panel-dark (#1A1E26). Le fond titlebar reste dessiné par l'app (SOFT à part) ; les
    // panneaux egui se mapquent sur --panel.
    visuals.panel_fill = PANEL;
    // FAINT n'est PAS mappé (revue slice 6 F1) : son unique consommateur egui conceivable
    // (rails inactifs de widgets) n'existe pas tant que les états `widgets` restent au défaut —
    // même arbitrage spéculatif que ci-dessous, consigné dans le plan.
    // --text : tout texte rendu SANS couleur explicite passe en TEXT ; un RichText/.color
    // explicite garde toujours la priorité (sémantique egui 0.31 vérifiée à la revue slice 6).
    visuals.override_text_color = Some(TEXT);
    // --accent : cool blue = « live / actionable » (lien cliquable). Pas d'ambre décoratif.
    visuals.hyperlink_color = ACCENT;
    // --yellow-risk (#E5C07B) : le signal « à risque » vit dans les données, jamais la marque
    // (convention DESIGN.md — même arbitrage OQ2 slice 5 pour la ligne d'erreur du catalogue).
    visuals.warn_fg_color = RISK;
    // --accent-soft : `rgba(90,162,255,.13)` de DESIGN.md, dérivé EXCLUSIVEMENT de --accent
    // (mêmes RGB, alpha .13 × 255 ≈ 33) — la sélection de texte hérite donc du token accent.
    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 33);

    visuals
}

/// E08 S4 (ligne clavier V8, finding revue) — routage de `Entrée` sur le focus clavier : décision
/// à router (`true` = approuver, `false` = refuser) ou `None` = AUCUNE décision. Pure et testée
/// (« la sémantique vit ici » — même discipline que `chat::appliquer`) :
/// - face-pop ouvert → chrome bloqué (miroir de la garde Ctrl+K) → `None` ;
/// - composer focusé → `Entrée` lui appartient (gel E06), JAMAIS routé vers une décision
///   destructrice pendant la saisie (INV-1 « la décision reste un geste délibéré ») → `None` ;
/// - focus sur un bouton de décision → la décision du bouton focusé (le bouton focusé gagne) ;
/// - tout autre focus (rail, palette, aucun) → `None`.
fn decision_entree(focus: Option<rail::Stop>, focus_compositeur: bool, facepop_ouvert: bool) -> Option<bool> {
    if facepop_ouvert || focus_compositeur {
        return None;
    }
    match focus {
        Some(rail::Stop::BoutonApprouver) => Some(true),
        Some(rail::Stop::BoutonRefuser) => Some(false),
        _ => None,
    }
}

/// E08 S4 (finding F7, revue visuelle live 2026-12-23) — Tab = LE geste de l'anneau clavier :
/// l'anneau avance ET le composeur relâche le focus egui. Racine de F7 : les deux systèmes de
/// focus (anneau `NavState` vs focus egui du composeur) pouvaient désaccordé sur le chemin de
/// la décision `Entrée` — le composeur gardait le focus après l'envoi (`lock_focus` + redemande
/// à chaque envoi + filtre Tab du TextEdit), donc le PREMIER `Entrée` sur un bouton de décision
/// focusé était avalé par les deux systèmes à la fois (le gate composer cédait à l'anneau via
/// `focus_bandeau`, [`decision_entree`] cédait au composeur via `focus_compositeur`), puis le
/// dead-man's switch egui relâchait le focus en fin de frame — le SECOND `Entrée` déclenchait.
/// Le relâchement ici rend `has_focus("chat_composer")` honnête : un focus composeur équivaut
/// désormais à une saisie réelle (clic/refocus délibéré), donc le garde `focus_compositeur` ne
/// bloque plus que le composeur engagé (INV-1 intact) et la ligne gelée V8 « `Entrée` n'active
/// que le bouton focusé » tient au PREMIER appui. Effet de bord assumé (revue indépendante
/// b16e5802) : un Tab composeur focusé n'insère plus `\t` — le composeur relâche le focus avant
/// que le TextEdit ne traite la touche ; Tab = LE geste de l'anneau, ligne gelée V8. Miroir côté
/// anneau : `rail::NavState::relacher_focus_decision` (la saisie relâche l'anneau).
/// `surrender_focus` sur un widget non focusé = no-op — chirurgicalement limité au composeur.
fn tab_cycle_anneau(ctx: &egui::Context, nav: &mut rail::NavState) {
    let backward = ctx.input(|i| i.modifiers.shift);
    nav.avancer_focus(backward); // cycle en boucle ; liste vide = no-op.
    ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("chat_composer")));
    ctx.request_repaint(); // le ring suit immédiatement, sans event souris pour redessiner.
}

fn main() -> eframe::Result {
    // E02-REQ-05 : racine du « projet ouvert » — premier argument CLI optionnel avec repli sur
    // le cwd (OQ1, tranché Gilles 2026-12-19) ; `PathBuf` vide résout en répertoire courant.
    // Premier scan en lecture directe du disque (INV-3 — jamais de store interne) pour un paint
    // immédiat ; depuis E03-REQ-01 le watcher tenu par bmad-watch reprend la main en live.
    // L'échec IO racine vit dans l'état de l'app ; aucune panic sur un projet ouvert illisible.
    let root = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_default());
    let skills_dir = root.join(".agents").join("skills");
    // Slice E03-REQ-03 : l'instant de CE scan est la fraîcheur des données affichées tant
    // qu'aucun snapshot n'a été appliqué — et CELLE du cas watcher jamais armé (la chaîne
    // littérale « Watcher inactif — données du {t} » porte alors cet horodatage).
    let boot_taken_at = std::time::SystemTime::now();
    let catalog = match bmad_core::scan_skills_dir(skills_dir.clone()) {
        Ok(entries) => Catalog::Entries(entries),
        Err(err) => Catalog::RootErr(err),
    };

    // E03-REQ-01 : chaîne vivante — le MÊME scan est recomputé en entier à chaque rafale
    // consolidée (notify + quiétude DEBOUNCE 300 ms) et livré en snapshot vN par channel
    // mpsc interne. Lecture directe du disque à chaque prise, jamais de diffs ni d'état
    // recopié (INV-3). Le scan ci-dessus ne sert plus qu'au premier paint immédiat ; la
    // dégradation visible (barre de statut) est livrée par le slice E03-REQ-03 ci-dessous :
    // `watcher_armed` porte ici l'inactivité à l'écran.
    let watch_rx = bmad_watch::spawn(skills_dir.clone(), bmad_watch::DEBOUNCE, move || {
        match bmad_core::scan_skills_dir(&skills_dir) {
            Ok(entries) => Catalog::Entries(entries),
            Err(err) => Catalog::RootErr(err),
        }
    });

    // Slice E03-REQ-03 : la surveillance a-t-elle pu être armée ? `None` = racine absente
    // ou illisible au spawn — la barre de statut bascule en ambre honnête (INV-2).
    let watcher_armed = watch_rx.is_some();

    // File des snapshots reçus, remplie par le thread de réveil (ci-dessous dans la closure
    // run_native, où le egui::Context existe) et vidée par update(). Le channel mpsc n'est pas
    // un event egui : sans ce pompage, aucune frame ne suivrait un event disque en veille.
    let pending_snapshots: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<Catalog>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // Slice E04-REQ-02 (D3) : MÊME contrat de fraîcheur pour l'arbre de tickets — premier scan
    // direct au boot (premier paint immédiat), puis second watcher sur `<root>/_bmad-output`
    // qui RECOMPUTE le chargement complet des programmes `program-*` à chaque rafale consolidée
    // et le livre en snapshot vN. Lecture directe du disque à chaque prise, jamais de cache
    // (INV-3) ; les deux watchers gardent leurs compteurs de version INDÉPENDANTS (Design Notes).
    let arbres_boot = tickets_view::charger_arbres(&root);
    let watch_tree_rx = {
        let root_watch = root.clone();
        bmad_watch::spawn(root.join("_bmad-output"), bmad_watch::DEBOUNCE, move || {
            tickets_view::charger_arbres(&root_watch)
        })
    };
    // File des snapshots arbres — même mécanique que ci-dessus, consommée par update().
    let pending_arbres: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<tickets_view::ArbresDisque>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // Slice S2 (E04-REQ-03) : MÊME contrat de fraîcheur pour la vue Documents — premier scan
    // direct au boot, puis troisième watcher sur `<root>/_bmad-output` qui RECOMPUTE le listing
    // complet à chaque rafale consolidée (INV-3). Même racine que le watcher arbres : les trois
    // watchers gardent leurs compteurs de version INDÉPENDANTS (un état idempotent par vN).
    let docs_boot = documents_view::lister_documents(&root);
    let watch_docs_rx = {
        let root_watch_docs = root.clone();
        bmad_watch::spawn(root.join("_bmad-output"), bmad_watch::DEBOUNCE, move || {
            documents_view::lister_documents(&root_watch_docs)
        })
    };
    // File des snapshots Documents — même mécanique, consommée par update().
    let pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // Slice S2 (E05-REQ-03/04) — canal mpsc typé du ping : thread std → UI, un résultat par clic.
    // Créé ici dans `main()` ; l'app tient les deux extrémités (Sender pour lancer, Receiver pour
    // pomper dans update()). Jamais d'async : reqwest::blocking vit dans le thread spawned par clic.
    let (ping_tx, ping_rx) = std::sync::mpsc::channel();

    // E06 — moteur v1 spawné au boot : AUCUN appel réseau au boot (INV-1 par construction — le
    // moteur n'ouvre rien tant qu'aucune commande Envoyer n'arrive). Les trois extrémités sont
    // tenues par l'app : Sender (commandes), Receiver (événements, pompés par le thread de réveil
    // ci-dessous), Receiver d'acquit de fin (shutdown vérifiable — Drop envoie `Quitter` et attend).
    let bmad_engine::Moteur {
        commandes: engine_tx,
        evenements: engine_rx,
        fini: engine_fini,
    } = bmad_engine::demarrer(root.clone());
    let pending_events: std::sync::Arc<std::sync::Mutex<Vec<EngineEvent>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false) // frameless : aucun chrome OS visible
        .with_title("BMAStudio")
        .with_inner_size([1280.0, 800.0]);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native("BMAStudio", options, Box::new(|cc| {
        // E02-REQ-06 : LE style/Visuals unique du cockpit, posé UNE fois au démarrage et nourri
        // exclusivement des tokens DESIGN.md — cf. `transplanted_visuals`. Aucun rendu écran ne
        // change (tout est peint à la main depuis les mêmes tokens) ; c'est le verrou structurel.
        cc.egui_ctx.set_visuals(transplanted_visuals());
        // Les petits cercles pleins passent sinon par le chemin « prerasterized discs »
        // d'epaint (quad texturé) qui rendait notre mark en CARRÉ au lieu d'un rond
        // (vérifié sur captures — constat visuel E01-REQ-02). Géométrie réelle à la place.
        cc.egui_ctx.tessellation_options_mut(|o| o.prerasterized_discs = false);

        // Thread de réveil (E03-REQ-01) : bloque sur le channel des snapshots ; chaque vN reçu
        // est mis en file et armé un repaint IMMÉDIAT — la latence disque→écran ne dépend donc
        // que du polling + debounce côté bmad-watch, jamais d'un event souris. egui::Context est
        // Clone+Send : c'est le mécanisme officiel de wake-up inter-threads d'egui.
        if let Some(rx) = watch_rx {
            let ctx_wake = cc.egui_ctx.clone();
            let pending_wake = std::sync::Arc::clone(&pending_snapshots);
            std::thread::spawn(move || {
                // Itération bloquante : se termine seule si le thread watcher meurt (sender mort).
                for snapshot in rx.iter() {
                    pending_wake
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(snapshot);
                    ctx_wake.request_repaint();
                }
            });
        }

        // Slice E04-REQ-02 (D3) : même thread de réveil pour les snapshots arbres.
        if let Some(rx) = watch_tree_rx {
            let ctx_wake = cc.egui_ctx.clone();
            let pending_wake = std::sync::Arc::clone(&pending_arbres);
            std::thread::spawn(move || {
                for snapshot in rx.iter() {
                    pending_wake
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(snapshot);
                    ctx_wake.request_repaint();
                }
            });
        }

        // Slice S2 (E04-REQ-03) : même thread de réveil pour les snapshots Documents.
        if let Some(rx) = watch_docs_rx {
            let ctx_wake = cc.egui_ctx.clone();
            let pending_wake = std::sync::Arc::clone(&pending_docs);
            std::thread::spawn(move || {
                for snapshot in rx.iter() {
                    pending_wake
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(snapshot);
                    ctx_wake.request_repaint();
                }
            });
        }

        // E06 — thread de réveil du moteur : chaque EngineEvent reçu est mis en file et arme un
        // repaint IMMÉDIAT (Delta, TourFini, Vivacite… n'attendent jamais un event souris).
        {
            let ctx_wake = cc.egui_ctx.clone();
            let pending_wake = std::sync::Arc::clone(&pending_events);
            std::thread::spawn(move || {
                for evenement in engine_rx.iter() {
                    pending_wake.lock().unwrap_or_else(|e| e.into_inner()).push(evenement);
                    ctx_wake.request_repaint();
                }
            });
        }

        Ok(Box::new(BmaStudioApp::new(
            catalog,
            pending_snapshots,
            watcher_armed,
            boot_taken_at,
            arbres_boot,
            pending_arbres,
            root.clone(),
            docs_boot,
            pending_docs,
            ping_tx,
            ping_rx,
            engine_tx,
            engine_fini,
            pending_events,
        )))
    }))
}

/// État du tooltip custom en cours (E01-REQ-05) : quel déclencheur est survolé et
/// depuis quand — le popup ne s'affiche qu'après TOOLTIP_DELAY_S de survol continu.
struct TipState {
    hovered: Option<usize>,
    since: std::time::Instant,
}

impl Default for TipState {
    fn default() -> Self {
        Self { hovered: None, since: std::time::Instant::now() }
    }
}

/// Résultat du scan `.agents/skills/` fait au démarrage (E02-REQ-05) : une entrée par artefact
/// lu du disque, ou l'échec IO racine du parcours — porté dans l'état de l'app, jamais paniqué.
enum Catalog {
    Entries(Vec<EntryScan>),
    RootErr(ParseError),
}

struct BmaStudioApp {
    /// Offset vertical de la liste du catalogue (points), clampé [0, contenu−vue] à chaque frame.
    scroll_offset: f32,
    tip: TipState,
    facepop: FacePopState,
    /// Scan réel du `.agents/skills/` au démarrage (E02-REQ-05) — lecture directe du disque ;
    /// remplacé depuis E03-REQ-01 par le dernier snapshot vN reçu du watcher.
    catalog: Catalog,
    /// E03-REQ-01 : snapshots vN reçus du thread de réveil (vide si la surveillance n'a pas
    /// pu être armée — racine absente ; log explicite côté bmad-watch, l'app continue).
    pending_snapshots: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<Catalog>>>>,
    /// Dernière version consommée : le seul état intermédiaire admis est « remplacer par un
    /// vN plus récent » — jamais de rattrapage par delta (idempotence structurelle, INV-3).
    catalog_version: u64,
    /// Slice E03-REQ-03 — la surveillance a-t-elle pu être armée au spawn ? `false` = le
    /// catalogue reste figé sur son scan de boot : dot ambre « Watcher inactif » à l'écran (INV-2).
    watcher_armed: bool,
    /// Slice E03-REQ-03 — instant de PRISE des données affichées (la fraîcheur horodatée fait
    /// foi) : scan de boot tant qu'aucun snapshot n'a été appliqué, puis `taken_at` du dernier vN.
    data_taken_at: std::time::SystemTime,
    /// E03-REQ-04..06 — état du chrome de navigation (rail, pile Esc, focus clavier) ; la
    /// sémantique vit dans `rail::NavState` (testée), le shell ne fait que câbler et peindre.
    nav: rail::NavState,
    /// Slice E04-REQ-02 — arbre de tickets : dernier snapshot vN appliqué du second watcher
    /// (`_bmad-output/`) ; le scan de boot tient jusque-là, exactement comme `catalog`.
    arbres: tickets_view::ArbresDisque,
    /// Slice E04-REQ-02 — file des snapshots arbres reçus (miroir du chemin Catalog).
    pending_arbres: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<tickets_view::ArbresDisque>>>>,
    /// Slice E04-REQ-02 — dernière version d'arbre consommée (« remplacer par un vN plus
    /// récent », jamais de delta — idempotence structurelle, INV-3).
    arbres_version: u64,
    /// Slice E04-REQ-02 — navigation drill-down du panneau Sprint (sémantique dans `tickets_view`).
    sprint: tickets_view::EtatSprint,
    /// Racine du projet ouvert (E02-REQ-05) — retenue par l'app pour que la couche Documents
    /// puisse résoudre ses cibles d'ouverture absolues (slice S2, E04-REQ-03).
    racine_projet: std::path::PathBuf,
    /// Slice S2 (E04-REQ-03) — listing `_bmad-output/` : dernier snapshot vN appliqué du troisième
    /// watcher ; le scan de boot tient jusque-là, exactement comme `arbres`.
    docs: documents_view::DocsDisque,
    /// Slice S2 (E04-REQ-03) — file des snapshots Documents reçus (miroir du chemin Arbres).
    pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>>,
    /// Slice S2 (E04-REQ-03) — dernière version de listing consommée (« remplacer par un vN plus
    /// récent », jamais de delta — idempotence structurelle, INV-3).
    docs_version: u64,
    /// Slice S2 (E04-REQ-03) — état du panneau Documents (scroll + erreur d'ouverture honnête).
    etat_docs: documents_view::EtatDocs,
    /// Slice S1 (E05-REQ-01/02/06/07) — état de la fenêtre Réglages : config inférence figée +
    /// bandeau SearXNG inerte (P5) + onglet affiché (state UI transitoire).
    reglages: reglages::EtatReglages,
    /// E05-REQ-07 — dernier contenu sérialisé de la config : l'écriture disque n'a lieu que quand
    /// l'état en diverge — le fichier n'est JAMAIS écrasé avant une édition explicite (matrice
    /// EDGE_CORRUPT_FILE : fichier absent/corrompu → défauts figés sans écriture silencieuse).
    reglages_ref: String,
    /// E05-REQ-07 — l'écriture disque a déjà échoué une fois (log une seule fois, pas de spam
    /// par frame ; l'app continue avec les valeurs en mémoire).
    reglages_ecriture_bloquee: bool,
    /// Slice S2 (E05-REQ-03/04) — état du ping « Tester la connexion » (trois états figés) ;
    /// la sémantique vit dans `ping`, le shell ne fait que pomper et peindre.
    ping: ping::EtatPing,
    /// Slice S2 — extrémité émettrice du canal mpsc typé thread ping → UI (un Sender par clic,
    /// cloné dans `ping::lancer_ping`) ; l'autre extrémité est pompée dans `update()`.
    ping_tx: std::sync::mpsc::Sender<ping::ResultatPing>,
    /// Slice S2 — extrémité réceptrice : le résultat du ping en vol y attend d'être pompé
    /// (idiome `pending_*` — sans pompage aucune frame ne suivrait la réponse en veille).
    ping_rx: std::sync::mpsc::Receiver<ping::ResultatPing>,
    /// E07-REQ-04/06 — état de la carte gate capacité (verdict relu du disque + évaluation en
    /// cours) ; la sémantique vit dans `reglages`, le shell ne fait que pomper et peindre.
    gate: reglages::EtatCarteGate,
    /// E07-REQ-04 — extrémité réceptrice du canal typé de l'évaluation en vol (`None` = rien en
    /// vol) ; miroir des champs ping — `gate::lancer_evaluation` spawn un thread par clic (AD-2).
    gate_rx: Option<std::sync::mpsc::Receiver<Result<bmad_engine::gate::Verdict, bmad_engine::gate::EchecEvaluation>>>,
    /// Loopback 1 (EDIT_INVALIDATION) — snapshot `(url, cle, timeout_s)` pris au lancement du
    /// ping : un résultat ne prouve que la configuration qu'au moment du clic. Divergence
    /// champs↔snapshot avec état `Repondu` → retour « jamais testé » (INV-2 stricte : pas de
    /// faux vert périmé ; réutilisation de `JamaisTeste`, pas de quatrième état).
    ping_snapshot: Option<(String, String, u64)>,
    /// E06 — extrémité émettrice des commandes moteur (canal std NON borné ; le borné 32 d'AD-2
    /// est le canal tokio interne du moteur) : le shell ne fait que transmettre des intentions
    /// (Envoyer/Annuler/Souscrire/Quitter…).
    engine_tx: std::sync::mpsc::Sender<EngineCommand>,
    /// E06 — acquit de fin du thread moteur : `Drop` envoie `Quitter` et attend cet acquit
    /// (acceptation E06-REQ-02 : `session_end{raison:"app_exit"}` écrit AVANT l'arrêt, vérifiable
    /// par `cat _bmad-output/chat/*.jsonl`).
    engine_fini: std::sync::mpsc::Receiver<()>,
    /// E06 — file des EngineEvents reçus du thread de réveil (vidée chaque frame par `update()`,
    /// idiom `pending_*` des watchers).
    pending_events: std::sync::Arc<std::sync::Mutex<Vec<EngineEvent>>>,
    /// E06 — état du panneau chat natif (K0–K4, règle d'or). Conservatif : il SURVIT à la
    /// fermeture de la couche — le handle moteur vit tant que `Quitter` (AD-5), la conversation
    /// reste relisible à la réouverture du panneau.
    chat: Option<chat::EtatChat>,
    /// E06 — état du panneau Sessions (sélecteur inline, roster P3 scanné en direct à l'ouverture,
    /// lignes relues du ledger + vivacité moteur — E06-REQ-03 S2).
    sessions: rail::EtatSessions,
    /// E06-REQ-03 (S2) — la couche Sessions était-elle ouverte au frame précédent ? L'ouverture
    /// déclenche le rescan du ledger (INV-3 : lecture directe, jamais de store).
    sessions_ouverte_avant: bool,
    /// E06-REQ-03 (S2) — rescan demandé (fin de tour `TourFini`, nouvelle session `SessionCreee`) :
    /// les totaux des lignes sont corrigés par l'`usage` serveur à chaque TourFini.
    sessions_a_rescanner: bool,
    /// E06 — instant d'ouverture de la couche Chat (tween 120–180 ms sans face-pop).
    chat_ouvert_at: Option<std::time::Instant>,
    /// E06 — dernière configuration envoyée au moteur (`Configurer`) : renvoyée à chaque édition
    /// des Réglages (le moteur ne lit JAMAIS la config app lui-même).
    config_envoyee: String,
    /// E12 S2 — dernière config MCP envoyée au moteur (`ConfigurerMcp`) : renvoyée à CHAQUE
    /// édition MCP (chips, ajout, retrait, switch web) — même discipline d'identité que
    /// `config_envoyee`/`cle_config` (AD-21), trace distincte de l'écriture disque.
    mcp_envoyee: String,
    /// E10-REQ-01 — cache d'affichage de la couche `Couche::Aperçu` (preview partagée empilée
    /// au-dessus du chat après un clic de lien de bulle). L'état vit dans le module Documents
    /// (relu du disque à chaque vN strictement supérieur — INV-3) ; le shell ne fait que le
    /// porter au dispatch de la couche et résoudre les clics de lien de bulle.
    etat_apercu: documents_view::ApercuCouche,
    /// E10-REQ-03 — état de la palette Ctrl+K sur données réelles : requalifié à l'ouverture
    /// et à chaque vN strictement supérieur tant qu'ouverte (roster rescan live du disque).
    palette: palette::EtatPalette,
    /// E10-REQ-03 — la palette était-elle ouverte au frame précédent ? L'ouverture déclenche
    /// la requalification (même idiome que `sessions_ouverte_avant`).
    palette_ouverte_avant: bool,
}

impl BmaStudioApp {
    /// E10-REQ-03 — requalifie la palette depuis les sources DU DISQUE : skills = snapshot watch
    /// courant (dernier vN appliqué, INV-3 — jamais de catalogue recopié), roster rescan live ;
    /// RootErr racine → état nommé honnête « Catalogue indisponible — … » (idiome barre de
    /// statut) plutôt que « Rien sur le disque » qui prétendrait un scan vide.
    fn reconstruire_palette(&mut self) {
        let version = self.catalog_version;
        match &self.catalog {
            Catalog::Entries(entries) => {
                let skills: Vec<bmad_core::Skill> =
                    entries.iter().filter_map(|e| e.result.as_ref().ok().cloned()).collect();
                let roster =
                    bmad_core::scanner_roster(&self.racine_projet.join(".agents").join("skills")).membres;
                self.palette.reconstruire(&skills, &roster, version);
            }
            Catalog::RootErr(err) => {
                self.palette.marquer_indisponible(err.to_string(), version);
            }
        }
    }
}

impl BmaStudioApp {
    #[allow(clippy::too_many_arguments)]
    fn new(
        catalog: Catalog,
        pending_snapshots: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<Catalog>>>>,
        watcher_armed: bool,
        boot_taken_at: std::time::SystemTime,
        arbres: tickets_view::ArbresDisque,
        pending_arbres: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<tickets_view::ArbresDisque>>>>,
        racine_projet: std::path::PathBuf,
        docs: documents_view::DocsDisque,
        pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>>,
        ping_tx: std::sync::mpsc::Sender<ping::ResultatPing>,
        ping_rx: std::sync::mpsc::Receiver<ping::ResultatPing>,
        engine_tx: std::sync::mpsc::Sender<EngineCommand>,
        engine_fini: std::sync::mpsc::Receiver<()>,
        pending_events: std::sync::Arc<std::sync::Mutex<Vec<EngineEvent>>>,
    ) -> Self {
        // E05-REQ-07 — config chargée au boot (fichier absent/corrompu → défauts figés du contrat) ;
        // la référence « dernier écrit » est la sérialisation de CET état.
        let reglages = reglages::charger();
        let reglages_ref = reglages::serialiser(&reglages);
        // E06 — config effectif envoyée AU BOOT au moteur (il ne lit JAMAIS la config app lui-même)
        // + souscription unique au snapshot de vivacité. Aucun appel réseau ici (INV-1 : le handle
        // et le POST ne naissent qu'au premier `Envoyer`).
        let config_envoyee = cle_config(&reglages);
        let _ = engine_tx.send(EngineCommand::Configurer {
            url: reglages.url.clone(),
            cle: reglages.cle.clone(),
            timeout_s: reglages.timeout_s,
            budget_calibre: reglages.budget_calibre,
            seuil_compactage_pct: Some(reglages.seuil_compactage),
            methode_compactage: Some(reglages.methode_compactage),
            automatisme_compactage: Some(reglages.compactage_automatique),
        });
        let _ = engine_tx.send(EngineCommand::Souscrire);
        // E12 S2 — miroir MCP AU BOOT (AD-18/C-2) : zéro spawn au lancement (INV-1 — le moteur
        // ne fait que MIROITER la config ; le redémarrage ne fait que relire). Renvoyé à chaque
        // édition via `cle_config_mcp` (bloc édition dans `update`).
        let mcp_envoyee = cle_config_mcp(&reglages);
        let _ = engine_tx.send(EngineCommand::ConfigurerMcp {
            serveurs: reglages.serveurs.clone(),
            recherche_web: reglages.searxng,
            url_searxng: reglages.url_searxng.clone(),
        });
        Self { scroll_offset: 0.0, tip: TipState::default(), facepop: FacePopState::default(), catalog, pending_snapshots, catalog_version: 0, watcher_armed, data_taken_at: boot_taken_at, nav: rail::NavState::default(), arbres, pending_arbres, arbres_version: 0, sprint: tickets_view::EtatSprint::default(), racine_projet, docs, pending_docs, docs_version: 0, etat_docs: documents_view::EtatDocs::default(), reglages, reglages_ref, reglages_ecriture_bloquee: false, ping: ping::EtatPing::default(), ping_tx, ping_rx, ping_snapshot: None, gate: reglages::EtatCarteGate::default(), gate_rx: None, engine_tx, engine_fini, pending_events, chat: None, sessions: rail::EtatSessions::default(), sessions_ouverte_avant: false, sessions_a_rescanner: false, chat_ouvert_at: None, config_envoyee, mcp_envoyee, etat_apercu: documents_view::ApercuCouche::default(), palette: palette::EtatPalette::default(), palette_ouverte_avant: false }
    }
}

/// E09 — construit l'état du chat LIÉ À SA CLÉ depuis le ledger de sa ligne relu du disque
/// (INV-3 : lecture directe, jamais de store) : fil relu en K4 (3e temps de l'arc, composer
/// actif). Utilisé par la reprise (`Reprendre`, clé = l'id du ledger) et par la réouverture
/// d'une ligne vivante dont le panneau est lié ailleurs (`Rouvrir`, Design Notes du plan).
fn chat_li_a_son_ledger(
    racine_projet: &std::path::Path,
    roster: &[bmad_core::Membre],
    id: &str,
    agent: &str,
    cle: &str,
) -> chat::EtatChat {
    let chemin = racine_projet.join("_bmad-output").join("chat").join(format!("{id}.jsonl"));
    let brut = std::fs::read_to_string(&chemin).unwrap_or_default();
    let fil = bmad_core::relire_fil(&bmad_core::lire_lignes(&brut));
    let membre = roster.iter().find(|m| m.code == agent);
    let skill_sur_disque = membre
        .map(|m| racine_projet.join(".agents").join("skills").join(&m.skill).is_dir())
        .unwrap_or(false);
    let nom_affiche = membre.map(|m| m.name.clone()).unwrap_or_else(|| agent.to_owned());
    let role_affiche = membre.map(|m| m.title.clone()).unwrap_or_default();
    let mut etat_chat = chat::EtatChat::nouveau(agent, &nom_affiche, &role_affiche, skill_sur_disque, cle);
    chat::appliquer_relecture(&mut etat_chat, &fil, id);
    etat_chat
}

/// E06 — identité de la config d'inférence envoyée au moteur (`Configurer`) : url/clé/timeout_s
/// + les quatre knobs de compactage E11 S2 (renvoi à CHAQUE édition — le moteur les relit à chaque
/// assemblage). `modele` voyage par `OuvrirSession` ; les autres champs sont des états UI.
fn cle_config(r: &reglages::EtatReglages) -> String {
    format!(
        "{}\u{1}\u{1}{}\u{1}\u{1}{}\u{1}\u{1}{:?}\u{1}\u{1}{}\u{1}\u{1}{:?}\u{1}\u{1}{}",
        r.url,
        r.cle,
        r.timeout_s,
        r.budget_calibre,
        r.seuil_compactage,
        r.methode_compactage,
        r.compactage_automatique
    )
}

/// E12 S2 — identité de la config MCP envoyée au moteur (`ConfigurerMcp`) : l'état COMPLET
/// (serveurs avec caches + coches, switch web, url_searxng) — renvoyée à CHAQUE édition (chips,
/// ajout, retrait, switch web), même discipline d'identité que [`cle_config`] (AD-21). Toute
/// édition doit faire DIVERGER cette clé — un cas par édition pince l'identité (test dédié).
fn cle_config_mcp(r: &reglages::EtatReglages) -> String {
    format!(
        "{}\u{1}\u{1}{}\u{1}\u{1}{}",
        serde_json::to_string(&r.serveurs).unwrap_or_default(),
        if r.searxng { 1 } else { 0 },
        r.url_searxng,
    )
}

/// E12 S2 (AD-19) — traduction PURE des gestes de l'onglet « Serveurs MCP » en commandes moteur
/// + mutations de la config POSSÉDÉE par l'UI (AD-18/C-2 — le moteur ne l'écrit jamais). Le
/// shell (`update`) ne passe que l'émetteur ; chaque geste est unitairement testé (explorer /
/// tester / ajouter avec sa garde champ vide / retirer).
fn traduire_gestes_mcp(
    reglages: &mut reglages::EtatReglages,
    gestes: &mut rail::GestesPile,
    mut envoyer: impl FnMut(EngineCommand),
) {
    if gestes.explorer_mcp {
        // INV-1 — listing local + sondes à CHAQUE affichage de l'onglet (déclencheurs : clic
        // pilule, réouverture de Réglages avec `voir_mcp` vrai) ; zéro spawn au boot — le boot
        // n'envoie que le miroir.
        gestes.explorer_mcp = false;
        envoyer(EngineCommand::ExplorerServeursMcp);
    }
    if let Some(serveur) = gestes.tester_mcp.take() {
        envoyer(EngineCommand::TesterServeurMcp { serveur });
    }
    if let Some((nom, commande)) = gestes.ajouter_mcp.take() {
        // Garde structurelle (E12-REQ-01) : champ vide → ZÉRO commande émise (le bouton est
        // déjà désactivé peinture — doublée ici). Nom trimé AVANT stockage ; commande TELLE QUE
        // SAISIE (tokenisation moteur, jamais un shell).
        if !nom.trim().is_empty() && !commande.trim().is_empty() {
            let nom = nom.trim().to_owned();
            // Même nom présent → REMPLACE l'entrée existante (sémantique miroir `ajouter` de S1)
            // — un doublon ferait rendre deux cartes la PREMIÈRE entrée et casserait le toggle
            // chips (`position`) / retirer (`retain`).
            let miroir = bmad_core::mcp::ServeurMcpMiroir {
                nom: nom.clone(),
                commande: commande.clone(),
                outils_coches: Vec::new(),
                outils_decouverts: Vec::new(),
            };
            match reglages.serveurs.iter().position(|s| s.nom == nom) {
                Some(i) => reglages.serveurs[i] = miroir,
                None => reglages.serveurs.push(miroir),
            }
            // Entrée config IMMÉDIATE (l'UI la POSSÈDE — persistance + `ConfigurerMcp` au
            // frame suivant) + ajout en attente (coche-tout au premier verdict terminal).
            reglages.mcp_ajouts_en_cours.push(nom.clone());
            envoyer(EngineCommand::AjouterServeurMcp { nom, commande });
        }
    }
    if let Some(serveur) = gestes.retirer_mcp.take() {
        // Seul « Confirmer » monte ce geste (« Annuler » n'émet RIEN — la confirmation est
        // posée peinture). La commande moteur part d'abord, la mutation config suit dans la
        // même frame (Design Notes — le remplacement miroir de S1 est idempotent sur contenu
        // identique ; le processus vivant est tué tracé `stop{raison:"retrait"}` côté moteur).
        reglages.serveurs.retain(|s| s.nom != serveur);
        reglages.mcp_etats.remove(&serveur);
        reglages.mcp_verdicts.remove(&serveur);
        reglages.mcp_ajouts_en_cours.retain(|n| *n != serveur);
        envoyer(EngineCommand::RetirerServeurMcp { serveur });
    }
}

/// E11-REQ-04 (revue) — identité de `Configurer` : les QUATRE knobs de compactage comptent dans
/// [`cle_config`]. Retirer un knob du `format!` ferait sauter le renvoi `Configurer` à l'édition
/// silencieusement (moteur au knob périmé, tous les tests verts) : un cas par knob pince l'identité.
#[cfg(test)]
mod tests_cle_config {
    use super::*;

    #[test]
    fn cle_config_pince_chaque_knob_et_l_identite() {
        let reference = reglages::EtatReglages::default();
        // Deux états identiques → même chaîne (l'identité ne dépend que des champs listés).
        assert_eq!(cle_config(&reference), cle_config(&reglages::EtatReglages::default()));

        // Un cas par knob : changer SEULEMENT ce knob doit changer la clé (renvoi `Configurer`).
        let mut budget = reglages::EtatReglages::default();
        budget.budget_calibre = Some(24_000);
        assert_ne!(cle_config(&budget), cle_config(&reference), "le knob budget pinse l'identité");

        let mut seuil = reglages::EtatReglages::default();
        seuil.seuil_compactage = 87.5;
        assert_ne!(cle_config(&seuil), cle_config(&reference), "le knob seuil pinse l'identité");

        let mut methode = reglages::EtatReglages::default();
        methode.methode_compactage = bmad_engine::MethodeCompactage::DelestageSeul;
        assert_ne!(cle_config(&methode), cle_config(&reference), "le knob méthode pinse l'identité");

        let mut automatisme = reglages::EtatReglages::default();
        automatisme.compactage_automatique = false;
        assert_ne!(cle_config(&automatisme), cle_config(&reference), "le knob automatisme pinse l'identité");
    }

    /// E12 S2 — identité `ConfigurerMcp` : CHAQUE édition (chip, ajout, retrait, switch web,
    /// `url_searxng`) fait diverger [`cle_config_mcp`] → le miroir COMPLET est renvoyé (AD-21).
    #[test]
    fn cle_config_mcp_pince_chaque_edition() {
        use bmad_core::mcp::{OutilDecouvert, ServeurMcpMiroir};
        let serveur = |nom: &str, coches: &[&str]| ServeurMcpMiroir {
            nom: nom.to_owned(),
            commande: "c".to_owned(),
            outils_coches: coches.iter().map(|c| (*c).to_owned()).collect(),
            outils_decouverts: vec![OutilDecouvert { nom: "lire".to_owned(), description: String::new(), schema: serde_json::json!({}) }],
        };
        let reference = reglages::EtatReglages::default();
        assert_eq!(cle_config_mcp(&reference), cle_config_mcp(&reglages::EtatReglages::default()));

        // Ajout → divergence ; puis chip (coche) → divergence à son tour.
        let mut ajoute = reglages::EtatReglages::default();
        ajoute.serveurs = vec![serveur("srv", &[])];
        assert_ne!(cle_config_mcp(&ajoute), cle_config_mcp(&reference), "l'ajout pinse l'identité");
        let mut chip = reglages::EtatReglages::default();
        chip.serveurs = vec![serveur("srv", &["lire"])];
        assert_ne!(cle_config_mcp(&chip), cle_config_mcp(&ajoute), "la chip pinse l'identité");

        // Retrait → divergence.
        let mut retire = reglages::EtatReglages::default();
        retire.serveurs = vec![serveur("srv", &[]), serveur("autre", &[])];
        let sans_autre = reglages::EtatReglages { serveurs: vec![serveur("srv", &[])], ..reglages::EtatReglages::default() };
        assert_ne!(cle_config_mcp(&retire), cle_config_mcp(&sans_autre), "le retrait pinse l'identité");

        // Switch web (miroité par `ConfigurerMcp`, PAS par `Configurer`) + `url_searxng`.
        let mut web = reglages::EtatReglages::default();
        web.searxng = true;
        assert_ne!(cle_config_mcp(&web), cle_config_mcp(&reference), "le switch web pinse l'identité");
        let mut url = reglages::EtatReglages::default();
        url.url_searxng = "http://lan:8080".to_owned();
        assert_ne!(cle_config_mcp(&url), cle_config_mcp(&reference), "l'url SearXNG pinse l'identité");
    }

    /// E12 S2 (revue G4) — [`traduire_gestes_mcp`] : chaque geste émet SA commande moteur ;
    /// ajouter avec champ vide → ZÉRO commande et ZÉRO entrée ; nom trimé avant stockage /
    /// émission (commande TELLE QUE SAISIE) ; même nom → REMPLACE (jamais de doublon) ;
    /// retirer nettoie config + maps transitoires.
    #[test]
    fn traduire_gestes_mcp_chaque_geste() {
        // Explorateur : clic pilule (ou réouverture avec `voir_mcp`) → `ExplorerServeursMcp`.
        let mut reglages = reglages::EtatReglages::default();
        let mut gestes = rail::GestesPile::default();
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.explorer_mcp = true;
        traduire_gestes_mcp(&mut reglages, &mut gestes, |c| cmds.push(c));
        assert!(matches!(cmds.as_slice(), [EngineCommand::ExplorerServeursMcp]), "explorer → une seule commande");
        assert!(!gestes.explorer_mcp, "geste consommé");

        // Tester → `TesterServeurMcp` (config inchangée).
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.tester_mcp = Some("srv".to_owned());
        traduire_gestes_mcp(&mut reglages, &mut gestes, |c| cmds.push(c));
        assert!(matches!(cmds.as_slice(), [EngineCommand::TesterServeurMcp { serveur }] if serveur == "srv"));

        // Ajouter valide : entrée config immédiate + `AjouterServeurMcp` + ajout en attente.
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.ajouter_mcp = Some(("srv".to_owned(), "python3 x.py".to_owned()));
        traduire_gestes_mcp(&mut reglages, &mut gestes, |c| cmds.push(c));
        assert!(matches!(cmds.as_slice(), [EngineCommand::AjouterServeurMcp { nom, commande }] if nom == "srv" && commande == "python3 x.py"));
        assert_eq!(reglages.serveurs.len(), 1, "entrée config immédiate");
        assert_eq!(reglages.serveurs[0].commande, "python3 x.py");
        assert_eq!(reglages.mcp_ajouts_en_cours, vec!["srv".to_owned()]);

        // Garde champ vide : ZÉRO commande, ZÉRO entrée config (doublée peinture).
        let mut reglages2 = reglages::EtatReglages::default();
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.ajouter_mcp = Some(("   ".to_owned(), "python3 x.py".to_owned()));
        traduire_gestes_mcp(&mut reglages2, &mut gestes, |c| cmds.push(c));
        gestes.ajouter_mcp = Some(("srv".to_owned(), "  ".to_owned()));
        traduire_gestes_mcp(&mut reglages2, &mut gestes, |c| cmds.push(c));
        assert!(cmds.is_empty(), "champ vide → aucune commande");
        assert!(reglages2.serveurs.is_empty() && reglages2.mcp_ajouts_en_cours.is_empty());

        // Nom trimé AVANT stockage/émission ; commande TELLE QUE SAISIE (spec).
        let mut reglages3 = reglages::EtatReglages::default();
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.ajouter_mcp = Some(("  srv  ".to_owned(), " python3 x.py ".to_owned()));
        traduire_gestes_mcp(&mut reglages3, &mut gestes, |c| cmds.push(c));
        assert!(matches!(cmds.as_slice(), [EngineCommand::AjouterServeurMcp { nom, commande }] if nom == "srv" && commande == " python3 x.py "), "nom trimé, commande intacte");
        assert_eq!(reglages3.serveurs[0].nom, "srv", "nom persisté trimé");

        // Même nom présent → REMPLACE (sémantique S1) — jamais de doublon en config.
        reglages3.serveurs[0].outils_coches = vec!["lire".to_owned()];
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.ajouter_mcp = Some(("srv".to_owned(), "nouvelle.py".to_owned()));
        traduire_gestes_mcp(&mut reglages3, &mut gestes, |c| cmds.push(c));
        assert_eq!(reglages3.serveurs.len(), 1, "remplacement, pas de doublon");
        assert_eq!(reglages3.serveurs[0].commande, "nouvelle.py");
        assert!(reglages3.serveurs[0].outils_coches.is_empty(), "entrée remplacée neuve");

        // Retirer : config + maps transitoires nettoyées + `RetirerServeurMcp`.
        reglages3.mcp_etats.insert("srv".to_owned(), bmad_engine::mcp::EtatServeurMcp::Arrete { raison: "x".to_owned() });
        reglages3.mcp_verdicts.insert("srv".to_owned(), bmad_engine::mcp::VerdictSonde::Connecte { outils: 1 });
        let mut cmds: Vec<EngineCommand> = Vec::new();
        gestes.retirer_mcp = Some("srv".to_owned());
        traduire_gestes_mcp(&mut reglages3, &mut gestes, |c| cmds.push(c));
        assert!(matches!(cmds.as_slice(), [EngineCommand::RetirerServeurMcp { serveur }] if serveur == "srv"));
        assert!(reglages3.serveurs.is_empty() && reglages3.mcp_etats.is_empty() && reglages3.mcp_verdicts.is_empty() && reglages3.mcp_ajouts_en_cours.is_empty());

        // Aucun geste → ZÉRO commande (le boot n'émet que le miroir, INV-1).
        let mut cmds: Vec<EngineCommand> = Vec::new();
        traduire_gestes_mcp(&mut reglages3, &mut gestes, |c| cmds.push(c));
        assert!(cmds.is_empty());
    }
}

/// Loopback 1 (EDIT_INVALIDATION) — cœur pur de la règle : un résultat de ping affiché ne prouve
/// que la configuration vécue au lancement (INV-2 stricte). Divergence champs↔snapshot avec état
/// `Repondu` (succès OU échec — même principe d'honnêteté) → « jamais testé » : le vert ne signale
/// plus qu'une configuration jamais testée ; pas de quatrième état, `JamaisTeste` est réutilisé.
fn ping_a_invalider(
    snapshot: Option<&(String, String, u64)>,
    etat: &ping::EtatPing,
    url: &str,
    cle: &str,
    timeout_s: u64,
) -> bool {
    let Some((s_url, s_cle, s_timeout)) = snapshot else {
        return false; // jamais de ping lancé : rien à invalider.
    };
    matches!(etat, ping::EtatPing::Repondu(_))
        && (url != s_url.as_str() || cle != s_cle.as_str() || timeout_s != *s_timeout)
}

/// État du panneau face-pop (E01-REQ-06) : None = retiré de l'écran ; sinon horodatage
/// d'ouverture, et éventuellement début de fermeture + pose instantanée au déclenchement
/// (continuité même si Échap arrive en pleine ouverture).
#[derive(Default)]
struct FacePopState {
    opened_at: Option<std::time::Instant>,
    closing_started: Option<(std::time::Instant, FacePopPose)>,
}

/// Pose du panneau à un instant t, dans les unités CSS de la track dwPop.
#[derive(Clone, Copy)]
struct FacePopPose {
    scale: f32,
    ry_deg: f32,
    tx_pct: f32,
    ty_pct: f32,
    opacity: f32,
}

impl eframe::App for BmaStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // E03-REQ-01 : chaque snapshot vN déposé en file par le thread de réveil remplace
        // l'état affiché en entier (remplacement idempotent par version plus récente — la
        // prochaine rafale répare tout event perdu). Le repaint est armé par le thread lui-même
        // à la réception : cette frame consomme la file.
        let received = self
            .pending_snapshots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect::<Vec<_>>();
        for snapshot in received {
            if snapshot.version > self.catalog_version {
                self.catalog = snapshot.state;
                self.catalog_version = snapshot.version;
                // Slice E03-REQ-03 — la fraîcheur affichée est celle du snapshot APPLIQUÉ :
                // elle avance à chaque rafale live (l'AC exige l'horodatage des données
                // réellement affichées, jamais un horloge murale déconnectée).
                self.data_taken_at = snapshot.taken_at;
            }
        }

        // Slice E04-REQ-02 — même pompage pour la file ARBRES : remplacement idempotent par vN
        // plus récent (le repaint est armé par le thread de réveil à la réception).
        let recu_arbres = self
            .pending_arbres
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect::<Vec<_>>();
        for snapshot in recu_arbres {
            if snapshot.version > self.arbres_version {
                self.arbres = snapshot.state;
                self.arbres_version = snapshot.version;
            }
        }

        // Slice S2 (E04-REQ-03) — même pompage pour la file DOCUMENTS : remplacement idempotent
        // par vN plus récent (INV-3 ; le repaint est armé par le thread de réveil à la réception).
        let recu_docs = self
            .pending_docs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect::<Vec<_>>();
        for snapshot in recu_docs {
            if snapshot.version > self.docs_version {
                self.docs = snapshot.state;
                self.docs_version = snapshot.version;
            }
        }

        // E06 — pompage des EngineEvents du thread de réveil : la glu du pompage vit dans le pont
        // testé (`pont::pomper_evenements`, AD-19) — ordre de la file préservé, règle d'or
        // (`chat::appliquer`), mapping vivacité (INV-2) et flag rescan (AI-6 fondu) gardés par
        // `tests_pont`. Le repaint est armé par le thread à la réception ; celui-ci est un filet.
        let recu_engine: Vec<EngineEvent> = self
            .pending_events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect();
        pont::pomper_evenements(
            &mut pont::EtatPompage {
                chat: self.chat.as_mut(),
                vivantes: &mut self.sessions.vivantes,
                a_rescanner: &mut self.sessions_a_rescanner,
                // E12 S2 — bras MCP : `ServeurMcpEtat`/`ServeurMcpOutils` consommés par la
                // fonction PURE `reglages::appliquer_evt_mcp` (ordre de la file préservé).
                mcp: Some(&mut self.reglages),
            },
            &recu_engine,
        );
        if !recu_engine.is_empty() {
            ctx.request_repaint();
        }
        // E06 — repaint continu tant qu'un tour vit (trois points 1.6 s, caret pulsé, « Arrêt en
        // cours… ») : ces pulsations sont échantillonnées au mur — elles ne peuvent jamais
        // attendre un event moteur ou un geste pour se poursuivre.
        if self.chat.as_ref().is_some_and(|c| c.phase != chat::Phase::Repos) {
            ctx.request_repaint();
        }

        // E10-REQ-03 — requalification de la palette à l'OUVERTURE et à chaque vN du watcher
        // STRICTEMENT SUPÉRIEUR au dernier build (un skill installé pendant que la palette est
        // ouverte apparaît — contrat E10-REQ-03) ; roster rescan live à chaque build (INV-3).
        // Le PRÉDICAT est pur et testé (`palette::palette_requalifiee` — audit matrice step-03) ;
        // le call site reste le seul juge : il fournit SES versions (snapshot watch vs build).
        let palette_ouverte = self.nav.couches.contains(&rail::Couche::Palette);
        if palette::palette_requalifiee(
            palette_ouverte,
            self.palette_ouverte_avant,
            self.catalog_version,
            self.palette.version_built,
        ) {
            self.reconstruire_palette();
        }
        self.palette_ouverte_avant = palette_ouverte;

        // E06-REQ-03 (S2) — rescan du ledger à l'OUVERTURE du panneau Sessions et à chaque fin
        // de tour (INV-3 : lecture directe du disque, jamais de store) ; le roster résout les
        // noms d'affichage. Dossier absent = état vide contractuel, jamais de panic.
        {
            let sessions_ouverte = self.nav.couches.contains(&rail::Couche::Attente(rail::SESSIONS));
            if (sessions_ouverte && !self.sessions_ouverte_avant) || self.sessions_a_rescanner {
                let roster =
                    bmad_core::scanner_roster(&self.racine_projet.join(".agents").join("skills")).membres;
                self.sessions.lignes = rail::rescanner_ledgers(&self.racine_projet, &roster);
                self.sessions_a_rescanner = false;
            }
            self.sessions_ouverte_avant = sessions_ouverte;
        }

        // Slice S2 (E05-REQ-03/04) — pompage du canal ping : le résultat du ping en vol remplace
        // l'état (un 2e clic ne relance jamais de ping — garde EnCours dans `ping::lancer_ping`).
        // Au succès, si le défaut persisté ne figure pas dans la liste vérifiée la sélection est
        // vidée ici (matrice gelée DEFAULT_PERSIST : jamais d'invalide muet ni de saisie libre).
        while let Ok(resultat) = self.ping_rx.try_recv() {
            if let Ok(rep) = &resultat {
                if !self.reglages.modele.is_empty()
                    && !rep.modeles.iter().any(|m| m == &self.reglages.modele)
                {
                    self.reglages.modele.clear();
                }
            }
            self.ping = ping::EtatPing::Repondu(resultat);
        }
        // Loopback 1 (EDIT_INVALIDATION) — édition de url/clé/timeout_s après une réponse (succès
        // ou échec) : l'état ping revient à « jamais testé » (dot/wording/latence, tag « ✓ Vérifié
        // par le ping » et liste vérifiée disparaissent ; le défaut persisté réapparaît inerte).
        // Jamais de faux vert : le vert ne prouve que la configuration affichée (INV-2 stricte).
        if ping_a_invalider(
            self.ping_snapshot.as_ref(),
            &self.ping,
            &self.reglages.url,
            &self.reglages.cle,
            self.reglages.timeout_s,
        ) {
            self.ping = ping::EtatPing::JamaisTeste;
            self.ping_snapshot = None;
        }
        // Pulse « Test en cours… » : redessiner chaque frame tant que le ping est en vol
        // (l'anneau pulsé est échantillonné au mur côté peinture).
        if matches!(self.ping, ping::EtatPing::EnCours) {
            ctx.request_repaint();
        }
        // E12 S2 — repaint continu tant qu'une sonde MCP vit (le dot pulsé est échantillonné au
        // mur — même idiome que le ping) : l'onglet MCP doit rester pulsé sans event moteur.
        if self.nav.couches.contains(&rail::Couche::Reglages)
            && self.reglages.mcp_verdicts.values().any(|v| matches!(v, bmad_engine::mcp::VerdictSonde::EnCours))
        {
            ctx.request_repaint();
        }

        // E07-REQ-04 — carte gate capacité : pompage du canal typé de l'évaluation en vol
        // (verdict appliqué / cause citable affichée — un échec est signalé, jamais masqué, INV-2),
        // repaint continu tant qu'EnCours (la pulsation est échantillonnée au mur).
        if self.gate.en_cours {
            let resultat = self.gate_rx.as_ref().and_then(|rx| rx.try_recv().ok());
            if let Some(resultat) = resultat {
                match resultat {
                    Ok(verdict) => self.gate.verdict = Some(verdict),
                    Err(cause) => self.gate.erreur = Some(cause.message()),
                }
                self.gate.en_cours = false;
                self.gate_rx = None;
            }
            ctx.request_repaint();
        }
        // E07-REQ-06 — fraîcheur de la carte : relecture directe du fichier verdict chaque frame
        // où la couche Réglages est ouverte + au changement de `modele` (INV-3 « relecture
        // directe » ; ~300 o — coût négligeable devant la frame egui). Un run CLI externe pendant
        // que l'app est ouverte se réaffiche sans geste ; fichier corrompu = pas de verdict.
        {
            let couche_reglages_ouverte = self.nav.couches.contains(&rail::Couche::Reglages);
            let modele_change = self.gate.modele_suivi != self.reglages.modele;
            if couche_reglages_ouverte || modele_change {
                if modele_change {
                    // Un échec survenu sur le modèle A ne traîne pas à côté du verdict fraîchement
                    // relu du modèle B — l'erreur porte sur un geste lancé SUR un modèle donné.
                    self.gate.erreur = None;
                }
                self.gate.verdict = reglages::lire_verdict_file(&self.racine_projet, &self.reglages.modele);
                self.gate.modele_suivi = self.reglages.modele.clone();
            }
        }

        // E05-REQ-07 — persistance de la config (premier writer runtime du cockpit) : l'état
        // Réglages est sérialisé chaque frame ; écriture disque UNIQUEMENT quand il diverge de
        // la référence chargée — aucune écrasature avant une édition explicite, et jamais sous
        // `_bmad/` (chemin résolu hors repo par construction, module `reglages`).
        {
            let serialise = reglages::serialiser(&self.reglages);
            if serialise != self.reglages_ref && !self.reglages_ecriture_bloquee {
                match reglages::enregistrer(&serialise) {
                    Ok(()) => self.reglages_ref = serialise,
                    Err(e) => {
                        eprintln!("Réglages : config non persistée ({e}) — l'app continue avec les valeurs en mémoire.");
                        self.reglages_ecriture_bloquee = true;
                    }
                }
            }
        }

        // E06 — édition de la config d'inférence (url/clé/timeout_s) : `Configurer` est RENVOYÉE
        // au moteur (il ne lit JAMAIS la config app lui-même). Trace distincte de `reglages_ref` :
        // même si l'écriture disque est bloquée, la config effective suit l'édition en mémoire.
        {
            let config = cle_config(&self.reglages);
            if config != self.config_envoyee {
                let _ = self.engine_tx.send(EngineCommand::Configurer {
                    url: self.reglages.url.clone(),
                    cle: self.reglages.cle.clone(),
                    timeout_s: self.reglages.timeout_s,
                    budget_calibre: self.reglages.budget_calibre,
                    seuil_compactage_pct: Some(self.reglages.seuil_compactage),
                    methode_compactage: Some(self.reglages.methode_compactage),
                    automatisme_compactage: Some(self.reglages.compactage_automatique),
                });
                self.config_envoyee = config;
            }
        }

        // E12 S2 — édition de la config MCP (chips, ajout, retrait, switch web) : `ConfigurerMcp`
        // COMPLET (serveurs + recherche_web + url_searxng) est RENVOYÉ à chaque divergence
        // d'identité (AD-21 — même idiomme que `Configurer` ci-dessus). L'écriture disque est
        // bloquée ? le miroir suit l'état EN MÉMOIRE (idiome E06 existant).
        {
            let config_mcp = cle_config_mcp(&self.reglages);
            if config_mcp != self.mcp_envoyee {
                let _ = self.engine_tx.send(EngineCommand::ConfigurerMcp {
                    serveurs: self.reglages.serveurs.clone(),
                    recherche_web: self.reglages.searxng,
                    url_searxng: self.reglages.url_searxng.clone(),
                });
                self.mcp_envoyee = config_mcp;
            }
        }

        // --- E03-REQ-05/06 : raccourcis globaux + pile Esc du chrome de navigation -------------
        let maintenant = std::time::Instant::now();
        if self.nav.rail_en_mouvement(maintenant) {
            ctx.request_repaint(); // glissement .3 s D1 : redessiner chaque frame jusqu'au terme.
        }
        {
            let mod_nav = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            if mod_nav && ctx.input(|i| i.key_pressed(egui::Key::K)) {
                // Chrome bloqué tant que la couche face-pop est ouverte (backdrop plein écran du
                // comp `.ovl` capture le pointeur) — le clavier suit la même règle pour ne pas
                // empiler sous un backdrop.
                if self.facepop.opened_at.is_none() {
                    self.nav.ouvrir_palette();
                    // E10-REQ-03 — (ré)ouverture : effacer toute copie/fermeture résiduelle d'une
                    // session précédente (sinon un Ctrl+K après copie→fermeture retomberait sur
                    // le pop immédiat ou un vieux pied « Copié … »). Tous les chemins de
                    // ré-ouverture passent par ici — y compris après un pop par `Esc`.
                    self.palette.ouvrir();
                    // E10-REQ-03 — requalification IMMÉDIATE : le premier frame paint déjà la
                    // liste réelle (pas de liste périmée le temps d'un frame).
                    self.reconstruire_palette();
                }
            }
            if mod_nav && ctx.input(|i| i.key_pressed(egui::Key::B)) {
                self.nav.basculer_rail(maintenant); // D1 — replie/déplie le rail (idiome comp).
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
            tab_cycle_anneau(ctx, &mut self.nav);
        }
        // E08 S4 (ligne clavier V8) — branchement nav↔approbation par frame : les deux stops de
        // décision n'existent QUE pendant une attente d'approbation COMPLÈTE et panneau chat au
        // dessus (même borne que le clic — jamais de geste délibéré à l'aveugle).
        let attente_approbation = self
            .chat
            .as_ref()
            .and_then(|c| c.approbation.as_ref())
            .is_some_and(|a| a.complet);
        let chat_au_dessus = self.nav.couches.last() == Some(&rail::Couche::Chat);
        self.nav.set_approbation_attendue(attente_approbation && chat_au_dessus);

        // E08 S4 (finding F7 — réconciliation des deux systèmes de focus) : le composeur focusé
        // egui EST la saisie réelle. L'anneau ne reste jamais sur un bouton de décision pendant
        // qu'il l'est — miroir de [`tab_cycle_anneau`] (Tab relâche le composeur) : ici la
        // saisie relâche l'anneau, donc « pas d'auto-approbation pendant la saisie » est
        // structurel — tant que le composeur est focusé, l'anneau n'y est pas et `Entrée` lui
        // appartient (gel composer ; la réconciliation tourne la frame suivante après un clic
        // composeur — frame transitoire pincée par `saisie_reelle_relache_l_anneau_aucune_decision`,
        // revue indépendante b16e5802). Le garde `focus_compositeur` de [`decision_entree`] reste
        // la seconde serrure (INV-1) ; le signal qu'il reçoit est désormais honnête.
        let composeur_engage = ctx.memory(|m| m.has_focus(egui::Id::new("chat_composer")));
        if composeur_engage {
            self.nav.relacher_focus_decision();
        }

        // E10-REQ-03 — tant que la Palette est AU-DESSUS (sommet de pile, mot du plan), la
        // capture texte lui appartient : tout widget egui focusé relâche le focus (précédent
        // `tab_cycle_anneau` — F7). Une palette ENTERRÉE sous un panneau ne relâche RIEN : la
        // frappe dans ce panneau lui appartient (sinon plus aucune saisie possible dessous).
        if self.nav.couches.last() == Some(&rail::Couche::Palette) {
            if let Some(id) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        }

        // `Entrée` sur un bouton de décision focusé = LE MÊME geste que le clic (mêmes
        // `GestesChat` → pont → moteur) ; consommé après la peinture des couches, ci-dessous.
        // La sémantique de routage vit dans [`decision_entree`] (pure, table de vérité testée).
        let mut entree_decision: Option<bool> = None;
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            // Garde face-pop en miroir de Ctrl+K ci-dessus : les couches peignent désormais
            // AU-DESSUS du face-pop (Area Order::Middle > panneaux) — empiler une couche sur un
            // face-pop ouvert masquerait ce dernier ; chrome bloqué tant que la couche est ouverte.
            let facepop_ouvert = self.facepop.opened_at.is_some();
            if !facepop_ouvert {
                if let Some(rail::Stop::Rail(i)) = self.nav.focus {
                    self.nav.ouvrir_couche(i); // clic clavier : sélection + placeholder éventuel (D2).
                }
            }
            // Le composeur engagé gagne : quand l'utilisateur édite le composeur, `Entrée` lui
            // appartient (gelé en attente d'approbation) — jamais routé vers un focus bandeau
            // périmé d'un Tab précédent. (F7 : après Tab, [`tab_cycle_anneau`] a relâché le
            // focus composeur — ce garde ne décrit plus qu'une saisie réelle, jamais un résidu.)
            entree_decision = decision_entree(self.nav.focus, composeur_engage, facepop_ouvert);
        }
        // Pile Esc : Échap referme la couche du DESSUS ; pile vide → no-op silencieux, jamais
        // d'effet sur le catalogue. Le face-pop E01 lit sa propre touche quand il est seul — les
        // deux ne peuvent pas être ouverts à la fois (garde Ctrl+K ci-dessus + backdrop bloquant).
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !self.nav.couches.is_empty() {
            // E06 — cas spécial : Sessions avec le sélecteur inline affiché = « ← Sessions »
            // (revient au corps placeholder) AVANT de popper la couche — pas de dialog OS, la
            // pile reste peu profonde (contrat E06-REQ-01). Chat ouvert : pop du chat d'abord.
            let selecteur_sessions =
                matches!(self.nav.couches.last(), Some(rail::Couche::Attente(rail::SESSIONS))) && self.sessions.selecteur;
            if selecteur_sessions {
                self.sessions.retour();
            } else {
                self.nav.pop_couche();
            }
        }

        draw_titlebar(ctx);

        // Slice E03-REQ-03 — barre de statut basse 26 px : dot watcher + fraîcheur à gauche,
        // chips raccourcis à droite (toujours visibles ; câblés depuis ce slice).
        draw_status_bar(ctx, self.watcher_armed, &self.catalog, self.data_taken_at);

        // E03-REQ-04 — rail d'activités 64 px entre titlebar et barre de statut (comp `.app`
        // grid `64px|1fr`, footer statusbar pleine largeur en dessous). Largeur échantillonnée :
        // pendant le glissement D1 la colonne se referme et le catalogue se recentre, comme le
        // `transition .3s` de la comp. Facteur nul = rail absent (replié au terme).
        let facteur_rail = self.nav.facteur_rail(maintenant);
        if facteur_rail > 0.01 {
            egui::SidePanel::left("rail")
                .exact_width(rail::RAIL_WIDTH * facteur_rail)
                .resizable(false) // largeur contractuelle — pas de poignée (chrome d'instrument).
                .show_separator_line(false) // bordure droite tracée à la main en token --line.
                .frame(egui::Frame::new().fill(SOFT).inner_margin(egui::Margin::ZERO))
                .show(ctx, |ui| {
                    rail::dessiner_rail(ui, &mut self.nav, &self.sessions);
                });
        }

        let screen = ctx.screen_rect();
        let Self { scroll_offset, tip, facepop, catalog, nav, arbres, sprint, docs, etat_docs, racine_projet, reglages, ping, ping_tx, ping_snapshot, docs_version, engine_tx, chat, sessions, chat_ouvert_at, gate, gate_rx, etat_apercu, palette, .. } = self;
        // Contractuel : toute couche ouverte neutralise le drag du thumb dessous — un
        // geste derrière le voile modifierait la liste hors champ de vision (même raison
        // que le blocage face-pop E01, finding F3 slice REQ-06).
        let couches_ouvertes = !nav.couches.is_empty();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_DARK))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                draw_catalog_surface(ui, rect, scroll_offset, tip, facepop, catalog, couches_ouvertes);
                // Le panneau face-pop couvre TOUT le viewport (backdrop rgba .55 par-dessus
                // la zone titlebar comme dans le comp `.ovl{inset:0}`) : peint en dernier dans
                // le panneau, painter rogné au screen_rect. Mutuellement exclusif avec les
                // couches (chaque backdrop bloque le déclencheur de l'autre) — d'où sa place
                // sous l'Area des couches sans conflit.
                draw_facepop_overlay(ui, screen, facepop);
            });
        // Primitive overlay (E03-REQ-05 + placeholders D2 / palette Ctrl+K) : Area plein écran
        // AU-DESSUS de tous les panneaux (Order::Middle > Background) — la carte Réglages de la
        // géométrie OQ1 (min(1560,98vw)×min(840,90vh)) dépasse le panneau central (le rail
        // l'occupe à gauche) ; un ui rogné au panneau la tronquerait à gauche. Le backdrop
        // plein viewport garde le catalogue INTACT dessous.
        // Slice S2 (E04-REQ-03/04) : les couches Documents et Sessions peignent aussi leur
        // contenu réel — le listing vit dans `docs` (dernier vN appliqué), la Session est un
        // panneau statique dispatché par rail sans état supplémentaire.
        // Slice S1 (E05-REQ-01) : la couche Réglages peinte par le même dispatch — l'état
        // vit dans l'app (persistance), le panneau ne fait que le peindre + porter les gestes.
        // Slice S2 (E05-REQ-03) : le dispatch remonte le clic sur « Tester la connexion » /
        // « Réessayer » — exactement UN GET {url}/models part alors, timeout du champ
        // `timeout_s` (INV-1 : aucun autre chemin n'est jamais ouvert par le flux).
        let mut vue_sprint = tickets_view::VueSprint { arbres, etat: sprint };
        // L'Area overlay n'existe QUE tant qu'une couche est ouverte : le hit-test d'egui
        // (`hit_test.rs`) exclut, pour le pointeur, toutes les couches dessous tout widget d'une
        // couche supérieure dont l'`interact_rect` couvre la zone de recherche — indépendamment
        // de son `sense`. Une Area plein écran permanente rendrait donc catalogue et rail
        // non-cliquables au boot (régression signalée par Gilles le 2026-12-21, après 7b2aa14).
        // Aucune couche ouverte : rien n'est peint, les panneaux gardent le pointeur. Couche
        // ouverte : le backdrop plein viewport bloque le chrome dessous comme contractuel, et
        // les widgets peints DANS l'Area (✕, « Tester la connexion », switch…) reçoivent leurs
        // clics — même couche, ajoutés après le widget « move » de l'Area.
        let mut gestes = rail::GestesPile::default();
        if !nav.couches.is_empty() {
            // E06 — `modele`/`timeout_s` LIVE capturés AVANT l'appel (le bloc vide du chat est
            // re-évalué chaque frame depuis ces valeurs — pas d'impasse périmée).
            // E11 S2 (option A V10) — le budget est TOUJOURS résolu (knob ou défaut du contrat
            // `BUDGET_TOKENS`) : caption + barre affichées en opération normale ; le gate 0-token
            // existant est conservé (la barre reste masquée sans compteur).
            let chat_args = chat.as_mut().map(|c| (c, reglages.modele.clone(), Some(reglages::budget_effectif(&reglages))));
            gestes = egui::Area::new(Id::new("couches_overlay"))
                .fixed_pos(pos2(0.0, 0.0))
                .movable(false)
                // Interactable : sans ça, egui ne suit pas le pointeur sur cette couche —
                // `rect_contains_pointer` (donc le gate molette de `ScrollArea`) est toujours
                // faux dans la couche et les widgets y sont inertes au pointeur (constaté
                // 2026-12-24 : colonne Réglages non défilante, hover=false au debug).
                .show(ctx, |ui| {
                    // L'Area se dimensionne sur son contenu : la allocation plein viewport
                    // garantit un clip screen_rect (pas de blink au premier frame d'ouverture,
                    // resize suivi).
                    ui.allocate_rect(screen, egui::Sense::empty());
                    rail::dessiner_couches(
                        ui,
                        screen,
                        nav,
                        Some(&mut vue_sprint),
                        Some(etat_docs),
                        docs,
                        *docs_version,
                        racine_projet,
                        Some(reglages),
                        Some(ping),
                        Some(gate),
                        // E06 — panneau chat : état porté par l'app + `modele` LIVE + `timeout_s`
                        // pour le wording figé du timeout (capturés ci-dessus).
                        chat_args,
                        sessions,
                        *chat_ouvert_at,
                        // E10-REQ-01 — couche `Couche::Aperçu` : cache porté par l'app, peint par
                        // le dispatch rail (même corps rendu que le drill-down Documents).
                        Some(etat_apercu),
                        // E10-REQ-03 — couche Palette : état porté par l'app (requalifié à
                        // l'ouverture et à chaque vN supérieur), peint par `palette::peindre_palette`.
                        Some(&mut *palette),
                    )
                })
                .inner;
        }
        if gestes.clic_ping {
            // Loopback 1 (EDIT_INVALIDATION) — snapshot de la configuration au lancement :
            // toute édition ultérieure de url/clé/timeout_s invalide le résultat affiché.
            *ping_snapshot = Some((reglages.url.clone(), reglages.cle.clone(), reglages.timeout_s));
            ping::lancer_ping(ctx, ping_tx, ping, &reglages.url, &reglages.cle, reglages.timeout_s);
        }
        if gestes.clic_evaluer && !gate.en_cours && !reglages.modele.is_empty() {
            // E07-REQ-04 — LE SEUL geste consommant des tokens (INV-1) : `ConfigGate` construit
            // depuis l'`EtatReglages` EN MÉMOIRE (décision S1 : aucun lecteur de config dans l'UI)
            // + harnais S1 lancé par canal typé (AD-2). Garde : EnCours ou modele vide → le clic
            // ne part RIEN (le bouton est déjà désactivé peinture — garde structurelle doublée).
            let config = bmad_engine::gate::ConfigGate {
                url: reglages.url.clone(),
                cle_api: reglages.cle.clone(),
                timeout_s: reglages.timeout_s,
                modele: reglages.modele.clone(),
            };
            *gate_rx = Some(bmad_engine::gate::lancer_evaluation(&config, None, racine_projet.clone()));
            gate.en_cours = true;
            gate.erreur = None; // nouvelle tentative : l'ancien échec ne traîne pas à l'écran.
            ctx.request_repaint();
        }
        // --- E08 S2 (AD-19) — les gestes chat sont traduits par le pont testé :
        // `pont::traduire_gestes_chat` pousse la bulle utilisateur exactement une fois à
        // « Envoyer », ZÉRO à « Réessayer » (AD-3) et passe le chat en `Phase::ArretEnCours` à
        // « Annuler » — chaque garantie gardée par `tests_pont` (AGG-7). Le reste du dispatch
        // (sélecteur Sessions, lignes, ping, gate, prefill) reste ici : navigation de pile, pas
        // glu moteur (hors couverture E08-REQ-25/26).
        // E08 S4 (ligne clavier V8) — `Entrée` sur le bouton de décision focusé : MÊME geste que
        // le clic (mêmes champs `GestesChat` → pont → `RepondreApprobation`, id ÉMIS par le moteur).
        if let Some(true) = entree_decision {
            gestes.approuver = true;
        }
        if let Some(false) = entree_decision {
            gestes.refuser = true;
        }
        pont::traduire_gestes_chat(&gestes, &mut *chat, &mut pont::PorteeMoteur(&mut *engine_tx));
        if let Some(texte) = gestes.prefill.take() {
            // Clic carte-suggestion = PRÉ-REMPLIT + focus du composer, JAMAIS d'envoi auto (INV-1).
            if let Some(etat_chat) = chat.as_mut() {
                etat_chat.composer = texte;
                etat_chat.focus_composer = true;
            }
        }
        // E10-REQ-02 — clic sur un lien markdown d'une bulle ASSISTANTE : la cible BRUTE est
        // résolue ici (contrat V2 [ADOPTED], mêmes classes que depuis Documents) : projet →
        // preview partagée empilée AU-DESSUS du chat ; hors projet → refus FAINT au fil ;
        // externe/ancre → RIEN (jamais d'app externe lancée). Le dossier porteur d'une bulle
        // est la racine ouverte (le fil n'est pas un fichier — même discipline que le listing).
        if let Some(cible) = gestes.lien_bulle.take() {
            // La résolution vit dans `documents_view::appliquer_clic_lien_bulle` (pure, testée
            // sur les 4 classes — VG-A/IA-08) ; le shell ne fait que l'appliquer.
            documents_view::appliquer_clic_lien_bulle(
                // Reborrow explicite : `etat_apercu` vient de la déstructuration `let Self { … } = self`
                // (mode de liaison `ref mut`) — on réemprunte le pointé, jamais le lien lui-même.
                &mut *etat_apercu,
                &mut nav.couches,
                chat.as_mut(),
                &cible,
                racine_projet,
                *docs_version,
            );
            ctx.request_repaint();
        }
        if gestes.ouvrir_reglages {
            if !nav.couches.contains(&rail::Couche::Reglages) {
                nav.couches.push(rail::Couche::Reglages);
                // INV-1 (figé) — « CHAQUE affichage » de l'onglet MCP déclenche listing + sondes :
                // rouvrir Réglages avec `voir_mcp` déjà vrai EST un affichage de l'onglet — même
                // chemin que le clic pilule (levé ici, consommé par le dispatch MCP juste en dessous).
                if reglages.voir_mcp {
                    gestes.explorer_mcp = true;
                }
            }
            ctx.request_repaint();
        }
        // --- E12 S2 — gestes de l'onglet « Serveurs MCP » : traduits par la fonction PURE
        // [`traduire_gestes_mcp`] (tests unitaires par geste) en commandes moteur + mutations de
        // la config POSSÉDÉE par l'UI (AD-18/C-2 — le moteur ne l'écrit jamais).
        // Les événements ont déjà été pompés AVANT ce dispatch dans la MÊME frame (ordre main.rs
        // — Design Notes : la fenêtre de course cache/sonde converge par l'inventaire poussé).
        traduire_gestes_mcp(reglages, &mut gestes, |commande| {
            let _ = engine_tx.send(commande);
        });
        if gestes.nouvelle_conversation {
            sessions.entrer_selecteur(racine_projet); // scan live du roster (INV-3) + corps en place.
            ctx.request_repaint();
        }
        if let Some(i) = gestes.agent_choisi {
            let infos = sessions.roster.get(i).map(|m| (m.code.clone(), m.name.clone(), m.title.clone(), m.skill.clone()));
            if let Some((code, name, title, skill)) = infos {
                // Sémantique CONTINUE E06 conservée (E09) : une NOUVELLE conversation porte la
                // clé `SESSION_CLE` — un panneau déjà ouvert CONTINUE la conversation ; l'état
                // (et le handle moteur au premier envoi) ne naît qu'à la première ouverture.
                // Le skill présent sur disque est vérifié honnêtement (carte conditionnelle),
                // même si le filtre roster P3 le garantit.
                if chat.is_none() {
                    let skill_sur_disque = racine_projet.join(".agents").join("skills").join(&skill).is_dir();
                    let modele = reglages.modele.clone();
                    *chat = Some(chat::EtatChat::nouveau(
                        &code,
                        &name,
                        &title,
                        skill_sur_disque,
                        chat::SESSION_CLE,
                    ));
                    let _ = engine_tx.send(EngineCommand::OuvrirSession {
                        session: chat::SESSION_CLE.to_owned(),
                        agent: code.to_string(),
                        modele,
                        reprise: None, // nouvelle conversation (le fichier naît au premier envoi).
                        selection_mcp: None, // E12 S1 : pas de surface override UI (S2) — défaut miroité seul.
                    });
                }
                if !nav.couches.contains(&rail::Couche::Chat) {
                    nav.couches.push(rail::Couche::Chat);
                }
                sessions.selecteur = false;
                *chat_ouvert_at = Some(std::time::Instant::now()); // tween d'ouverture 150 ms.
            }
            ctx.request_repaint();
        }
        if gestes.retour_sessions {
            sessions.retour();
            ctx.request_repaint();
        }
        // E06-REQ-03 (S2) → E09-REQ-11 — clic sur une ligne Sessions : ouvrir / reprendre le
        // chat, chaque ligne portant SA clé. Ligne VIVANTE : le handle vit déjà — zéro appel
        // moteur (INV-1) ; le panneau lié À CETTE session survit (réouverture conservatrice E06),
        // sinon relecture du ledger + liaison à la clé du handle. Ligne morte : « Reprendre »
        // (Q1 Gilles 2026-12-22) sur SA clé (l'id de son ledger) — le premier envoi CONTINUE le
        // MÊME fichier, JAMAIS celui d'une autre ligne vivante.
        if let Some(i) = gestes.ligne_session {
            let clic = sessions.lignes.get(i).map(|l| (l.id.clone(), l.resume.agent.clone()));
            if let Some((id, agent)) = clic {
                // E8 → E09 : la décision (réouverture conservatrice vs re-liaison vs reprise) et
                // la commande de reprise vivent dans la fonction PURE `rail::decision_clic_ligne`
                // — la suite garde toutes les garanties du critère (3) : zéro appel moteur sur
                // ligne vivante, reprise sur la clé de LA ligne, et comparaison de liaison testée
                // (mutations AD-19 : inverser la clé ou la liaison doit rendre la suite rouge).
                // Le shell ne fait que CONSOMMER la décision (AD-19).
                let decision = rail::decision_clic_ligne(
                    &sessions.vivantes,
                    &id,
                    chat.as_ref().map(|c| c.session_cle.as_str()),
                    agent.clone(),
                    reglages.modele.clone(),
                );
                match decision {
                    // Ligne VIVANTE, panneau déjà lié À CETTE session : état conservatif E06
                    // intact, seule la couche est rouverte. Zéro appel moteur (INV-1).
                    rail::DecisionClicLigne::Rouvrir => {
                        if !nav.couches.contains(&rail::Couche::Chat) {
                            nav.couches.push(rail::Couche::Chat);
                            *chat_ouvert_at = Some(std::time::Instant::now());
                        }
                    }
                    // Ligne VIVANTE, panneau lié ailleurs (ou fermé) : relecture du ledger de LA
                    // ligne (INV-3) + liaison du panneau à la clé du handle + `session_creee`
                    // posé SUR PREUVE (`rail::lier_panneau_vivant`, pur et testé) — nécessaire
                    // pour que « ■ Arrêter » agisse sur la session cliquée (démo S3) et que
                    // REQ-12 tienne. Limite acceptée (Design Notes) : une relecture en plein
                    // stream montre l'état committed du disque, les Delta suivants s'ajoutent à
                    // l'arrivée (règle d'or). Zéro appel moteur (INV-1).
                    rail::DecisionClicLigne::Relier { cle } => {
                        let roster =
                            bmad_core::scanner_roster(&racine_projet.join(".agents").join("skills")).membres;
                        let mut etat_chat = chat_li_a_son_ledger(racine_projet, &roster, &id, &agent, &cle);
                        rail::lier_panneau_vivant(&mut etat_chat, &sessions.vivantes);
                        *chat = Some(etat_chat);
                        if !nav.couches.contains(&rail::Couche::Chat) {
                            nav.couches.push(rail::Couche::Chat);
                            *chat_ouvert_at = Some(std::time::Instant::now());
                        }
                    }
                    // Ligne morte : « Reprendre » (Q1 Gilles 2026-12-22) : chat relu en K4 (fil
                    // depuis le ledger, 3e temps de l'arc, composer actif) lié à SA clé ; la
                    // commande porte l'id de SON ledger. Zéro appel avant `Envoyer` (INV-1) —
                    // `OuvrirSession` ne crée rien, seul le moteur ré-attache au premier envoi.
                    rail::DecisionClicLigne::Reprendre { cle, commande } => {
                        let roster =
                            bmad_core::scanner_roster(&racine_projet.join(".agents").join("skills")).membres;
                        let etat_chat = chat_li_a_son_ledger(racine_projet, &roster, &id, &agent, &cle);
                        *chat = Some(etat_chat);
                        let _ = engine_tx.send(commande);
                        if !nav.couches.contains(&rail::Couche::Chat) {
                            nav.couches.push(rail::Couche::Chat);
                        }
                        sessions.selecteur = false;
                        *chat_ouvert_at = Some(std::time::Instant::now());
                    }
                }
            }
            ctx.request_repaint();
        }
        // Slice S3 (E05-REQ-08 CLOSE_X) — le ✕ du comp referme la couche du dessus,
        // exactement comme Esc (même pop de pile + repaint).
        if gestes.fermer {
            nav.pop_couche();
            ctx.request_repaint();
        }
    }
}

/// E06/AD-5 + acceptation E06-REQ-02 — fermeture de la fenêtre : l'app envoie `Quitter` et attend
/// l'acquit du thread moteur, pour que `session_end{raison:"app_exit"}` soit écrit AVANT l'arrêt
/// (vérifiable par `cat _bmad-output/chat/*.jsonl`). eframe 0.31 n'expose pas de hook `on_close` —
/// Drop EST le mécanisme : la fenêtre fermée drop l'app.
impl Drop for BmaStudioApp {
    fn drop(&mut self) {
        let _ = self.engine_tx.send(EngineCommand::Quitter);
        let _ = self.engine_fini.recv_timeout(std::time::Duration::from_secs(3));
    }
}

/// Surface du catalogue scrollable + scrollbar overlay dessinée par l'app (contrat UX :
/// 8 px, rail transparent, thumb pilule `--line`, jamais de barre système — rendu
/// wgpu/egui intégral). Contenu depuis E02-REQ-05 : le scan réel du `.agents/skills/`
/// du projet ouvert — une ligne par entrée, nom résolu en TEXT au style de ligne P1.
fn draw_catalog_surface(
    ui: &mut egui::Ui,
    rect: Rect,
    offset: &mut f32,
    tip: &mut TipState,
    facepop: &mut FacePopState,
    catalog: &Catalog,
    couches_ouvertes: bool, // pile overlay E03-REQ-05 : neutralise le drag du thumb dessous.
) {
    let p = ui.pixels_per_point();

    // Hauteur de ligne réemployée telle quelle du style validé au gate P1.
    const ROW_H: f32 = 36.0;
    let row_h = ROW_H * p;
    // Une ligne par entrée du scan réel — le décompte vient du disque, jamais épinglé ici.
    let n_rows = match catalog {
        Catalog::Entries(entries) => entries.len(),
        Catalog::RootErr(_) => 0,
    };
    let content_h = (n_rows as f32) * row_h;
    let view_h = rect.height();

    // La molette ne scrolle que pointeur posé sur la surface ; le drag du thumb porte son propre delta.
    // Ctrl/Cmd+molette est l'idiome zoom (egui comme navigateur) — ce geste ne doit pas
    // scroller la liste : `raw_scroll_delta` s'accumule avant ce filtrage chez egui,
    // donc on écarte nous-mêmes le cas zoom.
    let surf_resp = ui.interact(rect, Id::new("demo_surface"), Sense::hover());
    if surf_resp.hovered() {
        let zoom_mod = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
        if !zoom_mod {
            *offset -= ui.input(|i| i.raw_scroll_delta.y);
        }
    }

    let overflow = (content_h - view_h).max(0.0);
    *offset = offset.clamp(0.0, overflow);

    // E01-REQ-05 : déclencheur hover détecté ce frame (une seule ligne par frame).
    let mut hovered_now: Option<usize> = None;

    // Contenu peint avec le painter rogné à la surface : les lignes défilent contre l'offset.
    {
        let clipped = ui.painter().with_clip_rect(rect);

        match catalog {
            Catalog::RootErr(err) => {
                // E02-REQ-05 ERROR_CASE : racine illisible ou `.agents/skills/` absent —
                // message explicite dans la zone de contenu ; chrome intact, aucune panic.
                // Même politique de troncature que les lignes d'artefacts (revue slice 5) :
                // jamais de coupe silencieuse au clip-rect sans « … » indicateur.
                clipped.text(
                    pos2(rect.left() + 16.0 * p, rect.top() + 24.0 * p),
                    egui::Align2::LEFT_CENTER,
                    tronquer(&format!("Catalogue indisponible — {err}"), MAX_CAUSE_CHARS),
                    egui::FontId::new(13.5, egui::FontFamily::Proportional),
                    TEXT,
                );
            }
            Catalog::Entries(entries) => {
                // Lignes visibles uniquement : bornes calculées depuis l'offset courant.
                let first = ((*offset / row_h).floor().max(0.0)) as usize;
                let last = (((*offset + view_h) / row_h).ceil()).min(n_rows as f32) as usize;
                // Itération par référence sur la fenêtre visible (pas d'indexation redondante).
                for (i, entry) in entries.iter().enumerate().skip(first).take(last - first) {
                    let y_top = rect.top() + (i as f32) * row_h - *offset;

                    match &entry.result {
                        // Nom résolu du skill, style de ligne P1 réemployé tel quel.
                        Ok(skill) => {
                            clipped.text(
                                pos2(rect.left() + 16.0 * p, y_top + row_h / 2.0),
                                egui::Align2::LEFT_CENTER,
                                skill.name.as_str(),
                                egui::FontId::new(13.5, egui::FontFamily::Proportional),
                                TEXT,
                            );
                        }
                        // OQ2 (tranché Gilles 2026-12-19) : ligne d'erreur VISIBLE portant
                        // la cause typée — l'isolation par artefact de REQ-04 reste observable
                        // à l'écran ; aucun skill cassé ne disparaît en silence. Composition
                        // avec les tokens existants : nom du dossier en TEXT, cause en statut
                        // « à risque » (const RISK). Pas de déclencheur tooltip sur ces lignes :
                        // la cause est déjà affichée dans la ligne.
                        Err(err) => {
                            let y_mid = y_top + row_h / 2.0;
                            let x_curs = rect.left() + 16.0 * p;
                            let font = egui::FontId::new(13.5, egui::FontFamily::Proportional);
                            let nom_galley = ui.ctx().fonts(|f| {
                                f.layout_no_wrap(label_dossier(&entry.path), font.clone(), TEXT)
                            });
                            let nom_w = nom_galley.size().x;
                            clipped.galley(
                                pos2(x_curs, y_mid - nom_galley.size().y * 0.5),
                                nom_galley,
                                TEXT,
                            );
                            let cause_galley = ui.ctx().fonts(|f| {
                                f.layout_no_wrap(tronquer(&format!(" — {err}"), MAX_CAUSE_CHARS), font, RISK)
                            });
                            clipped.galley(
                                pos2(x_curs + nom_w, y_mid - cause_galley.size().y * 0.5),
                                cause_galley,
                                RISK,
                            );
                        }
                    }

                    // Séparateur discret en token --line (même bordure que la titlebar).
                    clipped.line_segment(
                        [pos2(rect.left() + 16.0 * p, y_top + row_h), pos2(rect.right(), y_top + row_h)],
                        Stroke::new(p, LINE),
                    );

                    // E01-REQ-05 : déclencheur du tooltip — rect de survol propre à chaque
                    // ligne (peinture et interaction séparées ; la liste reste 100 % app-drawn).
                    // La fente de la scrollbar est exclue pour que le survol/drag du thumb ne
                    // lève pas de popup par-dessus le geste.
                    if entry.result.is_ok() {
                        let trigger = Rect::from_min_max(
                            pos2(rect.left(), y_top),
                            pos2(rect.right() - SB_SLOT * p, y_top + row_h),
                        )
                        .intersect(rect);
                        if trigger.is_positive() {
                            let resp = ui.interact(trigger, Id::new(("skill_row", i)), Sense::hover());
                            if resp.hovered() {
                                hovered_now = Some(i);
                            }
                        }
                    }
                }
            }
        }
    }

    // E01-REQ-06 : chip de déclenchement du face-pop — position fixe en haut à droite de la
    // surface. Les lignes situées dessous perdent survol/tooltip au profit du clic dans sa
    // zone (alloué APRÈS les lignes → priorité pointeur) ; acceptable sur une démo, dit ici.
    let chip_galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            "Déclencher le face-pop".to_owned(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            TEXT,
        )
    });
    let chip_size = egui::vec2(chip_galley.size().x + 26.0 * p, 30.0 * p);
    let chip_rect = Rect::from_min_max(
        pos2(rect.right() - SB_SLOT * p - 10.0 * p - chip_size.x, rect.top() + 10.0 * p),
        pos2(rect.right() - SB_SLOT * p - 10.0 * p, rect.top() + 10.0 * p + chip_size.y),
    );
    let chip_resp = ui.interact(chip_rect, Id::new("facepop_chip"), Sense::click());
    // E01-REQ-07 — état pressé (EXPERIENCE.md « États cliquables ») : la pilule se contracte
    // à .98 du centre pendant le maintien. Au repos s vaut EXACTEMENT 1.0 → chemin, géométrie et
    // galley strictement ceux d'avant ce slice (hash de repos garanti inchangé). Le rect de hit
    // reste pleine taille : un `transform` CSS ne change pas la layout non plus.
    let press_s =
        pressed_scale(ui, Id::new("facepop_chip_press"), chip_resp.is_pointer_button_down_on());
    if press_s >= 1.0 {
        // Pill token DESIGN.md (badges/chips/tabs) : rayon = demi-hauteur.
        ui.painter().rect_filled(
            chip_rect,
            CornerRadius::same((chip_size.y / 2.0).round() as u8),
            if chip_resp.hovered() { P2 } else { PANEL },
        );
        ui.painter().rect_stroke(
            chip_rect,
            CornerRadius::same((chip_size.y / 2.0).round() as u8),
            Stroke::new(p, LINE),
            egui::StrokeKind::Middle,
        );
        let text_pos =
            chip_rect.min + (chip_size - chip_galley.size()) * 0.5;
        ui.painter().galley(text_pos, chip_galley, TEXT);
    } else {
        // Pose pressée/retour : pilule et texte contractés du centre par la même échelle ; le
        // galley est pré-rastérisé puis transformé sommet par sommet (jamais re-layout — V2b).
        let size = chip_size * press_s;
        let shrunk = Rect::from_center_size(chip_rect.center(), size);
        let r = CornerRadius::same((shrunk.height() / 2.0).round() as u8);
        ui.painter().rect_filled(
            shrunk,
            r,
            if chip_resp.hovered() { P2 } else { PANEL },
        );
        ui.painter().rect_stroke(shrunk, r, Stroke::new(p, LINE), egui::StrokeKind::Middle);
        let anchor = chip_rect.min + (chip_size - chip_galley.size()) * 0.5;
        let c = chip_rect.center();
        add_galley_mapped(ui.ctx(), ui.painter(), &chip_galley, anchor, |q| {
            pos2(c.x + press_s * (q.x - c.x), c.y + press_s * (q.y - c.y))
        });
    }
    if chip_resp.clicked() && facepop.opened_at.is_none() {
        facepop.opened_at = Some(std::time::Instant::now());
        facepop.closing_started = None;
    }

    // Thumb overlay : rien n'est peint sous lui (rail transparent comme le comp).
    if overflow > 0.5 {
        let slot_w = SB_SLOT * p;
        let inset = SB_BORDER * p;
        let track_top = rect.top() + inset;
        let track_len = (rect.bottom() - rect.top()) - 2.0 * inset;
        // Proportion vue/contenu comme le navigateur ; plancher de saisie borné par la piste.
        let thumb_len =
            ((view_h / content_h) * track_len).clamp(SB_THUMB_MIN_LEN.min(track_len), track_len);
        let travel = (track_len - thumb_len).max(1.0);
        let ty = track_top + (*offset / overflow) * (track_len - thumb_len);

        // Couche face-pop ouverte : le drag du thumb est neutralisé — egui résout `hits.drag`
        // sans égard aux widgets click-sense posés au-dessus (`hit_test.rs`), donc un backdrop
        // seul ne suffit pas à bloquer le geste ; scroller derrière le voile modifierait la
        // liste hors champ de vision. Le comp CSS (`.drawer-ov{pointer-events:auto}`) bloque
        // tout pareillement — revue quick slice REQ-06, finding F3.
        let overlay_open = facepop.opened_at.is_some() || couches_ouvertes;

        // Interaction ENREGISTRÉE avant la peinture : le drag du thumb porte son propre delta.
        let x_right = rect.right() - inset;
        let thumb_rect = Rect::from_min_max(
            pos2(rect.right() - slot_w + inset, ty),
            pos2(x_right, (ty + thumb_len).min(track_top + track_len)),
        );
        let resp = ui.interact(thumb_rect, Id::new("demo_scrollbar_thumb"), Sense::drag());
        if resp.dragged() && !overlay_open {
            *offset += resp.drag_delta().y * (overflow / travel);
            *offset = offset.clamp(0.0, overflow);
        }

        // Pilule token --line ; rayon = demi-largeur (comp `border-radius:99px`).
        let thumb_w = x_right - thumb_rect.left();
        ui.painter().rect_filled(
            thumb_rect,
            CornerRadius::same((thumb_w / 2.0) as u8),
            LINE,
        );
    }

    // --- Tooltip custom (E01-REQ-05) : délai de survol puis popup dessiné par l'app.
    // Machine à états minimale : entrée dans un déclencheur → horodatage ; sortie ou
    // changement de déclencheur → masquage immédiat ; affichage après 150 ms continus.
    match hovered_now {
        Some(i) if tip.hovered != Some(i) => {
            tip.hovered = Some(i);
            tip.since = std::time::Instant::now();
        }
        None => tip.hovered = None,
        _ => {}
    }
    if let Some(idx) = tip.hovered {
        let elapsed = tip.since.elapsed().as_secs_f64();
        if elapsed < TOOLTIP_DELAY_S {
            // Pointeur immobile : aucune frame ne suivrait des événements souris ;
            // réveiller l'app juste pour que le délai s'écoule jusqu'au bout.
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(
                ((TOOLTIP_DELAY_S - elapsed) * 1000.0) as u64 + 8,
            ));
        } else if let Catalog::Entries(entries) = catalog {
            // Rect écran courant de la ligne déclencheur (dépend du scroll).
            let y_top = rect.top() + (idx as f32) * row_h - *offset;
            let anchor = Rect::from_min_max(
                pos2(rect.left(), y_top),
                pos2(rect.right() - SB_SLOT * p, y_top + row_h),
            );
            if anchor.intersect(rect).is_positive() {
                // E02-REQ-05 : la `description` résolue du skill survolé (frontmatter résolu
                // visible à l'écran) — idiome tooltip réutilisé tel quel, une seule ligne bornée.
                let texte = entries
                    .get(idx)
                    .and_then(|e| e.result.as_ref().ok())
                    .map(|skill| tronquer(&skill.description, MAX_TIP_CHARS))
                    .unwrap_or_default();
                draw_tooltip_custom(ui, anchor, rect, &texte);
            }
        }
    }
}

/// Nom du dossier d'un skill à partir de son chemin `SKILL.md` — sert aux lignes d'erreur
/// (OQ2), où le nom résolu n'existe pas : c'est l'identifiant disquaire le plus proche.
fn label_dossier(chemin_skill: &std::path::Path) -> String {
    chemin_skill
        .parent()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "(artefact sans dossier)".to_owned())
}

/// Tronque `s` à `max` caractères avec « … » quand il dépasse — lignes du catalogue et
/// tooltips tiennent sur une seule ligne (le popup custom ne retourne pas à la ligne).
fn tronquer(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let tete: String = s.chars().take(max).collect();
    format!("{tete}…")
}

/// Cause typée d'un artefact — et message racine « Catalogue indisponible » — bornées pour une
/// ligne du catalogue (les messages IO portent un chemin + l'erreur d'origine ; la surface
/// rognerait de toute façon, tronquer rend coupé net avec indicateur).
const MAX_CAUSE_CHARS: usize = 140;
/// Description bornée pour le tooltip : la fenêtre courante (~1264 pt de surface) absorbe
/// largement cette ligne à 11 px ; au-delà, troncature plutôt que débordement sous la fente.
const MAX_TIP_CHARS: usize = 170;

/// Popup du tooltip custom (E01-REQ-05), tokens du comp `[data-tip]:hover::before`
/// (`dashboard-native.html`) : fond `--p2`, bordure 1 px `--line`, texte `--text`,
/// padding 5×11, radius 8, une seule ligne. Positionné sous le déclencheur aligné à
/// gauche avec un décalage de 12 px (le comp rail le pose à droite ; ici les lignes
/// sont pleine largeur), retourné au-dessus si la place manque en bas, et clampé
/// dans la surface. Aucun widget egui natif (`on_hover_text`) n'est utilisé : le
/// popup est entièrement peint par l'app — conformément au contrat « aucun tooltip
/// OS natif ». Écart acté : le comp impose `font-weight:600` ; egui n'a pas de graisse
/// par FontId et aucune police semibold n'est embarquée ici — rendu au poids régulier,
/// exact aux vues (finding F2 slice 5, différé).
fn draw_tooltip_custom(ui: &egui::Ui, anchor: Rect, bounds: Rect, text: &str) {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
            TEXT,
        )
    });
    let size = galley.size() + egui::vec2(22.0 * p, 10.0 * p); // padding comp 5 px × 11 px
    let gap = 6.0 * p;
    let x = (anchor.left() + 12.0 * p).clamp(bounds.left(), (bounds.right() - size.x).max(bounds.left()));
    let below = anchor.bottom() + gap;
    let y = if below + size.y <= bounds.bottom() {
        below
    } else {
        (anchor.top() - gap - size.y).max(bounds.top())
    };
    let popup = Rect::from_min_size(pos2(x, y), size);

    // Ombre du comp `0 14px 30px rgba(0,0,0,.4)` : egui n'a pas de flou ; comme pour
    // le halo du mark (slice REQ-02) l'approximation retenue est l'omission — un quad
    // noir dur rendrait pire que le comp. À revalider au gate sensoriel, exact aux vues.
    ui.painter().rect_filled(popup, CornerRadius::same((8.0 * p).round() as u8), P2);
    ui.painter().rect_stroke(
        popup,
        CornerRadius::same((8.0 * p).round() as u8),
        Stroke::new(p, LINE),
        egui::StrokeKind::Middle,
    );
    // `Painter::galley` ancre son texte par le coin SUPÉRIEUR GAUCHE du galley (TextShape
    // translaté sans Align2 — finding F1 slice 5) : padding comp 5 px en haut, symétrique
    // avec size.y = galley_h + 10p.
    let text_pos = pos2(popup.min.x + 11.0 * p, popup.min.y + 5.0 * p);
    ui.painter().galley(text_pos, galley, TEXT);
}

// --- E01-REQ-07 — État pressé des contrôles dessinés -------------------------------------------
// Contrat : EXPERIENCE.md « États cliquables » — tout élément cliquable se contracte à scale .98
// en ~60 ms au pressage et revient au relâchement. egui (comme l'OS) ne fournit aucun état pressé
// pour du rendu app-drawn : le tween est porté par l'état de l'app, échantillonné chaque frame en
// immediate-mode — même pattern que le face-pop. EXPERIENCE.md fige valeur et durée, pas la courbe :
// arbitrage acté = `ease` CSS standard cubic-bezier(.25,.1,.25,1) ; le mockup v2 (`.active{scale(.97)}`
// sans transition) est cédé en conflit surface au contrat EXPERIENCE/EARS.

/// Durée du tween d'état pressé (EXPERIENCE.md « États cliquables » : ~60 ms).
const PRESSED_SCALE_S: f32 = 0.06;
/// Valeur contractuelle de l'état pressé (scale .98, EXPERIENCE.md « États cliquables »).
const PRESSED_SCALE: f32 = 0.98;

/// Pose pressée d'un contrôle à un instant t.
#[derive(Clone, Copy)]
struct PressAnim {
    down: bool,
    from: f32,
    target: f32,
    start: std::time::Instant,
}

fn press_anim_scale(a: &PressAnim) -> f32 {
    let elapsed = a.start.elapsed().as_secs_f32();
    if elapsed >= PRESSED_SCALE_S {
        return a.target; // pose EXACTE au terme : rendu de repos strictement identique au pré-slice.
    }
    let u = (elapsed / PRESSED_SCALE_S).clamp(0.0, 1.0);
    let e = css_bezier(u, 0.25, 0.1, 0.25, 1.0); // `ease` CSS standard — arbitrage au bloc ci-dessus.
    a.from + (a.target - a.from) * e
}

/// Scale courant d'un contrôle cliquable — état pressé immediate-mode (E01-REQ-07).
/// Porté par la `Data` egui sous cet id : front montant/descendant du maintien détecté entre
/// frames ; un re-pressage en cours de retour repart de la pose COURANTE (interruption comme un
/// `transition` CSS). Le repaint est redemandé tant que le tween tourne pour achever l'animation
/// pointeur immobile.
pub(crate) fn pressed_scale(ui: &egui::Ui, id: Id, is_down: bool) -> f32 {
    let now = std::time::Instant::now();
    let mut anim = ui
        .data_mut(|d| d.get_temp::<PressAnim>(id))
        .unwrap_or(PressAnim { down: false, from: 1.0, target: 1.0, start: now });
    if anim.down != is_down {
        anim = PressAnim {
            down: is_down,
            from: press_anim_scale(&anim),
            target: if is_down { PRESSED_SCALE } else { 1.0 },
            start: now,
        };
    }
    let s = press_anim_scale(&anim);
    ui.data_mut(|d| d.insert_temp(id, anim));
    if now.duration_since(anim.start).as_secs_f32() < PRESSED_SCALE_S {
        ui.ctx().request_repaint();
    }
    s
}

/// Dépose un galley PRÉ-RASTÉRISE dans le painter en passant chaque sommet par `map` — même
/// technique que la carte face-pop (leçon V2b slice 6 : jamais de re-layout/re-rastérisation du
/// texte en cours d'animation ; les UV des meshs de lignes sont des TEXELS non normalisés, à
/// diviser par la taille d'atlas — c'est le tessellateur qui le fait pour Shape::Text).
fn add_galley_mapped(
    ctx: &egui::Context,
    painter: &egui::Painter,
    galley: &egui::Galley,
    anchor: egui::Pos2,
    map: impl Fn(egui::Pos2) -> egui::Pos2,
) {
    let tex_size = ctx.fonts(|f| f.font_image_size());
    let uv_scale = egui::vec2(1.0 / tex_size[0] as f32, 1.0 / tex_size[1] as f32);
    let mut mesh = egui::epaint::Mesh::default();
    for row in &galley.rows {
        if row.visuals.mesh.is_empty() {
            continue;
        }
        let base = mesh.vertices.len();
        for v in &row.visuals.mesh.vertices {
            let q = map(egui::pos2(anchor.x + v.pos.x, anchor.y + v.pos.y));
            mesh.vertices.push(egui::epaint::Vertex {
                pos: q,
                uv: egui::pos2(v.uv.x * uv_scale.x, v.uv.y * uv_scale.y),
                color: v.color, // couleurs déjà portées par le galley (TEXT opaque).
            });
        }
        mesh.indices
            .extend(row.visuals.mesh.indices.iter().map(|i| i + base as u32));
    }
    if !mesh.vertices.is_empty() {
        painter.add(egui::epaint::Shape::Mesh(std::sync::Arc::new(mesh)));
    }
}

/// Échantillonne la fonction temporelle d'une courbe CSS `cubic-bezier(x1,y1,x2,y2)` :
/// pour une avance normalisée u ∈ [0,1], résout X(t)=u par bissection (X strictement
/// croissant quand x1,x2 ∈ [0,1]) puis rend Y(t). Y dépasse 1 en cours de courbe pour
/// (.22,1.45,.36,1) — c'est l'overshoot du comp à l'OUVERTURE (le « no elastic exit » porte
/// uniquement sur la fermeture), reproduit tel quel.
fn css_bezier(u: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let comp = |t: f32, a: f32, b: f32| {
        let s = 1.0 - t;
        3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if comp(mid, x1, x2) < u {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    comp((lo + hi) * 0.5, y1, y2)
}

/// Interpole une track de keyframes CSS [(fraction, valeur), ...]. Chaque SEGMENT est easé
/// par la courbe temporelle — sémantique d'`animation-timing-function`, appliquée intervalle
/// par intervalle : un segment dont la courbe dépasse 1 en cours de route déborde donc
/// légèrement au-delà de sa valeur cible, exactement comme dans un navigateur. Au-delà du
/// dernier repère la dernière valeur est tenue.
fn track_sample(keys: &[(f32, f32)], u: f32, ease: impl Fn(f32) -> f32) -> f32 {
    let last = keys.len() - 1;
    for w in 0..last {
        let (f0, v0) = keys[w];
        let (f1, v1) = keys[w + 1];
        if u <= f1 || w == last - 1 {
            let s = ((u - f0) / (f1 - f0)).clamp(0.0, 1.0);
            return v0 + (v1 - v0) * ease(s);
        }
    }
    keys[last].1
}

/// Pose de l'ouverture à l'avancement u = elapsed / .58 : chaque canal est sa propre track
/// dwPop easées segment par segment par la courbe signature — le dépassement du pic vient des
/// deux sources à la fois (valeurs des keys ET dépassement de la courbe), fidèlement au CSS.
fn fp_open_pose(u: f32) -> FacePopPose {
    let open = |x: f32| css_bezier(x, 0.22, 1.45, 0.36, 1.0);
    FacePopPose {
        scale: track_sample(&FP_KEYS_SCALE, u, open),
        ry_deg: track_sample(&FP_KEYS_ROT, u, open),
        tx_pct: track_sample(&FP_KEYS_TX, u, open),
        ty_pct: track_sample(&FP_KEYS_TY, u, open),
        opacity: track_sample(&FP_KEYS_ALPHA, u, open).clamp(0.0, 1.0),
    }
}

/// Panneau face-pop plein écran + backdrop (E01-REQ-06) : la couche « effet de face » dont la
/// signature tween .58 s est précisément ce que le gate sensoriel valide. Peint APÈS toute
/// l'UI avec un painter rogné au screen_rect — recouvre y compris la zone titlebar (comp
/// `.ovl{inset:0}`) et capte le pointeur sur chrome ; Échap ou clic hors panneau referme.
fn draw_facepop_overlay(ui: &mut egui::Ui, screen: Rect, state: &mut FacePopState) {
    let Some(opened_at) = state.opened_at else { return };
    let p = ui.pixels_per_point();

    // Pose du frame courant : ouverture échantillonnée sur la track dwPop, ou fermeture
    // reverse depuis l'instantané pris au geste de refermer.
    let pose;
    let animating;
    if let Some((close_start, from)) = state.closing_started {
        let uc = (close_start.elapsed().as_secs_f32() / FACEPOP_CLOSE_S).clamp(0.0, 1.0);
        // Courbe « ease-out » CSS standard — arbitrage DESIGN.md (« closes in 200ms ease-out
        // reverse — no elastic exit », source des tokens) sur le `transition:.2s ease` du mockup
        // v1 supprimé ; aucune des deux n'est élastique, l'AC ne fixe pas la courbe exacte.
        let e = css_bezier(uc, 0.0, 0.0, 0.58, 1.0);
        pose = FacePopPose {
            scale: from.scale + (FP_HIDDEN.scale - from.scale) * e,
            ry_deg: from.ry_deg + (FP_HIDDEN.ry_deg - from.ry_deg) * e,
            tx_pct: from.tx_pct + (FP_HIDDEN.tx_pct - from.tx_pct) * e,
            ty_pct: from.ty_pct + (FP_HIDDEN.ty_pct - from.ty_pct) * e,
            opacity: from.opacity + (FP_HIDDEN.opacity - from.opacity) * e,
        };
        animating = uc < 1.0;
    } else {
        let uo = opened_at.elapsed().as_secs_f32() / FACEPOP_OPEN_S;
        pose = fp_open_pose(uo.clamp(0.0, 1.0));
        animating = uo < 1.0;
    }

    // Teinte des tokens par l'opacité courante du panneau (fade CSS). Le backdrop-filter
    // blur du comp n'est pas reproductible en egui — omission documentée comme pour le halo
    // (slice REQ-02) et l'ombre du tooltip (slice REQ-05), à revalider au gate sensoriel.
    let alpha = |c: Color32| {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (pose.opacity * c.a() as f32) as u8)
    };

    // Échap referme — snapshot de la pose courante, continuité garantie même en pleine ouverture.
    let esc = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
    if state.closing_started.is_none() && esc {
        state.closing_started = Some((std::time::Instant::now(), pose));
    }

    // Géométrie CSS dwPop : translate en % de la boîte NON-scalée (l'ordre des transform
    // fonctions place le translate avant le scale), scale autour du centre ; rotateY approché
    // par compression horizontale cos(angle) — egui est 2D, sans perspective.
    let base_w = 460.0f32.min(screen.width() / p * 0.92) * p; // comp v1 `width:min(460px,92vw)`
    let base_h = 208.0 * p;
    let sx = pose.scale * pose.ry_deg.to_radians().cos();
    let sy = pose.scale;
    let center = screen.center()
        + egui::vec2(
            (pose.tx_pct / 100.0 + 0.5) * base_w,
            (pose.ty_pct / 100.0 + 0.5) * base_h,
        );
    let rect = Rect::from_center_size(center, egui::vec2(base_w * sx.max(0.0), base_h * sy));

    if pose.opacity > 0.003 {
        // Attention API egui 0.31 vérifiée sur sources (`painter.rs:71`) : `with_clip_rect`
        // n'ÉCRASE pas le clip, il l'INTERSECTE avec celui du painter parent — or le painter
        // de ce panneau central est déjà rogné sous la titlebar. Pour peindre par-dessus tout
        // le viewport (comp `.ovl{inset:0}`), on clone et on remplace via `set_clip_rect`.
        let mut painter = ui.painter().clone();
        painter.set_clip_rect(screen);

        // Backdrop comp `.ovl` : rgba(8,10,14,.55) plein viewport.
        painter.rect_filled(
            screen,
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(8, 10, 14, (pose.opacity * 0.55 * 255.0).round() as u8),
        );

        // Panneau `.agent-drawer` : fond --panel, bordure 1 px --line, radius 20 = rounded.xl
        // « chose qui vient vers toi ». Ombre box-shadow omise (pas de flou egui).
        let r = CornerRadius::same((20.0 * p * pose.scale).clamp(0.0, 254.0) as u8);
        painter.rect_filled(rect, r, alpha(PANEL));
        painter.rect_stroke(rect, r, Stroke::new(p, alpha(LINE)), egui::StrokeKind::Middle);

        // Contenu de la carte rogné AU PANNEAU : en fenêtre très étroite (`base_w` suit 92 % du
        // viewport sous ~470 pt) le contenu pourrait dépasser de la bordure --line. Ici le clip
        // intersecté est VOULU (finding F4 revue quick) — à l'opposé du backdrop plus haut.
        let content = ui.painter().with_clip_rect(rect);

        // Contenu rasterisé UNE SEULE FOIS par taille constante, puis transformé sommet par
        // sommet chaque frame avec le panneau — exactement ce que fait le compositeur d'un
        // navigateur sur la couche du texte. La version précédente re-layoutait les galleys à
        // une taille de police multipliée par le scale animé ; le rasteriseur changeait alors de
        // grille à chaque pas et les glyphes MORPHOSAIENT à l'écran — saccade constatée sur le
        // build réel par Gilles le 2026-12-17. Coordonnées des meshes `row.visuals.mesh` : espace
        // galley local (décalées de l'ancre au rendu, cf. `tessellator.rs`) ; couleurs en sRGBA.
        let title = ui.ctx().fonts(|f| {
            f.layout_no_wrap(
                "Profil agent — face-pop".to_owned(),
                egui::FontId::new(15.0, egui::FontFamily::Proportional),
                TEXT,
            )
        });
        let sub = ui.ctx().fonts(|f| {
            f.layout_no_wrap(
                ".58 s · overshoot scale 1.075 → settle .982 / 1.012 — tween immediate-mode"
                    .to_owned(),
                egui::FontId::new(11.5, egui::FontFamily::Proportional),
                FAINT,
            )
        });
        let hint = ui.ctx().fonts(|f| {
            f.layout_no_wrap(
                "Échap ou clic hors panneau — fermeture reverse 200 ms, sans élasticité".to_owned(),
                egui::FontId::new(10.5, egui::FontFamily::Proportional),
                FAINT,
            )
        });

        // Géométrie au REPOS (panneau centré C0 sans offset ni scale) : le contenu y est posé,
        // puis emporté par la même transformation que la boîte courante — un point q du repos se
        // retranche de C0 et se reprojecte depuis le centre courant avec (sx, sy). Identité au
        // repos (u=1) ; cohérent bord à bord pendant tout le tween.
        let c0 = screen.center();
        let map_pt = |q: egui::Pos2| {
            egui::pos2(center.x + sx * (q.x - c0.x), center.y + sy * (q.y - c0.y))
        };

        // Dépose un galley à `anchor` (coin haut-gauche, espace repos) : translation d'ancre,
        // projection de la transformation panneau, teinte alpha du fade courant sur chaque
        // sommet (espace gamma comme le TextShape d'egui), et NORMALISATION des UV : les meshs
        // de lignes portent des coordonnées en TEXELS non normalisés (« divide by the texture
        // size », doc `RowVisuals` — c'est le tessellateur qui le fait pour Shape::Text) ; un
        // Shape::Mesh direct avec ces UV échantillonne hors de l'atlas → texte invisible.
        let tex_size = ui.ctx().fonts(|f| f.font_image_size());
        let uv_scale = egui::vec2(1.0 / tex_size[0] as f32, 1.0 / tex_size[1] as f32);
        let bake_block = |galley: &std::sync::Arc<egui::Galley>, anchor: egui::Pos2, tint: Color32| {
            let mut mesh = egui::epaint::Mesh::default();
            for row in &galley.rows {
                if row.visuals.mesh.is_empty() {
                    continue;
                }
                let base = mesh.vertices.len();
                for v in &row.visuals.mesh.vertices {
                    let q = map_pt(egui::pos2(anchor.x + v.pos.x, anchor.y + v.pos.y));
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: q,
                        uv: egui::pos2(v.uv.x * uv_scale.x, v.uv.y * uv_scale.y),
                        color: tint.gamma_multiply(v.color.a() as f32 / 255.0),
                    });
                }
                mesh.indices
                    .extend(row.visuals.mesh.indices.iter().map(|i| i + base as u32));
            }
            if !mesh.vertices.is_empty() {
                content.add(egui::epaint::Shape::Mesh(std::sync::Arc::new(mesh)));
            }
        };

        // Ligne 1 au repos : pastille accent r7 + titre (padding comp `28px 30px`).
        let left_rest = c0.x - base_w / 2.0;
        let top_rest = c0.y - base_h / 2.0;
        let row1_cy_r = top_rest + (28.0 * p + 9.0 * p);
        content.circle_filled(
            map_pt(pos2(left_rest + 37.0 * p, row1_cy_r)),
            7.0 * p * sy,
            alpha(ACCENT),
        );
        bake_block(
            &title,
            pos2(left_rest + 54.0 * p, row1_cy_r - title.size().y * 0.5),
            alpha(TEXT),
        );

        // Lignes 2 et 3 empilées sous la première.
        bake_block(
            &sub,
            pos2(left_rest + 30.0 * p, top_rest + (28.0 * p + 26.0 * p)),
            alpha(FAINT),
        );
        bake_block(
            &hint,
            pos2(
                left_rest + 30.0 * p,
                top_rest + base_h - (16.0 * p + hint.size().y),
            ),
            alpha(FAINT),
        );
    }

    // Clic hors panneau referme aussi — backdrop alloué en tout dernier de la frame →
    // priorité pointeur sur toute l'UI (chrome compris, comportement du comp).
    let backdrop_resp = ui.interact(screen, Id::new("facepop_backdrop"), Sense::click());
    if state.closing_started.is_none() && backdrop_resp.clicked() {
        let outside = match ui.ctx().input(|i| i.pointer.latest_pos()) {
            Some(pt) => !rect.contains(pt),
            None => false,
        };
        if outside {
            state.closing_started = Some((std::time::Instant::now(), pose));
        }
    }

    // Tween actif : redessiner à chaque frame jusqu'à son terme. Au repos ouvert, plus aucune
    // repaint n'est armée — l'écran est statique.
    if animating {
        ui.ctx().request_repaint();
    }
    if let Some((close_start, _)) = state.closing_started {
        if close_start.elapsed().as_secs_f32() >= FACEPOP_CLOSE_S {
            // Fermeture achevée : overlay retiré de l'écran (dernière pose déjà invisible).
            state.opened_at = None;
            state.closing_started = None;
        }
    }
}

// --- Slice E03-REQ-03 — barre de statut basse 26 px : fraîcheur + dégradation honnêtes -------
// Contrat EXPERIENCE.md v2 : « Gauche : dot watcher + fraîcheur des données ; droite : chips
// raccourcis Ctrl K · Ctrl B, puis Esc — toujours visibles ». INV-2 : jamais de faux vert — un
// dot « actif » exige la preuve d'une surveillance réellement armée qui délivre les snapshots.

/// État du watcher tel que la barre de statut le rend — décision OQ1-b (Gilles 2026-12-19) :
/// chaque cause de dégradation porte son PROPRE libellé ; « inactif » ne désigne QUE la
/// surveillance réellement morte ou jamais armée, jamais des données partiellement illisibles.
#[derive(Debug, PartialEq)]
enum StatutBarre {
    /// Watcher armé et données entièrement lisibles — seul cas du dot vert (preuve = snapshots vN).
    Actif,
    /// Surveillance jamais armée au spawn (`bmad_watch::spawn` → `None`) : chaîne littérale EARS.
    Inactif,
    /// Racine morte en vol : le dernier snapshot porte un échec de parcours complet.
    ProjetIllisible,
    /// Watcher vivant mais ≥ 1 artefact illisible dans l'état affiché (nb porté pour le libellé).
    ArtefactsIllisibles(usize),
}

/// Dérive le statut affiché de l'état courant — fonction pure, testée sur les lignes EARS-03
/// de la matrice slice 3. Priorité : l'inactivité de la surveillance prime (si elle n'est pas
/// armée, il n'y a jamais eu de snapshot — l'état du catalogue, fût-il sain, ne prouve rien).
fn statut_barre(watcher_armed: bool, catalog: &Catalog) -> StatutBarre {
    if !watcher_armed {
        return StatutBarre::Inactif;
    }
    match catalog {
        Catalog::RootErr(_) => StatutBarre::ProjetIllisible,
        Catalog::Entries(entries) => {
            let n = entries.iter().filter(|e| e.result.is_err()).count();
            if n == 0 { StatutBarre::Actif } else { StatutBarre::ArtefactsIllisibles(n) }
        }
    }
}

/// Libellé de fraîcheur — `heure` est déjà formatée par [`heure_locale`]. Chaînes figées par la
/// décision OQ1-b : les cas dégradés ne disent JAMAIS « inactif » tant que la surveillance vit.
fn libelle_statut(statut: &StatutBarre, heure: &str) -> String {
    match statut {
        StatutBarre::Actif => format!("Watcher actif — données du {heure}"),
        StatutBarre::Inactif => format!("Watcher inactif — données du {heure}"),
        StatutBarre::ProjetIllisible => format!("Projet illisible — données du {heure}"),
        // Singulier contractuel (« 1 artefact illisible — … », figure OQ1-b) ; pluriel francisé.
        StatutBarre::ArtefactsIllisibles(1) => format!("1 artefact illisible — données du {heure}"),
        StatutBarre::ArtefactsIllisibles(n) => {
            format!("{n} artefacts illisibles — données du {heure}")
        }
    }
}

/// `SystemTime` → « HH:MM:SS » en heure LOCALE (cockpit français : UTC affiché tel quel serait
/// trompeur ; choix acté au Design Notes). `libc::localtime_r` — crate déjà dans l'arbre
/// verrouillé, pas de chrono/jiff embarqué pour trois champs.
fn heure_locale(t: std::time::SystemTime) -> String {
    let secs = match t.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs(),
        // Avant 1970 : le format ne porte pas de date, la précision n'a pas d'enjeu ici.
        Err(e) => e.duration().as_secs(),
    };
    let tt = secs as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY : `tt` est un nombre de secondes valide, `tm` tampon zeroed initialisé par le contrat C.
    if unsafe { libc::localtime_r(&tt, &mut tm) }.is_null() {
        return "--:--:--".to_owned();
    }
    format!("{:02}:{:02}:{:02}", tm.tm_hour, tm.tm_min, tm.tm_sec)
}

/// Barre de statut basse (E03-REQ-03) : un seul `TopBottomPanel::bottom` rendu depuis `update()`
/// — le CentralPanel prend le restant automatiquement, zéro changement dans le code scroll.
fn draw_status_bar(
    ctx: &egui::Context,
    watcher_armed: bool,
    catalog: &Catalog,
    data_taken_at: std::time::SystemTime,
) {
    let statut = statut_barre(watcher_armed, catalog);
    // Dot vert UNIQUEMENT sur preuve (INV-2) ; toute dégradation en ambre `--yellow-risk`.
    let dot_color = match statut {
        StatutBarre::Actif => GREEN,
        _ => RISK,
    };
    let texte = libelle_statut(&statut, &heure_locale(data_taken_at));

    egui::TopBottomPanel::bottom("statusbar")
        .exact_height(STATUSBAR_HEIGHT)
        .show_separator_line(false) // bordure haute tracée à la main en token --line (comp : `border-top`)
        .frame(
            egui::Frame::new()
                .fill(SOFT)
                .inner_margin(egui::Margin { left: 14, right: 14, ..egui::Margin::ZERO }), // comp : `.statusbar{padding:0 14px}`
        )
        .show(ctx, |ui| {
            let p = ui.pixels_per_point();

            // Bordure haute pleine largeur (comp : `border-top:1px solid var(--line)`) — même
            // pattern que la bordure basse titlebar ; fenêtre frameless => screen_rect = viewport.
            let screen = ctx.screen_rect();
            let y_top_barre = screen.max.y - STATUSBAR_HEIGHT;
            ui.painter().line_segment(
                [egui::pos2(screen.min.x, y_top_barre), egui::pos2(screen.max.x, y_top_barre)],
                Stroke::new(p, LINE),
            );

            // Une rangée horizontale à centrage vertical (même piège/layout que la titlebar :
            // éléments de gauche d'abord, puis enfant RTL collé au bord droit).
            ui.horizontal_centered(|ui| {
                // Dot watcher 7 px plein (comp : `.sdot{width/height:7px;border-radius:50%}`).
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(7.0 * p, 7.0 * p), egui::Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), dot_rect.width() / 2.0, dot_color);
                ui.add_space(8.0 * p); // comp : `.statusbar{gap:8px}`

                // Fraîcheur horodatée des données affichées (l'AC EARS-03 l'exige en toutes
                // circonstances — le libellé porte la cause de dégradation s'il y a lieu).
                ui.label(egui::RichText::new(texte).color(MUTED).size(10.5));

                // Chips raccourcis `.key` à droite — TOUJOURS visibles (contrat « idioome outil
                // pro ») mais INERTES : câblage clavier = story S2 / E03-REQ-06, rien n'est
                // branché ici. Push en RTL : Esc d'abord (donc le plus à droite — EXPERIENCE :
                // « Ctrl K · Ctrl B, puis Esc »), puis Ctrl B, puis Ctrl K.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0 * p;
                    draw_key_chip(ui, "Esc");
                    draw_key_chip(ui, "Ctrl B");
                    draw_key_chip(ui, "Ctrl K");
                });
            });
        });
}

/// Chip raccourci clavier (comp `.key`) : pilule fond P2 + bordure LINE radius 6, texte MUTED.
/// Le gradient `p2→#1a1d25` du comp est aplati sur son fond moyen — approximation documentée
/// comme le halo du mark et l'ombre du tooltip (egui n'a pas de flou/gradient CSS direct ici).
fn draw_key_chip(ui: &mut egui::Ui, label: &str) {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            label.to_owned(),
            egui::FontId::new(10.0, egui::FontFamily::Proportional),
            MUTED,
        )
    });
    // comp : `.key{padding:2.5px 7px}` — rayon 6 (`border-radius:6px`).
    let size = egui::vec2(galley.size().x + 14.0 * p, galley.size().y + 5.0 * p);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let radius = CornerRadius::same((6.0 * p).round() as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, P2);
    painter.rect_stroke(rect, radius, Stroke::new(p, LINE), egui::StrokeKind::Middle);
    painter.galley(
        rect.center() - galley.size() * 0.5,
        galley,
        MUTED,
    );
}

/// Titlebar app-drawn (E01-REQ-02/03) : mark + titre à gauche, minimize/maximize/
/// close à droite ; chaque bouton accomplit son action OS réelle via ViewportCommand,
/// et la zone centrale déplace la fenêtre via StartDrag (premier mouvement sous
/// pression) ou bascule maximize/restore au double-clic.
fn draw_titlebar(ctx: &egui::Context) {
    egui::TopBottomPanel::top("titlebar")
        .exact_height(TITLEBAR_HEIGHT)
        .show_separator_line(false) // bordure basse tracée à la main en token --line
        .frame(
            egui::Frame::new()
                .fill(SOFT)
                .inner_margin(egui::Margin {
                    left: 16, // comp : `padding: 0 8px 0 16px`
                    right: 8,
                    ..egui::Margin::ZERO
                }),
        )
        .show(ctx, |ui| {
            let p = ui.pixels_per_point();

            // Zone drag centrale (E01-REQ-03) : le pressage gauche dans la bande
            // déclenche un déplacement OS de la fenêtre (`_NET_WM_MOVERESIZE` en X11,
            // `xdg_toplevel._move` en Wayland), avec tout son contenu solidaire.
            // Rect pris depuis l'aire du viewport pleine largeur (même source que la
            // bordure tracée plus bas) : `ui.min_rect()` serait amputé des marges internes
            // 16/8 px, laissant deux colonnes de mort aux bords. Enregistrée AVANT les
            // widgets : alloués ensuite, ils gardent la priorité au pointeur (boutons
            // fenêtre toujours cliquables par-dessus).
            let avail = ui.ctx().available_rect();
            let drag_zone = egui::Rect::from_min_max(
                avail.min,
                egui::pos2(avail.max.x, avail.min.y + TITLEBAR_HEIGHT),
            );
            let drag_resp = ui.interact(drag_zone, egui::Id::new("titlebar_drag_zone"), egui::Sense::click());
            // StartDrag attend le bouton gauche pressé immédiatement avant l'appel.
            // `is_pointer_button_down_on` est résolu par la priorité des widgets (faux
            // sur un bouton fenêtre) mais ne filtre PAS le bouton : le front montant
            // n'est armé que s'il y a eu pressage PRIMAIRE ce frame, sinon winit
            // enverrait un MOVERESIZE « Button 1 » pour un pressage droit.
            let primary_press = ctx.input(|i| {
                i.events.iter().any(
                    |e| matches!(
                        e,
                        egui::Event::PointerButton {
                            pressed: true,
                            button: egui::PointerButton::Primary,
                            ..
                        }
                    ),
                )
            });
            let down = drag_resp.is_pointer_button_down_on();
            // Convention WM attendue (décision Gilles 2026-12-24) : double-clic sur la zone drag
            // = bascule maximize/restore via la MÊME commande que le bouton fenêtre. Le double-clic
            // supprime le StartDrag du déplacement (sinon la session de déplacement et le
            // maximize se curseraient côté compositeur). Les boutons fenêtre, alloués après la
            // zone, gardent la priorité au pointeur : un double-clic sur un bouton ne vient pas ici.
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            let double_clic = drag_resp.double_clicked();
            // StartDrag n'est PLUS envoyé au pressage : la session de déplacement Wayland prend
            // un grab sur le pointeur et AVALE le relâchement (revue visuelle 2026-12-24 : l'app
            // ne voyait que les pressages, jamais les relâchements) — envoyé au pressage, il
            // rendait tout clic invisible à egui, dont le double-clic. Envoyé à la place au
            // premier MOUVEMENT réel sous pression primaire (bouton toujours enfoncé), une fois
            // par pressage.
            // `sent` démarre à VRAI : armé (faux) uniquement par un pressage primaire tombant sur
            // la zone (`down` = flag widget, déjà faux si un bouton fenêtre a pris la priorité
            // pointeur). `sent` seul ne suffit pas — il peut rester faux après un simple clic
            // titlebar — ; le garde réel est le test « pressage originaire dans la zone » porté par
            // `moved_enough` ci-dessous. Pas de front montant à surveiller : ré-armement à chaque
            // pressage dans la zone, idempotent et survivant à l'état « relâchement avalé » où
            // egui croit encore le bouton enfoncé après une session de déplacement.
            let mut sent = ui
                .data_mut(|d| d.get_temp::<bool>(egui::Id::new("titlebar_drag_sent")))
                .unwrap_or(true);
            if down && primary_press {
                ui.data_mut(|d| d.insert_temp(egui::Id::new("titlebar_drag_sent"), false));
                sent = false;
            }
            // Déplacement CUMULÉ depuis le pressage (pas le delta frame-par-frame : un drag
            // lent à 1 px/frame ne l'aurait jamais franchi). Tolérance de clic propre à egui :
            // 6 px (`InputOptions::max_click_dist`) — au-delà, le relâchement cesse d'être un
            // clic, déplacement et double-clic ne peuvent donc pas se déclencher sur le même geste.
            let moved_enough = ctx.input(|i| {
                i.pointer.button_down(egui::PointerButton::Primary)
                    && match (i.pointer.latest_pos(), i.pointer.press_origin()) {
                        // Bug 2 (2026-12-25) : exiger que le pressage COURANT qui porte le mouvement
                        // ait ORIGINÉ dans la zone drag. `button_down` et `press_origin` valent pour
                        // n'importe quel pressage ; or `press_origin` persiste tant que le bouton est
                        // enfoncé (remis à `None` seulement au relâchement, jamais sur un mouvement —
                        // contrairement à `potential_click_id`, effacé dès `max_click_dist`). Tester sa
                        // position ici confine le déplacement à un pressage de la titlebar : un drag de
                        // scrollbar (pressage hors zone) n'atteint plus le gate et ne déclenche donc
                        // jamais StartDrag, qui dégagerait le maximisé (mutter restore la fenêtre).
                        (Some(now), Some(origin)) => {
                            origin.distance(now) > 3.0 && drag_zone.contains(origin)
                        }
                        _ => false,
                    }
            });
            if moved_enough && !sent && !double_clic {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                ui.data_mut(|d| d.insert_temp(egui::Id::new("titlebar_drag_sent"), true));
            }
            if double_clic {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }

            // Une seule rangée horizontale : les éléments de gauche allouent depuis le
            // curseur, puis l'enfant RTL reçoit la largeur restante et colle ses boutons
            // au bord droit. Deux enfants de layout frères (titre d'abord) faisaient
            // disparaître le second — piège vérifié visuellement sur build réel.
            ui.horizontal_centered(|ui| {
                draw_logo_mark(ui); // mark : comp `.logo-mark`
                ui.add_space(10.0 * p);
                ui.label(egui::RichText::new("BMAStudio").strong().color(TEXT));
                ui.label(
                    egui::RichText::new("BMad Method cockpit · BMAD-UX")
                        .color(FAINT)
                        .size(12.0),
                );

                // Boutons fenêtre à droite ; ordre de push inversé car layout RTL.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Le comp n'a que `.wctl{gap:2px}` ; sans ce zero, l'item_spacing
                    // par défaut d'egui s'ajoute au gap (mesuré 52 px entre centres,
                    // au lieu des 44 attendus — vérifié sur captures).
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if window_button(ui, egui::Id::new("wbtn_close"), IconKind::Close) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    ui.add_space(2.0 * p); // comp : `.wctl{gap:2px}`
                    // Icône d'état (demande Gilles 2026-12-24) : carré maximize à l'état
                    // fenêtré, glyphe restore (deux carrés) quand la fenêtre est maximisée —
                    // même source `maximized` que la commande envoyée au clic.
                    if window_button(
                        ui,
                        egui::Id::new("wbtn_maximize"),
                        if maximized {
                            IconKind::Restore
                        } else {
                            IconKind::Maximize
                        },
                    ) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    ui.add_space(2.0 * p);
                    if window_button(
                        ui,
                        egui::Id::new("wbtn_minimize"),
                        IconKind::Minimize,
                    ) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });

            // Bordure basse pleine largeur (comp : `border-bottom: 1px solid var(--line)`).
            // Tracée depuis l'aire disponible du viewport, pas le rect de contenu du panneau
            // (amputé des marges internes left/right), en fin de closure pour passer au-dessus.
            let y = avail.min.y + TITLEBAR_HEIGHT - 0.5 * p;
            ui.painter().line_segment(
                [egui::pos2(avail.min.x, y), egui::pos2(avail.max.x, y)],
                Stroke::new(p, LINE),
            );
        });
}

/// Pastille accent du mark (comp `.logo-mark`) : gradient deep→glow approximé par un
/// aplati dans la famille + halo doux ; le gradient exact revient avec les vues (P2).
fn draw_logo_mark(ui: &mut egui::Ui) {
    let p = ui.pixels_per_point();
    let size = 20.0 * p; // comp : `width/height: 20px`
    let (_rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    // Peintre global sans clip : le halo (r > allocation) doit déborder comme un
    // `box-shadow` du comp ; painter_at aurait rogné le rond dans l'allocation.
    let painter = ui.painter();
    let center = _rect.center();
    // Halo du comp : `box-shadow: 0 0 14px rgba(90,162,255,.45)` en token --accent.
    // Pas d'ombre floutée en egui : un disque plein à .45 brûlerait le rendu ;
    // alpha rabaissé à ~30 % pour approcher la tombée du flou (approx actée).
    let halo = Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 76);
    painter.circle_filled(center, size / 2.0 + 3.0 * p, halo);
    // Core : teinte médiane deep→glow (#4FA0F0).
    painter.circle_filled(center, size / 2.0, Color32::from_rgb(0x4f, 0xa0, 0xf0));
}

#[derive(Clone, Copy)]
enum IconKind {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// Bouton de fenêtre 42×28 r7 (comp `.wbtn`) : fond transparent au repos, hover `--p2`
/// (close : fond `#5A2B2B`, icône `#FFD9D9`). Renvoie vrai si cliqué ce frame.
fn window_button(ui: &mut egui::Ui, id: egui::Id, kind: IconKind) -> bool {
    let p = ui.pixels_per_point();
    let (rect, _alloc) = ui.allocate_exact_size(egui::vec2(42.0 * p, 28.0 * p), Sense::hover());
    // Interaction enregistrée explicitement : le painter custom ne sait pas dessiner
    // lui-même ses états, on leur prête ceux du widget.
    let response = ui.interact(rect, id, Sense::click());

    // E01-REQ-07 — état pressé (EXPERIENCE.md « États cliquables ») : fond et icône se contractent
    // à .98 du centre pendant le maintien ; au repos s == 1.0 exactement → rendu inchangé.
    let s = pressed_scale(ui, id.with("press"), response.is_pointer_button_down_on());

    let is_close = matches!(kind, IconKind::Close);
    if response.hovered() {
        let bg = if is_close { CLOSE_HOVER_BG } else { P2 };
        let box_ = if s >= 1.0 {
            rect
        } else {
            Rect::from_center_size(rect.center(), rect.size() * s)
        };
        ui.painter_at(box_)
            .rect_filled(box_, CornerRadius::same(7), bg);
    }

    // Icône : faint au repos (tous boutons), rosée au survol du close, text ailleurs.
    let icon_color = if !response.hovered() {
        FAINT
    } else if is_close {
        CLOSE_HOVER_TEXT
    } else {
        TEXT
    };

    // Le comp dessine un viewBox 12×12 dans une boîte de 11 px : échelle rendue = 11/12 ;
    // l'état pressé contracte l'icône entière (offsets ET trait, comme un `transform` CSS).
    let icon_scale = p * 11.0 / 12.0 * s;
    draw_window_icon(ui.painter(), rect.center(), kind, icon_color, icon_scale);
    response.clicked()
}

/// Icônes filaires du comp (viewBox 12×12, stroke-width 1.4), tracées en points logiques.
fn draw_window_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    kind: IconKind,
    color: Color32,
    p: f32,
) {
    let stroke = Stroke::new(1.4 * p, color);
    match kind {
        // Minimize : trait horizontal (comp `<line x1=2 y1=6 x2=10 y2=6/>`).
        IconKind::Minimize => {
            painter.line_segment(
                [center + egui::vec2(-4.0 * p, 0.0), center + egui::vec2(4.0 * p, 0.0)],
                stroke,
            );
        }
        // Maximize : carré arrondi (comp `<rect x=2.5 y=2.5 width=7 height=7 rx=1.5/>`).
        IconKind::Maximize => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(7.0 * p, 7.0 * p)),
                CornerRadius::same((1.5 * p).round() as u8),
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        // Restore : deux carrés arrondis chevauchés (arrière haut-gauche, avant bas-droite) —
        // glyphe WM « passer en fenêtré » affiché quand la fenêtre est maximisée (demande
        // Gilles 2026-12-24) ; même idiome filaire 12×12 stroke 1.4 que le carré du comp.
        IconKind::Restore => {
            let side = 6.0 * p;
            let rx = CornerRadius::same((1.25 * p).round() as u8);
            let off = 1.5 * p;
            painter.rect_stroke(
                egui::Rect::from_center_size(center - egui::vec2(off, off), egui::vec2(side, side)),
                rx,
                stroke,
                egui::StrokeKind::Middle,
            );
            painter.rect_stroke(
                egui::Rect::from_center_size(center + egui::vec2(off, off), egui::vec2(side, side)),
                rx,
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        // Close : croix (comp `<line x1=3 y1=3 x2=9 y2=9/>` × 2).
        IconKind::Close => {
            let d = 3.0 * p;
            painter.line_segment(
                [center - egui::vec2(d, d), center + egui::vec2(d, d)],
                stroke,
            );
            painter.line_segment(
                [center + egui::vec2(-d, d), center + egui::vec2(d, -d)],
                stroke,
            );
        }
    }
}

/// Chrome fenêtre : double-clic sur la zone drag = bascule maximize/restore (convention WM,
/// décision Gilles 2026-12-24) — gardé headless via `ctx.viewport(|v| v.commands)` (temps egui
/// figé en test : dans la séquence multi-frames [move, press, release, press, release], le
/// second relâchement tombe dans la fenêtre de double-clic).
#[cfg(test)]
mod tests_titlebar {
    use super::*;

    fn bouton(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        }
    }

    /// Séquence multi-frames sur un MÊME contexte : une frame par groupe d'événements (sonde
    /// vérifiée — un frame unique portant les quatre événements n'atteint pas l'état pointeur ;
    /// egui construit l'interaction depuis la frame précédente).
    fn sequence(ctx: &egui::Context, frames: Vec<Vec<egui::Event>>, cmds: &mut Vec<egui::ViewportCommand>) {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        for events in frames {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    draw_titlebar(ctx);
                    cmds.extend(ctx.viewport(|v| v.commands.clone()));
                },
            );
        }
    }

    /// [move, press, release, press, release] : un double-clic complet sur la zone drag.
    fn clics(pos: egui::Pos2) -> Vec<Vec<egui::Event>> {
        vec![
            vec![egui::Event::PointerMoved(pos)],
            vec![bouton(pos, true)],
            vec![bouton(pos, false)],
            vec![bouton(pos, true)],
            vec![bouton(pos, false)],
        ]
    }

    /// Double-clic sur la zone drag : maximize (état initial fenêtré) via la commande du bouton.
    #[test]
    fn double_clic_zone_drag_bascule_maximize() {
        let ctx = egui::Context::default();
        let mut cmds = Vec::new();
        sequence(&ctx, clics(egui::pos2(600.0, TITLEBAR_HEIGHT * 0.5)), &mut cmds);
        assert!(
            cmds.iter().any(|c| matches!(c, egui::ViewportCommand::Maximized(true))),
            "le double-clic maximise : {cmds:?}"
        );
        // Sans mouvement sous pression, aucun StartDrag : la session de déplacement avalerait
        // les relâchements (bug Wayland constaté en revue visuelle 2026-12-24).
        assert!(
            !cmds.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag)),
            "le double-clic sans mouvement n'ouvre aucune session de déplacement : {cmds:?}"
        );
    }

    /// Mouvement réel sous pression = déplacement (StartDrag), JAMAIS maximize : le geste
    /// simple ne doit pas avaler la branche double-clic.
    #[test]
    fn mouvement_sous_pression_declenche_start_drag() {
        let ctx = egui::Context::default();
        let pos = egui::pos2(600.0, TITLEBAR_HEIGHT * 0.5);
        let mut cmds = Vec::new();
        sequence(
            &ctx,
            vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![bouton(pos, true)],
                vec![egui::Event::PointerMoved(egui::pos2(pos.x + 12.0, pos.y))],
                vec![bouton(pos, false)],
            ],
            &mut cmds,
        );
        assert!(
            cmds.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag)),
            "le mouvement sous pression déplace la fenêtre : {cmds:?}"
        );
        assert!(
            !cmds.iter().any(|c| matches!(c, egui::ViewportCommand::Maximized(_))),
            "le geste simple ne maximise pas : {cmds:?}"
        );
    }

    /// Pressage + relâchement SANS mouvement : aucune commande viewport — le clic reste
    /// visible d'egui (c'est ce qui rend le double-clic possible ; un StartDrag au pressage
    /// avalait le relâchement côté Wayland).
    #[test]
    fn pressage_sans_mouvement_aucune_commande() {
        let ctx = egui::Context::default();
        let pos = egui::pos2(600.0, TITLEBAR_HEIGHT * 0.5);
        let mut cmds = Vec::new();
        sequence(
            &ctx,
            vec![
                vec![egui::Event::PointerMoved(pos)],
                vec![bouton(pos, true)],
                vec![bouton(pos, false)],
            ],
            &mut cmds,
        );
        assert!(cmds.is_empty(), "pressage sans mouvement : aucune commande : {cmds:?}");
    }

    /// Bug 2 (2026-12-25, report Gilles) : un clic simple sur la zone drag (pressage sans
    /// mouvement ≥ 3 px) armé `sent=false` ne doit JAMAIS laisser un pressage+mouvement
    /// ultérieur AILLEURS dans l'app — ex. le thumb d'une scrollbar de réglages — déclencher
    /// StartDrag. Sans confinement, `moved_enough` lit `press_origin` (dernier pressage où
    /// qu'il soit) et `button_down` (maintenu depuis n'importe quel pressage) : le gate passait
    /// dès que `sent` était resté faux, ouvrant une session de déplacement sur un drag hors zone.
    /// En fenêtre maximisée, mutter dégage alors le maximisé → « la scrollbar fait sortir du plein
    /// écran ». Le correctif confine `moved_enough` au pressage originaire dans la zone
    /// (`drag_zone.contains(press_origin)`).
    #[test]
    fn clic_zone_puis_drag_hors_zone_pas_de_start_drag() {
        let ctx = egui::Context::default();
        let zone = egui::pos2(600.0, TITLEBAR_HEIGHT * 0.5);
        let hors_zone = egui::pos2(600.0, 400.0); // ex. scrollbar, loin sous le titlebar
        let mut cmds = Vec::new();
        sequence(
            &ctx,
            vec![
                // Clic simple sur la zone drag : armement `sent=false`, aucun mouvement.
                vec![egui::Event::PointerMoved(zone)],
                vec![bouton(zone, true)],
                vec![bouton(zone, false)],
                // Pressage ailleurs + mouvement > 3 px : ne doit PAS déclencher StartDrag.
                vec![egui::Event::PointerMoved(hors_zone)],
                vec![bouton(hors_zone, true)],
                vec![egui::Event::PointerMoved(egui::pos2(hors_zone.x, hors_zone.y + 40.0))],
                vec![bouton(hors_zone, false)],
            ],
            &mut cmds,
        );
        assert!(
            !cmds.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag)),
            "un drag hors de la zone drag ne doit jamais ouvrir de session de déplacement : {cmds:?}"
        );
    }
}

/// E08 S4 (ligne clavier V8) — table de vérité de [`decision_entree`] : le routage `Entrée`
/// n'active QUE le bouton de décision focusé, et cède au composer focusé comme au face-pop
/// ouvert (INV-1 — jamais de décision destructrice pendant la saisie ni sous un backdrop).
#[cfg(test)]
mod tests_decision_entree {
    use super::decision_entree;
    use crate::rail::Stop;

    #[test]
    fn table_de_verite_decision_entree() {
        // Bouton de décision focusé → la décision du bouton focusé (comportement V8 figé).
        assert_eq!(decision_entree(Some(Stop::BoutonApprouver), false, false), Some(true));
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), false, false), Some(false));
        // Composer focusé gagne : `Entrée` lui appartient — JAMAIS de décision à l'aveugle (INV-1).
        assert_eq!(decision_entree(Some(Stop::BoutonApprouver), true, false), None);
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), true, false), None);
        // Face-pop ouvert : chrome bloqué (miroir de la garde Ctrl+K).
        assert_eq!(decision_entree(Some(Stop::BoutonApprouver), false, true), None);
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), false, true), None);
        // Le compositeur focusé ET le face-pop restent prioritaires sur tout.
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), true, true), None);
        // Tout autre focus : aucune décision.
        assert_eq!(decision_entree(Some(Stop::Rail(0)), false, false), None);
        assert_eq!(decision_entree(Some(Stop::ChampPalette), false, false), None);
        assert_eq!(decision_entree(None, false, false), None);
    }

    /// E08 S4 (finding F7) — la réconciliation des deux systèmes de focus précède le routage,
    /// dans les DEUX sens : (1) la saisie réelle (composeur focusé) relâche l'anneau via
    /// `relacher_focus_decision` → composeur engagé ⟹ JAMAIS de décision, même seconde pression
    /// (INV-1 « pas d'auto-approbation pendant la saisie » — structurel) ; (2) Tab relâche le
    /// composeur via `tab_cycle_anneau` → anneau sur bouton + composeur relâché ⟹ le PREMIER
    /// `Entrée` routé déclenche (ligne gelée V8 au premier appui). Le harnais headless
    /// `tests_f7_premier_entree` pince la même composition sur le focus egui RÉEL.
    #[test]
    fn reconciliation_anneau_composeur_avant_routage() {
        use crate::rail::NavState;

        // (1) Saisie réelle sur anneau-bouton : l'anneau est relâché AVANT le routage → aucune
        // décision, quelle que soit la pression (la dead-man's switch egui ne peut plus rendre
        // le garde mensonger : le composeur focusé reste focusé, l'anneau est parti).
        let mut nav = NavState::default();
        nav.focus = Some(Stop::BoutonRefuser);
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, None, "la saisie réelle relâche l'anneau");
        assert_eq!(decision_entree(nav.focus, true, false), None);
        assert_eq!(decision_entree(nav.focus, true, false), None, "même seconde pression : rien");

        // (2) Tab (composeur relâché) sur anneau-bouton : le PREMIER `Entrée` routé déclenche.
        let mut nav2 = NavState::default();
        nav2.focus = Some(Stop::BoutonApprouver);
        assert_eq!(decision_entree(nav2.focus, false, false), Some(true), "PREMIER Entrée : approuver");
        nav2.focus = Some(Stop::BoutonRefuser);
        assert_eq!(decision_entree(nav2.focus, false, false), Some(false), "PREMIER Entrée : refuser");
    }
}

/// E08 S4 (finding F7, revue visuelle live 2026-12-23) — harnais headless egui du chemin
/// clavier de la décision : le PREMIER `Entrée` sur le bouton de décision focusé déclenche, et
/// la saisie réelle ne déclenche JAMAIS. Reproduit la structure de focus de `update()` :
/// (1) chrome cliquable peint AVANT le composeur (titlebar, items rail, backdrop couches — tous
/// `Sense::click()` donc focusables egui) : c'est ce chrome qui absorbe le grab natif de focus
/// à Tab (egui donne le focus au premier widget intéressé), le composeur étant peint en dernier ;
/// (2) le composeur réel (TextEdit multiline, `lock_focus(true)`, id `chat_composer`) ; (3) la
/// logique du shell dans l'ordre de `update()` : Tab → [`tab_cycle_anneau`], réconciliation
/// nav↔composeur (`relacher_focus_decision`), `Entrée` → [`decision_entree`] avec le focus egui
/// RÉEL. Pince la ligne gelée V8 au PREMIER appui (avant le correctif, le premier `Entrée`
/// était avalé — captures f2-06 → f2-07) et son miroir INV-1 (« pas d'auto-approbation pendant
/// la saisie »).
#[cfg(test)]
mod tests_f7_premier_entree {
    use super::*;

    const ID_COMPOSER: &str = "chat_composer";

    /// Chrome focusable peint avant le composeur : 1 titlebar + NB_ITEMS items rail + 1 backdrop
    /// couches — l'inventaire réel du dessin (titlebar → rail → CentralPanel → Area couches).
    const CHROME_COUNT: usize = 2 + rail::NB_ITEMS;

    fn chrome_rect(i: usize) -> Rect {
        Rect::from_min_size(pos2(10.0 + 36.0 * i as f32, 10.0), egui::vec2(28.0, 28.0))
    }

    fn composer_rect() -> Rect {
        Rect::from_min_size(pos2(100.0, 600.0), egui::vec2(500.0, 44.0))
    }

    fn touche(key: egui::Key) -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]
    }

    /// Press + release sur `cible` — les deux événements dont egui a besoin pour `clicked()`
    /// (même idiome que `tests_area_couche_clic`).
    fn clic(cible: Rect) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerButton { pos: cible.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::default() },
            egui::Event::PointerButton { pos: cible.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::default() },
        ]
    }

    /// Un frame : logique du shell d'abord (raccourcis AVANT les panneaux — ordre de `update()`),
    /// puis les widgets dans l'ordre de dessin (chrome, puis composeur en dernier). `decision`
    /// capture le routage `Entrée` (cellule : `ctx.run` ne rend que des FullOutput).
    fn frame(
        ctx: &egui::Context,
        screen: Rect,
        events: Vec<egui::Event>,
        texte: &mut String,
        nav: &mut rail::NavState,
        decision: &std::cell::Cell<Option<bool>>,
    ) {
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
            |ctx| {
                // --- Logique du shell (comme update()). ---
                if ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
                    tab_cycle_anneau(ctx, nav);
                }
                let composeur_engage = ctx.memory(|m| m.has_focus(egui::Id::new(ID_COMPOSER)));
                if composeur_engage {
                    nav.relacher_focus_decision(); // réconciliation F7 (miroir de Tab).
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    decision.set(decision_entree(nav.focus, composeur_engage, false));
                }
                // --- Widgets dans l'ordre de update() : chrome d'abord, composeur en dernier. ---
                egui::CentralPanel::default().show(ctx, |ui| {
                    for i in 0..CHROME_COUNT {
                        let _ = ui.interact(chrome_rect(i), egui::Id::new(("f7_chrome", i)), egui::Sense::click());
                    }
                    ui.allocate_rect(composer_rect(), egui::Sense::click());
                    let inner = composer_rect().shrink2(egui::vec2(8.0, 5.0));
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                        ui.add(egui::TextEdit::multiline(texte).id(egui::Id::new(ID_COMPOSER)).lock_focus(true));
                    });
                });
            },
        );
    }

    /// Composeur focusé par clic délibéré (comme l'envoi/le clic carte) + UNE frame de chauffe
    /// avant tout Tab : le filtre `lock_focus` du TextEdit (`set_focus_lock_filter`) ne s'enregistre
    /// qu'une fois le composeur focusé depuis la frame précédente — dans l'app réelle il est actif
    /// AVANT tout Tab (F7 : « le focus ne quitte jamais le composeur » à Tab). Sans cette chauffe,
    /// le premier Tab ferait migrer le focus par la navigation native egui — artefact du harnais,
    /// pas de l'app — et le test ne pincerait plus rien.
    fn composer_focus_par_clic(
        ctx: &egui::Context,
        screen: Rect,
        texte: &mut String,
        nav: &mut rail::NavState,
        decision: &std::cell::Cell<Option<bool>>,
    ) {
        frame(ctx, screen, clic(composer_rect()), texte, nav, decision);
        frame(ctx, screen, vec![], texte, nav, decision); // filtre lock_focus actif + dead-man's switch satisfait.
        assert!(ctx.memory(|m| m.has_focus(egui::Id::new(ID_COMPOSER))), "prémisse : composeur focusé après le clic");
    }

    /// Scénario commun : attente pendante + chat au-dessus (stops présents), composeur focusé
    /// par clic délibéré (comme l'envoi), puis Tab jusqu'au bouton `cible`. À CHAQUE frame du
    /// cycle, le composeur ne doit JAMAIS avoir regagné le focus egui — la promesse de
    /// [`tab_cycle_anneau`] (le chrome peint avant lui absorbe le grab natif de Tab). Renvoie
    /// le nombre de Tabs utilisés.
    fn approcher_via_tab(
        ctx: &egui::Context,
        screen: Rect,
        cible: rail::Stop,
        texte: &mut String,
        nav: &mut rail::NavState,
        decision: &std::cell::Cell<Option<bool>>,
    ) -> usize {
        let mut tabs = 0;
        while nav.focus != Some(cible) {
            frame(ctx, screen, touche(egui::Key::Tab), texte, nav, decision);
            tabs += 1;
            assert!(tabs <= 4 * CHROME_COUNT, "le cycle n'a jamais atteint {cible:?}");
            assert!(
                !ctx.memory(|m| m.has_focus(egui::Id::new(ID_COMPOSER))),
                "F7 : le composeur doit relâcher le focus egui à Tab (tab {tabs}) — il le garde encore"
            );
        }
        tabs
    }

    /// F7 — le PREMIER `Entrée` déclenche : composeur focusé après l'envoi → Tab jusqu'à
    /// « Refuser » (composeur libre à chaque frame) → PREMIER `Entrée` = refus routé (le même
    /// geste que le clic). Avant le correctif, ce premier `Entrée` était un no-op silencieux
    /// (f2-05 → f2-06 : anneau sur « Refuser », bandeau toujours là) et le second déclenchait.
    #[test]
    fn premier_entree_declenche_apres_tab() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut texte = String::new();
        let mut nav = rail::NavState::default();
        nav.couches.push(rail::Couche::Chat);
        nav.set_approbation_attendue(true); // attente pendante + chat au-dessus : stops présents.
        let decision = std::cell::Cell::new(None);

        frame(&ctx, screen, vec![], &mut texte, &mut nav, &decision); // chauffe : rects enregistrés.
        composer_focus_par_clic(&ctx, screen, &mut texte, &mut nav, &decision);

        let tabs = approcher_via_tab(&ctx, screen, rail::Stop::BoutonRefuser, &mut texte, &mut nav, &decision);
        assert!(tabs > rail::NB_ITEMS, "les stops de décision suivent les stops rail ({tabs} Tabs)");

        decision.set(Some(true)); // sentinelle : le routage doit ÉCRIRE sa valeur.
        frame(&ctx, screen, touche(egui::Key::Enter), &mut texte, &mut nav, &decision);
        assert_eq!(
            decision.get(),
            Some(false),
            "F7 : le PREMIER Entrée sur « Refuser » focusé doit déclencher le refus (ligne gelée V8)"
        );
    }

    /// F7 miroir + INV-1 — la saisie réelle relâche l'anneau, aucune décision ne part pendant la
    /// saisie : composeur re-focusé par clic délibéré alors que l'anneau est sur « Refuser » →
    /// la réconciliation du shell (`relacher_focus_decision`) écarte l'anneau → PREMIER et
    /// SECOND `Entrée` ne déclenchent RIEN. Avant la réconciliation, le gate avalait le geste
    /// sans allouer le widget, le dead-man's switch egui relâchait le focus composeur — et le
    /// second `Entrée` déclenchait (« auto-approbation pendant la saisie »).
    #[test]
    fn saisie_reelle_relache_l_anneau_aucune_decision() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut texte = String::new();
        let mut nav = rail::NavState::default();
        nav.couches.push(rail::Couche::Chat);
        nav.set_approbation_attendue(true);
        let decision = std::cell::Cell::new(None);

        frame(&ctx, screen, vec![], &mut texte, &mut nav, &decision);
        composer_focus_par_clic(&ctx, screen, &mut texte, &mut nav, &decision);
        let _ = approcher_via_tab(&ctx, screen, rail::Stop::BoutonRefuser, &mut texte, &mut nav, &decision);

        // Clic délibéré sur le composeur : la saisie réelle reprend la main (l'anneau est encore
        // sur « Refuser » ce frame — la réconciliation tourne la frame suivante, comme update()).
        frame(&ctx, screen, clic(composer_rect()), &mut texte, &mut nav, &decision);
        assert!(ctx.memory(|m| m.has_focus(egui::Id::new(ID_COMPOSER))), "prémisse : composeur re-focusé");
        assert_eq!(nav.focus, Some(rail::Stop::BoutonRefuser), "l'anneau est encore sur le bouton ce frame");

        decision.set(Some(true));
        frame(&ctx, screen, touche(egui::Key::Enter), &mut texte, &mut nav, &decision);
        assert_eq!(nav.focus, None, "la saisie réelle relâche l'anneau (réconciliation F7)");
        assert_eq!(decision.get(), None, "INV-1 : aucune décision pendant la saisie (1re pression)");

        decision.set(Some(true));
        frame(&ctx, screen, touche(egui::Key::Enter), &mut texte, &mut nav, &decision);
        assert_eq!(decision.get(), None, "INV-1 : aucune décision pendant la saisie (2e pression — F7 ne migre pas ici)");
    }
}

#[cfg(test)]
mod tests_statut_barre {
    use super::*;

    fn artefact_ok() -> EntryScan {
        EntryScan {
            path: std::path::PathBuf::from("skill-a/SKILL.md"),
            result: Ok(bmad_core::Skill { name: "a".into(), description: "A".into() }),
        }
    }

    fn artefact_casse() -> EntryScan {
        EntryScan {
            path: std::path::PathBuf::from("skill-b/SKILL.md"),
            result: Err(bmad_core::ParseError::OuvreuseAbsente),
        }
    }

    /// EARS-03 / FRAÎCHEUR_NOMINALE : watcher armé + données entièrement lisibles → statut sain
    /// (seul cas du dot vert, INV-2 par preuve — la fraîcheur horodatée fait foi).
    #[test]
    fn arme_donnees_saines_donne_statut_actif() {
        let catalog = Catalog::Entries(vec![artefact_ok(), artefact_ok()]);
        assert_eq!(statut_barre(true, &catalog), StatutBarre::Actif);
    }

    /// EARS-03 / WATCHER_INACTIF : spawn → None. Priorité à l'inactivité même sur un catalogue
    /// sain au boot : sans surveillance armée il n'y a jamais eu de snapshot — rien ne prouve
    /// « actif » (INV-2, aucun faux vert).
    #[test]
    fn watcher_jamais_arme_donne_inactif_meme_sur_catalogue_sain() {
        let catalog = Catalog::Entries(vec![artefact_ok()]);
        assert_eq!(statut_barre(false, &catalog), StatutBarre::Inactif);
        // Chaîne littérale EARS figée par la décision OQ1-b.
        assert_eq!(libelle_statut(&StatutBarre::Inactif, "09:07:05"),
                   "Watcher inactif — données du 09:07:05");
    }

    /// EARS-03 / ERREUR_ISOLÉE (décision OQ1-b) : watcher VIVANT avec ≥ 1 artefact illisible →
    /// ambre porteur du compte, jamais le mot « inactif » ; singulier contractuel à 1.
    #[test]
    fn erreurs_isolees_sur_watcher_vivant_jamais_le_mot_inactif() {
        let un = Catalog::Entries(vec![artefact_ok(), artefact_casse()]);
        assert_eq!(statut_barre(true, &un), StatutBarre::ArtefactsIllisibles(1));
        assert_eq!(libelle_statut(&StatutBarre::ArtefactsIllisibles(1), "09:07:05"),
                   "1 artefact illisible — données du 09:07:05");

        let deux = Catalog::Entries(vec![artefact_casse(), artefact_casse()]);
        assert_eq!(statut_barre(true, &deux), StatutBarre::ArtefactsIllisibles(2));
        let texte = libelle_statut(&StatutBarre::ArtefactsIllisibles(2), "09:07:05");
        assert_eq!(texte, "2 artefacts illisibles — données du 09:07:05");
        assert!(!texte.to_lowercase().contains("inactif"));
    }

    /// Racine morte en vol (snapshot RootErr) : statut propre « Projet illisible » — là non plus,
    /// jamais « inactif » (la surveillance est vivante, c'est le parcours disque qui échoue).
    #[test]
    fn root_err_live_est_projet_illisible_pas_inactif() {
        let catalog = Catalog::RootErr(bmad_core::ParseError::OuvreuseAbsente);
        assert_eq!(statut_barre(true, &catalog), StatutBarre::ProjetIllisible);
        let texte = libelle_statut(&StatutBarre::ProjetIllisible, "09:07:05");
        assert_eq!(texte, "Projet illisible — données du 09:07:05");
    }

    /// Horodatage local : forme « HH:MM:SS » garantie quel que soit le fuseau de la machine.
    #[test]
    fn heure_locale_forme_hh_mm_ss() {
        let h = heure_locale(std::time::SystemTime::UNIX_EPOCH);
        assert_eq!(h.len(), 8, "forme HH:MM:SS attendue, reçu : {h}");
        let cs: Vec<char> = h.chars().collect();
        assert_eq!(&cs[2..3], &[':']);
        assert_eq!(&cs[5..6], &[':']);
        for c in cs.iter().filter(|c| **c != ':') {
            assert!(c.is_ascii_digit(), "chiffre attendu, reçu : {h}");
        }
    }
}

#[cfg(test)]
mod tests_ping_invalidation {
    use super::*;

    fn snapshot(url: &str, cle: &str, timeout_s: u64) -> (String, String, u64) {
        (url.to_owned(), cle.to_owned(), timeout_s)
    }

    fn ping_ok() -> ping::EtatPing {
        ping::EtatPing::Repondu(Ok(ping::ReponsePing {
            modeles: vec!["qwen4".to_owned()],
            latence: std::time::Duration::from_millis(42),
        }))
    }

    /// Loopback 1 (EDIT_INVALIDATION, matrice gelée) — succès puis édition d'un champ → l'état
    /// revient « jamais testé » : le vert ne prouvait que la configuration au lancement (INV-2
    /// stricte). Sans édition, le résultat reste valable.
    #[test]
    fn reponse_puis_edition_invalide() {
        let etat = ping_ok();
        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "", 30), "aucune édition : pas d'invalidation");
        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://pc-fixe.local:1234/v1", "", 30), "édition de l'url");
        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "sk-x", 30), "édition de la clé");
        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &etat, "http://localhost:1234/v1", "", 45), "édition du timeout");
    }

    /// L'échec est invalidé de la même façon (même principe d'honnêteté : wording périmé après
    /// édition) ; « jamais testé » / ping en vol et snapshot absent ne s'invalident JAMAIS.
    #[test]
    fn bornes_de_la_regle() {
        let echec = ping::EtatPing::Repondu(Err(ping::CasEchec::ServeurEteint));
        assert!(ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &echec, "http://autre.local:1234/v1", "", 30), "échec aussi invalidé");
        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &ping::EtatPing::JamaisTeste, "x", "", 30));
        assert!(!ping_a_invalider(Some(&snapshot("http://localhost:1234/v1", "", 30)), &ping::EtatPing::EnCours, "x", "", 30));
        assert!(!ping_a_invalider(None, &ping_ok(), "x", "", 30), "pas de snapshot : rien à invalider");
    }
}

/// Régression signalée par Gilles le 2026-12-21 après le commit 7b2aa14 : « plus rien n'est
/// cliquable quand j'ouvre l'application ». Cause racine : le hit-test d'egui (`hit_test.rs`)
/// iterate les widgets front-à-back et s'arrête dès qu'un widget dont l'`interact_rect` couvre la
/// zone de recherche du pointeur — « nothing behind this layer could ever be interacted with » —
/// indépendamment de son `sense` : le widget « move » plein écran de l'`Area` overlay bloquait
/// donc catalogue et rail même au boot. Correctif (dispatch main.rs) : cette Area n'existe QUE
/// tant qu'une couche est ouverte. Contrat testé ici :
/// - boot, aucune couche ouverte → pas d'Area → les panneaux dessous gardent le pointeur ;
/// - couche ouverte → le backdrop plein viewport bloque le chrome dessous (contractuel), tandis
///   que les widgets peints DANS l'Area (✕, « Tester la connexion », switch…) reçoivent leurs
///   clics — même couche, ajoutés après le widget « move » de l'Area.
#[cfg(test)]
mod tests_area_couche_clic {
    use super::*;

    /// Panneau dessous (catalogue/rail) : bouton peint dans le CentralPanel.
    fn cible_dessous() -> Rect {
        Rect::from_min_size(pos2(200.0, 200.0), egui::vec2(120.0, 30.0))
    }

    /// Widget DANS l'Area (façon ✕) : peint dans le contenu de la couche, ajouté après le widget
    /// « move » de l'Area.
    fn cible_dans_area() -> Rect {
        Rect::from_min_size(pos2(900.0, 100.0), egui::vec2(30.0, 30.0))
    }

    /// Press + release sur `cible` — les deux événements dont egui a besoin pour `clicked()`.
    fn clic(cible: Rect) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerButton {
                pos: cible.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: cible.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ]
    }

    /// Un frame avec la même structure que le dispatch de main.rs : CentralPanel dessous
    /// cliquable, puis — uniquement si `couche_ouverte` — l'Area plein écran au-dessus (ordres
    /// Middle > Background), construite exactement comme main.rs la construit
    /// (`interactable(false)` + allocation plein viewport). `ctx.run` renvoie un `FullOutput`
    /// sans chemin de retour vers l'appelant → capture par deux cellules.
    fn frame(
        ctx: &egui::Context,
        screen: Rect,
        events: Vec<egui::Event>,
        couche_ouverte: bool,
        dessous: &std::cell::Cell<bool>,
        dans_area: &std::cell::Cell<bool>,
    ) {
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if ui.put(cible_dessous(), egui::Button::new("cible")).clicked() {
                        dessous.set(true);
                    }
                });
                if couche_ouverte {
                    let _ = egui::Area::new(Id::new("couches_overlay"))
                        .fixed_pos(pos2(0.0, 0.0))
                        .movable(false)
                        .interactable(false)
                        .show(ctx, |ui| {
                            ui.allocate_rect(screen, egui::Sense::empty());
                            if ui.put(cible_dans_area(), egui::Button::new("✕")).clicked() {
                                dans_area.set(true);
                            }
                        })
                        .inner;
                }
            },
        );
    }

    /// Fait tourner le scénario `couche_ouverte` sur trois frames : deux frames de chauffe (le
    /// routage des clics lit les rects du pass PRÉCÉDENT), puis un frame de mesure portant
    /// `events`. Renvoie (clic reçu par le panneau dessous, clic reçu par le widget dans l'Area).
    fn mesure(couche_ouverte: bool, events: Vec<egui::Event>) -> (bool, bool) {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let dessous = std::cell::Cell::new(false);
        let dans_area = std::cell::Cell::new(false);
        for _ in 0..2 {
            frame(&ctx, screen, vec![], couche_ouverte, &dessous, &dans_area);
        }
        frame(&ctx, screen, events, couche_ouverte, &dessous, &dans_area);
        (dessous.get(), dans_area.get())
    }

    /// Boot : aucune couche ouverte → l'Area overlay n'existe pas → catalogue et rail gardent
    /// le pointeur (la régression 7b2aa14 venait de l'Area permanente).
    #[test]
    fn au_boot_sans_couche_les_panneaux_dessous_recoivent_le_clic() {
        let (dessous, _) = mesure(false, clic(cible_dessous()));
        assert!(
            dessous,
            "boot sans couche ouverte : catalogue/rail doivent recevoir le clic (régression 7b2aa14)"
        );
    }

    /// Couche ouverte : le backdrop plein viewport bloque le chrome dessous (contractuel — un
    /// geste derrière le voile ne doit rien modifier), et les widgets peints dans l'Area gardent
    /// leurs clics.
    #[test]
    fn couche_ouverte_le_backdrop_bloque_le_dessous_l_area_garde_ses_widgets() {
        let (dessous, _) = mesure(true, clic(cible_dessous()));
        assert!(!dessous, "couche ouverte : le backdrop plein viewport doit bloquer le panneau dessous");
        let (_, dans_area) = mesure(true, clic(cible_dans_area()));
        assert!(
            dans_area,
            "couche ouverte : les widgets peints dans l'Area (✕, switch…) doivent rester cliquables"
        );
    }
}
