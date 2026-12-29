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

// Backlog 16 — mémoire du root projet hors repo (`~/.config/bma-studio/projet.toml`) : cœur pur
// testé + disque à chemin injecté (REQ-01/17/23). La sémantique vit dans le module, le shell
// ne fait que booter/réécrire/effacer la mémoire et router le panneau projet.
mod memoire_projet;

// E15 S1 — bootstrap BMAD à la création : cœur pur (taxonomie d'erreurs, mapping payload AD-30,
// vérification de charge AD-29, verrou AD-32, date ISO locale, prévol AD-36) + seam `SourceAmont`
// injectable et `installer` à hook d'interruption par étape (AD-27…AD-36, arch-epic).
mod bootstrap;

// Backlog 16 — panneau projet : ouvrir / créer / clôturer (REQ-04..19, REQ-25). Navigateur
// d'arborescence maison au comp validé `mockups/modal-ouverture-projet.html` (breadcrumb sans
// titre, lignes 32 px, chevrons pivotants, création en ligne, pied chemin + deux gestes). La
// sémantique (arbre, navigation, validation) vit dans le module testé ; le shell ne fait que
// peindre et router les gestes.
mod panneau_projet;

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

// E14-REQ-01/02 (epic accueil-dashboard, story S1) : le dashboard d'accueil au comp `dash.png`
// redevient la vue de base — peinture sur données réelles (arbres vN, roster, sessions vivantes),
// helpers purs testables, gestes repliés sur les surfaces réelles (palette, Sprint, sélecteur
// Sessions, aperçu). Le catalogue skills réel quitte la vue de base pour la couche `SKILLS` du rail.
mod dashboard;

// Plan « dégradés conformes mockup » (2026-12-28) : module de peinture partagé — dégradés
// linéaires/radiaux procéduraux en textures ColorImage cachées, masque arrondi, cache
// frame-persistant ; UN SEUL idiome pour tous les sites du comp (fin des « milieux de famille »).
mod degrade;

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
// Plan « dégradés conformes mockup » (2026-12-28) — tokens DESIGN.md / valeurs codées du comp
// `dashboard-native.html`, transplantés tels quels (règle mockups AGENTS.md ; aucune couleur
// inventée : les « milieux de famille » aplatis #4FA0F0/#46AFEC/#4A92F0 sont SUPPRIMÉS).
const ACCENT_GLOW: Color32 = Color32::from_rgb(0x6e, 0xd4, 0xf5); // --accent-glow (DESIGN.md ; fin des dégradés / glow hero)
const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(12, 21, 33, 33); // --accent-soft rgba(90,162,255,.13) (DESIGN.md) — stockage premultiplié : 90×33/255≈12, 162×33/255≈21, 255×33/255=33
const BLEU: Color32 = Color32::from_rgb(0x6d, 0xb3, 0xf2); // --blue-story (DESIGN.md ; --blue du comp — promu de tickets_view)
const KEY_BAS: Color32 = Color32::from_rgb(0x1a, 0x1d, 0x25); // comp `.key` : bas du gradient 180deg #1a1d25
const KEY_BORD_BAS: Color32 = Color32::from_rgb(0x23, 0x27, 0x2f); // comp `.key` : border-bottom 2.5px #23272f
const HUB_HAUTE: Color32 = Color32::from_rgb(0x22, 0x27, 0x34); // comp `.hub` : radial-gradient(circle at 35% 30%, #222734, …)
const SWITCH_BORD: Color32 = Color32::from_rgb(0x3a, 0x41, 0x50); // comp `.switch` : border 1.5px #3a4150
const BLANC_DOUX: Color32 = Color32::from_rgb(0xf4, 0xfa, 0xff); // comp `.switch.on .knob` / `.btn-primary` : #F4FAFF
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
// Hover d'une carte agent de la table ronde : `.tile:hover` du comp `dashboard-native.html`
// (`border-color:#465066`) — valeur transposée telle quelle, même discipline que CLOSE_HOVER_BG
// (bordure de survol du comp, pas un token inventé).
const TILE_HOVER_BORDER: Color32 = Color32::from_rgb(0x46, 0x50, 0x66);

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

// --- E01-REQ-06 : la signature face-pop en tween immediate-mode -------------------------
// Track dwPop complète (.58 s, pic overshoot scale 1.075 @52 %, settle .982@72 % puis
// 1.012@88 %) — chiffres figés de EARS E01-REQ-06 et tokens motion.face-pop-open de
// DESIGN.md ; détail des poses intermédiaires repris du prototype v1 (source documentée,
// cf. memlog de l'epic). Pas d'API d'animation egui : c'est volontairement un échantillonnage
// manuel par frame — le tween EST la mécanique immediate-mode que le gate sensoriel valide.

