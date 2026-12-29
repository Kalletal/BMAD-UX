# Preuve visuelle — changement de police (2026-12-29)

## Diagnostic
Pile par défaut egui/eframe 0.31 (aucun `set_fonts` dans l'app) : Proportional =
Ubuntu-Light → NotoEmoji → emoji-icon-font ; Monospace = Hack → Ubuntu-Light → …
Couverture mesurée par inspection des cmap (parseur `_bmad-output/.tmp-build/cmap.py`,
inventaire des littéraux `bmad-ui/src/**/*.rs` : 52 glyphes non-ASCII distincts) :

| Police | Manquants / 73 testés |
|---|---|
| Ubuntu-Light (actuelle) | 21 — dont ✕ U+2715, →, ⇒, ✓, ▶, ■, ▍, ↑, ↓ |
| Inter Regular | 9 — seulement ✕, ▍, ▾, ∈, ∩, ≡, ＋, ✔, ❌ |
| DejaVu Sans | 2 — ＋ (plein-largeur, commentaires seulement) et ❌ (non rendu) |
| Hack (monospace actuel) | 7 — dont ✕, ⟹ |

## Décision
**Inter Regular** (OFL, celle déclarée dans DESIGN.md) en principal, **DejaVu Sans** en
repli (couvre les 6 manquants réellement rendus d'Inter), **DejaVu Sans Mono** en repli
monospace après Hack. Polices embarquées (`include_bytes!` dans `installer_polices`,
`bmad-ui/src/main.rs`) — aucune dépendance au système. Les icônes dessinées au trait
(✕ d'en-tête, ＋, ✕ d'image au survol, `chat.rs`) sont conservées : style volontaire,
géométrie testée ; les glyphes ✕/▶/■/▍ utilisés en texte (`panneau_projet.rs`,
`main.rs`, `chat.rs`, `md_peinture.rs`) passent désormais par la police.

## Captures (helper stdio `/tmp/cu.sh`, fenêtre BMAStudio 1280×800)
- `01-dashboard-inter.png` — dashboard en Inter, « × » de l'en-tête rendu.
- `02-palette.png` — palette Ctrl+K.
- `03-chat.png` / `04-chat-amelia.png` — invitation d'agent.
- `05-chat-ouvert.png` — chat Amelia : ▶ rendu en glyphe (avant : tofu), ✕ d'en-tête.

## Vérification
`cargo build -p bmad-ui` vert ; `cargo test --workspace` vert (16 suites, 621 tests).