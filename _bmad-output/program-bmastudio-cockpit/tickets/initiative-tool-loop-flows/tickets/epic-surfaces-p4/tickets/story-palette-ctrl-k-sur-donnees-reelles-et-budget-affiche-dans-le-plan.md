---
title: 'Palette Ctrl+K sur données réelles et budget affiché dans le chat'
type: feature
ticket: '2'
created: '2026-12-24'
status: built
baseline_revision: 'ddf7809f66119015daf8a7980cee49dd498b8af2'
route: full
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-ui/src/rail.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/reglages.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/backlog/spike-chiffrage-budgets-contexte.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-reelle.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-sans-resultat.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/palette-copie.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/chat-markdown.png
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-tool-loop-flows/tickets/epic-surfaces-p4/ux-epic-surfaces-p4/mockups/captures/budget-depasse.png
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E10-REQ-03, E10-REQ-04 · INV-2, INV-3

**Problem:** La palette Ctrl+K reste un placeholder D2 et la barre de budget différée tant que `budget_calibre` n'était pas chiffré — or le spike AD-6 est clos (16 384 gravé, câblage reglages.rs → chat.rs en place) et le catalogue réel (skills + roster) est déjà scanné par les watchers.

**Approach:** `Couche::Palette` délègue sa peinture à un module dédié : fuzzy sur le snapshot watch courant (requalifié à chaque vN supérieur), groupes AGENTS puis SKILLS avec dédoublonnage, `Enter` copie `/{slug}` + pied « Copié … » puis fermeture ~1,1 s. Côté chat : barre 3 px entre en-tête et fil (dégradé `accent-deep → accent`, largeur `min(tok/budget, 1)`) avec la même caption « · X % du contexte » — un seul nombre honnête.

## Boundaries & Constraints

**Always:** INV-2 (état nommé, jamais de jauge sur du vide, compteur honnête au-delà) ; INV-3 (snapshot watch + roster scannés du disque, jamais de catalogue recopié) ; pile Esc E03 + `Ctrl+K` anti-doublon intacts ; géométrie chat E06 gelée ; caption hors barre de statut ; wordings figés mot pour mot ; aucun nouveau token.

**Never:** envoi automatique ou ouverture au `Enter` (copie = référence, pas de parseur slash) ; barre par ligne Sessions ; surface de latence (P6) ; 2e couleur au dépassement ; toucher `budget_calibre`/son câblage ; E10-REQ-05/06 hors périmètre.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-03 | Catalogue réel + vN | Ctrl+K ; skill installé pendant l'ouverture (vN >) | Liste fuzzy du snapshot watch, groupes AGENTS puis SKILLS, lignes 40 px, pastille accent-soft ; requalifiée à chaque vN supérieur | — |
| REQ-03 | Dédup + fuzzy | Skill = skill d'un agent ; « brainstrom » | Skill montré une fois sous Agents ; « brainstrom » → brainstorming, casse indifférente ; ordre préfixe → début de mot → subséquence, à égalité Agents avant Skills puis alpha | — |
| REQ-03 | Enter | Enter sur une ligne | `/{slug}` copié (agent → `code`, skill → son nom) ; pied « Copié : /{slug} — colle-le dans une conversation » ; fermeture ~1,1 s ; aucun envoi ni ouverture | — |
| REQ-03 | Query vide / sans résultat / catalogue vide | ouvert sans query ; query sans match ; scan vide | Catalogue complet (Agents puis Skills) / « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. » / « Rien sur le disque — le catalogue vient du projet ouvert. » | Jamais inventé ; RootErr → « Catalogue indisponible — … » (idiome barre de statut) |
| REQ-03 | Placeholder D2 | Palette ouverte | Ligne D2 disparue, liste réelle à sa place ; anti-doublon, `Esc` seul, focus libéré, tests E03 intacts | — |
| REQ-04 | Barre + un seul nombre | `budget_calibre` chiffré, compteur > 0 | Barre 3 px pleine largeur entre en-tête et fil (fond line-dark, dégradé légal, `min(tok/budget,1)`) ; même compteur que la caption (usage serveur à TourFini) | — |
| REQ-04 | Masquée | Budget absent OU compteur 0 | Barre masquée, caption « N tok » seule (gate AD-6) | Jamais de jauge sur du vide |
| REQ-04 | Dépassement | tok > budget | Barre pleine à 100 %, caption honnête (« 17 024 tok · 104 % du contexte »), aucune couleur nouvelle | Conséquence portée par la ligne typée moteur |
</frozen-after-approval>

