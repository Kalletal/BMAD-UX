---
title: 'Pas de saisie clavier directe à « ＋ Nouvelle conversation »'
type: bugfix
ticket: '6'
created: '2026-12-28'
status: built
baseline_revision: '03db13d'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/rail.rs
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e08-s4-approbation/README.md
---

## Intent

**Traces:** finding F6 (revue visuelle E08 S4, 2026-12-23) ; AC BUG-01..04 du ticket.

**Problem:** « ＋ Nouvelle conversation » (panneau Sessions) est un widget egui click-only :
aucune entrée clavier directe — asymétrie avec le sélecteur roster (↑↓ + Entrée). L'utilisateur
clavier doit souris-cliquer pour ouvrir le picker d'agent.

**Approach:** le widget rejoint le cycle Tab existant (`NavState::ordre_stops`) sous UN NOUVEAU
stop `BoutonNouvelleConversation`, présent uniquement pendant que le corps du panneau Sessions
affiche le bouton (couche présente ET sélecteur inactif — même borne que le clic, idiom de
`set_approbation_attendue`) ; anneau accent 2 px (`FOCUS_RING_W`) sur focus ; activation
EXPlicite par `Entrée` sur focusé (même idiom que les boutons de décision — aucun raccourci
global). Le sélecteur roster (↑↓ + Entrée) n'est pas touché.

## Implementation Notes

- `rail.rs` : variante `Stop::BoutonNouvelleConversation` ; champ `NavState.sessions_nouvelle_active`
  + `set_nouvelle_active(bool)` (relâche le focus à la disparition, idiom décision) ; push du stop
  dans `ordre_stops` sous le champ ; `peindre_panneau_sessions` reçoit `focus: Option<Stop>` et
  peint l'anneau (idiome rail/chat : expand `FOCUS_RING_W`, Stroke 2 px accent) ; le call site
  passe `nav.focus`.
- `main.rs` : câblage par frame `set_nouvelle_active(couches contient SESSIONS && !selecteur)`
  (à côté de `set_approbation_attendue`) ; activation `Entrée` sur focus avant la consommation
  de `gestes.nouvelle_conversation` (mêmes bornes que le clic).
- Tests purs : stop absent/present selon le champ + relâchement du focus à la disparition.
- Hors périmètre : raccourcis globaux ; navigation ↑↓ interne au roster (inchangée, BUG-03).

## Plan Change Log

- 2026-12-28 — plan rédigé sous le mode pré-approbation du lot « tous les bugs du backlog »
  (mandat Gilles) ; aucune déviation à ce jour.
- 2026-12-28 — revue quick (session Bionic indépendante) : 4 findings ; 2 patch appliqués
  (garde composeur F7 seconde serrure + commentaire d'activation honnête ; doc de cycle
  `ordre_stops`), 1 reject en règle (bornes triple-encoded, harm futuriste), 1 attesté
  (suite 301/301, 0 warnings). Transport de la revue : `bionic_tool` absent du schéma de
  outils de CETTE session (vérifié : pas de MCP, pas de CLI, pas de chemin API) — session
  enfant créée via l'UI de l'app Bionic (Ctrl+N, même projet/répertoire, modèle par défaut) ;
  indépendance conforme à `regle-revue-code-sous-agents-bionic`, déviation de transport
  divulgâchée à Gilles.

## Review Triage Log

Lenses : quick (session Bionic indépendante « Revue de code : bug pas de saisie clavier »,
4 findings). Chaque claim vérifié contre le code avant verdict.

- F1 « préambule faux du commentaire d'activation + garde composeur absente » — verdict
  **low**, route **patch** (appliqué). Le mauvais outcome décrit (un seul `Entrée` activant
  l'anneau ET intercepté par le composeur) n'est pas atteignable aujourd'hui :
  `tab_cycle_anneau` (main.rs:273-278) relâche le composeur à chaque Tab, et le harnais
  `approcher_via_tab` (main.rs:3885-3893) pince que le `lock_focus(true)` du composeur ne le
  reprend JAMAIS pendant le cycle ; aucun événement de re-focus (ouverture/envoi) entre Tab et
  Entrée. MAIS la pile [Chat, Attente(SESSIONS)] est bel et bien atteignable (auto-ouverture en
  fin de tour main.rs:1770 ; `Entrée` rail avec Chat au-dessus) et le commentaire niait cet
  état ; et l'idiome invoqué (« mêmes boutons de décision ») a une seconde serrure
  (`decision_entree` → `None` si composeur focusé) que ce stop n'avait pas. Patch : commentaire
  honnête + `&& !composeur_engage` (seconde serrure F7, coût nul, aucun changement de rendu).
- F2 « doc de `ordre_stops` non mise à jour » — verdict **low**, route **patch** (appliqué).
  Le commentaire de contrat énumérait le cycle sans le stop inséré au milieu par ce diff ;
  correction directe, appliquée (doc de `ordre_stops`, rail.rs).
- F3 « borne triple-encoded sans prédicat partagé ni test » — verdict **low**, **reject en
  règle**. Le reviewer a lui-même vérifié l'équivalence comportementale actuelle des trois
  copies ; le harm nommé (désynchronisation future) n'est pas une rencontre d'usage courant,
  et le correctif (extraire un prédicat pur + test) va au-delà d'une correction directe —
  règle « reject low » du step-04.
- F4 « exigence de vérification du plan non attestée » — **réel** (processus), route
  **attesté**. `cargo test -p bmad-ui` = 301 passed / 0 failed ; `cargo build` = 0 warnings,
  sur l'arbre patché ; consigné dans le README de preuve et ici. (La revue en inspection seule
  ne pouvait pas l'attester — mandat « ni build ni tests ».)

Aucun finding `false` ni `maybe-false` ; aucun defer (rien de préexistant, rien d'all
maybe-false).

## Verification

- `cargo test -p bmad-ui` vert ; `cargo build` 0 warning.
- Preuve runtime (AGENTS.md, widget rendu) : app lancée ; panneau Sessions ouvert ; Tab jusqu'à
  l'anneau sur « ＋ Nouvelle conversation » (capture ANNEAU) ; `Entrée` → sélecteur roster ouvert
  (capture ACTIVATION) ; navigation ↑↓ du roster rejouée (capture, BUG-03). Captures dans
  `_bmad-output/evidence-bug6-clavier-nouvelle-conv/`.
- Revue quick par session Bionic indépendante (recette AGENTS.md), triage dans le log ci-dessus.