/// Durée de l'ouverture signature (DESIGN.md motion.face-pop-open : .58 s) — E14-REQ-04 :
/// l'ouverture de CHAQUE fenêtre de la pile rail suit cette pose (story S2 de l'épic).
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
/// Polices embarquées (2026-12-29, demande Gilles) — remplace la pile par défaut d'egui 0.31
/// (Ubuntu-Light → NotoEmoji → emoji-icon-font, qui produisait des carrés tofu : ✕ U+2715,
/// →, ⇒, ▶, ■, ▍ absents de Ubuntu-Light et des repliks emoji).
///
/// Pile choisie après inventaire des 52 glyphes non-ASCII des littéraux `bmad-ui/src/**`
/// (couverture mesurée par inspection des cmap, `_bmad-output/.tmp-build/cmap.py`) :
/// - **Inter Regular** (OFL, celle déclarée dans DESIGN.md) en principal : neutre, même
///   famille d'esprit que l'actuelle ; couvre 64/73 glyphes testés, y compris → ↑ ↓ ←,
///   ⇒ ⇔, ✓, ▶, ■, Δ, π, ≤ ≥ ≠ ≈ ± ° µ § — manquent seulement ✕, ▍, ▾, ∈, ∩, ≡.
/// - **DejaVu Sans** en repli : couvre les 6 manquants d'Inter (seuls ＋ plein-largeur et
///   ❌, non rendus, restent absents) ; n'est consultée que pour les glyphes absents d'Inter.
/// - **DejaVu Sans Mono** en repli monospace après Hack (⟹ manquant dans Hack).
/// Les polices emoji par défaut sont conservées en fin de pile (aucun emoji n'est rendu
/// aujourd'hui, mais le repli reste disponible). Aucune dépendance au système : l'app rend
/// la même chose sur n'importe quelle machine.
fn installer_polices(ctx: &egui::Context) {
    let mut definitions = egui::FontDefinitions::default();
    definitions.font_data.insert(
        "Inter".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf"))),
    );
    definitions.font_data.insert(
        "DejaVu Sans".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/DejaVuSans.ttf"))),
    );
    definitions.font_data.insert(
        "DejaVu Sans Mono".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/DejaVuSansMono.ttf"))),
    );
    definitions
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".to_owned());
    definitions
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(1, "DejaVu Sans".to_owned());
    definitions
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(1, "DejaVu Sans Mono".to_owned());
    definitions
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(2, "DejaVu Sans".to_owned());
    ctx.set_fonts(definitions);
}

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
/// - composer focusé → `Entrée` lui appartient (gel E06), JAMAIS routé vers une décision
///   destructrice pendant la saisie (INV-1 « la décision reste un geste délibéré ») → `None` ;
/// - focus sur un bouton de décision → la décision du bouton focusé (le bouton focusé gagne) ;
/// - tout autre focus (rail, palette, aucun) → `None`.
fn decision_entree(focus: Option<rail::Stop>, focus_compositeur: bool) -> Option<bool> {
    if focus_compositeur {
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

/// Backlog 16 — thread de réveil générique : pompe UN `Receiver` vers la file `pending_*` en
/// armant un repaint IMMÉDIAT à chaque prise reçue (idiome E03-REQ-01 — la latence disque→écran
/// ne dépend que du polling + debounce, jamais d'un event souris). Le drapeau d'arrêt
/// (`arret_reveil`, génération de la racine) permet au thread de sortir proprement en ≤ 250 ms
/// sur un changement de racine : son `Receiver` est dropé là, et le producteur (thread
/// bmad-watch / moteur) meurt au prochain envoi — aucun changement bmad-watch (plan). Jamais
/// d'async : thread std bloquant ; egui::Context Clone+Send, mécanisme officiel de wake-up
/// inter-threads.
fn armer_reveil<T: Send + 'static>(
    ctx: &egui::Context,
    recepteur: std::sync::mpsc::Receiver<T>,
    file: std::sync::Arc<std::sync::Mutex<Vec<T>>>,
    arret: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    let ctx_wake = ctx.clone();
    std::thread::spawn(move || loop {
        if arret.load(std::sync::atomic::Ordering::Relaxed) {
            return; // changement de racine — sortie propre (le Receiver meurt ici → producteur au prochain envoi).
        }
        match recepteur.recv_timeout(std::time::Duration::from_millis(250)) {
            Ok(item) => {
                file.lock().unwrap_or_else(|e| e.into_inner()).push(item);
                ctx_wake.request_repaint();
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return, // producteur mort.
        }
    });
}

/// Backlog 16 — liaison d'une racine : TOUT ce que l'app tient d'un root (scan catalogue,
/// trois watchers, moteur, files pending) naît ici. Le MÊME code sert au boot (main) et au
/// changement de racine (REQ-02/03 + tâche 2 du plan — « factoriser la liaison racine en
/// fonction réutilisable »).
struct LiaisonRacine {
    racine: std::path::PathBuf,
    catalog: Catalog,
    watcher_armed: bool,
    boot_taken_at: std::time::SystemTime,
    pending_snapshots: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<Catalog>>>>,
    watch_rx: Option<std::sync::mpsc::Receiver<bmad_watch::Snapshot<Catalog>>>,
    arbres: tickets_view::ArbresDisque,
    pending_arbres: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<tickets_view::ArbresDisque>>>>,
    watch_tree_rx: Option<std::sync::mpsc::Receiver<bmad_watch::Snapshot<tickets_view::ArbresDisque>>>,
    docs: documents_view::DocsDisque,
    pending_docs: std::sync::Arc<std::sync::Mutex<Vec<bmad_watch::Snapshot<documents_view::DocsDisque>>>>,
    watch_docs_rx: Option<std::sync::mpsc::Receiver<bmad_watch::Snapshot<documents_view::DocsDisque>>>,
    engine_tx: std::sync::mpsc::Sender<EngineCommand>,
    evenements: Option<std::sync::mpsc::Receiver<EngineEvent>>,
    engine_fini: std::sync::mpsc::Receiver<()>,
    pending_events: std::sync::Arc<std::sync::Mutex<Vec<EngineEvent>>>,
}

/// Lie une racine à l'app : premier scan direct (paint immédiat, INV-3), trois watchers
/// (skills + `_bmad-output` tickets + documents — compteurs de version INDÉPENDANTS, E03/E04),
/// moteur (`demarrer` — AUCUN appel réseau au boot, INV-1). Une racine vide (mémoire absente)
/// lie un état dégénéré : catalogue RootErr, watchers non armés, moteur inerte — le tout reste
/// derrière le panneau bloquant.
fn ligaturer_racine(racine: std::path::PathBuf) -> LiaisonRacine {
    // Backlog 16 (REQ-03/D2 + revue step-04) — racine vide (premier lancement sans mémoire) :
    // état DÉGÉNÉRÉ réellement inerte. Les `join` d'une racine vide seraient des chemins RELATIFS
    // résolus contre le cwd du processus — un lancement depuis un repo armerait watchers et
    // catalogue sur le cwd derrière le panneau bloquant. On lit donc des sentinelles ABSOLUES
    // inexistantes (dégradations typées honnêtes, INV-3), sans watcher ni moteur ; `fini` est
    // pré-satisfait pour qu'aucun acquit moteur ne soit attendu depuis cet état.
    if racine.as_os_str().is_empty() {
        let absent = std::path::Path::new("/");
        let catalog = match bmad_core::scan_skills_dir(absent.join(".agents").join("skills")) {
            Ok(entries) => Catalog::Entries(entries),
            Err(err) => Catalog::RootErr(err),
        };
        let (engine_tx, commandes_non_lues) = std::sync::mpsc::channel();
        drop(commandes_non_lues); // aucun moteur : tout `send` échoue silencieusement (callers ignorent)
        let (fin_tx, engine_fini) = std::sync::mpsc::channel();
        fin_tx.send(()).ok(); // fini pré-satisfait : le switch depuis l'état dégénéré n'attend rien.
        return LiaisonRacine {
            racine,
            catalog,
            watcher_armed: false,
            boot_taken_at: std::time::SystemTime::now(),
            pending_snapshots: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            watch_rx: None,
            arbres: tickets_view::charger_arbres(absent),
            pending_arbres: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            watch_tree_rx: None,
            docs: documents_view::lister_documents(absent),
            pending_docs: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            watch_docs_rx: None,
            engine_tx,
            evenements: None,
            engine_fini,
            pending_events: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        };
    }
    let skills_dir = racine.join(".agents").join("skills");
    // Slice E03-REQ-03 : l'instant de CE scan est la fraîcheur des données affichées tant
    // qu'aucun snapshot n'a été appliqué — et CELLE du cas watcher jamais armé (la chaîne
    // littérale « Watcher inactif — données du {t} » porte alors cet horodatage).
    let boot_taken_at = std::time::SystemTime::now();
    let catalog = match bmad_core::scan_skills_dir(skills_dir.clone()) {
        Ok(entries) => Catalog::Entries(entries),
        Err(err) => Catalog::RootErr(err),
    };

    // E03-REQ-01 : chaîne vivante — le MÊME scan est recomputé en entier à chaque rafale
    // consolidée (notify + quiétude DEBOUNCE 300 ms) et livré en snapshot vN par channel mpsc
    // interne. Lecture directe du disque à chaque prise, jamais de diffs ni d'état recopié
    // (INV-3).
    let watch_rx = bmad_watch::spawn(skills_dir.clone(), bmad_watch::DEBOUNCE, move || {
        match bmad_core::scan_skills_dir(&skills_dir) {
            Ok(entries) => Catalog::Entries(entries),
            Err(err) => Catalog::RootErr(err),
        }
    });
    // Slice E03-REQ-03 : la surveillance a-t-elle pu être armée ? `None` = racine absente ou
    // illisible au spawn — la barre de statut bascule en ambre honnête (INV-2).
    let watcher_armed = watch_rx.is_some();
    // File des snapshots reçus — remplie par le thread de réveil (`armer_reveil`), vidée par
    // update(). Le channel mpsc n'est pas un event egui : sans pompage, aucune frame ne
    // suivrait un event disque en veille.
    let pending_snapshots = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // Slice E04-REQ-02 (D3) : MÊME contrat de fraîcheur pour l'arbre de tickets — second
    // watcher sur `<root>/_bmad-output` (recompute complet, INV-3, compteurs indépendants).
    let arbres_boot = tickets_view::charger_arbres(&racine);
    let watch_tree_rx = {
        let root_watch = racine.clone();
        bmad_watch::spawn(racine.join("_bmad-output"), bmad_watch::DEBOUNCE, move || {
            tickets_view::charger_arbres(&root_watch)
        })
    };
    let pending_arbres = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // Slice S2 (E04-REQ-03) : MÊME contrat pour la vue Documents — troisième watcher.
    let docs_boot = documents_view::lister_documents(&racine);
    let watch_docs_rx = {
        let root_watch_docs = racine.clone();
        bmad_watch::spawn(racine.join("_bmad-output"), bmad_watch::DEBOUNCE, move || {
            documents_view::lister_documents(&root_watch_docs)
        })
    };
    let pending_docs = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // E06 — moteur v1 : AUCUN appel réseau au boot (INV-1 par construction — le moteur n'ouvre
    // rien tant qu'aucune commande Envoyer n'arrive).
    let bmad_engine::Moteur {
        commandes: engine_tx,
        evenements: engine_rx,
        fini: engine_fini,
    } = bmad_engine::demarrer(racine.clone());
    let pending_events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    LiaisonRacine {
        racine,
        catalog,
        watcher_armed,
        boot_taken_at,
        pending_snapshots,
        watch_rx,
        arbres: arbres_boot,
        pending_arbres,
        watch_tree_rx,
        docs: docs_boot,
        pending_docs,
        watch_docs_rx,
        engine_tx,
        evenements: Some(engine_rx),
        engine_fini,
        pending_events,
    }
}

// --- Garde SIGTERM (bug 11 — trace de clôture) ---------------------------------------------------------------

/// Posé par le thread gardien à la réception d'un SIGTERM ; `update()` le lit et performe la
/// fermeture gracieuse. Statique car le signal arrive HORS boucle d'évènements (aucun évènement
/// winit sur lequel le pister).
static SIGTERM_RECU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Contexte UI rangé à la construction de l'app — la garde s'en sert pour réveiller `update()`
/// par `request_repaint` (même idiome que les pumps de réveil). `None` avant construction :
/// le drapeau suffit, la première peinture le lira quand même.
static CTX_UI: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();

/// Bloque SIGTERM process-wide (appelé en tête de `main()`, AVANT tout spawn de thread — les
/// threads suivants héritent du masque). Bug 11 : SIGTERM tuait le processus par défaut SANS que
/// le moteur n'écrive `session_end`. Un signal bloqué est consommé atomiquement par le `sigwait`
/// de la garde — aucun gestionnaire de signal, rien d'asynchrone à faire en contexte signal.
fn bloquer_sigterm() {
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

/// Thread gardien (bug 11) : bloqué sur `sigwait` pour SIGTERM ; à réception, pose le drapeau et
/// réveille `update()` (fermeture gracieuse → `session_end{raison:"app_exit"}` par session ouverte
/// → Close viewport). Le premier signal gagne ; les suivants restent pendants (masque persistant)
/// — pas de double fermeture. Hors périmètre (ticket muet) : SIGINT.
fn demarrer_garde_sigterm() {
    std::thread::spawn(|| {
        unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGTERM);
            let mut sig: libc::c_int = 0;
            if libc::sigwait(&set, &mut sig) == 0 && sig == libc::SIGTERM {
                SIGTERM_RECU.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(ctx) = CTX_UI.get() {
                    ctx.request_repaint();
                }
            }
        }
    });
}

fn main() -> eframe::Result {
    // Bug 11 — SIGTERM n'est plus une mort silencieuse : bloqué process-wide avant tout spawn
    // (threads héritiers du masque) ; la garde réveille `update()` qui performe la fermeture
    // gracieuse (`Quitter` + acquit borné → le moteur écrit `session_end` AVANT son arrêt).
    bloquer_sigterm();
    demarrer_garde_sigterm();

    // Backlog 16 (REQ-02/03 + décision Gilles 2026-12-27) — la mémoire gagne toujours :
    // `argv[1]` et le repli cwd disparaissent de la résolution racine (l'argument en ligne de
    // commande n'existait que pendant le dev ; le produit final se lance par double-clic ou au
    // terminal). Root mémorisé ET trouvable → ouverture directe (REQ-02) ; sinon panneau
    // strictement bloquant (REQ-03). D1 : mémoire présente mais root introuvable → également
    // panneau — le boot ne teste jamais l'ouverture d'un root avant de l'afficher comme candidat.
    let memoire = memoire_projet::charger_valide();
    let projet_memorise = memoire.is_some();
    let root = memoire.map(|m| m.racine).unwrap_or_default();

    // Liaison racine (catalogue + 3 watchers + moteur) — le MÊME code sert au changement de
    // racine (backlog 16, tâche 2 du plan).
    let mut liaison = ligaturer_racine(root);
    let arret_reveil = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

    // Slice S2 (E05-REQ-03/04) — canal mpsc typé du ping : thread std → UI, un résultat par clic.
    // Créé ici dans `main()` ; l'app tient les deux extrémités (Sender pour lancer, Receiver pour
    // pomper dans update()). Jamais d'async : reqwest::blocking vit dans le thread spawned par clic.
    let (ping_tx, ping_rx) = std::sync::mpsc::channel();

    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false) // frameless : aucun chrome OS visible
        .with_title("BMAStudio")
        // app_id Wayland = id du .desktop (packaging/bmastudio.desktop) : sans lui,
        // GNOME Shell ne rattache pas la fenêtre au raccourci (dock sans icône,
        // pas d'épinglage — bug HITL epic-packaging-deb, 2026-12-29).
        .with_app_id("bmastudio")
        .with_inner_size([1280.0, 800.0]);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native("BMAStudio", options, Box::new(|cc| {
        // Bug 11 — contexte UI rangé pour la garde SIGTERM (réveil de `update()` par repaint).
        let _ = CTX_UI.set(cc.egui_ctx.clone());
        // E02-REQ-06 : LE style/Visuals unique du cockpit, posé UNE fois au démarrage et nourri
        // exclusivement des tokens DESIGN.md — cf. `transplanted_visuals`. Aucun rendu écran ne
        // change (tout est peint à la main depuis les mêmes tokens) ; c'est le verrou structurel.
        installer_polices(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(transplanted_visuals());
        // Les petits cercles pleins passent sinon par le chemin « prerasterized discs »
        // d'epaint (quad texturé) qui rendait notre mark en CARRÉ au lieu d'un rond
        // (vérifié sur captures — constat visuel E01-REQ-02). Géométrie réelle à la place.
        cc.egui_ctx.tessellation_options_mut(|o| o.prerasterized_discs = false);

        // Backlog 16 — threads de réveil (E03-REQ-01 / E04-REQ-02 / S2 / E06) : chaque channel
        // de la liaison est pompé vers sa file `pending_*` par [`armer_reveil`] — repaint
        // IMMÉDIAT à chaque prise, la latence disque→écran ne dépend que du polling + debounce.
        // Le drapeau `arret_reveil` (UNE génération par racine) les fait sortir ≤ 250 ms sur un
        // changement de racine : leurs Receiver sont dropés là et les producteurs (bmad-watch /
        // moteur) meurent au prochain envoi — aucun changement bmad-watch (plan).
        if let Some(rx) = liaison.watch_rx.take() {
            armer_reveil(&cc.egui_ctx, rx, std::sync::Arc::clone(&liaison.pending_snapshots), std::sync::Arc::clone(&arret_reveil));
        }
        if let Some(rx) = liaison.watch_tree_rx.take() {
            armer_reveil(&cc.egui_ctx, rx, std::sync::Arc::clone(&liaison.pending_arbres), std::sync::Arc::clone(&arret_reveil));
        }
        if let Some(rx) = liaison.watch_docs_rx.take() {
            armer_reveil(&cc.egui_ctx, rx, std::sync::Arc::clone(&liaison.pending_docs), std::sync::Arc::clone(&arret_reveil));
        }
        if let Some(rx) = liaison.evenements.take() {
            armer_reveil(&cc.egui_ctx, rx, std::sync::Arc::clone(&liaison.pending_events), std::sync::Arc::clone(&arret_reveil));
        }

        Ok(Box::new(BmaStudioApp::new(liaison, ping_tx, ping_rx, arret_reveil, projet_memorise)))
    }))
}

/// État du tooltip custom en cours (E01-REQ-05) : quel déclencheur est survolé et
/// depuis quand — le popup ne s'affiche qu'après TOOLTIP_DELAY_S de survol continu.
/// `pub(crate)` : le catalogue panneau flottant (E14) porte le même idiome de tooltip.
pub(crate) struct TipState {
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
    /// E14 — état du dashboard d'accueil (roster + lignes rescannés à chaque snapshot vN / boot /
    /// fin de tour ; dock survolé ; dernière copie). Les données affichées restent celles des
    /// snapshots vN et du disque — jamais un store interne (INV-3).
    dash: dashboard::EtatDashboard,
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
    /// foi) : scan de boot tant qu'aucun snapshot n'a été appliqué, puis `taken_at` du dernier
    /// vN APPLIQUÉ — catalogue, arbres ou documents (bug 7 : la fraîcheur suit TOUTES les rafales
    /// du watcher, pas seulement celles du catalogue).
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
    /// Bug 14 v2 (décision produit Gilles 2026-12-28, révisée) — mémoire TEMPORAIRE des
    /// commentaires non envoyés (brouillons), par code d'agent : au moment où la fenêtre de A
    /// se ferme pour ouvrir B (ou où A est reconstruit du ledger), le brouillon de A y est
    /// posé ; y revenir (roster ou ligne) le préremplit — aucun brouillon perdu. RAM
    /// uniquement, vidée au changement de racine. UN seul agent à la fois : aucun chat tenu en
    /// mémoire en parallèle (« croisement de commit » — le processus cadrage → … → Rétro
    /// implémente une fonctionnalité à la fois, sans paralléliser).
    brouillons: std::collections::HashMap<String, String>,
    /// Bug 14 v2 — clé moteur émise par conversation neuve, en ordre (la première =
    /// `SESSION_CLE`, puis principale-2, principale-3…) : le moteur traite `session` comme clé
    /// opaque ; réutiliser « principale » tant qu'un ancien handle vit dessous ferait appendre
    /// le premier envoi du nouvel agent au ledger de l'ancien.
    compteur_cles: usize,
    /// Les sessions VIVANTES à preuve moteur (story « Rail nu, invitation chez soi » : le
    /// panneau Sessions est retiré — `vivantes` ne sert plus qu'aux dots de la table ronde et
    /// au chat, INV-2).
    sessions: rail::EtatSessions,
    /// E06-REQ-03 (S2) — rescan demandé (fin de tour `TourFini`, nouvelle session `SessionCreee`) :
    /// les totaux des lignes sont corrigés par l'`usage` serveur à chaque TourFini.
    sessions_a_rescanner: bool,
    /// E06 — dernière configuration envoyée au moteur (`Configurer`) : renvoyée à chaque édition
    /// des Réglages (le moteur ne lit JAMAIS la config app lui-même).
    config_envoyee: String,
    /// E12 S2 — dernière config MCP envoyée au moteur (`ConfigurerMcp`) : renvoyée à CHAQUE
    /// édition MCP (chips, ajout, retrait, switch web) — même discipline d'identité que
    /// `config_envoyee`/`cle_config` (AD-21), trace distincte de l'écriture disque.
    mcp_envoyee: String,
    /// Bug 11 — SIGTERM déjà routé vers la fermeture gracieuse (one-shot : les signaux suivants
    /// restent pendants, le masque process-wide persiste).
    sigterm_traite: bool,
    /// E10-REQ-01 — cache d'affichage de la couche `Couche::Aperçu` (preview partagée empilée
    /// au-dessus du chat après un clic de lien de bulle). L'état vit dans le module Documents
    /// (relu du disque à chaque vN strictement supérieur — INV-3) ; le shell ne fait que le
    /// porter au dispatch de la couche et résoudre les clics de lien de bulle.
    etat_apercu: documents_view::ApercuCouche,
    /// E10-REQ-03 — état de la palette Ctrl+K sur données réelles : requalifié à l'ouverture
    /// et à chaque vN strictement supérieur tant qu'ouverte (roster rescan live du disque).
    palette: palette::EtatPalette,
    /// E10-REQ-03 — la palette était-elle ouverte au frame précédent ? L'ouverture déclenche
    /// la requalification (même idiome : champ shell posé par frame, comparé à l'état avant).
    palette_ouverte_avant: bool,
    /// Backlog 16 — état du panneau projet (ouvrir/créer/clôturer). `None` tant qu'aucun
    /// panneau n'a été créé (projet mémorisé au boot, jamais rouvert en session) ; l'état
    /// SURVIT au pop — la fermeture reverse 200 ms (E14-REQ-04) le peint non-interactif, il est
    /// écrasé à la prochaine ouverture (le drain des gestes est un no-op quand il est fermé).
    panneau_projet: Option<panneau_projet::EtatPanneauProjet>,
    /// Backlog 16 — drapeau d'arrêt des threads de réveil : UNE génération par racine. Vrai au
    /// moment du changement de racine — les pumps de l'ancienne génération sortent ≤ 250 ms et
    /// dropent leurs Receiver (les producteurs bmad-watch/moteur meurent au prochain envoi —
    /// AUCUN changement bmad-watch) ; une génération FRAÎCHE est posée à la re-liaison.
    arret_reveil: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Backlog 16 — un projet est-il ouvert ? `false` = premier lancement (panneau bloquant,
    /// légende D2 derrière le scrim, titlebar sans chip ni bouton — REQ-22) ; `true` dès qu'une
    /// validation a convergé vers une ouverture (D1 : la validation converge toujours).
    projet_ouvert: bool,
    /// Backlog 16 (revue step-04) — override injecté du chemin mémoire (tests) ; `None` = chemin
    /// produit `<config-dir>/bma-studio/projet.toml`. Jamais la mémoire réelle d'un test.
    chemin_memoire_force: Option<std::path::PathBuf>,
    /// E15 S1 — canal de résultat du worker d'installation (thread std → UI, AD-35) ; `None` =
    /// aucune installation en vol. Pompé chaque frame par [`BmaStudioApp::pomper_installation`].
    installation_rx: Option<std::sync::mpsc::Receiver<Result<bootstrap::VerrouPose, bootstrap::ErreurInstallation>>>,
    /// E15 S1 — root visé par l'installation en vol (consommé au succès : consommation mémoire
    /// AD-33 + switch existant). E15 S2 : CONSERVÉ à l'échec (cible pinnée de la relance —
    /// lu uniquement via [`plan_reessayer`], qui exige l'état `Echec` ; une sélection changeante
    /// efface l'état → Repos et la valeur résiduelle devient inatteignable).
    installation_courante: Option<std::path::PathBuf>,
    /// E15 S2 (REQ-05b) — options mémorisées de la tentative courante : « Réessayer » rejoue le
    /// cycle COMPLET avec les MÊMES root + options que la tentative échouée (consentement déjà
    /// donné — pas de re-prévol ni de re-confirmation ; le prévol INTERNE de `installer` garde
    /// le cas A). Réécrites à chaque `demarrer_installation`.
    installation_options: Option<bootstrap::OptionsInstallation>,
}

impl BmaStudioApp {
    /// E10-REQ-03 — requalifie la palette depuis les sources DU DISQUE : skills = snapshot watch
    /// courant (dernier vN appliqué, INV-3 — jamais de catalogue recopié), roster rescan live ;
    /// RootErr racine → état nommé honnête « Catalogue indisponible — … » (idiome barre de
    /// statut) plutôt que « Rien sur le disque » qui prétendrait un scan vide.
    fn reconstruire_palette(&mut self) {
        requalifier_palette(&mut self.palette, &self.catalog, self.catalog_version, &self.racine_projet);
    }
}

/// E14 — cœur pur de [`BmaStudioApp::reconstruire_palette`] : le shell (après déstructuration
/// `let Self { … } = self`) ne peut plus appeler la méthode ; les deux chemins d'ouverture de la
/// palette (Ctrl+K, clic recherche du dashboard) passent par cette fonction libre.
fn requalifier_palette(
    palette: &mut palette::EtatPalette,
    catalog: &Catalog,
    version: u64,
    racine: &std::path::Path,
) {
    match catalog {
        Catalog::Entries(entries) => {
            let skills: Vec<bmad_core::Skill> =
                entries.iter().filter_map(|e| e.result.as_ref().ok().cloned()).collect();
            let roster = bmad_core::scanner_roster(&racine.join(".agents").join("skills")).membres;
            palette.reconstruire(&skills, &roster, version);
        }
        Catalog::RootErr(err) => {
            palette.marquer_indisponible(err.to_string(), version);
        }
    }
}

/// Surface RÉELLE de la discussion d'un agent (E14-REQ-02 — chaque geste se replie sur une
/// surface existante) : source de vérité UNIQUE pour le clic sur une carte de la table ronde
/// (demande Gilles 2026-12-28 — « clic sur un agent → sa fenêtre de discussion »). Le choix
/// d'un candidat au popover d'invitation (story « Rail nu, invitation chez soi ») N'OUVRE PAS
/// de discussion : il s'assied via `dashboard::asseoir` et ferme le popover. Zéro comportement
/// parallèle.
///
/// Sémantique CONTINUE E06 conservée (E09) : une NOUVELLE conversation porte une clé UNIQUE en
/// ordre (`SESSION_CLE` la première, puis `principale-2`… — bug 14 v2, jamais de croisement de
/// ledger) — un panneau déjà ouvert CONTINUE la conversation (le clic le ramène au
/// premier plan sans le recréer) ; l'état (et le handle moteur au premier envoi) ne naît qu'à
/// la première ouverture. Le skill présent sur disque est vérifié honnêtement (carte
/// conditionnelle), même si le filtre roster P3 le garantit.
fn ouvrir_discussion_agent(
    chat: &mut Option<chat::EtatChat>,
    nav: &mut rail::NavState,
    modele: &str,
    engine_tx: &std::sync::mpsc::Sender<EngineCommand>,
    racine_projet: &std::path::Path,
    membre: &bmad_core::Membre,
    brouillons: &mut std::collections::HashMap<String, String>,
    compteur_cles: &mut usize,
) {
    // Bug 14 v2 (Gilles 2026-12-28 révisé) — UN seul agent à la fois : demander un AUTRE agent
    // alors qu'une fenêtre est ouverte LA FERME d'abord (brouillon sauvegardé dans la mémoire
    // temporaire de cet agent), puis ouvre la cible. Même agent = CONTINUE E06 : le clic ramène
    // au premier plan sans recréation (brouillon intact).
    if chat.as_ref().is_some_and(|c| c.agent_code != membre.code) {
        remplacer_fenetre(chat, brouillons);
    }
    match chat {
        Some(_) => {} // CONTINUE E06 — rien à faire.
        None => {
            let skill_sur_disque = racine_projet.join(".agents").join("skills").join(&membre.skill).is_dir();
            let mut etat = chat::EtatChat::nouveau(
                &membre.code,
                &membre.name,
                &membre.title,
                skill_sur_disque,
                &cle_conversation_index(*compteur_cles),
            );
            restaurer_brouillon(&mut etat, brouillons); // brouillon de l'agent en place dès l'ouverture.
            let cle = etat.session_cle.clone();
            *compteur_cles += 1;
            *chat = Some(etat);
            let _ = engine_tx.send(EngineCommand::OuvrirSession {
                session: cle,
                agent: membre.code.to_string(),
                modele: modele.to_owned(),
                reprise: None, // nouvelle conversation (le fichier naît au premier envoi).
                selection_mcp: None, // E12 S1 : pas de surface override UI (S2) — défaut miroité seul.
            });
        }
    }
    // E14-REQ-04 — l'ouverture du chat suit la signature face-pop comme toute couche :
    // l'horodatage vit dans `NavState` (push centralisé), plus de tween propre à E06.
    nav.pousser_si_absent(rail::Couche::Chat);
}

/// Bug 14 v2 — fermeture (ou remplacement) d'une fenêtre d'agent : le commentaire non envoyé,
/// s'il y en a, est sauvegardé dans la mémoire temporaire au nom de cet agent ; un composeur
/// vide efface un brouillon périmé (jamais de texte mort servi plus tard).
fn fermer_garder_brouillon(
    ancienne: chat::EtatChat,
    brouillons: &mut std::collections::HashMap<String, String>,
) {
    if chat::segments_vides(&ancienne.segments) {
        brouillons.remove(&ancienne.agent_code);
    } else {
        brouillons.insert(ancienne.agent_code.clone(), ancienne.texte_composer());
    }
}

/// Bug 14 v2 (revue quick) — remplacer la fenêtre ouverte (choix d'un AUTRE agent au roster,
/// Relier/Reprendre depuis le ledger) : la fermeture passe TOUJOURS par
/// [`fermer_garder_brouillon`], pour que le commentaire non envoyé survive au remplacement
/// (décision v2 : « au moment de sa fermeture, il est sauvegardé temporairement »).
fn remplacer_fenetre(
    chat: &mut Option<chat::EtatChat>,
    brouillons: &mut std::collections::HashMap<String, String>,
) {
    if let Some(ancienne) = chat.take() {
        fermer_garder_brouillon(ancienne, brouillons);
    }
}

/// Bug 14 v2 — le brouillon restauré est CONSOMMÉ : une fois « en place » dans la fenêtre, la
/// mémoire temporaire ne doit pas resservir un texte déjà envoyé ou édité à la prochaine
/// ouverture (la ré-ouverture de la fenêtre re-sauvegardera l'état courant au prochain
/// remplacement — le cycle complet vit dans `fermer_garder_brouillon`).
fn restaurer_brouillon(
    etat: &mut chat::EtatChat,
    brouillons: &mut std::collections::HashMap<String, String>,
) {
    if let Some(d) = brouillons.remove(&etat.agent_code) {
        etat.segments = chat::segments_depuis_texte(&d);
    }
}

/// Bug 14 v2 — clé moteur par conversation neuve, en ordre : la première = `SESSION_CLE`, puis
/// clés dérivées uniques (principale-2, principale-3…). Le moteur traite `session` comme clé de
/// registre OPAQUE (bmad-engine lib.rs:134 et 595-620) ; réutiliser « principale » tant qu'un
/// ancien handle vit dessous ferait appendre le premier envoi du nouvel agent au ledger de
/// l'ancien — le « croisement de commit » que la décision v2 interdit.
fn cle_conversation_index(i: usize) -> String {
    if i == 0 {
        chat::SESSION_CLE.to_owned()
    } else {
        format!("{}-{}", chat::SESSION_CLE, i + 1)
    }
}

// --- Story 3.2 « Nouvelle conversation » : filesystem + état d'écran, jamais de commande moteur
// (INV-1 : `OuvrirSession` seul, comme à l'ouverture — le handle naît au premier envoi).

/// Décision pure au clic « ＋ Nouvelle conversation » : bandeau sur fil non vide en `Repos`
/// (INV-5), signal « déjà vierge » sans message envoyé, rien pendant un tour en vol
/// (l'utilisateur arrête d'abord via « ■ Arrêter »).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionNouvelleConversation {
    OuvrirBandeau,
    SignalerVierge,
    Ignorer,
}

/// Application pure du clic « ＋ Nouvelle conversation » au `EtatChat` (testée, idiome
/// `decision_nouvelle_conversation`) : bandeau sur fil non vide en `Repos`, signal vierge
/// sinon, rien en tour en vol. Le brouillon n'est jamais touché ici (REQ-06/07).
fn traiter_nouvelle_conversation(etat: &mut chat::EtatChat) {
    match decision_nouvelle_conversation(etat.phase, etat.fil_non_vide()) {
        ActionNouvelleConversation::OuvrirBandeau => {
            etat.confirmation_effacement = true;
            etat.signal_deja_vierge = false;
        }
        ActionNouvelleConversation::SignalerVierge => {
            etat.signal_deja_vierge = true;
            etat.confirmation_effacement = false;
        }
        ActionNouvelleConversation::Ignorer => {}
    }
}

/// Prédicat Échap (INV-5) : Échap referme le bandeau d'abord que si la couche Chat est au
/// dessus et que la confirmation est déployée — sinon la pile se dépile normalement.
fn echap_referme_bandeau(top_est_chat: bool, confirmation_effacement: bool) -> bool {
    top_est_chat && confirmation_effacement
}

fn decision_nouvelle_conversation(phase: chat::Phase, fil_non_vide: bool) -> ActionNouvelleConversation {
    if phase != chat::Phase::Repos {
        ActionNouvelleConversation::Ignorer
    } else if fil_non_vide {
        ActionNouvelleConversation::OuvrirBandeau
    } else {
        ActionNouvelleConversation::SignalerVierge
    }
}

/// Chemin du SEUL fichier supprimable à l'effacement : `_bmad-output/chat/<session_id>.jsonl`.
/// Le `session_id` (id moteur porté par `SessionCreee`) est la SEULE source du nom — jamais
/// `session_cle` (`principale`/`principale-2` n'est pas un nom de fichier, INV-4).
fn chemin_ledger_conversation(racine: &std::path::Path, session_id: &str) -> std::path::PathBuf {
    racine.join("_bmad-output").join("chat").join(format!("{session_id}.jsonl"))
}

/// Supprime le ledger du `session_id` courant s'il existe. `None` (aucun envoi) = rien à
/// supprimer ; `NotFound` = déjà absent (repart vierge quand même) ; toute autre erreur fs =
/// `Err` (le dispatch referme le bandeau et laisse la fenêtre inchangée). Les fichiers
/// générés ne sont jamais touchés (INV-4).
fn effacer_ledger_courant(racine: &std::path::Path, session_id: Option<&str>) -> Result<(), std::io::Error> {
    let Some(id) = session_id else { return Ok(()); };
    // Garde INV-4 : le `session_id` moteur est un nom de fichier plat (`<date>-<4hex>`) —
    // un séparateur ou `..` ne doit jamais faire sortir la suppression de `_bmad-output/chat/`.
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("session_id invalide comme nom de fichier de ledger : {id:?}"),
        ));
    }
    let res = match std::fs::remove_file(chemin_ledger_conversation(racine, id)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    };
    if res.is_ok() {
        // INV-4 : dossier d'images du même session_id, ensemble.
        match std::fs::remove_dir_all(racine.join("_bmad-output").join("chat").join(id)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    res
}

/// Reset sur une session vierge — miroir de la branche `None` d'`ouvrir_discussion_agent`
/// (mêmes champs agent relus de l'ancien état, `skill_sur_disque` conservé, nouvelle clé
/// unique en ordre, `OuvrirSession` `reprise: None`) SANS restauration de brouillon : l'entrée
/// `brouillons[agent_code]` est purgée (le brouillon effacé ne doit pas resservir).
fn repartir_session_vierge(
    chat: &mut Option<chat::EtatChat>,
    engine_tx: &std::sync::mpsc::Sender<EngineCommand>,
    modele: &str,
    brouillons: &mut std::collections::HashMap<String, String>,
    compteur_cles: &mut usize,
) {
    let Some(ancienne) = chat.take() else { return; };
    let (agent_code, agent_name, agent_title, skill_sur_disque) =
        (ancienne.agent_code.clone(), ancienne.agent_name.clone(), ancienne.agent_title.clone(), ancienne.skill_sur_disque);
    brouillons.remove(&agent_code);
    let etat = chat::EtatChat::nouveau(
        &agent_code,
        &agent_name,
        &agent_title,
        skill_sur_disque,
        &cle_conversation_index(*compteur_cles),
    );
    let cle = etat.session_cle.clone();
    *compteur_cles += 1;
    *chat = Some(etat);
    let _ = engine_tx.send(EngineCommand::OuvrirSession {
        session: cle,
        agent: agent_code,
        modele: modele.to_owned(),
        reprise: None,
        selection_mcp: None,
    });
}

/// « Effacer la conversation » : garde du bandeau d'abord (sans confirmation déployée, le
/// geste est ignoré — INV-5), suppression du seul ledger, puis reset vierge. Retourne
/// `Ok(true)` si le reset a eu lieu ; en erreur fs, le bandeau est refermé et la fenêtre
/// reste inchangée (aucun reset, aucun `OuvrirSession`).
fn effacer_conversation_confirmee(
    chat: &mut Option<chat::EtatChat>,
    racine_projet: &std::path::Path,
    engine_tx: &std::sync::mpsc::Sender<EngineCommand>,
    modele: &str,
    brouillons: &mut std::collections::HashMap<String, String>,
    compteur_cles: &mut usize,
) -> Result<bool, std::io::Error> {
    let Some(etat) = chat.as_ref() else { return Ok(false); };
    if !etat.confirmation_effacement {
        return Ok(false);
    }
    let session_id = etat.session_id.clone();
    if let Err(e) = effacer_ledger_courant(racine_projet, session_id.as_deref()) {
        if let Some(etat) = chat.as_mut() {
            etat.confirmation_effacement = false;
        }
        return Err(e);
    }
    repartir_session_vierge(chat, engine_tx, modele, brouillons, compteur_cles);
    Ok(true)
}

impl BmaStudioApp {
    /// Backlog 16 — construit l'app depuis une [`LiaisonRacine`] déjà ligaturée : le MÊME code
    /// de liaison sert au boot et au changement de racine (tâche 2 du plan). `projet_memorise` :
    /// la mémoire portait un root trouvable au boot → ouverture directe (REQ-02), pas de panneau ;
    /// sinon panneau STRICTEMENT bloquant posé au sommet de pile (REQ-03).
    fn new(
        liaison: LiaisonRacine,
        ping_tx: std::sync::mpsc::Sender<ping::ResultatPing>,
        ping_rx: std::sync::mpsc::Receiver<ping::ResultatPing>,
        arret_reveil: std::sync::Arc<std::sync::atomic::AtomicBool>,
        projet_memorise: bool,
    ) -> Self {
        let LiaisonRacine {
            racine: racine_projet,
            catalog,
            watcher_armed,
            boot_taken_at,
            pending_snapshots,
            arbres,
            pending_arbres,
            docs,
            pending_docs,
            engine_tx,
            engine_fini,
            pending_events,
            // Les quatre channels ont déjà été pris par les threads de réveil armés dans `main()`
            // (`armer_reveil`) — l'app ne tient que les files `pending_*`.
            ..
        } = liaison;
        // E05-REQ-07 — config chargée au boot (fichier absent/corrompu → défauts figés du contrat) ;
        // la référence « dernier écrit » est la sérialisation de CET état.
        let reglages = reglages::charger();
        let reglages_ref = reglages::serialiser(&reglages);
        // Backlog 16 — premier lancement : pas de mémoire trouvable → panneau strictement
        // bloquant AU-DESSUS de pile (REQ-03) ; mémoire lisible → ouverture directe, pas de panneau.
        let panneau_projet = if projet_memorise {
            None
        } else {
            Some(panneau_projet::EtatPanneauProjet::nouveau(panneau_projet::Mode::Bloquant, None))
        };
        let mut nav = rail::NavState::default();
        if panneau_projet.is_some() {
            nav.pousser(rail::Couche::PanneauProjet); // push centralisé (E14-REQ-04 — horodatage).
        }
        // E14 — premier rescan du dashboard au boot (INV-3 : lecture directe du disque).
        // Semis des sièges (story « Rail nu, invitation chez soi », SEED_BOOT) : le roster du
        // boot sème la table (`take(MAX_SEATS)`) — apparence de démarrage inchangée.
        let mut dash = dashboard::EtatDashboard::default();
        dash.rescanner(&racine_projet);
        dash.semer_sieges();
        let mut app = Self {
            scroll_offset: 0.0,
            sigterm_traite: false,
            tip: TipState::default(),
            dash,
            catalog,
            pending_snapshots,
            catalog_version: 0,
            watcher_armed,
            data_taken_at: boot_taken_at,
            nav,
            arbres,
            pending_arbres,
            arbres_version: 0,
            sprint: tickets_view::EtatSprint::default(),
            racine_projet,
            docs,
            pending_docs,
            docs_version: 0,
            etat_docs: documents_view::EtatDocs::default(),
            reglages,
            reglages_ref,
            reglages_ecriture_bloquee: false,
            ping: ping::EtatPing::default(),
            ping_tx,
            ping_rx,
            ping_snapshot: None,
            gate: reglages::EtatCarteGate::default(),
            gate_rx: None,
            engine_tx,
            engine_fini,
            pending_events,
            chat: None,
            brouillons: std::collections::HashMap::new(),
            compteur_cles: 0,
            sessions: rail::EtatSessions::default(),
            sessions_a_rescanner: false,
            // Réarmés par `renvoyer_config` juste après (config boot + miroir MCP).
            config_envoyee: String::new(),
            mcp_envoyee: String::new(),
            etat_apercu: documents_view::ApercuCouche::default(),
            palette: palette::EtatPalette::default(),
            palette_ouverte_avant: false,
            panneau_projet,
            arret_reveil,
            projet_ouvert: projet_memorise,
            chemin_memoire_force: None,
            installation_rx: None,
            installation_courante: None,
            installation_options: None,
        };
        // E06 + E12 S2 (AD-18/C-2) — config effectif envoyée AU BOOT au moteur : `Configurer` +
        // `Souscrire` + `ConfigurerMcp` (le moteur ne lit JAMAIS la config app lui-même). Aucun
        // appel réseau ici (INV-1 : le handle et le POST ne naissent qu'au premier `Envoyer`).
        // La MÉTHODE est réutilisée telle quelle au changement de racine (`valider_racine`).
        app.renvoyer_config();
        app
    }

    /// Backlog 16 — renvoie la config EFFECTIVE au moteur courant : `Configurer` (inférence) +
    /// `Souscrire` (snapshot de vivacité) + `ConfigurerMcp` (miroir MCP COMPLET). Appelé au boot
    /// et à CHAQUE changement de racine — le nouveau moteur ne lit JAMAIS la config app lui-même.
    fn renvoyer_config(&mut self) {
        let _ = self.engine_tx.send(EngineCommand::Configurer {
            url: self.reglages.url.clone(),
            cle: self.reglages.cle.clone(),
            timeout_s: self.reglages.timeout_s,
            budget_calibre: self.reglages.budget_calibre,
            seuil_compactage_pct: Some(self.reglages.seuil_compactage),
            methode_compactage: Some(self.reglages.methode_compactage),
            automatisme_compactage: Some(self.reglages.compactage_automatique),
        });
        let _ = self.engine_tx.send(EngineCommand::Souscrire);
        let _ = self.engine_tx.send(EngineCommand::ConfigurerMcp {
            serveurs: self.reglages.serveurs.clone(),
            recherche_web: self.reglages.searxng,
            url_searxng: self.reglages.url_searxng.clone(),
        });
        self.config_envoyee = cle_config(&self.reglages);
        self.mcp_envoyee = cle_config_mcp(&self.reglages);
    }

    /// Backlog 16 (revue step-04, matrice REQ-01) — chemin effectif de la mémoire : override
    /// injecté (tests), sinon le chemin produit ; base config absente → chemin invalide qui
    /// échoue typé (jamais de faux succès — INV-2).
    fn chemin_memoire_effectif(&self) -> std::path::PathBuf {
        self.chemin_memoire_force.clone().unwrap_or_else(|| {
            memoire_projet::chemin_memoire().unwrap_or_else(|| {
                std::path::PathBuf::from("/dev/null/bma-studio/projet.toml")
            })
        })
    }

    /// Backlog 16 (REQ-23/24 + EXPERIENCE « Clôturer ») — « Clôturer le projet » : la mémoire du
    /// root est EFFACÉE immédiatement, puis le panneau rouvre en mode
    /// [`panneau_projet::Mode::Cloturer`] sur le projet chargé. La session COURANTE survit —
    /// ✕/Échap annule et préserve le projet chargé et son contexte (REQ-24) ; seule la mémoire du
    /// prochain boot change (« clôturer = on n'y revient plus », EXPERIENCE.md).
    fn cloturer_projet(&mut self) {
        // Anti-doublon : panneau déjà AU-DESSUS de pile → rien à rouvrir (le scrim couvre la
        // titlebar — le bouton n'y est pas atteignable ; garde défensive).
        if self.nav.couches.last() == Some(&rail::Couche::PanneauProjet) {
            return;
        }
        let mut erreur_memoire: Option<String> = None;
        if let Err(e) = memoire_projet::effacer_de(&self.chemin_memoire_effectif()) {
            // L'échec est VOYABLE (INV-2) : sans ligne typée, « clôturer » promettrait un
            // prochain boot vierge que le disque contredirait.
            erreur_memoire = Some(format!(
                "Mémoire projet : effacement impossible ({e}) — le root restera mémorisé au prochain boot."
            ));
        }
        self.panneau_projet = Some(panneau_projet::EtatPanneauProjet::nouveau(
            panneau_projet::Mode::Cloturer,
            Some(&self.racine_projet),
        ));
        if let (Some(p), Some(msg)) = (self.panneau_projet.as_mut(), erreur_memoire) {
            p.erreur = Some(msg);
        }
        // `remonter` : retire toute instance puis repousse AU-DESSUS avec horodatage NEUF —
        // jamais de doublon, signature rejouée (idiome Aperçu du shell).
        self.nav.remonter(rail::Couche::PanneauProjet);
    }

    /// Backlog 16 — referme le panneau projet (✕/Échap en mode Cloturer, ou validation). Le pop
    /// AMORCE la fermeture reverse 200 ms (E14-REQ-04) ; l'état SURVIT au pop — peint
    /// non-interactif pendant le reverse puis écrasé à la prochaine ouverture.
    fn fermer_panneau_projet(&mut self, ctx: &egui::Context) {
        if self.nav.couches.last() == Some(&rail::Couche::PanneauProjet) {
            self.nav.pop_couche();
            ctx.request_repaint();
        }
    }

    /// Backlog 16 (REQ-16/18 + tâches 2/6 du plan) — validation d'un root : la mémoire porte
    /// d'abord l'intention (`projet_nouveau` — REQ-17), puis SWITCH COMPLET vers la nouvelle
    /// racine : ancien moteur `Quitter` + acquit borné (idioome du Drop), génération de réveil
    /// basculée (les pumps anciens sortent ≤ 250 ms et dropent leurs Receiver — les watchers
    /// anciens meurent au prochain envoi, AUCUN changement bmad-watch), re-liaison par
    /// [`ligaturer_racine`], renvoi config au nouveau moteur, remise à zéro de tout ce qui
    /// appartient au ledger et aux panneaux de l'ANCIEN root. La validation converge TOUJOURS
    /// vers une ouverture (D1) : le panneau se referme.
    fn valider_racine(&mut self, ctx: &egui::Context, racine: std::path::PathBuf, nouveau_projet: bool) {
        // 1. Mémoire D'ABORD (REQ-17/23) : l'intention est posée avant tout switch. Échec disque
        //    → matrice gelée REQ-01 : PANNEAU INTACT + ligne d'erreur typée, aucun switch —
        //    ouvrir quand même serait un faux vert pour la promesse de persistance (INV-2).
        if let Err(e) = memoire_projet::enregistrer_de(&self.chemin_memoire_effectif(), &racine, nouveau_projet) {
            match self.panneau_projet.as_mut() {
                Some(p) => p.erreur = Some(format!(
                    "Mémoire projet : écriture impossible ({e}) — panneau intact, le projet n'est pas ouvert."
                )),
                None => eprintln!("Mémoire projet : racine non mémorisée ({e})."),
            }
            return;
        }
        self.basculer_vers_racine(ctx, racine);
    }

    /// E15 S1 — étapes 2-8 de [`BmaStudioApp::valider_racine`], extraites TELLES QUELLES
    /// (Design Notes du plan : « extraire les étapes 2-8 … en méthode réutilisée AS-IS ») : le
    /// succès d'installation les rejoue (E15-REQ-04) — le scan catalogue du nouveau root voit
    /// l'arbre déjà posé, le catalogue s'illumine via le mécanisme watcher EXISTANT (zéro code
    /// bmad-watch). L'étape mémoire RESTE dans `valider_racine` — matrice gelée REQ-01 intouchée.
    fn basculer_vers_racine(&mut self, ctx: &egui::Context, racine: std::path::PathBuf) {
        // 2. Ancien moteur : `Quitter` + acquit borné 3 s (idioome existant du Drop) ; puis la
        //    génération de réveil est basculée — les pumps de l'ancienne racine sortent ≤ 250 ms
        //    et dropent leurs Receiver (producteurs bmad-watch qui mourissent au prochain envoi).
        let _ = self.engine_tx.send(EngineCommand::Quitter);
        let _ = self.engine_fini.recv_timeout(std::time::Duration::from_secs(3));
        self.arret_reveil.store(true, std::sync::atomic::Ordering::Relaxed);
        // 3. Re-liaison — le MÊME code que le boot (tâche 2 du plan).
        let liaison = ligaturer_racine(racine);
        let LiaisonRacine {
            racine: nouvelle_racine,
            catalog,
            watcher_armed,
            boot_taken_at,
            pending_snapshots,
            watch_rx,
            arbres,
            pending_arbres,
            watch_tree_rx,
            docs,
            pending_docs,
            watch_docs_rx,
            engine_tx,
            evenements,
            engine_fini,
            pending_events,
        } = liaison;
        // 4. Assignation EN BLOC de tout ce que l'app tient d'un root (compteurs de version
        //    remis à zéro — le premier snapshot vN de la nouvelle racine portera v1).
        self.catalog = catalog;
        self.catalog_version = 0;
        self.watcher_armed = watcher_armed;
        self.data_taken_at = boot_taken_at;
        self.pending_snapshots = pending_snapshots;
        self.arbres = arbres;
        self.arbres_version = 0;
        self.pending_arbres = pending_arbres;
        self.docs = docs;
        self.docs_version = 0;
        self.pending_docs = pending_docs;
        self.racine_projet = nouvelle_racine;
        self.engine_tx = engine_tx;
        self.engine_fini = engine_fini;
        self.pending_events = pending_events;
        // 5. NOUVELLE génération de réveil + pumps des quatre channels FRAIS. Les files
        //    `pending_*` sont fraîches par génération : les pumps anciens tiennent les anciens
        //    Arc — tout snapshot tardif de l'ancienne racine atterrit dans des fichiers
        //    orphelins, jamais dans l'état affiché (la course est fermée sans stamp de génération).
        self.arret_reveil = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        if let Some(rx) = watch_rx {
            armer_reveil(ctx, rx, std::sync::Arc::clone(&self.pending_snapshots), std::sync::Arc::clone(&self.arret_reveil));
        }
        if let Some(rx) = watch_tree_rx {
            armer_reveil(ctx, rx, std::sync::Arc::clone(&self.pending_arbres), std::sync::Arc::clone(&self.arret_reveil));
        }
        if let Some(rx) = watch_docs_rx {
            armer_reveil(ctx, rx, std::sync::Arc::clone(&self.pending_docs), std::sync::Arc::clone(&self.arret_reveil));
        }
        if let Some(rx) = evenements {
            armer_reveil(ctx, rx, std::sync::Arc::clone(&self.pending_events), std::sync::Arc::clone(&self.arret_reveil));
        }
        // 6. Config renvoyée au NOUVEAU moteur (il ne lit JAMAIS la config app lui-même).
        self.renvoyer_config();
        // 7. Remise à zéro de tout ce qui appartient à l'ANCIEN root : chat/sessions (ledger de
        //    l'ancien root), états de panneaux, palette, gate, ping, dashboard (rescan du NOUVEAU
        //    root — INV-3). Les files pending de l'ancien moteur sont déjà orphelins (étape 5).
        self.chat = None;
        self.brouillons.clear(); // Bug 14 v2 — les brouillons appartiennent à l'ANCIEN root.
        self.compteur_cles = 0;
        self.sessions = rail::EtatSessions::default();
        self.sessions_a_rescanner = false;
        self.sprint = tickets_view::EtatSprint::default();
        self.etat_docs = documents_view::EtatDocs::default();
        self.etat_apercu = documents_view::ApercuCouche::default();
        self.palette = palette::EtatPalette::default();
        self.gate = reglages::EtatCarteGate::default();
        self.gate_rx = None;
        self.ping = ping::EtatPing::default();
        self.ping_snapshot = None;
        self.scroll_offset = 0.0;
        self.dash = dashboard::EtatDashboard::default();
        self.dash.rescanner(&self.racine_projet);
        self.dash.semer_sieges(); // SEED_BOOT : le roster du NOUVEAU root sème la table.
        // E15 S1 — plus d'installation en vol après un switch (le worker éventuel enverrait sur
        // un canal déjà dropé — silencieux ; le root visé est consumed par `pomper_installation`).
        self.installation_rx = None;
        self.installation_courante = None;
        self.installation_options = None; // E15 S2 — les options meurent avec la cible pinnée.
        // 8. Le projet est ouvert ; le panneau se referme (convergence D1).
        self.projet_ouvert = true;
        self.fermer_panneau_projet(ctx);
    }

    /// E15 S1 (AD-36) — PRÉVOL au clic « Créer le projet ici » : cas A (projet BMAD déjà présent)
    /// → refus typé `EmplacementOccupe` dans le panneau (ni mémoire ni réseau) ; cas B (non vide
    /// sans projet) → fenêtre de confirmation (copy figée du comp, rien d'écrit avant le OK) ;
    /// cas C (vide) → flux direct. La sémantique vit dans [`bootstrap::classer_prevol`] (pur).
    fn prevol_creation(&mut self, ctx: &egui::Context, racine: std::path::PathBuf) {
        // Garde structurelle anti double-thread (AD-35) : clic pendant le vol = no-op.
        if self
            .panneau_projet
            .as_ref()
            .is_some_and(|p| p.installation == panneau_projet::EtatInstallation::Occupe)
        {
            return;
        }
        match bootstrap::classer_prevol(&racine) {
            bootstrap::Prevol::Occupe => {
                let message = bootstrap::ErreurInstallation::EmplacementOccupe { chemin: racine.clone() }.message();
                match self.panneau_projet.as_mut() {
                    Some(p) => {
                        p.erreur = Some(message);
                        p.confirmation = None;
                    }
                    None => eprintln!("bootstrap : {message}"),
                }
            }
            bootstrap::Prevol::Confirmation { payloads } => {
                if let Some(p) = self.panneau_projet.as_mut() {
                    p.confirmation = Some(panneau_projet::Confirmation { payloads });
                    p.erreur = None;
                }
            }
            bootstrap::Prevol::Vide => {
                self.demarrer_installation(ctx, racine, false, None);
            }
        }
    }

    /// E15 S1 — démarre l'installation : mémoire D'ABORD (matrice gelée REQ-01 : échec disque →
    /// ligne typée, aucun switch, aucune installation), puis état Occupe + thread worker std
    /// (AD-35, idiome `ping.rs`). `source` : seam injectable des tests ; `None` = source réelle
    /// (GitHub — AD-27/AD-28, INV-1 : zéro requête modèle, zéro token).
    /// E15 S2 — les options sont MÉMORISÉES (`installation_options`) : « Réessayer » rejoue le
    /// cycle COMPLET avec les mêmes root + options (le cas B — payloads non supprimés faute de
    /// commit — les retrouve tels quels au commit).
    fn demarrer_installation(
        &mut self,
        ctx: &egui::Context,
        racine: std::path::PathBuf,
        remplacer_payloads: bool,
        source: Option<Box<dyn bootstrap::SourceAmont + Send + Sync + 'static>>,
    ) {
        // Garde structurelle anti double-thread (AD-35) : un 2e clic ne relance JAMAIS.
        if self
            .panneau_projet
            .as_ref()
            .is_some_and(|p| p.installation == panneau_projet::EtatInstallation::Occupe)
        {
            return;
        }
        // 1. Mémoire D'ABORD (REQ-17) — matrice gelée : échec → panneau intact + ligne typée.
        if let Err(e) = memoire_projet::enregistrer_de(&self.chemin_memoire_effectif(), &racine, true) {
            match self.panneau_projet.as_mut() {
                Some(p) => p.erreur = Some(format!(
                    "Mémoire projet : écriture impossible ({e}) — panneau intact, le projet n'est pas ouvert."
                )),
                None => eprintln!("Mémoire projet : racine non mémorisée ({e})."),
            }
            return;
        }
        // 2. État Occupe (E15-REQ-03) + confirmation refermée.
        if let Some(p) = self.panneau_projet.as_mut() {
            p.installation = panneau_projet::EtatInstallation::Occupe;
            p.confirmation = None;
            p.erreur = None;
        }
        self.installation_courante = Some(racine.clone());
        self.installation_options = Some(bootstrap::OptionsInstallation { remplacer_payloads });
        let (tx, rx) = std::sync::mpsc::channel();
        self.installation_rx = Some(rx);
        let source: Box<dyn bootstrap::SourceAmont + Send + Sync + 'static> =
            source.unwrap_or_else(|| Box::new(bootstrap::SourceGitHub::neuf()));
        let ctx_thread = ctx.clone(); // egui::Context est Clone + Send + Sync (idiome ping).
        std::thread::spawn(move || {
            let mut hook_neutre = |_etape: &str| Ok(());
            let resultat = bootstrap::installer(
                &racine,
                source.as_ref(),
                bootstrap::OptionsInstallation { remplacer_payloads },
                &mut hook_neutre,
            );
            let _ = tx.send(resultat); // canal fermé (fenêtre morte) : silencieux.
            ctx_thread.request_repaint();
        });
    }

    /// E15 S1/S2 — pompage du canal d'installation chaque frame (idiome ping `main.rs`). Succès →
    /// consommation de l'intention (AD-33 : échec de réécriture = log + poursuite du switch —
    /// jamais de faux rouge après une pose réussie) puis switch existant ; échec (`Err`) ET mort
    /// du worker (`Disconnected`) → état [`panneau_projet::EtatInstallation::Echec`] + ligne
    /// typée (REQ-14) + « Réessayer » : `installation_courante` CONSERVÉE (cible pinnée de la
    /// relance — plan E15 S2), `scroll = 0` (unité d'échec visible, risque d'impasse INV-2).
    fn pomper_installation(&mut self, ctx: &egui::Context) {
        // `Empty` = worker vivant (no-op) ; `Disconnected` = worker mort SANS envoyer
        // (panic/kill) : jamais de « Installation… » suspendu éternellement — même état qu'un
        // `Err` : rien n'a été posé, relançable par « Réessayer » (INV-2, matrice E15 S2).
        let resultat = match self.installation_rx.as_ref().map(|rx| rx.try_recv()) {
            None | Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                self.installation_rx = None;
                self.entree_echec(
                    "Installation interrompue — worker mort sans résultat, rien n'a été posé ; « Réessayer » rejoue le cycle complet.",
                );
                return;
            }
            Some(Ok(v)) => v,
        };
        self.installation_rx = None;
        match resultat {
            Ok(_verrou) => {
                let racine = self.installation_courante.take().unwrap_or_default();
                // AD-33 / E15-REQ-09 — consommation : réécriture `projet_nouveau = false`
                // (`racine` conservée, fichier NON supprimé — supprimer = sémantique Clôturer).
                if let Err(e) = memoire_projet::enregistrer_de(&self.chemin_memoire_effectif(), &racine, false) {
                    eprintln!(
                        "Mémoire projet : intention non consommée ({e}) — switch poursuivi (l'arbre sur disque est la vérité)."
                    );
                }
                if let Some(p) = self.panneau_projet.as_mut() {
                    p.installation = panneau_projet::EtatInstallation::Repos;
                }
                self.basculer_vers_racine(ctx, racine);
            }
            Err(cause) => {
                let message = cause.message();
                self.entree_echec(&message); // `installation_courante` CONSERVÉE (cible pinnée).
            }
        }
    }

    /// E15 S2 — entrée en état [`panneau_projet::EtatInstallation::Echec`] : ligne typée REQ-14
    /// et bouton « Réessayer » (peint par `peindre_liste`), `scroll = 0` pour que l'unité
    /// d'échec soit VOYABLE sur un arbre défilé (Design Notes du plan — sinon ni ligne ni
    /// bouton visibles, risque d'impasse INV-2). La cible pinnée (`installation_courante`) n'est
    /// PAS consommée : « Réessayer » la relit via [`plan_reessayer`].
    fn entree_echec(&mut self, message: &str) {
        match self.panneau_projet.as_mut() {
            Some(p) => {
                p.installation = panneau_projet::EtatInstallation::Echec(message.to_owned());
                p.erreur = Some(message.to_owned());
                p.scroll = 0.0;
            }
            None => eprintln!("bootstrap : {message}"),
        }
    }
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

/// Pose du panneau à un instant t, dans les unités CSS de la track dwPop — E14-REQ-04 :
/// consommée par `rail::NavState` pour l'ouverture/la fermeture de CHAQUE couche de la pile.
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
        // Bug 11 — SIGTERM reçu (garde : drapeau + request_repaint) : fermeture gracieuse, MÊME
        // idiom que ✕/Drop (`Quitter` + acquit borné 3 s — le moteur écrit `session_end` par
        // session ouverte AVANT son arrêt, E06-REQ-02), puis Close viewport. One-shot
        // (`sigterm_traite`) ; le Drop qui suit renvoie un second `Quitter` inoffensif.
        if SIGTERM_RECU.load(std::sync::atomic::Ordering::SeqCst) && !self.sigterm_traite {
            self.sigterm_traite = true;
            let _ = self.engine_tx.send(EngineCommand::Quitter);
            let _ = self.engine_fini.recv_timeout(std::time::Duration::from_secs(3));
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // Backlog 16 — drainage des gestes du panneau projet : stashiés par la peinture du
        // frame PRÉCÉDENT (le shell déstructure `self` APRÈS la peinture — les gestes ne
        // peuvent plus y être routés directement), consommés ici par `std::mem::take`
        // (idiome `pending_*`). Latence d'une frame : imperceptible. No-op panneau fermé
        // (sa file de gestes est vide — l'état survit au pop, jamais de double routage).
        let gestes_projet = self
            .panneau_projet
            .as_mut()
            .map(|p| std::mem::take(&mut p.gestes));
        if let Some(gestes) = gestes_projet {
            // REQ-16/17/18 — table geste → (racine, intention) pinée en test pur
            // (`intention_du_geste`) : la couture shell↔mémoire sinon non exercée (revue step-04).
            // E15 S1 — le geste `créer` route par le PRÉVOL (AD-36) avant toute mémoire ni
            // réseau ; `ouvrir` garde le chemin gelé (REQ-18).
            if let Some((racine, nouveau_projet)) = intention_du_geste(&gestes) {
                if nouveau_projet {
                    self.prevol_creation(ctx, racine);
                } else {
                    self.valider_racine(ctx, racine, nouveau_projet);
                }
            }
            // E15 S1 (AD-36 cas B) — la confirmation consomme ses propres gestes :
            // annuler = rien d'écrit, panneau intact (INV-2) ; OK = installation démarrée
            // (payloads existants remplacés si la variante 2 les nommait).
            if gestes.annuler_confirmation {
                if let Some(p) = self.panneau_projet.as_mut() {
                    p.confirmation = None;
                }
            }
            if gestes.confirmer {
                // Le geste ne consomme QUE si la confirmation est OUVERTE (annuler + clic dans
                // le même frame = aucune installation — le consentement n'est jamais court-circuité,
                // revue 2026-12-27) ; routage piné par le test de table `plan_confirmer`.
                let plan = self
                    .panneau_projet
                    .as_ref()
                    .and_then(|p| plan_confirmer(p.confirmation.as_ref(), p.cible_pied()));
                if let Some((racine, remplacer)) = plan {
                    if let Some(p) = self.panneau_projet.as_mut() {
                        p.confirmation = None;
                    }
                    self.demarrer_installation(ctx, racine, remplacer, None);
                }
            }
            // E15 S2 (REQ-05b) — « Réessayer » : cycle COMPLET rejoué sur le root pinné avec les
            // options mémorisées (consentement déjà donné — pas de re-prévol ni de re-confirmation ;
            // le prévol INTERNE de `installer` garde le cas A). Routage piné par `plan_reessayer`
            // (état `Echec` + cible pinnée présents) ; la mémoire réécrite est idempotente.
            if gestes.reessayer {
                let plan = self.panneau_projet.as_ref().and_then(|p| {
                    plan_reessayer(&p.installation, self.installation_courante.as_deref())
                });
                if let Some(racine) = plan {
                    let options = self.installation_options.unwrap_or_default();
                    self.demarrer_installation(ctx, racine, options.remplacer_payloads, None);
                }
            }
        }

        // E15 S1 — pompage du canal d'installation + repaint continu tant qu'Occupe (la
        // pulsation « Installation… » est échantillonnée au mur — idiome ping AD-35).
        self.pomper_installation(ctx);
        if self
            .panneau_projet
            .as_ref()
            .is_some_and(|p| p.installation == panneau_projet::EtatInstallation::Occupe)
        {
            ctx.request_repaint();
        }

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
                // Bug 7 revue F1 — MONOTONE entre watchers : chaque watcher tamponne son
                // `taken_at` à son scan ; sans garde, un snapshot DIFFÉRÉ d'un autre watcher
                // (plus ancien) appliqué après un plus frais ferait REGRESSER l'horodatage
                // affiché (« données du 12:00 » → « 11:59 »). La barre affiche la fraîcheur
                // LA PLUS FRAÎCHE appliquée — jamais un retour arrière visible.
                if snapshot.taken_at > self.data_taken_at {
                    self.data_taken_at = snapshot.taken_at;
                }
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
                // Bug 7 — la fraîcheur affichée est celle du DERNIER snapshot appliqué, quel que
                // soit le watcher : une rafale ARBRES seule (chaîne de tickets qui bouge) doit
                // faire meutir l'horodatage de la barre (S5-F9 : le compteur mue, la barre
                // restait figée sur la fraîcheur du catalogue). Monotone (revue F1) : jamais de
                // retour arrière si un snapshot différé d'un autre watcher est plus ancien.
                if snapshot.taken_at > self.data_taken_at {
                    self.data_taken_at = snapshot.taken_at;
                }
                // E14 — le dashboard se rescanne à CHAQUE snapshot vN (INV-3 : roster + ledger
                // relus du disque, jamais un store) — les compteurs et dots suivent le réel.
                self.dash.rescanner(&self.racine_projet);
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
                // Bug 7 — même idiome que le bras catalogue : les artefacts de `_bmad-output`
                // ne produisent QUE des snapshots DOCUMENTS (watcher dédié) — sans ce bras la
                // barre restait figée pendant que le compteur Documents mue (S5-F9 nominallement).
                // Monotone (revue F1) : jamais de retour arrière entre watchers.
                if snapshot.taken_at > self.data_taken_at {
                    self.data_taken_at = snapshot.taken_at;
                }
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

        // Rescan du ledger à chaque fin de tour / nouvelle session (INV-3 : lecture directe du
        // disque, jamais de store) — le dashboard suit la preuve (dots « En cours » de la table
        // ronde, INV-2). Dossier absent = état vide contractuel, jamais de panic. Le rescan met
        // à jour les DONNÉES, jamais les sièges (Design Notes : un module installé en cours de
        // run rejoint la table par l'invitation, plus automatiquement).
        if self.sessions_a_rescanner {
            self.dash.rescanner(&self.racine_projet);
            self.sessions_a_rescanner = false;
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
        // Backlog 16 — le panneau projet AU-DESSUS écarte le chrome global : ses stops clavier
        // sont LOCAUX (décision Gilles 2026-12-27 — Tab Arbre → Ouvrir → Créer) et le panneau
        // strictement bloquant (REQ-03) gèle tout raccourci de navigation global : la palette
        // Ctrl+K s'empilerait AU-DESSUS du panneau (le panel enterré), Ctrl+B manipulerait le
        // rail derrière le scrim. tracé : artefacts UX silencieux sur ces deux raccourcis —
        // lecture conservatrice de « strictement bloquant ».
        let panneau_projet_dessus = self.nav.couches.last() == Some(&rail::Couche::PanneauProjet);
        if !panneau_projet_dessus {
            let mod_nav = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            if mod_nav && ctx.input(|i| i.key_pressed(egui::Key::K)) {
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
            if mod_nav && ctx.input(|i| i.key_pressed(egui::Key::B)) {
                self.nav.basculer_rail(maintenant); // D1 — replie/déplie le rail (idiome comp).
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Tab)) && !panneau_projet_dessus {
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
        // Backlog 16 — panneau au-dessus : `Entrée` lui appartient (descend / active le bouton
        // visé — REQ-10/25) ; jamais routé vers un focus rail périmé d'un Tab précédent.
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && !panneau_projet_dessus {
            if let Some(rail::Stop::Rail(i)) = self.nav.focus {
                self.nav.ouvrir_couche(i); // clic clavier : sélection + placeholder éventuel (D2).
            }
            // Le composeur engagé gagne : quand l'utilisateur édite le composeur, `Entrée` lui
            // appartient (gelé en attente d'approbation) — jamais routé vers un focus bandeau
            // périmé d'un Tab précédent. (F7 : après Tab, [`tab_cycle_anneau`] a relâché le
            // focus composeur — ce garde ne décrit plus qu'une saisie réelle, jamais un résidu.)
            entree_decision = decision_entree(self.nav.focus, composeur_engage);
        }
        // Pile Esc : Échap referme la couche du DESSUS ; pile vide → no-op silencieux, jamais
        // d'effet sur la vue de base (dashboard depuis E14).
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !self.nav.couches.is_empty() {
            // Backlog 16 — Échap appartient au panneau quand il est AU-DESSUS : champ de
            // création ouvert → le champ le consomme d'abord (REQ-12) ; Clôturer = annuler
            // (REQ-24) ; BLOQUANT = QUITTER l'app (décision Gilles 2026-12-27 : « il faut
            // pouvoir sortir de l'application si l'on ne souhaite pas créer de projet » —
            // remplace la lecture « inerte » de REQ-03 pour cette touche ; la sortie passe par
            // ViewportCommand::Close, le Drop envoie EngineCommand::Quitter + acquit, idiom du
            // ✕ titlebar).
            if panneau_projet_dessus {
                match decision_echap_panneau(
                    self.panneau_projet.as_ref().map(|p| p.mode),
                    self.panneau_projet.as_ref().is_some_and(|p| p.creation.is_some()),
                    self.panneau_projet.as_ref().is_some_and(|p| p.confirmation.is_some()),
                    self.panneau_projet
                        .as_ref()
                        .is_some_and(|p| matches!(p.installation, panneau_projet::EtatInstallation::Occupe)),
                ) {
                    DecisionEchapPanneau::Annuler => self.fermer_panneau_projet(ctx),
                    DecisionEchapPanneau::Quitter => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    DecisionEchapPanneau::Rien => {}
                }
            } else if echap_referme_bandeau(
                self.nav.couches.last() == Some(&rail::Couche::Chat),
                self.chat.as_ref().is_some_and(|c| c.confirmation_effacement),
            ) {
                // Story 3.2 (INV-5) — Échap referme le bandeau d'abord ; la pile n'est PAS
                // dépilée tant que la confirmation est ouverte.
                if let Some(etat) = self.chat.as_mut() {
                    etat.confirmation_effacement = false;
                }
            } else {
                self.nav.pop_couche();
            }
        }

        // Backlog 16 — la chip titlebar porte le NOM du projet ouvert (REQ-20) : `file_name`
        // de la racine ; `None` sans projet ouvert (premier lancement — chip ET bouton absents,
        // REQ-22). Le clic « Clôturer le projet » (REQ-21) efface la mémoire et rouvre le
        // panneau en mode Clôturer — la session courante survit (REQ-24).
        let nom_projet = if self.projet_ouvert {
            self.racine_projet.file_name().map(|n| n.to_string_lossy().into_owned())
        } else {
            None
        };
        if draw_titlebar(ctx, nom_projet.as_deref()) {
            self.cloturer_projet();
        }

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
                    rail::dessiner_rail(ui, &mut self.nav);
                });
        }

        let screen = ctx.screen_rect();
        let Self { scroll_offset, tip, catalog, catalog_version, nav, arbres, sprint, dash, docs, etat_docs, racine_projet, reglages, ping, ping_tx, ping_snapshot, docs_version, engine_tx, chat, brouillons, compteur_cles, sessions, gate, gate_rx, etat_apercu, palette, panneau_projet, projet_ouvert, .. } = self;
        // E14-REQ-01 — la vue de base est le dashboard au comp : peinture sur données réelles
        // (arbres vN, roster + lignes rescannés, sessions vivantes). Le catalogue skills réel a
        // quitté cette surface pour la couche `SKILLS` du rail (E14-REQ-03).
        let mut gestes_dash = dashboard::GestesDashboard::default();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_DARK))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                // Plan « dégradés conformes mockup » — fond `.main` du comp
                // (`radial-gradient(900px 420px at 75% -8%, rgba(90,162,255,.07), transparent
                // 60%)`) : peint EN TOUT PREMIER sous le contenu, ellipse 900×420 px centrée à
                // (75 %, −8 %) du panneau, fade transparent à 60 % des rayons.
                {
                    let p = ui.pixels_per_point();
                    let transparent = Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 0);
                    degrade::peindre_radial(
                        ui.ctx(),
                        &ui.painter(),
                        rect,
                        0.75,
                        -0.08,
                        900.0 * p,
                        420.0 * p,
                        &[
                            (0.0, Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 2)),
                            // comp rgba(90,162,255,.07) = byte 18 ; calibré par mesure (plan
                            // « recalibrage famille translucide ») : app (23,34,49) vs comp promu
                            // dash.png (17,21,28) au point (1100,105) fenêtre 1520×1060 — delta
                            // gamma ~0,25× → byte 5 (itération 1 mesurée (18,25,36) vs cible
                            // (17,21,28), encore sur) ; itération 2 : pente locale → byte 2.
                            // Itération 3 MESURÉE (5 points (850,105),(980,105),(1100,105),
                            // (900,130),(1050,130) fenêtre 1520×1060) : app (16,19,25),(16,20,28),
                            // (16,21,30),(15,18,24),(16,19,27) vs dash.png (16,19,24),(17,21,27),
                            // (17,21,28),(16,19,24),(17,20,26) → Δ ≤ (−1,−1,+2) partout :
                            // CONVERGÉ ±2 par canal.
                            (0.6, transparent),
                            (1.0, transparent),
                        ],
                        0.0,
                        degrade::BLANC,
                    );
                }
                if *projet_ouvert {
                    // E14-REQ-01 — la vue de base est le dashboard au comp : peinture sur
                    // données réelles (arbres vN, roster + lignes rescannés, sessions vivantes).
                    // Le catalogue skills réel a quitté cette surface pour la couche `SKILLS`.
                    gestes_dash = dashboard::peindre(ui, rect, arbres, dash, &sessions.vivantes, racine_projet);
                } else {
                    // Backlog 16 (D2) — derrière le panneau bloquant : AUCUN autre chrome neuf,
                    // seulement la légende neutre validée (microcopy Gilles 2026-12-27).
                    draw_legende_aucun_projet(ui, screen, rect);
                }
            });
        // Primitive overlay (E03-REQ-05 + placeholders D2 / palette Ctrl+K) : Area plein écran
        // AU-DESSUS de tous les panneaux (Order::Middle > Background) — la carte Réglages de la
        // géométrie OQ1 (min(1560,98vw)×min(840,90vh)) dépasse le panneau central (le rail
        // l'occupe à gauche) ; un ui rogné au panneau la tronquerait à gauche. Le backdrop
        // plein viewport garde le catalogue INTACT dessous.
        // Slice S2 (E04-REQ-03/04) : la couche Documents peint aussi son contenu réel — le
        // listing vit dans `docs` (dernier vN appliqué), sans état supplémentaire.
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
        // E14-REQ-04 — l'Area survit TANT QU'UNE fermeture reverse tourne encore (pile vide
        // mais `fermetures` non vides) : sans ça, le pop ferait disparaître la couche et
        // le backdrop d'un coup avant les 200 ms de fermeture.
        if nav.a_des_couches_ou_fermetures() {
            // E06 — `modele`/`timeout_s` LIVE capturés AVANT l'appel (le bloc vide du chat est
            // re-évalué chaque frame depuis ces valeurs — pas d'impasse périmée).
            // E11 S2 (option A V10) — le budget est TOUJOURS résolu (knob ou défaut du contrat
            // `BUDGET_TOKENS`) : caption + barre affichées en opération normale ; le gate 0-token
            // existant est conservé (la barre reste masquée sans compteur).
            let vision_prouvee = gate.verdict.as_ref().is_some_and(|v| v.modele == reglages.modele) && reglages::vision_prouvee(gate.verdict.as_ref());
            let chat_args = chat.as_mut().map(|c| (c, reglages.modele.clone(), Some(reglages::budget_effectif(&reglages)), vision_prouvee));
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
                        // E10-REQ-01 — couche `Couche::Aperçu` : cache porté par l'app, peint par
                        // le dispatch rail (même corps rendu que le drill-down Documents).
                        Some(etat_apercu),
                        // E10-REQ-03 — couche Palette : état porté par l'app (requalifié à
                        // l'ouverture et à chaque vN supérieur), peint par `palette::peindre_palette`.
                        Some(&mut *palette),
                        // E14-REQ-03 — couche SKILLS : le catalogue RÉEL (scan + erreur typée
                        // E02-REQ-05) peint en panneau flottant ; le scroll et le tooltip vivent
                        // dans l'app (même idiome que la surface d'origine).
                        Some(CataloguePanneau {
                            catalog,
                            offset: scroll_offset,
                            tip,
                        }),
                        // Backlog 16 — panneau projet : état porté par l'app (modes
                        // Bloquant/Cloturer) ; les gestes sont stashiés dans l'état et drainés
                        // en tête du frame suivant (idiome `pending_*`).
                        panneau_projet.as_mut(),
                    )
                })
                .inner;
        }
        // --- E14-REQ-02 — gestes du dashboard : chaque geste se replie sur une surface RÉELLE
        // existante (palette, couche Sprint, popover d'invitation, aperçu) ou copie la commande.
        if gestes_dash.recherche {
            nav.ouvrir_palette();
            palette.ouvrir();
            // Requalification IMMÉDIATE (même idiome que Ctrl+K ci-dessus) : le premier frame
            // paint la liste réelle.
            requalifier_palette(palette, catalog, *catalog_version, racine_projet);
        }
        if gestes_dash.kanban || gestes_dash.hero_continuer.is_some() || gestes_dash.dock_carte.is_some() {
            // « Continuer » et clic carte épics ciblent LE niveau Stories du Sprint ; « Ouvrir
            // le kanban » ouvre la couche à son niveau courant.
            if let Some((init, epic)) = gestes_dash.hero_continuer.or(gestes_dash.dock_carte) {
                vue_sprint
                    .etat
                    .aller(tickets_view::Niveau::Stories { init_id: init, epic_id: epic }, std::time::Instant::now());
            }
            // E14-REQ-04 — push centralisé (`pousser_si_absent`) : la couche porte SON
            // horodatage d'ouverture et sonnera la signature à sa poussée.
            nav.pousser_si_absent(rail::Couche::Attente(rail::SPRINT));
            ctx.request_repaint();
        }
        if gestes_dash.inviter {
            // Pill « Inviter un agent » → popover de roster AU-DESSUS de la table (REQ-03) :
            // toggle — re-clic = fermeture ; la fermeture par clic-hors vit dans la peinture
            // (`peindre_table`). Zéro requête modèle (INV-1).
            dash.invopop_ouvert = !dash.invopop_ouvert;
            ctx.request_repaint();
        }
        if let Some(code) = gestes_dash.inviter_agent.take() {
            // SEAT_AGENT (REQ-03) : le candidat choisi s'assied — la tuile (carte réelle) est
            // ajoutée, l'ellipse et les compteurs suivent au frame suivant (`cartes_table`
            // résout les sièges) ; le popover se ferme. Garde MAX_SEATS dans `asseoir`.
            dashboard::asseoir(&mut dash.sieges, &dash.roster, &code);
            dash.invopop_ouvert = false;
            ctx.request_repaint();
        }
        if let Some(i) = gestes_dash.agent_clic.take() {
            // Gilles 2026-12-28 — clic sur une carte agent de la table ronde → SA fenêtre de
            // discussion. Le geste se replie sur la surface RÉELLE du chat (E14-REQ-02) via le
            // chemin partagé `ouvrir_discussion_agent` (sémantique CONTINUE E06/E09). L'index
            // est celui du SIÈGE TEL QUE PEINT : la résolution passe par la MÊME fonction pure
            // que la peinture (`membres_assis`) — rien de deviné, membre absent écarté partout.
            let assis = dashboard::membres_assis(&dash.sieges, &dash.roster);
            if let Some(m) = assis.get(i) {
                ouvrir_discussion_agent(chat, nav, &reglages.modele, engine_tx, racine_projet, m, brouillons, compteur_cles);
            }
            ctx.request_repaint();
        }
        if let Some(cmd) = gestes_dash.hero_copier.take() {
            // « Copier la commande » : presse-papier `bmad-build-auto <ref>` + pied de
            // confirmation temporaire sur le dashboard (~1,5 s, même idiome que la palette).
            ctx.copy_text(cmd.clone());
            dash.copie = Some((cmd, std::time::Instant::now()));
            ctx.request_repaint();
        }
        if let Some((chemin, rel)) = gestes_dash.hero_voir.take() {
            // « Voir la story » : preview partagée du plan réel du disque (même couche et même
            // cache vN que Documents/bulles — INV-3).
            etat_apercu.ouvrir_absolu(&chemin, &rel, *docs_version);
            // E14-REQ-04 — `remonter` : retire toute instance puis repousse AU-DESSUS avec un
            // horodatage neuf (l'aperçu rouverte rejoue SA signature d'ouverture).
            nav.remonter(rail::Couche::Apercu);
            ctx.request_repaint();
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
        // (ping, gate, prefill, invitation de la table ronde) reste ici : navigation de pile, pas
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
        // Story 3.2 — gestes « Nouvelle conversation » : filesystem + état d'écran uniquement
        // (pont inchangé, INV-1). Le bandeau ne se déploie qu'en `Repos` ; le signal « déjà
        // vierge » préserve le brouillon ; Effacer exige le bandeau déployé.
        if gestes.nouvelle_conversation {
            if let Some(etat) = chat.as_mut() {
                traiter_nouvelle_conversation(etat);
            }
        }
        if gestes.annuler_effacement {
            if let Some(etat) = chat.as_mut() {
                etat.confirmation_effacement = false;
            }
        }
        if gestes.effacer {
            if let Ok(true) = effacer_conversation_confirmee(
                &mut *chat,
                racine_projet,
                &*engine_tx,
                &reglages.modele,
                &mut *brouillons,
                &mut *compteur_cles,
            ) {
                // INV-3 — le rescan relit le disque : la conversation effacée ne doit plus
                // être listée (le fichier vient de disparaître).
                self.sessions_a_rescanner = true;
                ctx.request_repaint();
            }
        }
        if let Some(texte) = gestes.prefill.take() {
            // Clic carte-suggestion = PRÉ-REMPLIT + focus du composer, JAMAIS d'envoi auto (INV-1).
            if let Some(etat_chat) = chat.as_mut() {
                etat_chat.segments = chat::segments_depuis_texte(&texte);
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
                nav, // E14 S2 (G1) — push centralisé : `remonter` horodate l'aperçu repoussé.
                chat.as_mut(),
                &cible,
                racine_projet,
                *docs_version,
            );
            ctx.request_repaint();
        }
        if gestes.ouvrir_reglages {
            if !nav.couches.contains(&rail::Couche::Reglages) {
                nav.pousser(rail::Couche::Reglages); // E14-REQ-04 — push horodaté (anti-doublon gardé par le `contains` ci-dessus).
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
        // Bug 11 (revue quick QR-3) — si le chemin SIGTERM a déjà posté `Quitter` + acquit
        // (one-shot `sigterm_traite`), ne PAS enchaîner un second wait borné : sur la pathologie
        // « moteur bloqué > 3 s », la borne totale serait ≈ 6 s sans écrire `session_end` de toute
        // façon. Le moteur a déjà reçu son Quitter ; le chemin ✕/Drop normal reste inchangé.
        if self.sigterm_traite {
            return;
        }
        let _ = self.engine_tx.send(EngineCommand::Quitter);
        let _ = self.engine_fini.recv_timeout(std::time::Duration::from_secs(3));
    }
}

/// E14-REQ-03 — état porté par la couche SKILLS du rail : le catalogue réel + son scroll + son
/// tooltip, tous trois vivants dans l'app (même idiome que la surface d'origine). Struct dédiée
/// pour que `rail::dessiner_couches` re-emprunte les champs à travers `&mut` sans gymnastique.
pub(crate) struct CataloguePanneau<'a> {
    pub catalog: &'a Catalog,
    pub offset: &'a mut f32,
    pub tip: &'a mut TipState,
}