## Code Map

- `bmad-ui/src/rail.rs` -- `Couche::Palette`, `NavState` (ouvrir_palette/pop_couche/ordre_stops, stop `ChampPalette`) ; placeholder D2 dans `dessiner_carte` (l.1560-1565) ; `dessiner_couches` délègue Chat/Reglages/Apercu à leurs modules, Palette tombe au gabarit compact `carte_geom` (440×190) ; idiomes : `peindre_selecteur` (lignes 40 px, avatar hue FNV-1a, accent-soft, ↑↓ borné PAR FRAME).
- `bmad-ui/src/chat.rs` -- `peindre_chat` : `corps_haut = rect.top() + entree_h` (fil juste dessous) ; `peindre_entete` (micro-caption à droite) ; `micro_caption(tok, budget)` gate AD-6 ; `tokens_affiches` corrigé par `usage.completion_tokens` à `TourFini` (l.401-409) = source unique ; `couleur_avatar` pub.
- `bmad-ui/src/main.rs` -- App : `catalog`/`catalog_version` (vN appliqués l.688-695), `racine_projet`, `nav` ; clavier Ctrl+K/Esc/Enter l.877-946 ; précédent `surrender_focus` (`tab_cycle_anneau`) ; `bmad_core::scanner_roster(&racine/.agents/skills)` (l.763).
- `bmad-ui/src/documents_view.rs` -- `geometrie_thumb`/`peindre_thumb` privées (l.634-660) = idiome scrollbar overlay 8 px ; `SB_SLOT` crate-level.
- `bmad-core` -- `scan_skills_dir` → `EntryScan{result: Result<Skill,ParseError>}` (name+description) ; `scanner_roster().membres` → `Membre{code,name,title,skill}` ; `hue_avatar`.
- `bmad-ui/src/reglages.rs` -- `budget_calibre: Option<usize>` OPTIONNEL déjà câblé (main.rs l.1020) : NE PAS TOUCHER.

## Tasks & Acceptance

**Execution:**
- [x] `bmad-ui/src/palette.rs` (nouveau) -- modèle pur : `EtatPalette` (query, selection, lignes, version_built, scroll, copie), `fuzzy` (tiers + transposition adjacente), `construire_lignes` (dédup, groupes, ordre), `slug_commande` ; tests purs dont « brainstrom ».
- [x] `bmad-ui/src/palette.rs` -- `peindre_palette` : carte radius 14, champ + focus ring ChampPalette, micro-labels AGENTS/SKILLS, lignes 40 px (agent = avatar hue + nom graisse + rôle ; skill = nom + description tronquée), sélection accent-soft + survol, scrollbar (rendre `geometrie_thumb`/`peindre_thumb` `pub(crate)`), états nommés, pied « Copié … » puis aide, tween fermeture 150 ms après ~1,1 s ; clavier actif : capture `Event::Text`/Backspace (anneau ChampPalette), ↑↓ borné PAR FRAME, Enter → `ctx.copy_text`.
- [x] `bmad-ui/src/rail.rs` -- branche Palette de `dessiner_couches` délègue à `palette::peindre_palette` (avec `nav` pour le pop) ; retirer le bras Palette de `dessiner_carte` ; `geom_couche` : gabarit dédié min(560,92vw)×min(480,72vh).
- [x] `bmad-ui/src/main.rs` -- champ `palette` ; rebuild à l'ouverture et à chaque vN supérieur avec la pile Palette (roster rescan live) ; relâcher tout widget egui focusé (`m.focused()` → `surrender_focus`) tant que Palette au-dessus ; `request_repaint` pendant copie/tween.
- [x] `bmad-ui/src/chat.rs` -- fonction pure `largeur_remplissage(tok, budget)` (clamp 1) + barre 3 px (piste LINE + mesh 4 sommets dégradé) conditionnée compteur > 0 ET budget Some(>0) ; `fil_rect.top()` décalé 3 px seulement si visible ; tests gate + clamp.
- [x] Tests existants intacts (pile Esc, anti-doublon, stops `ChampPalette` dernier, `micro_caption_gate_pourcentage`, F7).

