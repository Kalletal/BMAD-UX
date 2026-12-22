---
title: 'Le cadre du composer chat suit le wrapping visuel du texte'
type: bugfix
ticket: '1'
created: '2026-12-22'
status: done
baseline_revision: 'ff064df393edce61dd802f7723f94828e3e6eefe'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/ux-epic-chat-natif/mockups/captures/chat-multiline.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/tickets/story-une-conversation-live-annulable-a-tout-moment.md
  - bmad-ui/src/chat.rs   # ajouté 2026-12-22 (trace backlog) : context déclaré par le ticket, absent du frontmatter du plan — alignement mécanique
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** aucun `covers`/`invariants`/`okrs` déclaré sur ce ticket bug ; ses AC BUG-01…BUG-08 font foi, contrat source E06-REQ-01 « Composer multi-ligne » (EXPERIENCE.md).

**Problem:** le cadre du composer (pill / `rounded.md`) est dimensionné par le compte des sauts de ligne explicites (`etat.composer.lines().count()`, `bmad-ui/src/chat.rs` ~L493) alors que l'editeur enveloppe aussi le texte à la largeur du champ : un bloc long sans `\n` reste dans un cadre haut une ligne et ses lignes enveloppees se peignent sous le cadre, en collision avec le hint « Échap referme · clic hors panneau » (capture Gilles 2026-12-22).

**Approach:** dimensionner le cadre et le rayon par le nombre de lignes « vues » (galley enveloppée à la largeur/même police que l'editeur), plafonné à six lignes comme le contrat, et au-delà clipper + faire défiler l'editeur en interne (idiome ScrollArea du fil) pour montrer la dernière ligne ; test de regression headless sur texte enveloppé sans saut de ligne.

</frozen-after-approval>

## Implementation Notes

Oneshot : correctif géométrique localisé à un fichier (`bmad-ui/src/chat.rs`), ~60 lignes hors tests, sans décision produit — le contrat UX (EXPERIENCE.md « Composer multi-ligne ») fixe déjà croissance, radius et plafond.

- Découverte au build : l'editeur egui s'enveloppe par défaut à `spacing.text_edit_width` (280 px), pas à la largeur du champ — d'où `.desired_width(largeur_enveloppe_composer(rect, p))` sur le TextEdit (sémantique textarea native) ; sans ça le cadre mesurait large et le texte s'enroulait plus étroit (déborde-dessous persistant).
- `largeur_enveloppe_composer` = source unique de la largeur de mesure (cadre, `desired_width`, test) — la dérive entre les trois réintroduirait le bug en silence (revue quick).
- Scroll du composer : `ScrollArea::vertical` dans le cadre clippe au-delà du plafond six lignes ; le « montre la dernière ligne » vient du `scroll_to_rect` du TextEdit egui sur saisie focusée (frappe/collage) — commentaire du code corrigé pour ne pas surenchérir (revue quick).
- Vérification visuelle (règle AGENTS.md) : injection souris indisponible dans la session (MCP `click` → « Invalid URL », `drag` expédié mais non livré ; `/dev/uinput` refusé, ydotool/xdotool/wtype absents — même contrainte déjà différée en E05/F6) ; clavier livré. États du composer amorcés par un harnais temporaire `BMA_PROBE_COMPOSER` (même chemin de rendu `peindre_chat`, retiré avant commit — `git diff` ne contient que `chat.rs`) ; captures 04/05/06 + README de preuve consignés. Limite dite explicitement : dernière ligne au-delà du plafond non prouvée en capture faute de pointeur.
- Exécution consignée : `cargo test -p bmad-ui` → 84 passed / 0 failed (dont `composer_suite_le_wrapping_visuel`) ; `cargo clippy -p bmad-ui --all-targets` → aucun warning nouveau (les warnings restants sont préexistants : `chat.rs:237`, rail, reglages, documents_view, main, bmad-core, bmad-engine).

## Plan Change Log

## Review Triage Log

Revue quick — lens `quick` (session Bionic indépendante 38f1fd2c, modèle par défaut de l'appareil), 2026-12-22. Verdicts : 0 high, 2 medium, 2 low, 0 false, 0 maybe-false.

- medium → patch (groupe « largeur dupliquée » + « test hors câblage », même cause) : la largeur de mesure existait en trois copies sans source unique — un désaccord aurait réintroduit le bug silencieusement, et le test ne couvrait pas le câblage. Corrigé par `largeur_enveloppe_composer` (source unique) utilisée par `peindre_chat`, le `desired_width` de l'editeur et le test.
- medium → patch : captures « après » présentes mais non consignées + capture sans rapport archivée. Corrigé : README de preuve complété (02/04/05/06 + 00-test documentés, limites dites), références par nom ici.
- low → patch : commentaire du ScrollArea surenchérissait (« déroule vers le curseur » présenté comme implémenté alors qu'il vient du TextEdit egui sur saisie focusée) — commentaire corrigé ; l'AC BUG-03 reste tenue par le chemin saisie focusée (la seule atteignable en usage réel).
- low → patch : `rayon_composer` recevait un compte non plafonné — clamp 1..6 ajouté au rayon (même plafond que la hauteur).
- defer : artefacts non suivis à la racine (`.tmp-review/`, `bmad-e06-s2-change.diff`) — préexistants au changement ; entrée ajoutée à `deferred-work.md`.
- low (process) → patch : exécution de la vérification non consignée — résultats réels ajoutés aux Implementation Notes ci-dessus.

## Verification

**Commands (exécutées le 2026-12-22) :**
- `cargo test -p bmad-ui` -- expected: suite verte dont le nouveau test de regression (texte enveloppé sans `\n` → hauteur cadre > hauteur 1 ligne ; Maj+Entrée inchangé). -- EXÉCUTÉ : 84 passed / 0 failed.
- `cargo clippy -p bmad-ui --all-targets` -- expected: aucun warning nouveau (le dépôt porte des warnings préexistants hors périmètre : `chat.rs:237`, rail, reglages, documents_view, main, bmad-core, bmad-engine). -- EXÉCUTÉ : mêmes warnings préexistants, aucun introduit par le correctif.

**Manual checks (if no CLI) :**
- `cargo run -p bmad-ui` + MCP computer-use-linux (règle AGENTS.md) : coller un long « aaaa… » sans saut → cadre englobe 2–3 lignes, radius `rounded.md`, aucun chevauchement du hint ; texte > 6 lignes → cadre plafonné, scroll interne vers la dernière ligne ; Maj+Entrée → croissance ligne à ligne comme en E06 S1. Captures avant/après archivées dans `_bmad-output/evidence-bug-composer-chat-cadre/` (après : `04-apres-wrap-2-3-lignes.png`, `05-apres-plafond-six-lignes.png`, `06-apres-maj-entree.png` ; avant : `01-composer-deborde-signale-gilles.png`). Injection souris indisponible dans la session (voir Implementation Notes) — états amorcés par harnais temporaire retiré avant commit ; limite « dernière ligne en capture » dite explicitement.