/// Corps du catalogue scrollable + scrollbar overlay dessinée par l'app (contrat UX :
/// 8 px, rail transparent, thumb pilule `--line`, jamais de barre système — rendu
/// wgpu/egui intégral). Contenu depuis E02-REQ-05 : le scan réel du `.agents/skills/`
/// du projet ouvert — une ligne par entrée, nom résolu en TEXT au style de ligne P1.
/// E14-REQ-03 : ce corps vit désormais dans le PANNEAU FLOTTANT `Couche::Attente(SKILLS)`
/// (le dashboard a repris la vue de base) — `interactive` = la couche est AU-DESSUS de la
/// pile (seule elle reçoit les gestes) ; `profondeur` discrimine les ids d'interaction.
pub(crate) fn peindre_catalogue_panneau(
    ui: &mut egui::Ui,
    rect: Rect,
    offset: &mut f32,
    tip: &mut TipState,
    catalog: &Catalog,
    interactive: bool,
    profondeur: usize,
) {
    let p = ui.pixels_per_point();

    // Chrome du panneau flottant (revue visuelle E14-S1, finding 05) : le panneau a son propre
    // fond `--panel` et sa bordure `--line` — sinon les lignes du catalogue se peignent en
    // transparence sur le dashboard (rect centré, idiome couches existantes).
    let r_cadre = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r_cadre, PANEL);
    ui.painter().rect_stroke(rect, r_cadre, Stroke::new(p, LINE), egui::StrokeKind::Middle);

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
    let surf_resp = ui.interact(rect, Id::new(("cat_surface", profondeur)), Sense::hover());
    // Gate `interactive` (comme le thumb drag) : une couche NOYÉE sous la pile ne doit pas
    // capter la molette d'une surface qui n'est pas la surface active.
    if surf_resp.hovered() && interactive {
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
                            let resp = ui.interact(trigger, Id::new(("skill_row", profondeur, i)), Sense::hover());
                            if resp.hovered() {
                                hovered_now = Some(i);
                            }
                        }
                    }
                }
            }
        }
    }

    // E14-REQ-03 : le chip de déclenchement du face-pop de démo est RETIRÉ avec son overlay —
    // le face-pop redevient l'idiome d'ouverture des fenêtres réelles (story S2 de l'épic).
    // (Le test `chip_demo_absent_du_code` pinse l'absence des id et libellés de démo.)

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

        // Contractuel (finding F3 slice REQ-06) : une couche ENTERREE sous le voile ne doit pas
        // recevoir le drag du thumb — egui résout `hits.drag` sans égard aux widgets click-sense
        // posés au-dessus (`hit_test.rs`), donc le gate `interactive` (couche au-dessus de la
        // pile) neutralise le geste hors champ de vision.

        // Interaction ENREGISTRÉE avant la peinture : le drag du thumb porte son propre delta.
        let x_right = rect.right() - inset;
        let thumb_rect = Rect::from_min_max(
            pos2(rect.right() - slot_w + inset, ty),
            pos2(x_right, (ty + thumb_len).min(track_top + track_len)),
        );
        let resp = ui.interact(thumb_rect, Id::new(("cat_scrollbar_thumb", profondeur)), Sense::drag());
        if resp.dragged() && interactive {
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

/// E14-REQ-04 — pose d'ouverture à un elapsed donné en secondes (u = elapsed / .58 borné) :
/// au terme, la pose de repos EXACTE (échelle 1, translate −50 %/−50 % qui recentre, opacity 1).
fn fp_open_at(elapsed_s: f32) -> FacePopPose {
    fp_open_pose((elapsed_s / FACEPOP_OPEN_S).clamp(0.0, 1.0))
}

/// E14-REQ-04 — fermeture « reverse » (DESIGN.md : 200 ms ease-out, AUCUNE élasticité) :
/// interpole chaque canal depuis la pose snapshot au pop vers [`FP_HIDDEN`], easée par la
/// courbe `ease-out` CSS standard (`cubic-bezier(0,0,.58,1)`). u = elapsed / FACEPOP_CLOSE_S
/// (borné par appelant). Pure et testée : la machine de fermeture vit ici.
fn fp_close_pose(depuis: FacePopPose, u: f32) -> FacePopPose {
    let e = css_bezier(u.clamp(0.0, 1.0), 0.0, 0.0, 0.58, 1.0);
    let vers = |a: f32, b: f32| a + (b - a) * e;
    FacePopPose {
        scale: vers(depuis.scale, FP_HIDDEN.scale),
        ry_deg: vers(depuis.ry_deg, FP_HIDDEN.ry_deg),
        tx_pct: vers(depuis.tx_pct, FP_HIDDEN.tx_pct),
        ty_pct: vers(depuis.ty_pct, FP_HIDDEN.ty_pct),
        opacity: vers(depuis.opacity, FP_HIDDEN.opacity),
    }
}

/// E14-REQ-04 — transform géométrique du rect d'une couche par sa pose (leçon V2b slice 6 :
/// JAMAIS de re-rastérisation de texte — la taille de police reste constante, le transform
/// ne touche que la GÉOMÉTRIE) : scale autour du centre, compression horizontale cos(ry)
/// (approximation du rotateY, même idiome que l'ancien overlay), translate tx/ty en % de la
/// boîte ORIGINALE — les tracks CSS sont ancrées AUTOUR de −50 % (le recentrage `left:50%;
/// top:50%; translate(-50%,-50%)` du comp v1) : l'offset utile est donc (tx + 50) % de la
/// boîte. À la pose de repos (u = 1, tx = ty = −50) l'offset est nul et le résultat EST le
/// rect d'origine — le rendu au terme est identique au pré-tween.
fn rect_transforme(rect: Rect, pose: &FacePopPose) -> Rect {
    let cos_ry = pose.ry_deg.to_radians().cos().max(0.05);
    let centre = egui::pos2(
        rect.center().x + (pose.tx_pct + 50.0) / 100.0 * rect.width(),
        rect.center().y + (pose.ty_pct + 50.0) / 100.0 * rect.height(),
    );
    Rect::from_center_size(
        centre,
        egui::vec2(rect.width() * pose.scale * cos_ry, rect.height() * pose.scale),
    )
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

/// Chip raccourci clavier (comp `.key`) : pilule gradient 180deg `p2→#1a1d25` + bordure LINE
/// radius 6 + liseré bas 2.5px `#23272f`, texte MUTED. Dégradé réel via [`degrade`] (plan
/// « dégradés conformes mockup », plus d'aplati).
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
    peindre_fond_key(ui.ctx(), &ui.painter(), rect, 6.0 * p);
    painter_lisere_key(&ui.painter(), rect, 6.0 * p, p);
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        MUTED,
    );
}