**Acceptance Criteria:**
- E10-REQ-03: WHEN ouverte, THEN la palette fuzzy-search le snapshot watch courant et se requalifie à chaque vN strictement supérieur.
- E10-REQ-03: WHEN Enter valide, THEN `/{slug}` copié + pied « Copié … » + fermeture, sans envoi ni ouverture.
- E10-REQ-03: WHEN query vide / sans résultat / catalogue vide, THEN catalogue complet / wording figé « Rien ne correspond… » / « Rien sur le disque… » ; ligne D2 disparue.
- E10-REQ-04: WHEN budget chiffré et compteur > 0, THEN barre 3 px et caption partagent le MÊME compteur ; masquée sinon ; pleine à 100 % au dépassement, caption honnête, aucune couleur nouvelle.

## Implementation Notes

## Plan Change Log

## Review Triage Log

Revue thorough — 4 lentilles (blind-hunter, edge-case-hunter, verification-gap, intent-alignment), sessions Bionic indépendantes, diff `ddf7809..HEAD` (1 532 lignes). Verdicts rendus un par finding, vérification code à l'appui.

**Findings vérifiés réels (regroupés puis routés) :**

- **G1 — `high` → patch.** `copie`/`fermeture` jamais remis à `None` (grep : aucun `copie = None` dans palette.rs/main.rs) : après copie→fermeture, un Ctrl+K ultérieur retombe direct sur `PhaseApresCopie::Pop` — la palette se referme à chaque réouverture (ou affiche le vieux pied « Copié … » saisie+Enter désactivés si réouverture < 1,1 s). La palette est morte après la première copie. [blind-1, edge-A, VG-other ; confirmé par lecture]
- **G2 — `medium` → patch.** Câblage egui jamais exercé par un test : aucun test n'appelle `peindre_palette` ; les 4 sites `tests_couches` passés par ce diff passent `palette: None` ; retirer `copy_text`, l'armement `copie` ou le `pop_couche` laisse les 164 tests verts. Le repo a le précédent (harnais headless `tests_couches`/`tests_f7_premier_entree`) ; le comportement actuel n'est prouvé que par les captures manuelles. Juge : correctif trivial (tests calqués sur le harnais existant) → patch plutôt que bad_plan (le plan avait fixé la stratégie pure+visuelle ; un loopback revertirait du code vérifié). [VG1, VG2, IA1]
- **G3 — `medium` → patch.** Machine copie exécutée sans test d'`actif` : palette enterrée sous une couche ouverte au clavier dans la fenêtre 1,1 s → l'échéance pop la couche DU DESSUS (la mauvaise). [edge-B]
- **G4 — `medium` → patch.** Relâchement de focus sur `couches.contains(Palette)` au lieu du sommet : tant que Palette est enterrée sous un panneau, tout widget focusé de ce panneau relâche chaque frame (frappe impossible dedans) — le plan dit « tant que Palette au-dessus ». [edge-C + claim]
- **G5 — `medium` → patch.** Bras `Pop` : `return` avant `request_repaint`, alors que le backdrop de la frame est déjà peint SANS la palette (cloné avant pop) → frame éteinte périmée jusqu'à un événement tiers. [blind-2]
- **G6 — `low` → patch.** Deux `ui.interact` par ligne avec le même `Id` (survol puis clic) : redondant ; egui le tolère (build debug nettoyé pendant la revue visuelle) mais le consolider est direct. [blind-13, edge-D]
- **G7 — `low` → patch.** Commentaire `matcher` tiers 2 : « espaces tolérés » faux (la subséquence ne saute aucun espace) ; le garde `ch == q.chars().next()` est redondant mais inoffensif. [blind-7]
- **G8 — `low` → patch.** `hauteur_contenu` ajoute un `LIGNE_GAP` final que `positions_lignes` n'utilise jamais : overflow/scrollbar trop hauts de 4 px. [blind-15, edge-I]
- **G9 — `low` → patch.** Galley du query peinte sans clip : une query longue (paste) déborde du champ et de la carte. [edge-F]
- **G10 — `low` → patch.** Newline final manquant (`palette.rs`, plan md) : bruit de diff futur. [blind-10]

**Findings rejetés (verdict + réfutation) :**

- `false` — blind-4 « 06-copie sur build temporaire, constante pas prouvée restaurée » : le code livré porte `FERMETRE_APRES_COPIE_S = 1.1` et `machine_copie_fermeture` gèle les bornes 1,1 s/150 ms — toute dérive casse les tests.
- `false` — blind-11/IA3 « ACCENT_DEEP non aligné DESIGN.md / nouveau token » : valeur vérifiée identique (`#3D7FE8` = `0x3d7fe8`, DESIGN.md l.22) ; l'Approche gelée EXIGE le dégradé `accent-deep → accent` ; transposer un token existant n'en invente pas.
- `false` — blind-12 « mutation de pile pendant la peinture » : sûr par construction (pile clonée avant la boucle ; le traitement backdrop suit le même clone) ; aucun appelant nommé ne lit `nav.couches` de façon incohérente aujourd'hui.
- `false` — blind-8 « métadonnées ticket inachevées » : artefact de process en cours de build, aucun défaut de code nommé ; ce log + `lenses_ran` + statut sont remplis par le workflow.
- `false` — edge-E « dédup fait disparaître un skill si l'agent ne matche pas » : réfuté par les données — le filtre « installé » de `scanner_roster` exige le répertoire du skill, et TOUS les membres réels ont `code == skill` (vérifié sur chaque `roster.toml`) : toute query matchant le skill matche aussi l'agent par son code.
- `false` — edge-G « Err d'entrées silencieusement exclus » : idiome du repo — `statut_barre` porte honnêtement « N artefacts illisibles » en barre de statut ; les autres consommateurs du catalogue filtrent identiquement (main.rs:1591) ; la matrice ne définit que le RootErr pour la palette.
- `false` — IA2 « tween additif aux ~1,1 s » : le « ~ » gelé tolère le fondu ; les Design Notes du plan approuvé figent « tween 150 ms après ~1,1 s » ; bornes testées.
- `false` — IA4 « pastille accent-soft par ligne » : le Code Map de l'intent cite l'idiome E06 (avatar hue FNV-1a, accent-soft) comme référence à reprendre — lecture du diff cohérente avec le texte de l'intent.
- `false` — IA5 « repli D2 subsiste » : la ligne D2 peinte a disparu du chemin réel ; le texte restant est un repli inaccessible (le shell câble toujours `Some`).
- `false` — IA6 « tests E03 modifiés » : les 4 éditions n'ajoutent que le paramètre `None` ; sémantique intacte, suite E03 complète verte.
- `false` — IA7 « même compteur barre/caption non prouvé » : vérifié directement — les deux lisent le MÊME champ `etat.tokens_affiches` (chat.rs:812/820 vs 976), source structurelle unique.
- `low` rejeté — blind-3 « 03-copie.png identique à 00-boot.png » : vrai (même blob) sans préjudice — l'état après Enter EST la palette refermée, vue identique au boot ; aucune surprise pour l'utilisateur.
- `low` rejeté — blind-5 « double rebuild à l'ouverture » : rescan disk idempotent, ms-scale, aucun effet observable ; le rebuild immédiat est voulu (fraîcheur du premier frame).
- `low` rejeté — blind-6 « paramètre `focus` mort dans `dessiner_carte` » : cosmétique ; la suppression toucherait plusieurs call sites sans gain de comportement.
- `low` rejeté — blind-9 « captures orphelines » : prises de contexte subsidiaires ; les décisives sont consignées dans le log de revue visuelle.
- `low` (folded) — blind-14 « pas de test du branchage Entries/RootErr de `reconstruire_palette` » : colle de 6 lignes prouvée visuellement (captures 11/12 couvrent les DEUX états nommés) ; les vrais trous de non-couverture sont G1/G2, patchés avec tests de régression.