/// Fond `.key` du comp : `linear-gradient(180deg, var(--p2), #1a1d25)` radius 6 — partagé par
/// [`draw_key_chip`] et [`draw_puce_projet`] (même idioome chip, jamais une seconde peinture).
fn peindre_fond_key(ctx: &egui::Context, painter: &egui::Painter, rect: Rect, rayon_px: f32) {
    degrade::peindre_lineaire(ctx, painter, rect, 180.0, P2, KEY_BAS, rayon_px, degrade::BLANC);
}

/// Bordures `.key` du comp : `border:1px solid var(--line)` + `border-bottom:2.5px solid
/// #23272f`. Le liseré bas est un segment droit dans les coins arrondis (approximation actée —
/// le rayon 6 à 2.5px d'épaisseur est sub-pixel aux coins).
fn painter_lisere_key(painter: &egui::Painter, rect: Rect, rayon_px: f32, p: f32) {
    painter.rect_stroke(rect, CornerRadius::same(rayon_px.round() as u8), Stroke::new(p, LINE), egui::StrokeKind::Middle);
    let y = rect.bottom() - 1.25 * p;
    painter.line_segment(
        [egui::pos2(rect.left() + rayon_px, y), egui::pos2(rect.right() - rayon_px, y)],
        Stroke::new(2.5 * p, KEY_BORD_BAS),
    );
}