**Aucun `intent_gap` ni `bad_plan`** — pas de loopback. Diffus direct des 10 entrées G1→G10 au sous-agent d'implémentation step-03.

## Design Notes

- **Fuzzy** : tiers 0 préfixe / 1 début de mot / 2 subséquence, casse indifférente ; variante tolérante = transposition adjacente de la query ré-évaluée aux mêmes tiers (« brainstrom » → « brainstorm » = préfixe). Ordre : tier, groupe (Agents < Skills), alpha. Dédup par nom de skill insensible à la casse.
- **Saisie** : tant que Palette au-dessus, tout widget focusé relâche (`m.focused()` → `surrender_focus`, précédent `tab_cycle_anneau`) ; capture texte seulement anneau sur `ChampPalette`. Clic souris = sélection (validation = `Enter`, contrat) ; survol = sélection.
- **Copie** : `ctx.copy_text` (presse-papiers winit déjà dans l'arbre). `copie: Option<(String, Instant)>` ; pied « Copié … » remplace l'aide ; à ~1,1 s tween fermeture 150 ms puis `pop_couche`.
- **RootErr** : « Catalogue indisponible — … » (honnête) plutôt que « Rien sur le disque » qui prétendrait un scan vide.
- **Barre** : le repo aplatisse les dégradés, mais DESIGN.md réserve le dégradé aux progress fills — ici légal (mesh 4 sommets interpolé) ; repli aplati famille si la revue rejette. Piste LINE peinte seulement avec la barre.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: SUCCESS — nouveaux tests (fuzzy gelé, dédup, ordre, états, barre gate/clamp) + TOUS les tests existants intacts.
- `cargo build --workspace` -- expected: SUCCESS.

**Manual checks (revue visuelle AGENTS.md, obligatoire) :**
- App réelle : Ctrl+K catalogue réel groupé ; « brainstrom » ; dédup sous Agents ; Enter → `Ctrl+V` composeur vérifie `/{slug}` + pied « Copié … » + fermeture ; D2 absente ; Esc/anti-doublon intacts ; états sans résultat / catalogue vide (projet temporaire sans `.agents/skills`).
- Budget : caption + barre au même compteur que l'usage serveur à TourFini ; masquée sans `budget_calibre` (test négatif code ; config utilisateur NON touchée) ; pleine à 100 % couverte par test.
- Captures consignées dans ce plan.

**Log de revue visuelle 2026-12-24 16:30–16:34 (binaire `cargo run -p bmad-ui`, fenêtre BMAStudio, backend computer-use-linux/portal)** — preuves dans `preuves-visuelles/story-2-palette-budget/` de cet epic :
- `01b-ctrl-k.png` — palette ouverte sur le projet réel : catalogue complet groupé AGENTS (avatar hue + nom graisse + rôle) puis SKILLS, scrollbar, pied d'aide, D2 absente ; champ focus ring accent.
- `02-brainstrom.png` — exemple GELÉ : « brainstrom » → `bmad-brainstorming` sous SKILLS (transposition adjacente, tier préfixe) ; saisie capturée dans la palette (composeur intact).
- `05-sans-resultat.png` — état nommé « Rien ne correspond — essaie un autre nom. Le catalogue vient du projet ouvert. » mot pour mot.
- `06-copie.png` — Enter → pied « Copié : /bmad-founder-agent-advisor — colle-le dans une conversation » FAINT (capture prise avec délai de fermeture allongé à 8 s dans un build de revue TEMPORAIRE, constant regravé à 1.1 s avant livraison — la fermeture ~1,1 s + tween 150 ms avait déjà été observée sur le build nominal : `03-copie.png` montre la palette déjà refermée après Enter).
- `09b-paste.png` — `Ctrl+V` dans le composeur d'une conversation : `/bmad-founder-agent-advisor` collé, RIEN envoyé (contrat V4 : référence, pas d'envoi).
- `12-rien-sur-le-disque.png` — projet temporaire `/tmp/projet-vide` avec `.agents/skills/` vide : « Rien sur le disque — le catalogue vient du projet ouvert. » mot pour mot.
- `11-catalogue-vide.png` — même projet SANS `.agents/skills/` (RootErr) : « Catalogue indisponible — lecture impossible de … » (idiome barre de statut, jamais « Rien sur le disque »).
- `10-budget-zoom.png` — tour réel envoyé (`turn_done usage.completion=20`, ledger `_bmad-output/chat/`) : caption « 20 tok · 0 % du contexte » + barre 3 px sous l'en-tête au MÊME compteur (remplissage ~0,1 % = frange bleue minuscule visible au bord gauche du zoom) ; dépassement pleine à 100 % et masquage sans budget couverts par `barre_budget_gate_et_clamp` (config utilisateur NON touchée).
- Dédup sous Agents observée indirectement : le roster réel (8 membres) ne double aucun skill autonome dans `01b`/`06` ; la dédup elle-même est gardée par `dedup_skill_porte_par_agent` (test pur).
- Esc / anti-doublon / stops `ChampPalette` : inchangés — 160 tests `bmad-ui` verts (dont toute la suite E03 pile/focus).

**Log de re-vérification visuelle APRÈS PATCH de revue 2026-12-24 16:47–16:50 (arbre patché G1→G10, binaire `cargo run -p bmad-ui` sur le projet réel, backend computer-use-linux/portal)** — preuves `patchcheck-*` dans `preuves-visuelles/story-2-palette-budget/` de cet epic :
- `patchcheck-01-ctrl-k.png` — Ctrl+K sur l'arbre patché : catalogue réel groupé (AGENTS : avatar hue + nom graisse + rôle, sélection accent-soft ; scrollbar ; pied « Échap referme · clic hors panneau »), D2 absente.
- `patchcheck-02-fermeture-auto.png` — après Enter (copie) : palette fermée à l'échéance ~1,1 s + tween (la latence du portal > 1,1 s empêche de photographier le pied lui-même — wording figé gardé par `pied_copie_word_for_word` + capture `06-copie.png` ci-dessus) ; UI normale, backdrop retiré → le repaint après pop (G5) ne laisse aucune frame éteinte.
- `patchcheck-03-reouverture-vivante.png` — **Ctrl+K APRÈS copie→fermeture : la palette se rouvre VIVANTE** (query « bmad-build » persistée, filtrée SKILLS `bmad-build`/`bmad-build-auto`, sélection active) — correctif G1 vérifié de bout en bout ; avant patch cette frame retombait sur `PhaseApresCopie::Pop` et refermait instantanément.
- `patchcheck-04-esc.png` — `Esc` referme la palette vers l'UI normale (octets identiques à `patchcheck-02`) : pile E03 intacte sur l'arbre patché.
- Tests : `cargo test -p bmad-ui` → **166 passés** (164 + 2 tests headless de câblage G2 : Enter → `OutputCommand::CopyText("/bmad-build")` capturé, pop, réouverture vivante ; machine enterrée ne pop pas) ; `cargo build --workspace` SUCCESS ; aucune app/watcher laissé.