/// Titlebar app-drawn (E01-REQ-02/03) : mark + titre à gauche, minimize/maximize/
/// close à droite ; chaque bouton accomplit son action OS réelle via ViewportCommand,
/// et la zone centrale déplace la fenêtre via StartDrag (premier mouvement sous
/// pression) ou bascule maximize/restore au double-clic.
/// Backlog 16 — `projet` : nom du projet ouvert pour la chip-info (REQ-20) ; `None`
/// (premier lancement) → chip ET bouton « Clôturer le projet » absents (REQ-22).
/// Renvoie vrai si « Clôturer le projet » a été cliqué ce frame : le shell efface la
/// mémoire et rouvre le panneau en mode Clôturer (REQ-21/23 — session préservée).
fn draw_titlebar(ctx: &egui::Context, projet: Option<&str>) -> bool {
    let mut clic_cloturer = false;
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

                // Backlog 16 (REQ-20/21) — chip-info muette du projet ouvert + bouton « Clôturer
                // le projet ». Absents sans projet ouvert (premier lancement — REQ-22).
                if let Some(nom) = projet {
                    ui.add_space(12.0 * p);
                    draw_puce_projet(ui, nom);
                    ui.add_space(10.0 * p);
                    if draw_bouton_cloturer(ui) {
                        clic_cloturer = true;
                    }
                }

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
    clic_cloturer
}

/// Pastille du mark (comp `.logo-mark`) : `linear-gradient(135deg, var(--deep), var(--glow))`
/// masqué cercle + halo radial doux accent .45→0 (comp `box-shadow: 0 0 14px
/// rgba(90,162,255,.45)`, décision D2 du plan). Approximation documentée : egui n'a pas de
/// flou — le halo est un radial accent .45→0 sur ~14 px autour du cercle (idioome « approximation
/// actée », halo du mark = seule exception flou assumée du Design Notes). Le .45 du comp est
/// surdosé par le pipeline premultiplié d'egui : le byte rendu est calibré à 8 par mesure (plan
/// « recalibrage famille translucide » — mesures au stop du radial ci-dessous).
fn draw_logo_mark(ui: &mut egui::Ui) {
    let p = ui.pixels_per_point();
    let size = 20.0 * p; // comp : `width/height: 20px`
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    // Peintre global sans clip : le halo (r > allocation) doit déborder comme un
    // `box-shadow` du comp ; painter_at aurait rogné le rond dans l'allocation.
    let painter = ui.painter();
    let center = rect.center();
    // Halo radial : comp accent .45×255 ≈ 115 au centre → transparent à +14 px (rectangle du
    // cercle élargi de chaque côté ; le core opaque peint ensuite masque le centre du radial).
    // Byte rendu calibré par mesure : 8 au centre (comp .45 surdosé par le pipeline premultiplié
    // d'egui — itérations et mesures au stop ci-dessous).
    let r_halo = size / 2.0 + 14.0 * p;
    let transparent = Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 0);
    degrade::peindre_radial(
        ui.ctx(),
        painter,
        Rect::from_center_size(center, egui::vec2(2.0 * r_halo, 2.0 * r_halo)),
        0.5,
        0.5,
        r_halo,
        r_halo,
        &[
            (0.0, Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 8)),
            // comp rgba(90,162,255,.45) = byte 115 ; calibré par mesure (plan « recalibrage
            // famille translucide ») : anneau d=13 autour du mark — app (43,68,103) vs comp promu
            // dash.png (27,36,50), mêmes coordonnées (géométrie fixe identique) — delta gamma
            // ~0,29× constant sur 3 canaux → byte 33 (itération 1 mesurée (32,49,72) vs cible
            // (27,36,50), encore sur) ; itération 2 byte 12 mesurée (26,38,56) — bleu +6 sur,
            // r/g dans ±3 ; itération 3 : pente locale → byte 8.
            // Itération 3 MESURÉE (byte 8 ; anneau 8 directions, d∈{11,13,15,17}, centre mark
            // (25.5, 19.5) — mêmes coordonnées app/comp, géométrie fixe) : moyenne anneau
            // Δ(−2,0,+1) → CONVERGÉ ±2 en moyenne ; par distance d11 (−4,−5,−5) → d17 (0,+3,+5)
            // : dispersion de courbe (falloff légèrement plus large dans l'app) qu'un seul alpha
            // ne ferme pas — le byte 12 laissait un bleu +6..+7 UNIFORME sur tout l'anneau,
            // le byte 8 a supprimé ce résiduel par canal (mécanisme .regweb +7) ; la dispersion
            // résiduelle est géométrique, consignée.
            (1.0, transparent),
        ],
        0.0,
        degrade::BLANC,
    );
    // Core : gradient 135° deep→glow du comp, masqué cercle (rayon = size/2).
    degrade::peindre_lineaire(
        ui.ctx(),
        painter,
        rect,
        135.0,
        ACCENT_DEEP,
        ACCENT_GLOW,
        size / 2.0,
        degrade::BLANC,
    );
}

/// Backlog 16 (REQ-20/21) — chip-info du projet ouvert dans la titlebar : pastille `.key`
/// (fond P2, liseré LINE, radius 6 — idioome [`draw_key_chip`]) portant l'icône dossier
/// (même famille que la chip titlebar — handoff Sally 2026-12-18) + le NOM en TEXT.
/// STRICTEMENT muette : allocation `Sense::hover` seule, jamais un contrôle (revue comp
/// Gilles 2026-12-18 — info, pas interaction).
fn draw_puce_projet(ui: &mut egui::Ui, nom: &str) {
    let p = ui.pixels_per_point();
    let galley_brut = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            nom.to_owned(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            TEXT,
        )
    });
    // Troncature honnête au caractère près (même idiome que le pied du panneau, `panneau_projet`) :
    // un nom de dossier long ne doit jamais pousser les boutons fenêtre hors titlebar
    // (revue step-04, finding F-F).
    const LARGEUR_NOM_MAX: f32 = 220.0; // px à p=1 — chip ~244 px dans une titlebar de 1280 px.
    let largeur_max = LARGEUR_NOM_MAX * p;
    let galley = if galley_brut.size().x > largeur_max {
        let mut tete: String = nom.chars().take((largeur_max / (6.2 * p)).max(4.0) as usize).collect();
        tete.push('…');
        ui.ctx().fonts(|f| f.layout_no_wrap(tete, egui::FontId::new(12.0, egui::FontFamily::Proportional), TEXT))
    } else {
        galley_brut
    };
    let taille_icone = 12.0 * p; // famille « chip titlebar » (handoff Sally 2026-12-18).
    // comp `.key{padding:2.5px 7px}` — rayon 6 ; l'icône ajoute sa largeur + un écart de 6.
    let size = egui::vec2(
        galley.size().x + taille_icone + 6.0 * p + 14.0 * p,
        galley.size().y.max(taille_icone) + 5.0 * p,
    );
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    // Plan « dégradés conformes mockup » : la puce projet hérite du chip `.key` corrigé —
    // même fond gradient 180deg + mêmes bordures que [`draw_key_chip`] (jamais une seconde peinture).
    peindre_fond_key(ui.ctx(), &painter, rect, 6.0 * p);
    painter_lisere_key(&painter, rect, 6.0 * p, p);
    // Icône dossier à gauche (centre vertical), nom à droite de l'icône.
    let x_icone = rect.left() + 7.0 * p + taille_icone / 2.0;
    panneau_projet::peindre_icone_dossier(
        painter,
        egui::pos2(x_icone, rect.center().y),
        taille_icone,
        TEXT,
        p,
    );
    painter.galley(
        egui::pos2(rect.left() + 7.0 * p + taille_icone + 6.0 * p, rect.center().y - galley.size().y * 0.5),
        galley,
        TEXT,
    );
}

/// Backlog 16 (REQ-21/22) — bouton « Clôturer le projet » : pill P2 + liseré FAINT + texte
/// TEXT + icône sortie (famille `IconKind::Close`). Hover : fond `CLOSE_HOVER_BG`, texte et
/// icône `CLOSE_HOVER_TEXT` (mêmes tokens que le bouton fenêtre close). Le semibold du comp
/// est simulé par un second tracé à +0,35 px (idioome du repo — la police embarquée n'a
/// qu'une graisse). Renvoie vrai si cliqué ce frame.
fn draw_bouton_cloturer(ui: &mut egui::Ui) -> bool {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            panneau_projet::W_CLOTURER_LE_PROJET.to_owned(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
            TEXT,
        )
    });
    let taille_icone = 10.0 * p; // boîte d'icône 10 px (échelle 10/12 du viewBox comp).
    // Padding 10 px, écart texte→icône 6 px (gabarit libre — le comp ne donne que les tokens).
    let size = egui::vec2(
        galley.size().x + taille_icone + 6.0 * p + 20.0 * p,
        galley.size().y.max(taille_icone) + 7.0 * p,
    );
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let response = ui.interact(rect, egui::Id::new("titlebar_bouton_cloturer"), egui::Sense::click());
    let radius = CornerRadius::same((6.0 * p).round() as u8);
    let painter = ui.painter();
    // Repos : fond P2 + liseré FAINT (comp — bouton EXPLICITE et labellisé, handoff Sally
    // 2026-12-18). Hover : fond/texte/icône err (tokens close existants).
    let survole = response.hovered();
    let fond = if survole { CLOSE_HOVER_BG } else { P2 };
    let liseré = if survole { CLOSE_HOVER_TEXT } else { FAINT };
    let texte = if survole { CLOSE_HOVER_TEXT } else { TEXT };
    painter.rect_filled(rect, radius, fond);
    painter.rect_stroke(rect, radius, Stroke::new(p, liseré), egui::StrokeKind::Middle);
    // Texte — semibold simulé (second tracé à +0,35 px, idioome reglages 0.5 px).
    let pos_texte = egui::pos2(rect.left() + 10.0 * p, rect.center().y - galley.size().y * 0.5);
    painter.galley(pos_texte, galley.clone(), texte);
    painter.galley(pos_texte + egui::vec2(0.35 * p, 0.0), galley, texte);
    // Icône sortie à droite — famille `IconKind::Close`, échelle 10/12 du viewBox 12 px.
    let centre_icone = egui::pos2(rect.right() - 10.0 * p - taille_icone / 2.0, rect.center().y);
    draw_window_icon(painter, centre_icone, IconKind::Close, texte, p * 10.0 / 12.0);
    response.clicked()
}

/// Backlog 16 — décision Échap quand le panneau projet est AU-DESSUS (PURE, pinnée en test).
/// Champ de création ouvert → `Rien` ici (le champ consomme son Échap, REQ-12) ; Clôturer →
/// `Annuler` (REQ-24) ; BLOQUANT → `Quitter` (décision Gilles 2026-12-27 — pouvoir sortir de
/// l'app sans créer de projet).
#[derive(Debug, PartialEq)]
pub enum DecisionEchapPanneau {
    Rien,
    Annuler,
    Quitter,
}

pub fn decision_echap_panneau(
    mode: Option<panneau_projet::Mode>,
    creation_ouverte: bool,
    confirmation_ouverte: bool,
    installation_occupe: bool,
) -> DecisionEchapPanneau {
    // E15 S1 (revue 2026-12-27) — installation en vol : le worker appartient au shell ; Échap
    // ne doit jamais fermer l'app en pleine installation (worker tué) ni « annuler ».
    if installation_occupe {
        return DecisionEchapPanneau::Rien;
    }
    // E15 S1 (AD-36 cas B) — la confirmation ouverte CONSOMME Échap (annuler : rien d'écrit,
    // panneau intact) — jamais le Quitter du mode Bloquant ni l'Annuler du mode Clôturer.
    if creation_ouverte || confirmation_ouverte {
        return DecisionEchapPanneau::Rien;
    }
    match mode {
        Some(panneau_projet::Mode::Cloturer) => DecisionEchapPanneau::Annuler,
        Some(panneau_projet::Mode::Bloquant) => DecisionEchapPanneau::Quitter,
        None => DecisionEchapPanneau::Rien,
    }
}

/// Backlog 16 (REQ-16/17/18 + revue step-04) — table geste → (racine, intention « nouveau »).
/// Pure pour être pinée en test : la couture shell↔mémoire (`créer` → `projet_nouveau = true`,
/// `ouvrir` → `false`) sinon non exercée par aucun test (revue thorough, lens verification-gap).
fn intention_du_geste(gestes: &panneau_projet::GestesPanneauProjet) -> Option<(std::path::PathBuf, bool)> {
    if let Some(racine) = gestes.ouvrir.clone() {
        Some((racine, false)) // REQ-18 — reprise telle quelle, intention « nouveau » effacée.
    } else if let Some(racine) = gestes.creer.clone() {
        Some((racine, true)) // REQ-16/17 — root d'un NOUVEAU projet, marque hors repo.
    } else {
        None
    }
}

/// E15 S2 (REQ-05b) — routage `reessayer` → root pinné, piné en test de table (idiome
/// `plan_confirmer`) : SEUL l'état [`panneau_projet::EtatInstallation::Echec`] avec une cible
/// pinnée encore présente autorise la relance. Une sélection changeante efface l'état (→ Repos,
/// matrice INV-2) : la valeur résiduelle devient inatteignable — jamais de relance sur le mauvais
/// root. Options relues séparément (`installation_options`, mémorisées au démarrage).
fn plan_reessayer(
    installation: &panneau_projet::EtatInstallation,
    courante: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    if !matches!(installation, panneau_projet::EtatInstallation::Echec(_)) {
        return None;
    }
    courante.map(std::path::Path::to_path_buf)
}

/// E15 S1 — routage `confirmer` → (racine, remplacer), piné en test de table (idiome
/// `intention_du_geste`, revue 2026-12-27) : confirmation ouverte = consentement d'installer sur
/// `cible` (payloads nommés → remplacer, variante 2 du comp) ; confirmation `None` (annuler +
/// clic dans le même frame) = AUCUNE installation — le consentement n'est jamais court-circuité.
fn plan_confirmer(
    confirmation: Option<&panneau_projet::Confirmation>,
    cible: std::path::PathBuf,
) -> Option<(std::path::PathBuf, bool)> {
    let confirmation = confirmation?;
    Some((cible, !confirmation.payloads.is_empty()))
}

/// Backlog 16 (D2) — légende neutre dédiée derrière le panneau bloquant : « Aucun projet
/// ouvert — choisissez un dossier » (microcopy validée Gilles 2026-12-27 — seul wording neuf
/// de la story). Centrée horizontalement dans la zone contenu, à mi-chemin entre le bas du
/// panneau (centre à 46 % de la hauteur écran, comp `.modal{top:46%}`) et le bas de la zone
/// contenu. TRACÉ : le comp est silencieux sur ce placement — décision consignée dans les
/// Design Notes du plan (jamais devinée en silence, règle 2026-12-28).
fn draw_legende_aucun_projet(ui: &mut egui::Ui, screen: egui::Rect, contenu: egui::Rect) {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            panneau_projet::W_AUCUN_PROJET_OUVERT.to_owned(),
            egui::FontId::new(13.0, egui::FontFamily::Proportional),
            MUTED,
        )
    });
    let size = galley.size();
    // Bas du panneau — MÊME clamp que `rail::geom_couche` (hauteur 90 vh max) pour que la
    // légende s'accolle au vrai bas du panneau, écran petit compris.
    let hauteur_panneau = (panneau_projet::HAUTEUR * p).min(screen.height() * 0.90);
    let y_panel = screen.top() + screen.height() * 0.46 + hauteur_panneau * 0.5;
    // Milieu entre le bas du panneau et le bas de la zone contenu, clampé dans la zone
    // (min ≤ max garanti par `.max()` — jamais de panic clamp).
    let y_haut = contenu.top() + size.y;
    let y_bas = (contenu.bottom() - size.y).max(y_haut);
    let y = ((y_panel + contenu.bottom()) * 0.5).clamp(y_haut, y_bas);
    ui.painter().galley(
        egui::pos2(contenu.center().x - size.x * 0.5, y - size.y * 0.5),
        galley,
        MUTED,
    );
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
                    draw_titlebar(ctx, None);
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
/// n'active QUE le bouton de décision focusé, et cède au composer focusé (INV-1 — jamais de
/// décision destructrice pendant la saisie).
#[cfg(test)]
mod tests_decision_entree {
    use super::decision_entree;
    use crate::rail::Stop;

    #[test]
    fn table_de_verite_decision_entree() {
        // Bouton de décision focusé → la décision du bouton focusé (comportement V8 figé).
        assert_eq!(decision_entree(Some(Stop::BoutonApprouver), false), Some(true));
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), false), Some(false));
        // Composer focusé gagne : `Entrée` lui appartient — JAMAIS de décision à l'aveugle (INV-1).
        assert_eq!(decision_entree(Some(Stop::BoutonApprouver), true), None);
        assert_eq!(decision_entree(Some(Stop::BoutonRefuser), true), None);
        // Tout autre focus : aucune décision.
        assert_eq!(decision_entree(Some(Stop::Rail(0)), false), None);
        assert_eq!(decision_entree(Some(Stop::ChampPalette), false), None);
        assert_eq!(decision_entree(None, false), None);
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
        assert_eq!(decision_entree(nav.focus, true), None);
        assert_eq!(decision_entree(nav.focus, true), None, "même seconde pression : rien");

        // (2) Tab (composeur relâché) sur anneau-bouton : le PREMIER `Entrée` routé déclenche.
        let mut nav2 = NavState::default();
        nav2.focus = Some(Stop::BoutonApprouver);
        assert_eq!(decision_entree(nav2.focus, false), Some(true), "PREMIER Entrée : approuver");
        nav2.focus = Some(Stop::BoutonRefuser);
        assert_eq!(decision_entree(nav2.focus, false), Some(false), "PREMIER Entrée : refuser");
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
                    decision.set(decision_entree(nav.focus, composeur_engage));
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
// --- E14 S2 — signature face-pop : helpers purs (pose → rect, machine de fermeture) -------------

mod tests_facepop_purs {
    use super::*;

    /// E14-REQ-04 OPEN_ANY_WINDOW — la signature est observable : mi-overshoot scale > 1
    /// (capture possible), settle 1.0 EXACT au terme, fade d'entrée 0 → 1.
    #[test]
    fn ouverture_overshoot_puis_repos_exact() {
        let mi = fp_open_pose(0.52); // pic d'overshoot (key scale 1.075)
        assert!(mi.scale > 1.0, "mi-overshoot : scale > 1 (capture contractuelle)");
        let repos = fp_open_at(FACEPOP_OPEN_S + 1.0); // terme dépassé
        assert!((repos.scale - 1.0).abs() < 1e-6, "settle : scale exactement 1.0 au terme");
        assert!((repos.opacity - 1.0).abs() < 1e-6, "settle : opacity exactement 1.0");
        assert!(fp_open_at(0.0).opacity < 0.05, "fade d'entrée : invisible à u = 0");
    }

    /// E14-REQ-04 CLOSE_ANY_WINDOW — machine reverse : snapshot strict à u = 0,
    /// `FP_HIDDEN` EXACT à u = 1, SANS élasticité (scale et opacity monotones — DESIGN.md
    /// « no elastic exit »).
    #[test]
    fn fermeture_reverse_sans_elasticite() {
        let depart = fp_open_pose(1.0); // pose de repos
        let p0 = fp_close_pose(depart, 0.0);
        assert!((p0.scale - depart.scale).abs() < 1e-6, "u = 0 : snapshot strict (continuité)");
        assert!((p0.opacity - depart.opacity).abs() < 1e-6);
        let p1 = fp_close_pose(depart, 1.0);
        assert!((p1.scale - FP_HIDDEN.scale).abs() < 1e-6, "u = 1 : pose cachée exacte");
        assert!((p1.opacity - FP_HIDDEN.opacity).abs() < 1e-6);
        let mut prec_s = f32::MAX;
        let mut prec_o = f32::MAX;
        for i in 0..=40 {
            let p = fp_close_pose(depart, i as f32 / 40.0);
            assert!(p.scale <= prec_s + 1e-6, "scale monotone : aucune élasticité de sortie");
            assert!(p.opacity <= prec_o + 1e-6, "opacity monotone : aucune élasticité de sortie");
            prec_s = p.scale;
            prec_o = p.opacity;
        }
    }

    /// E14 S2 (G5c) — pin des constantes contractuelles : .58 s d'ouverture (DESIGN.md
    /// motion.face-pop-open), .20 s de fermeture (reverse sans élasticité).
    #[test]
    fn constantes_signature_pinnees() {
        assert_eq!(FACEPOP_OPEN_S, 0.58);
        assert_eq!(FACEPOP_CLOSE_S, 0.20);
    }

    /// E14-REQ-04 — transform géométrique : pose de repos = rect D'ORIGINE strict (le
    /// translate −50 % recentre ; rendu au terme identique au pré-tween) ; mi-overshoot =
    /// rect AGRANDI (scale > 1 visible — le hit-test, lui, reste sur la géométrie FINALE).
    #[test]
    fn rect_transforme_repos_et_mi_ouverture() {
        let rect = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(680.0, 540.0));
        let r_repos = rect_transforme(rect, &fp_open_pose(1.0));
        assert!((r_repos.min.x - rect.min.x).abs() < 1e-3, "repos : bord gauche intact");
        assert!((r_repos.min.y - rect.min.y).abs() < 1e-3, "repos : bord haut intact");
        assert!((r_repos.max.x - rect.max.x).abs() < 1e-3, "repos : bord droit intact");
        assert!((r_repos.max.y - rect.max.y).abs() < 1e-3, "repos : bord bas intact");
        let r_mi = rect_transforme(rect, &fp_open_pose(0.52));
        assert!(r_mi.width() > rect.width(), "mi-overshoot : rect agrandi (scale > 1)");
        assert!(r_mi.height() > rect.height());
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

#[cfg(test)]
mod tests_backlog16 {
    use super::*;

    fn bouton(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        }
    }

    /// Répertoire temporaire unique zéro-dépendance (idiome `documents_view`).
    fn chemin_temp(nom: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CPT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "bmad-ui-backlog16-{}-{}-{}",
            std::process::id(),
            CPT.fetch_add(1, Ordering::Relaxed),
            nom
        ));
        std::fs::create_dir_all(&dir).expect("répertoire temporaire de test");
        dir
    }

    fn frame(ctx: &egui::Context, events: Vec<egui::Event>, projet: Option<&str>) -> bool {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut clique = false;
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
            |ctx| clique = draw_titlebar(ctx, projet),
        );
        clique
    }

    /// Backlog 16 (REQ-20/21/22 + revue step-04, lens verification-gap) : en session la chip et
    /// le bouton « Clôturer le projet » sont peints et le bouton est CLIQUABLE — le `clicked()`
    /// qui remonte `true` au shell (déclenche `cloturer_projet`, REQ-23). Sans projet, aucun
    /// widget cliquable ne porte cet id (REQ-22).
    #[test]
    fn puce_et_bouton_cloturer_peints_et_cliquables_en_session() {
        let ctx = egui::Context::default();
        for _ in 0..2 {
            frame(&ctx, vec![egui::Event::PointerMoved(egui::pos2(5.0, 5.0))], Some("demo-projet"));
        }
        let resp = ctx
            .read_response(egui::Id::new("titlebar_bouton_cloturer"))
            .expect("REQ-21 : bouton « Clôturer le projet » présent quand un projet est ouvert");
        let centre = resp.rect.center();
        let mut clique = false;
        for events in vec![
            vec![egui::Event::PointerMoved(centre)],
            vec![bouton(centre, true)],
            vec![bouton(centre, false)],
        ] {
            clique = frame(&ctx, events, Some("demo-projet"));
        }
        assert!(clique, "REQ-21/23 : le clic sur le bouton remonte `true` au shell");
        let ctx_vierge = egui::Context::default();
        frame(&ctx_vierge, vec![], None);
        assert!(
            ctx_vierge.read_response(egui::Id::new("titlebar_bouton_cloturer")).is_none(),
            "REQ-22 : rien à clôturer sans projet ouvert"
        );
    }

    /// REQ-19 au niveau module : un root SANS `.agents/skills/` donne `Catalog::RootErr` —
    /// l'erreur E02-REQ-05 que la cockpit porte (pas de double garde dans le panneau).
    #[test]
    fn ligaturer_root_sans_skills_catalog_rooterr() {
        let tmp = chemin_temp("root-sans-skills");
        let liaison = ligaturer_racine(tmp.clone());
        assert!(matches!(liaison.catalog, Catalog::RootErr(_)), "REQ-19 : RootErr attendu");
        assert!(!liaison.watcher_armed, "racine sans skills : watcher non armé (ambre honnête)");
        std::fs::remove_dir_all(&tmp).ok();
    }

    /// Revue step-04 (finding F-D) : la racine vide (premier lancement sans mémoire) lie un état
    /// DÉGÉNÉRÉ réellement inerte — aucun watcher, aucun moteur lié au cwd du processus ; `fini`
    /// pré-satisfait (le switch depuis cet état n'attend aucun acquit moteur).
    #[test]
    fn ligaturer_racine_vide_etat_degenere_inerte() {
        let liaison = ligaturer_racine(std::path::PathBuf::default());
        assert!(!liaison.watcher_armed, "aucun watcher armé sans projet");
        assert!(liaison.watch_rx.is_none() && liaison.watch_tree_rx.is_none() && liaison.watch_docs_rx.is_none());
        assert!(matches!(liaison.catalog, Catalog::RootErr(_)), "catalogue dégradé typé");
        assert!(matches!(liaison.arbres, tickets_view::ArbresDisque::Erreur(_)));
        assert!(matches!(liaison.docs, documents_view::DocsDisque::Erreur(_)));
        assert!(
            liaison.engine_fini.recv_timeout(std::time::Duration::from_millis(50)).is_ok(),
            "fini pré-satisfait : aucun acquit attendu depuis l'état dégénéré"
        );
    }

    /// Revue step-04 (lens verification-gap 2, REQ-16/17/18) : la table geste → intention est
    /// pinée — « Créer le projet ici » → `projet_nouveau = true`, « Ouvrir ce dossier » → `false`.
    #[test]
    fn intention_du_geste_table_req16_17_18() {
        let r = std::path::PathBuf::from("/tmp/quoi-que-se-soit");
        let ouvrir = panneau_projet::GestesPanneauProjet { ouvrir: Some(r.clone()), creer: None, annuler: false, confirmer: false, annuler_confirmation: false, reessayer: false };
        assert_eq!(intention_du_geste(&ouvrir), Some((r.clone(), false)), "REQ-18 : reprise sans intention");
        let creer = panneau_projet::GestesPanneauProjet { ouvrir: None, creer: Some(r.clone()), annuler: false, confirmer: false, annuler_confirmation: false, reessayer: false };
        assert_eq!(intention_du_geste(&creer), Some((r, true)), "REQ-16/17 : root d'un NOUVEAU projet");
        let vide = panneau_projet::GestesPanneauProjet { ouvrir: None, creer: None, annuler: true, confirmer: false, annuler_confirmation: false, reessayer: false };
        assert_eq!(intention_du_geste(&vide), None, "✕/Échap : aucun geste de validation");
    }

    /// E15 S2 (REQ-05b) — table `plan_reessayer` pinée (idiome `plan_confirmer`) : seul l'état
    /// `Echec` avec une cible pinnée encore présente autorise la relance ; une sélection
    /// changeante efface l'état (matrice INV-2) → la valeur résiduelle devient inatteignable.
    #[test]
    fn plan_reessayer_table_2026_12_28() {
        use panneau_projet::EtatInstallation;
        let r = std::path::PathBuf::from("/tmp/quoi-que-se-soit");
        assert_eq!(plan_reessayer(&EtatInstallation::Repos, Some(&r)), None, "relance hors Echec : no-op");
        assert_eq!(plan_reessayer(&EtatInstallation::Occupe, Some(&r)), None, "vol en cours : no-op (garde structurelle)");
        assert_eq!(plan_reessayer(&EtatInstallation::Echec("x".to_owned()), None), None, "cible pinnée absente : no-op");
        assert_eq!(
            plan_reessayer(&EtatInstallation::Echec("x".to_owned()), Some(&r)),
            Some(r),
            "Echec + cible pinnée : relance sur ce root (cycle complet, REQ-05b)"
        );
    }

    /// Décision Gilles 2026-12-27 — Échap sur le panneau projet au-dessus : champ ouvert → le
    /// champ le consomme (rien ici) ; Clôturer → annuler (REQ-24) ; BLOQUANT → QUITTER l'app
    /// (pouvoir sortir sans créer de projet — la lecture « inerte » de REQ-03 cède pour cette
    /// touche).
    #[test]
    fn decision_echap_panneau_table_2026_12_27() {
        use panneau_projet::Mode;
        assert_eq!(decision_echap_panneau(Some(Mode::Bloquant), false, false, false), DecisionEchapPanneau::Quitter, "bloquant + champ fermé : Échap quitte l'app");
        assert_eq!(decision_echap_panneau(Some(Mode::Cloturer), false, false, false), DecisionEchapPanneau::Annuler, "clôturer : Échap annule (REQ-24)");
        assert_eq!(decision_echap_panneau(Some(Mode::Bloquant), true, false, false), DecisionEchapPanneau::Rien, "champ ouvert : Échap appartient au champ (REQ-12)");
        assert_eq!(decision_echap_panneau(Some(Mode::Cloturer), true, false, false), DecisionEchapPanneau::Rien, "clôturer + champ ouvert : le champ consomme");
        assert_eq!(decision_echap_panneau(None, false, false, false), DecisionEchapPanneau::Rien, "pas de panneau : no-op");
        // E15 S1 (AD-36 cas B) — la confirmation ouverte CONSOMME Échap (annuler), jamais le
        // Quitter du mode Bloquant ni l'Annuler du mode Clôturer.
        assert_eq!(decision_echap_panneau(Some(Mode::Bloquant), false, true, false), DecisionEchapPanneau::Rien, "confirmation ouverte : Échap annule la confirmation");
        assert_eq!(decision_echap_panneau(Some(Mode::Cloturer), false, true, false), DecisionEchapPanneau::Rien, "clôturer + confirmation : la confirmation consomme");
        // E15 S1 (revue 2026-12-27) — installation en vol : Échap est INERTE dans tous les modes
        // (jamais de fermeture de l'app ni d'annulation pendant que le worker pose l'arbre).
        assert_eq!(decision_echap_panneau(Some(Mode::Bloquant), false, false, true), DecisionEchapPanneau::Rien, "installation en vol bloquant : Échap inerte");
        assert_eq!(decision_echap_panneau(Some(Mode::Cloturer), false, false, true), DecisionEchapPanneau::Rien, "installation en vol clôturer : Échap inerte");
    }

    /// E15 S1 (revue 2026-12-27) — table `plan_confirmer` pinée (idiome `intention_du_geste`) :
    /// la couture geste confirmer → (racine, remplacer) sinon non exercée par aucun test.
    #[test]
    fn plan_confirmer_table_2026_12_27() {
        let cible = std::path::PathBuf::from("/tmp/quoi-que-se-soit");
        assert_eq!(
            plan_confirmer(None, cible.clone()),
            None,
            "annuler + clic dans le même frame : aucune installation (consentement non court-circuité)"
        );
        let variante1 = panneau_projet::Confirmation { payloads: vec![] };
        assert_eq!(
            plan_confirmer(Some(&variante1), cible.clone()),
            Some((cible.clone(), false)),
            "variante 1 : installation à côté, rien de remplacé"
        );
        let variante2 = panneau_projet::Confirmation { payloads: vec![".agents/".to_owned(), "_bmad/".to_owned()] };
        assert_eq!(
            plan_confirmer(Some(&variante2), cible),
            Some((std::path::PathBuf::from("/tmp/quoi-que-se-soit"), true)),
            "payloads nommés → remplacer (variante 2)"
        );
    }

    /// E15 S1→S2 — worker mort SANS envoyer (panic/kill → `Disconnected`) : le panneau ne reste
    /// jamais suspendu à « Installation… » — état [`panneau_projet::EtatInstallation::Echec`],
    /// ligne typée (REQ-14) et « Réessayer » (INV-2 : Err ET Disconnected = « rien n'a été posé,
    /// relançable », même état, même relance — Design Notes du plan). La cible pinnée est
    /// CONSERVÉE ; `Empty` reste un no-op (canal vide ≠ worker mort).
    #[test]
    fn worker_mort_sans_envoyer_etat_echec_et_ligne_tipee() {
        let ctx = egui::Context::default();
        let config = chemin_temp("install-worker-mort");
        let mut app = app_avec_panneau(&config);
        let cible = std::path::PathBuf::from("/tmp/quoi-que-se-soit");
        let (tx, rx) = std::sync::mpsc::channel::<Result<bootstrap::VerrouPose, bootstrap::ErreurInstallation>>();
        drop(tx); // worker mort : plus aucun émetteur.
        app.installation_rx = Some(rx);
        app.installation_courante = Some(cible.clone());
        if let Some(p) = app.panneau_projet.as_mut() {
            p.installation = panneau_projet::EtatInstallation::Occupe;
        }
        app.pomper_installation(&ctx);
        assert!(app.installation_rx.is_none(), "canal consommé");
        let p = app.panneau_projet.as_ref().expect("panneau intact");
        assert!(
            matches!(p.installation, panneau_projet::EtatInstallation::Echec(_)),
            "Echec — jamais « Installation… » figé (INV-2)"
        );
        assert!(
            p.erreur.as_deref().is_some_and(|m| m.contains("Réessayer")),
            "ligne typée (REQ-14) portant la relance : {:?}",
            p.erreur
        );
        assert_eq!(p.scroll, 0.0, "unité d'échec visible");
        assert_eq!(
            app.installation_courante.as_deref(),
            Some(cible.as_path()),
            "cible pinnée CONSERVÉE (relance via plan_reessayer)"
        );
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S1 / AD-33 (revue 2026-12-27) — consommation impossible au succès : réécriture mémoire
    /// bloquée par chmod 555 (idiome existant de la matrice REQ-01) entre `demarrer_installation`
    /// et le pompage → log + poursuite du switch (projet ouvert, catalogue vivant, AUCUNE ligne
    /// d'erreur depuis ce chemin — le panneau se referme par le switch, pas par un échec),
    /// mémoire toujours à l'intention. Permissions restaurées après le test.
    #[test]
    fn ad33_consommation_impossible_switch_poursuit() {
        use std::os::unix::fs::PermissionsExt;
        let ctx = egui::Context::default();
        let root = chemin_temp("install-ad33");
        let config = chemin_temp("install-ad33-config");
        let mut app = app_avec_panneau(&config);
        let archive = crate::bootstrap::tests::archive_factice_complet();
        let source: Box<dyn bootstrap::SourceAmont + Send + Sync> =
            Box::new(crate::bootstrap::tests::SourceFactice::neuf(archive));
        app.demarrer_installation(&ctx, root.clone(), false, Some(source));
        // Réécriture de la consommation rendue impossible entre demarrer et le pompage :
        // `enregistrer_de` écrit le fichier EXISTANT par `fs::write` — c'est le fichier lui-même
        // qu'on passe en 555 (idiome chmod 555 de la matrice REQ-01, côté fichier).
        let chemin = app.chemin_memoire_effectif();
        std::fs::set_permissions(&chemin, std::fs::Permissions::from_mode(0o555)).expect("chmod 555");
        for _ in 0..500 {
            app.pomper_installation(&ctx);
            if app.installation_rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::fs::set_permissions(&chemin, std::fs::Permissions::from_mode(0o755)).expect("chmod restore");
        assert!(app.installation_rx.is_none(), "résultat pompé");
        // AD-33 — jamais de faux rouge : le switch continue.
        assert!(app.projet_ouvert, "switch poursuivi (AD-33)");
        assert!(matches!(app.catalog, Catalog::Entries(_)), "catalogue illuminé par la pose");
        // L'état panneau survit au pop (idiome) : il porte NI ligne typée NI Occupe depuis ce
        // chemin — la consommation impossible ne fabrique jamais de faux échec (AD-33).
        let p = app.panneau_projet.as_ref().expect("état panneau (survit au pop)");
        assert!(p.erreur.is_none(), "aucune ligne typée depuis la consommation impossible (AD-33)");
        assert!(matches!(p.installation, panneau_projet::EtatInstallation::Repos), "bouton au repos");
        let memoire = memoire_projet::charger_de(&chemin).expect("fichier non supprimé");
        assert!(memoire.projet_nouveau, "intention non consommée (réécriture impossible) — log seul");
        assert_eq!(memoire.racine, root, "racine intacte");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// Fixture app minimale pour les tests E15 (panneau Bloquant au-dessus de pile + mémoire
    /// injectée — jamais la mémoire réelle de l'utilisateur).
    fn app_avec_panneau(config: &std::path::Path) -> BmaStudioApp {
        let liaison = ligaturer_racine(std::path::PathBuf::default());
        let (ping_tx, ping_rx) = std::sync::mpsc::channel();
        let arret = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut app = BmaStudioApp::new(liaison, ping_tx, ping_rx, arret, false);
        app.chemin_memoire_force = Some(config.join("bma-studio").join("projet.toml"));
        app.panneau_projet = Some(panneau_projet::EtatPanneauProjet::nouveau(panneau_projet::Mode::Bloquant, None));
        app.nav.pousser(rail::Couche::PanneauProjet);
        app
    }

    /// E15 S1 (AD-36) — prévol cas A : projet BMAD déjà présent → refus typé dans le panneau
    /// (idiome REQ-14), mémoire NON écrite, aucune installation lancée.
    #[test]
    fn prevol_cas_a_refus_tipe_sans_memoire_ni_reseau() {
        let ctx = egui::Context::default();
        let root = chemin_temp("prevol-cas-a");
        let config = chemin_temp("prevol-cas-a-config");
        std::fs::create_dir_all(root.join(".agents").join("skills")).expect("fixture projet BMAD");
        let mut app = app_avec_panneau(&config);
        app.prevol_creation(&ctx, root.clone());
        let p = app.panneau_projet.as_ref().expect("panneau intact");
        assert!(
            p.erreur.as_deref().is_some_and(|m| m.contains("déjà un projet BMAD")),
            "refus typé EmplacementOccupe : {:?}",
            p.erreur
        );
        assert!(p.confirmation.is_none(), "pas de fenêtre au cas A");
        assert!(app.installation_rx.is_none(), "aucune installation lancée");
        assert!(
            !app.chemin_memoire_effectif().exists(),
            "mémoire non écrite au cas A (ni réseau)"
        );
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S1 (AD-36 cas B) — dossier non vide sans projet : la fenêtre de confirmation s'ouvre,
    /// RIEN n'est écrit avant le OK (mémoire ni root), la copy porte la variante choisie.
    #[test]
    fn prevol_cas_b_confirmation_rien_ecrit_avant_ok() {
        let ctx = egui::Context::default();
        let root = chemin_temp("prevol-cas-b");
        let config = chemin_temp("prevol-cas-b-config");
        std::fs::write(root.join("notes.txt"), b"x").expect("contenu utilisateur");
        let mut app = app_avec_panneau(&config);
        app.prevol_creation(&ctx, root.clone());
        let p = app.panneau_projet.as_ref().expect("panneau intact");
        let confirmation = p.confirmation.as_ref().expect("fenêtre de confirmation ouverte (cas B)");
        assert!(confirmation.payloads.is_empty(), "variante 1 : rien à remplacer");
        assert_eq!(panneau_projet::texte_confirmation(&confirmation.payloads), panneau_projet::W_CONFIRMATION_V1);
        assert!(!app.chemin_memoire_effectif().exists(), "rien d'écrit avant le OK");
        assert!(app.installation_rx.is_none(), "aucune installation avant le OK");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S1 — installation RÉUSSIE avec source injectée (zéro réseau en test) : état Occupe
    /// posé, mémoire écrite `true` D'ABORD (REQ-17), puis au pompage : consommation relue du
    /// disque (`projet_nouveau = false`, `racine` intacte, fichier non supprimé — E15-REQ-09 /
    /// AD-33), switch complet (E15-REQ-04 : projet ouvert, catalogue VIVANT via la ligature
    /// existante — zéro code bmad-watch).
    #[test]
    fn installation_succes_memoire_consommee_et_switch() {
        let ctx = egui::Context::default();
        let root = chemin_temp("install-succes");
        let config = chemin_temp("install-succes-config");
        let mut app = app_avec_panneau(&config);

        let archive = crate::bootstrap::tests::archive_factice_complet();
        let source: Box<dyn bootstrap::SourceAmont + Send + Sync> =
            Box::new(crate::bootstrap::tests::SourceFactice::neuf(archive));
        app.demarrer_installation(&ctx, root.clone(), false, Some(source));

        // E15-REQ-03 — état Occupe posé immédiatement ; mémoire D'ABORD avec l'intention.
        let p = app.panneau_projet.as_ref().expect("panneau");
        assert!(matches!(p.installation, panneau_projet::EtatInstallation::Occupe), "état Occupe");
        let memoire = memoire_projet::charger_de(&app.chemin_memoire_effectif()).expect("mémoire écrite D'ABORD (REQ-17)");
        assert!(memoire.projet_nouveau, "intention posée avant installation");

        // Pompage jusqu'au retour du worker (source factice : instantanée).
        for _ in 0..500 {
            app.pomper_installation(&ctx);
            if app.installation_rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(app.installation_rx.is_none(), "le résultat du worker a été pompé");

        // E15-REQ-09 — mémoire RELUE DU DISQUE : intention consommée, racine intacte, fichier
        // NON supprimé (supprimer = sémantique Clôturer, REQ-23).
        let chemin = app.chemin_memoire_effectif();
        let memoire = memoire_projet::charger_de(&chemin).expect("fichier mémoire non supprimé (AD-33)");
        assert!(!memoire.projet_nouveau, "intention consommée (E15-REQ-09)");
        assert_eq!(memoire.racine, root, "racine intacte");

        // E15-REQ-04 — switch : projet ouvert, panneau refermé, catalogue VIVANT (scan direct du
        // root posé — le mécanisme watcher existant prend le relais, zéro code bmad-watch).
        assert!(app.projet_ouvert, "projet ouvert après succès");
        assert!(matches!(app.catalog, Catalog::Entries(_)), "catalogue illuminé par la pose");
        assert!(
            root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file(),
            "arbre posé sur disque (INV-3)"
        );
        assert!(!root.join(bootstrap::NOM_STAGING).exists(), "staging purgé");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S1→S2 — échec du worker (archive corrompue) : état [`panneau_projet::EtatInstallation::Echec`],
    /// ligne typée REQ-14 et « Réessayer » (E15-REQ-05), cible pinnée CONSERVÉE, mémoire
    /// conservée avec l'intention, aucune écriture dans les chemins finaux, `scroll = 0`.
    #[test]
    fn installation_echec_etat_echec_cible_pinnée() {
        let ctx = egui::Context::default();
        let root = chemin_temp("install-echec");
        let config = chemin_temp("install-echec-config");
        let mut app = app_avec_panneau(&config);

        let source: Box<dyn bootstrap::SourceAmont + Send + Sync> =
            Box::new(crate::bootstrap::tests::SourceFactice::neuf(b"pas-du-gzip".to_vec()));
        app.demarrer_installation(&ctx, root.clone(), false, Some(source));
        for _ in 0..500 {
            app.pomper_installation(&ctx);
            if app.installation_rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let p = app.panneau_projet.as_ref().expect("panneau intact (INV-2)");
        assert!(
            matches!(p.installation, panneau_projet::EtatInstallation::Echec(_)),
            "état Echec après échec (E15-REQ-05 — « Réessayer » peint par peindre_liste)"
        );
        assert!(
            p.erreur.as_deref().is_some_and(|m| m.contains("corrompue")),
            "ligne d'erreur typée : {:?}",
            p.erreur
        );
        assert_eq!(p.scroll, 0.0, "unité d'échec visible");
        assert_eq!(app.installation_courante.as_deref(), Some(root.as_path()), "cible pinnée CONSERVÉE (REQ-05b)");
        let memoire = memoire_projet::charger_de(&app.chemin_memoire_effectif()).expect("mémoire conservée");
        assert!(memoire.projet_nouveau, "intention conservée à l'échec (relance idempotente)");
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists(), "zéro écriture finale");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S2 (REQ-05b) — « Réessayer » après rétablissement du réseau : la relance rejoue le
    /// cycle COMPLET sur le root pinné avec les options mémorisées (compteurs partagés à travers
    /// les deux tentatives : `resoudre` + `telecharger` = 2 chacun — aucune reprise partielle)
    /// et réussit : arbre + verrou posés, mémoire consommée. Le routage geste lui-même est piné
    /// par la table `plan_reessayer` ; ici le cycle rejoué passe par la MÊME seam que le shell
    /// (`demarrer_installation`, options réécrites à chaque tentative).
    #[test]
    fn reessayer_apres_reseau_retabli_cycle_complet_puis_succes() {
        let ctx = egui::Context::default();
        let root = chemin_temp("reessayer-succes");
        let config = chemin_temp("reessayer-succes-config");
        let mut app = app_avec_panneau(&config);

        // Tentative 1 — réseau coupé sur le tarball (injection S2) ; état partagé pour compter
        // à travers la relance (wrapper Arc — seam tests de bootstrap).
        let archive = crate::bootstrap::tests::archive_factice_complet();
        let factice1 = crate::bootstrap::tests::SourceFactice::neuf(archive.clone());
        let etat_partage = factice1.etat();
        etat_partage.echecs_telechargement.store(1, std::sync::atomic::Ordering::Relaxed);
        let source1: Box<dyn bootstrap::SourceAmont + Send + Sync> = Box::new(factice1);
        // Consentement cas B (`remplacer_payloads = true`) mémorisé à cette tentative : la
        // relance DOIT le retrouver (AC E15-REQ-05b « mêmes root + options »).
        app.demarrer_installation(&ctx, root.clone(), true, Some(source1));
        for _ in 0..500 {
            app.pomper_installation(&ctx);
            if app.installation_rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let p = app.panneau_projet.as_ref().expect("panneau intact");
        assert!(matches!(p.installation, panneau_projet::EtatInstallation::Echec(_)), "échec réseau → Echec");
        assert_eq!(app.installation_courante.as_deref(), Some(root.as_path()), "cible pinnée");
        // Routage piné : le geste « Réessayer » cible bien ce root avec les options mémorisées.
        let plan = app
            .panneau_projet
            .as_ref()
            .and_then(|p| plan_reessayer(&p.installation, app.installation_courante.as_deref()));
        assert_eq!(plan.as_deref(), Some(root.as_path()), "plan_reessayer → root pinné");
        assert_eq!(
            app.installation_options,
            Some(bootstrap::OptionsInstallation { remplacer_payloads: true }),
            "options mémorisées (consentement cas B conservé pour la relance)"
        );

        // Tentative 2 — « Réessayer » (réseau rétabli) : MÊME seam que le routage update()
        // (options relues via `installation_options`, bloc piné par
        // `bloc_reessayer_lit_options_memorisees`), source partagée → compteurs à travers les
        // deux tentatives.
        let options_retry = app.installation_options.expect("options mémorisées après l'échec");
        let source2: Box<dyn bootstrap::SourceAmont + Send + Sync> = Box::new(
            crate::bootstrap::tests::SourceFactice::partagee(archive, std::sync::Arc::clone(&etat_partage)),
        );
        app.demarrer_installation(&ctx, root.clone(), options_retry.remplacer_payloads, Some(source2));
        for _ in 0..500 {
            app.pomper_installation(&ctx);
            if app.installation_rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // REQ-05b — cycle COMPLET rejoué : 2 résolutions + 2 téléchargements, zéro reprise.
        use std::sync::atomic::Ordering;
        assert_eq!(etat_partage.resolutions.load(Ordering::Relaxed), 2, "résolution rejouée (pas de reprise partielle)");
        assert_eq!(etat_partage.telechargements.load(Ordering::Relaxed), 2, "téléchargement rejoué intégralement");
        // Succès final : arbre + verrou + mémoire consommée (E15-REQ-09) + switch (REQ-04).
        assert!(app.projet_ouvert, "switch après succès de la relance");
        assert!(matches!(app.catalog, Catalog::Entries(_)), "catalogue illuminé");
        assert!(root.join(".agents").join("skills").join("bmad").join("SKILL.md").is_file(), "arbre posé (INV-3)");
        assert!(root.join("_bmad").join("bmad.lock.toml").is_file(), "verrou posé");
        let memoire = memoire_projet::charger_de(&app.chemin_memoire_effectif()).expect("mémoire relue du disque");
        assert!(!memoire.projet_nouveau, "intention consommée à la relance");
        assert_eq!(memoire.racine, root, "racine intacte");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S2 (REQ-06) — « Ouvrir ce dossier » sur projet existant : dossier chargé TEL QUEL et
    /// ZÉRO écriture dans le root (hors mémoire existante, format gelé). Le « zéro appel source »
    /// est STRUCTUREL (`valider_racine` ne câble jamais de source — pas de sonde à poser : une
    /// sonde jamais câblée ne pourrait jamais échouer) ; ce test pinne donc les gardes réelles :
    /// aucune installation déclenchée, aucune cible pinnée, root inchangé, mémoire correcte.
    /// Non-régression des suites REQ-18/19 (la table geste est pinée par
    /// `intention_du_geste_table_req16_17_18`).
    #[test]
    fn ouvrir_ce_dossier_zero_appel_source_zero_ecriture() {
        let ctx = egui::Context::default();
        let root = chemin_temp("req06-root");
        let config = chemin_temp("req06-config");
        std::fs::write(root.join("notes.txt"), b"contenu utilisateur").expect("projet existant");
        let mut app = app_avec_panneau(&config);

        // Geste « ouvrir » routé par la table pinée (chemin gelé du shell — REQ-18).
        let geste = panneau_projet::GestesPanneauProjet { ouvrir: Some(root.clone()), ..Default::default() };
        let (racine, nouveau_projet) = intention_du_geste(&geste).expect("geste ouvrir routé");
        app.valider_racine(&ctx, racine, nouveau_projet);

        assert!(app.installation_rx.is_none(), "ZÉRO installation déclenchée");
        assert!(app.installation_courante.is_none(), "aucune cible pinnée");
        // Root chargé tel quelle : rien de créé, rien de supprimé.
        assert!(root.join("notes.txt").is_file(), "dossier chargé tel quelle");
        assert!(!root.join(".agents").exists() && !root.join("_bmad").exists() && !root.join(bootstrap::NOM_STAGING).exists(), "ZÉRO écriture dans le root");
        // Mémoire : reprise sans intention (REQ-18), format gelé.
        let memoire = memoire_projet::charger_de(&app.chemin_memoire_effectif()).expect("mémoire écrite");
        assert!(!memoire.projet_nouveau, "« Ouvrir ce dossier » efface l'intention (REQ-18)");
        assert_eq!(memoire.racine, root, "racine mémorisée");
        assert!(app.projet_ouvert, "projet ouvert");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// E15 S2 (REQ-05b) — le routage « Réessayer » de `update()` DOIT relire les options
    /// mémorisées : une régression qui codait `false` en dur à ce site perdrait le consentement
    /// `remplacer_payloads = true` au retry (boucle `EmplacementOccupe` typée invisible pour la
    /// suite de tests). Idiome glue du dépôt (`include_str!` — cf. dashboard.rs) : le bloc geste
    /// `gestes.reessayer` → `plan_reessayer` → `self.installation_options` est piné.
    #[test]
    fn bloc_reessayer_lit_options_memorisees() {
        const MAIN: &str = include_str!("main.rs");
        assert!(MAIN.contains("if gestes.reessayer {"), "le geste reessayer est routé dans update()");
        assert!(
            MAIN.contains("plan_reessayer(&p.installation, self.installation_courante.as_deref())"),
            "routage piné par plan_reessayer (état Echec + cible pinnée)"
        );
        assert!(
            MAIN.contains("let options = self.installation_options.unwrap_or_default();"),
            "les options mémorisées sont RELUES au retry (jamais de false codé en dur)"
        );
        assert!(
            MAIN.contains("self.demarrer_installation(ctx, racine, options.remplacer_payloads, None);"),
            "la relance repart avec l'option mémorisée (consentement cas B conservé)"
        );
    }

    /// E15 S2 (REQ-07 / AD-34) — redémarrage après installation interrompue : mémoire valide
    /// (`racine`, `projet_nouveau = true`) + root SANS `.agents/skills/` (staging seul, ou
    /// `_bmad` sans skills, verrou absent toléré) → le boot charge la mémoire (D1) et lie le
    /// root : catalogue `RootErr` « Catalogue indisponible » — JAMAIS `Entries`. La garde
    /// E02-REQ-05 EXISTANTE fait tout (zéro code nouveau, AD-34) et relit le DISQUE (INV-3) :
    /// la variante à skills donne `Entries` (contrôle). `projet_nouveau` n'est jamais relu au
    /// boot (AD-33/34 — le boot ne lit que `racine`).
    #[test]
    fn boot_apres_installation_interrompue_rooterr_jamais_entries() {
        let config = chemin_temp("req07-config");
        let chemin = config.join("bma-studio").join("projet.toml");

        // Variante 1 — root avec staging seul (téléchargement tué en pleine vol).
        let root = chemin_temp("req07-staging-seul");
        std::fs::create_dir_all(root.join(bootstrap::NOM_STAGING)).expect("staging");
        std::fs::write(root.join(bootstrap::NOM_STAGING).join("archive.tar.gz"), b"x").expect("archive partielle");
        memoire_projet::enregistrer_de(&chemin, &root, true).expect("mémoire à l'intention");
        let memoire = memoire_projet::charger_valide_de(&chemin).expect("D1 : root existant = mémoire valide");
        assert!(memoire.projet_nouveau, "intention conservée sur disque");
        let liaison = ligaturer_racine(memoire.racine.clone());
        assert!(
            matches!(liaison.catalog, Catalog::RootErr(_)),
            "garde E02-REQ-05 : jamais Entries après installation interrompue"
        );

        // Variante 2 — `_bmad/` posé sans `.agents/` (commit tué en pleine vol), verrou absent.
        let root2 = chemin_temp("req07-bmad-sans-agents");
        std::fs::create_dir_all(root2.join("_bmad").join("scripts")).expect("_bmad");
        std::fs::write(root2.join("_bmad").join("scripts").join("roster.py"), b"x").expect("script");
        let liaison2 = ligaturer_racine(root2.clone());
        assert!(matches!(liaison2.catalog, Catalog::RootErr(_)), "verrou absent toléré, RootErr quand même");

        // Contrôle — skills présents : `Entries` (la garde relit le DISQUE, INV-3).
        let root3 = chemin_temp("req07-avec-skills");
        std::fs::create_dir_all(root3.join(".agents").join("skills")).expect("skills");
        let liaison3 = ligaturer_racine(root3.clone());
        assert!(matches!(liaison3.catalog, Catalog::Entries(_)), "arbre posé → catalogue vivant");

        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&root2).ok();
        std::fs::remove_dir_all(&root3).ok();
        std::fs::remove_dir_all(&config).ok();
    }

    /// Matrice gelée REQ-01 + revue step-04 (F-A) : écriture mémoire impossible → PANNEAU INTACT
    /// avec ligne d'erreur typée, aucun switch, mémoire non écrite. Chemin injecté : jamais la
    /// mémoire réelle de l'utilisateur.
    #[test]
    fn valider_racine_ecriture_memoire_refusee_panneau_intact() {
        use std::os::unix::fs::PermissionsExt;
        let ctx = egui::Context::default();
        let root = chemin_temp("root-valider");
        let config_ro = chemin_temp("config-ro-valider");
        std::fs::set_permissions(&config_ro, std::fs::Permissions::from_mode(0o555)).expect("chmod 555");
        let app_chemin = config_ro.join("bma-studio").join("projet.toml");

        let liaison = ligaturer_racine(root.clone());
        let (ping_tx, ping_rx) = std::sync::mpsc::channel();
        let arret = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut app = BmaStudioApp::new(liaison, ping_tx, ping_rx, arret, false);
        app.chemin_memoire_force = Some(app_chemin.clone());
        app.panneau_projet = Some(panneau_projet::EtatPanneauProjet::nouveau(panneau_projet::Mode::Bloquant, None));
        app.nav.pousser(rail::Couche::PanneauProjet);

        app.valider_racine(&ctx, root.clone(), true);

        std::fs::set_permissions(&config_ro, std::fs::Permissions::from_mode(0o755)).expect("chmod restore");
        let p = app.panneau_projet.as_ref().expect("panneau intact (REQ-01)");
        assert!(p.erreur.is_some(), "ligne d'erreur typée visible (matrice REQ-01)");
        assert_eq!(app.nav.couches.last(), Some(&rail::Couche::PanneauProjet), "panneau au-dessus de pile");
        assert!(!app_chemin.exists(), "mémoire non écrite");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&config_ro).ok();
    }

    /// Matrice gelée REQ-23 + revue step-04 (F-B) : effacement impossible → le message voyage
    /// dans le panneau Cloturer (jamais une promesse contrite par le disque).
    #[test]
    fn cloturer_effacer_impossible_message_voyable() {
        use std::os::unix::fs::PermissionsExt;
        let config_ro = chemin_temp("config-ro-effacer");
        let parent = config_ro.join("bma-studio");
        std::fs::create_dir_all(&parent).expect("sous-répertoire");
        let chemin = parent.join("projet.toml");
        std::fs::write(&chemin, "racine = /tmp/quoi-que-se-soit\n").expect("mémoire posée");
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).expect("chmod 555");

        let liaison = ligaturer_racine(std::path::PathBuf::default());
        let (ping_tx, ping_rx) = std::sync::mpsc::channel();
        let arret = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut app = BmaStudioApp::new(liaison, ping_tx, ping_rx, arret, true);
        app.chemin_memoire_force = Some(chemin.clone());

        app.cloturer_projet();

        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).expect("chmod restore");
        let p = app.panneau_projet.as_ref().expect("panneau Cloturer rouvert");
        assert!(
            p.erreur.as_deref().is_some_and(|m| m.contains("effacement impossible")),
            "message voyage dans le panneau : {:?}",
            p.erreur
        );
        std::fs::remove_dir_all(&config_ro).ok();
    }

    /// Bug 11 — garde SIGTERM : module dédié (placement organisationnel, revue quick QR-5).
    mod bug11_garde_sigterm {
        use super::*;

        /// Bug 11 — plumbing libc behavior : après `bloquer_sigterm()`, le bit SIGTERM est posé dans
        /// le masque du thread appelant (interrogé par un `pthread_sigmask` no-op qui rend l'ancien).
        #[test]
        fn bloquer_sigterm_pose_le_masque() {
        bloquer_sigterm();
        unsafe {
            let mut vieux: libc::sigset_t = std::mem::zeroed();
            let mut vide: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut vide);
            // SIG_BLOCK avec ensemble vide = no-op qui rend le masque courant.
            libc::pthread_sigmask(libc::SIG_BLOCK, &vide, &mut vieux);
            assert_eq!(
                libc::sigismember(&vieux, libc::SIGTERM),
                1,
                "SIGTERM dans le masque du thread appelant — le blocage process-wide vient du site \
                 d'appel en tête de main() avant tout spawn (pinné par le pinning ci-dessous)"
            );
            // Hermeticité (revue quick QR-4) : restauration du masque — `--test-threads=1`
            // réutilise le thread du harnais d'un test à l'autre.
            libc::pthread_sigmask(libc::SIG_SETMASK, &vieux, std::ptr::null_mut());
        }
    }

        /// Bug 11 — glue pinnée en texte source (idiome dépôt `include_str!` — cf. dashboard.rs) :
        /// le boot bloque + spawnne la garde AVANT `eframe::run_native` ; la garde sigwait puis pose
        /// le drapeau + repaint ; `update()` route `Quitter` + acquit borné + Close ; le contexte UI
        /// est rangé. Le guarantee côté moteur est behavioré par integration.rs
        /// (`shutdown_ecrire_session_end_avant_arret` — handle idle → `session_end{app_exit}`).
        #[test]
        fn pinning_sigterm_ritourne_vers_quitter_avec_acquit() {
        const MAIN: &str = include_str!("main.rs");
        let i_main = MAIN.find("fn main() -> eframe::Result").expect("main présent");
        let i_bloque = MAIN.find("bloquer_sigterm();").expect("blocage au boot");
        let i_garde = MAIN.find("demarrer_garde_sigterm();").expect("garde spawnée au boot");
        let i_native = MAIN.find("eframe::run_native(").expect("run_native");
        assert!(i_bloque > i_main && i_bloque < i_native, "blocage SIGTERM avant run_native");
        assert!(i_garde > i_main && i_garde < i_native, "garde SIGTERM avant run_native");
        assert!(MAIN.contains("libc::sigwait(&set, &mut sig)"), "sigwait dans la garde");
        assert!(MAIN.contains("SIGTERM_RECU.store(true"), "la garde pose le drapeau");
        // Revue quick QR-2 : pin SCOPÉ à la fenêtre de la garde — `ctx.request_repaint();` existe
        // aussi dans les pumps de réveil ; un assert global ne pourrait pas échouer sur une
        // régression du câblage garde→repaint.
        let i_garde_fn = MAIN.find("fn demarrer_garde_sigterm()").expect("garde présente");
        let fenetre_garde = &MAIN[i_garde_fn..i_garde_fn.saturating_add(1200)];
        assert!(
            fenetre_garde.contains("if let Some(ctx) = CTX_UI.get()") && fenetre_garde.contains("ctx.request_repaint();"),
            "la garde réveille update() (fenêtre gardien)"
        );
        assert!(
            MAIN.contains("let _ = CTX_UI.set(cc.egui_ctx.clone());"),
            "contexte UI rangé à la construction"
        );
        // Le routage vit en tête d'`update()` — fenêtre bornée pour ne pas matcher le module tests.
        let i_update = MAIN.find("fn update(&mut self, ctx: &egui::Context").expect("update présent");
        let fenetre = &MAIN[i_update..i_update.saturating_add(4000)];
        assert!(
            fenetre.contains("if SIGTERM_RECU.load(std::sync::atomic::Ordering::SeqCst) && !self.sigterm_traite"),
            "update lit le drapeau (one-shot)"
        );
        assert!(fenetre.contains("EngineCommand::Quitter"), "update route Quitter");
        assert!(
            fenetre.contains("recv_timeout(std::time::Duration::from_secs(3))"),
            "acquit borné 3 s (idiome ✕/Drop)"
        );
        assert!(fenetre.contains("egui::ViewportCommand::Close"), "Close viewport après acquit");
        }
    }
}

/// Bug 14 — tests de l'échange d'agent au roster/gare de la table ronde : le chat courant est
/// GARÉ avec son brouillon (mémoire temporaire), la cible gagée est restituée à l'identique.
#[cfg(test)]
mod tests_bug14 {
    use super::*;
    use std::collections::HashMap;

    /// Décision v2 (Gilles 2026-12-28) : un seul agent à la fois — choisir B ferme A (brouillon
    /// sauvegardé), B s'ouvre avec sa clé propre ; le retour à A préremplit le brouillon
    /// (consommé) ; même agent = CONTINUE E06 (rien d'émis, composeur intact).
    #[test]
    fn un_agent_a_la_fois_brouillon_sauvegarde_a_la_fermeture() {
        let (tx, rx) = std::sync::mpsc::channel();
        let racine = std::path::Path::new("/tmp/bug14-harnais-inexistant"); // skill absent → carte honnête, zéro disque
        let a = bmad_core::Membre { code: "agent-a".into(), name: "A".into(), title: "".into(), skill: "skill-a".into(), module: "mod-test".into(), module_installe: true };
        let b = bmad_core::Membre { code: "agent-b".into(), name: "B".into(), title: "".into(), skill: "skill-b".into(), module: "mod-test".into(), module_installe: true };
        let mut nav = rail::NavState::default();
        let mut brouillons: HashMap<String, String> = HashMap::new();
        let mut compteur_cles = 0;
        let mut chat: Option<chat::EtatChat> = None;

        // Première conversation : clé conventionnelle, commande émise.
        ouvrir_discussion_agent(&mut chat, &mut nav, "m", &tx, racine, &a, &mut brouillons, &mut compteur_cles);
        assert_eq!(chat.as_ref().unwrap().session_cle, chat::SESSION_CLE);
        assert!(matches!(
            rx.try_recv(),
            Ok(EngineCommand::OuvrirSession { session, .. }) if session == chat::SESSION_CLE
        ));

        // Commentaire non envoyé dans A.
        chat.as_mut().unwrap().segments = chat::segments_depuis_texte("mon brouillon A");

        // B demandé : A est FERMÉ (brouillon sauvegardé), B neuf avec clé unique.
        ouvrir_discussion_agent(&mut chat, &mut nav, "m", &tx, racine, &b, &mut brouillons, &mut compteur_cles);
        assert_eq!(chat.as_ref().unwrap().agent_code, "agent-b");
        assert_eq!(chat.as_ref().unwrap().session_cle, "principale-2", "clé propre — pas de croisement de ledger");
        assert_eq!(brouillons.get("agent-a").unwrap(), "mon brouillon A", "brouillon sauvegardé à la fermeture de A");
        assert!(matches!(
            rx.try_recv(),
            Ok(EngineCommand::OuvrirSession { session, .. }) if session == "principale-2"
        ));

        // Retour à A : conversation neuve pour A, brouillon préremplacé et CONSOMMÉ.
        ouvrir_discussion_agent(&mut chat, &mut nav, "m", &tx, racine, &a, &mut brouillons, &mut compteur_cles);
        assert_eq!(chat.as_ref().unwrap().agent_code, "agent-a");
        assert_eq!(chat.as_ref().unwrap().session_cle, "principale-3");
        assert_eq!(chat::texte_des_segments(&chat.as_ref().unwrap().segments), "mon brouillon A", "brouillon en place au retour");
        assert!(brouillons.is_empty(), "brouillon consommé — jamais reservi");
        assert!(matches!(
            rx.try_recv(),
            Ok(EngineCommand::OuvrirSession { session, .. }) if session == "principale-3"
        ));

        // Même agent : CONTINUE E06 — pas de recréation, composeur intact, aucune commande.
        ouvrir_discussion_agent(&mut chat, &mut nav, "m", &tx, racine, &a, &mut brouillons, &mut compteur_cles);
        assert_eq!(chat::texte_des_segments(&chat.as_ref().unwrap().segments), "mon brouillon A");
        assert!(rx.try_recv().is_err());
    }

    /// Helper pur : première clé = SESSION_CLE, puis dérivées uniques en ordre.
    #[test]
    fn cle_conversation_index_en_ordre() {
        assert_eq!(cle_conversation_index(0), chat::SESSION_CLE);
        assert_eq!(cle_conversation_index(1), "principale-2");
        assert_eq!(cle_conversation_index(5), "principale-6");
    }

    /// Composeur vide à la fermeture : aucun brouillon périmé laissé en mémoire.
    #[test]
    fn fermer_sans_commentaire_efface_le_brouillon_perime() {
        let mut brouillons: HashMap<String, String> = HashMap::new();
        brouillons.insert("agent-a".into(), "vieux".into());
        let vide = chat::EtatChat::nouveau("agent-a", "A", "", false, chat::SESSION_CLE);
        fermer_garder_brouillon(vide, &mut brouillons);
        assert!(brouillons.is_empty());
    }

    /// Revue quick ticket 14 — la reconstruction depuis le ledger (Relier/Reprendre) remplace la
    /// fenêtre ouverte comme le roster : la fermeture passe par la mémoire des brouillons.
    #[test]
    fn remplacer_fenetre_sauvegarde_le_brouillon() {
        let mut brouillons: HashMap<String, String> = HashMap::new();
        let mut chat = Some(chat::EtatChat::nouveau("agent-a", "A", "", false, chat::SESSION_CLE));
        chat.as_mut().unwrap().segments = chat::segments_depuis_texte("brouillon en place");
        remplacer_fenetre(&mut chat, &mut brouillons);
        assert!(chat.is_none(), "la fenêtre ouverte est retirée avant remplacement");
        assert_eq!(
            brouillons.get("agent-a").unwrap(),
            "brouillon en place",
            "composeur non envoyé sauvegardé à la fermeture"
        );
    }
}

/// Story 3.2 — suppression ciblée, reset vierge et gardes (matrice I/O du plan).
#[cfg(test)]
mod tests_nouvelle_conversation {
    use super::*;
    use std::collections::HashMap;

    fn dossier_temp(nom: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!("bmad-3-2-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("_bmad-output").join("chat")).unwrap();
        base
    }

    /// REQ-05/INV-4 — seul le `.jsonl` du `session_id` courant disparaît ; l'autre ledger et
    /// les fichiers générés survivent ; `None` et `NotFound` ne sont pas des erreurs.
    #[test]
    fn suppression_ciblee_seul_ledger_courant() {
        let racine = dossier_temp("suppression");
        let cible = chemin_ledger_conversation(&racine, "20261228-120000-ab12");
        let autre = chemin_ledger_conversation(&racine, "20261228-110000-cd34");
        let genere = racine.join("_bmad-output").join("note-generee.md");
        std::fs::write(&cible, "{\"session_start\"}\n").unwrap();
        std::fs::write(&autre, "autre\n").unwrap();
        std::fs::write(&genere, "fichier généré\n").unwrap();
        let dir_courant = racine.join("_bmad-output").join("chat").join("20261228-120000-ab12");
        let dir_autre = racine.join("_bmad-output").join("chat").join("20261228-110000-cd34");
        std::fs::create_dir_all(&dir_courant).unwrap();
        std::fs::create_dir_all(&dir_autre).unwrap();
        std::fs::write(dir_courant.join("a.png"), b"img").unwrap();
        std::fs::write(dir_autre.join("b.png"), b"img").unwrap();
        effacer_ledger_courant(&racine, Some("20261228-120000-ab12")).unwrap();
        assert!(!cible.exists(), "le seul ledger courant disparaît");
        assert!(!dir_courant.exists(), "le dossier d'images du courant disparaît ensemble");
        assert!(dir_autre.exists(), "le dossier d'images de l'autre session survit");
        assert!(autre.exists(), "l'autre conversation est intacte");
        assert!(genere.exists(), "les fichiers générés survivent (INV-4)");
        // Absent = repart vierge quand même (REQ-05) ; aucun envoi = rien à supprimer.
        effacer_ledger_courant(&racine, Some("20261228-120000-ab12")).unwrap();
        effacer_ledger_courant(&racine, None).unwrap();
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// REQ-05/08, INV-1/2 — Effacer confirmé : reset vierge canonique (salutation K0 par
    /// construction, tokens masqués, phase Repos), brouillon purgé, seule commande émise =
    /// `OuvrirSession` sur la nouvelle clé (aucune requête modèle).
    #[test]
    fn effacer_confirme_reset_vierge_et_une_seule_ouverture() {
        let racine = dossier_temp("reset");
        let ledger = chemin_ledger_conversation(&racine, "20261228-120000-ab12");
        std::fs::write(&ledger, "fil\n").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut brouillons: HashMap<String, String> = HashMap::new();
        brouillons.insert("agent-a".into(), "brouillon effacé".into());
        let mut compteur_cles = 1; // la première clé a déjà été émise.
        let mut chat = Some(chat::EtatChat::nouveau("agent-a", "A", "rôle", true, chat::SESSION_CLE));
        {
            let etat = chat.as_mut().unwrap();
            etat.bulles.push(chat::Bulle { moi: true, texte: "salut".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
            etat.session_id = Some("20261228-120000-ab12".into());
            etat.session_creee = true;
            etat.tokens_affiches = Some(42);
            etat.segments = chat::segments_depuis_texte("brouillon effacé");
            etat.confirmation_effacement = true;
        }
        assert_eq!(effacer_conversation_confirmee(&mut chat, &racine, &tx, "m", &mut brouillons, &mut compteur_cles).unwrap(), true);
        assert!(!ledger.exists(), "ledger supprimé");
        let etat = chat.as_ref().unwrap();
        assert_eq!(etat.session_cle, "principale-2", "nouvelle clé unique en ordre");
        assert!(etat.bulles.is_empty() && !etat.session_creee && etat.session_id.is_none(), "session vierge (REQ-08)");
        assert_eq!(etat.tokens_affiches, None, "aucun compteur de tokens (INV-2)");
        assert_eq!(etat.phase, chat::Phase::Repos, "aucune pulsation accent (INV-2)");
        assert!(chat::segments_vides(&etat.segments) && brouillons.is_empty(), "brouillon effacé et purgé (REQ-07)");
        assert_eq!(etat.honnetete(), chat::W_RIEN_ENVOYE, "ligne d'honnêteté pré-premier-message");
        assert!(matches!(
            rx.try_recv(),
            Ok(EngineCommand::OuvrirSession { session, reprise, .. }) if session == "principale-2" && reprise.is_none()
        ), "seul OuvrirSession émis (INV-1)");
        assert!(rx.try_recv().is_err(), "aucune autre commande moteur");
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// REQ-05 (erreur fs autre que `NotFound`) — un répertoire à la place du `.jsonl` fait
    /// échouer `remove_file` : bandeau refermé, fenêtre INCHANGÉE, aucune commande émise.
    #[test]
    fn effacer_erreur_fs_referme_sans_reset() {
        let racine = dossier_temp("erreur-fs");
        let chemin = chemin_ledger_conversation(&racine, "20261228-120000-ab12");
        std::fs::create_dir(&chemin).unwrap(); // remove_file sur un dossier = erreur non-NotFound.
        let (tx, rx) = std::sync::mpsc::channel();
        let mut brouillons: HashMap<String, String> = HashMap::new();
        let mut compteur_cles = 0;
        let mut chat = Some(chat::EtatChat::nouveau("agent-a", "A", "", true, chat::SESSION_CLE));
        {
            let etat = chat.as_mut().unwrap();
            etat.session_id = Some("20261228-120000-ab12".into());
            etat.confirmation_effacement = true;
        }
        assert!(effacer_conversation_confirmee(&mut chat, &racine, &tx, "m", &mut brouillons, &mut compteur_cles).is_err());
        let etat = chat.as_ref().unwrap();
        assert!(!etat.confirmation_effacement, "bandeau refermé");
        assert_eq!(etat.session_cle, chat::SESSION_CLE, "aucun reset");
        assert!(rx.try_recv().is_err(), "aucun OuvrirSession");
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// INV-5 — Effacer sans bandeau déployé : aucun fichier touché, aucune commande, état intact.
    #[test]
    fn effacer_sans_bandeau_est_ignore() {
        let racine = dossier_temp("garde");
        let ledger = chemin_ledger_conversation(&racine, "20261228-120000-ab12");
        std::fs::write(&ledger, "fil\n").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut brouillons: HashMap<String, String> = HashMap::new();
        let mut compteur_cles = 0;
        let mut chat = Some(chat::EtatChat::nouveau("agent-a", "A", "", true, chat::SESSION_CLE));
        chat.as_mut().unwrap().session_id = Some("20261228-120000-ab12".into());
        // confirmation_effacement reste false (défaut).
        assert_eq!(effacer_conversation_confirmee(&mut chat, &racine, &tx, "m", &mut brouillons, &mut compteur_cles).unwrap(), false);
        assert!(ledger.exists(), "rien supprimé sans bandeau");
        assert_eq!(chat.as_ref().unwrap().session_cle, chat::SESSION_CLE, "état intact");
        assert!(rx.try_recv().is_err(), "aucune commande émise");
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Dispatch testable : fil non vide en Repos → bandeau (brouillon intact) ; vierge →
    /// signal (brouillon préservé) ; tour en vol → rien ne change.
    #[test]
    fn traiter_nouvelle_conversation_applique_la_decision() {
        let mut etat = chat::EtatChat::nouveau("agent-a", "A", "", true, chat::SESSION_CLE);
        etat.segments = chat::segments_depuis_texte("brouillon");
        traiter_nouvelle_conversation(&mut etat);
        assert!(etat.signal_deja_vierge && !etat.confirmation_effacement, "vierge → signal");
        assert_eq!(chat::texte_des_segments(&etat.segments), "brouillon", "brouillon préservé sur fil vierge (REQ-06)");
        etat.bulles.push(chat::Bulle { moi: true, texte: "salut".into(), note: None, note_resume: false, images: Vec::new(), images_perdues: 0 });
        traiter_nouvelle_conversation(&mut etat);
        assert!(etat.confirmation_effacement && !etat.signal_deja_vierge, "fil non vide → bandeau");
        etat.phase = chat::Phase::Streaming;
        etat.confirmation_effacement = false;
        traiter_nouvelle_conversation(&mut etat);
        assert!(!etat.confirmation_effacement && !etat.signal_deja_vierge, "tour en vol → ignoré");
    }

    /// Échap : bandeau d'abord que si Chat est au dessus ET confirmation déployée.
    #[test]
    fn echap_referme_bandeau_predicat() {
        assert!(echap_referme_bandeau(true, true));
        assert!(!echap_referme_bandeau(true, false));
        assert!(!echap_referme_bandeau(false, true));
        assert!(!echap_referme_bandeau(false, false));
    }

    /// INV-4 — un `session_id` avec séparateur ou `..` ne sort jamais de `_bmad-output/chat/`.
    #[test]
    fn session_id_traversal_rejete() {
        let racine = dossier_temp("traversal");
        let victime = racine.join("victime.jsonl");
        std::fs::write(&victime, "ne pas toucher\n").unwrap();
        assert!(effacer_ledger_courant(&racine, Some("../victime")).is_err());
        assert!(effacer_ledger_courant(&racine, Some("a/b")).is_err());
        assert!(victime.exists(), "fichier hors du dossier chat intact");
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// REQ-04/06/10 — décision pure : tour en vol = ignoré, fil non vide = bandeau, vierge =
    /// signal (aucune suppression, aucun ledger créé au simple clic).
    #[test]
    fn decision_nouvelle_conversation_matricielle() {
        assert_eq!(decision_nouvelle_conversation(chat::Phase::Repos, true), ActionNouvelleConversation::OuvrirBandeau);
        assert_eq!(decision_nouvelle_conversation(chat::Phase::Repos, false), ActionNouvelleConversation::SignalerVierge);
        for phase in [chat::Phase::Attente, chat::Phase::Streaming, chat::Phase::ArretEnCours] {
            assert_eq!(decision_nouvelle_conversation(phase, true), ActionNouvelleConversation::Ignorer, "jamais de bandeau en vol");
            assert_eq!(decision_nouvelle_conversation(phase, false), ActionNouvelleConversation::Ignorer);
        }
    }
}
