---
title: 'Salutation du dashboard : le nom vient de l'utilisateur de la session Ubuntu, plus de constante « Gilles »'
type: feature
ticket: ''
created: '2026-12-28'
status: built
baseline_revision: 'ec7bff583f3bf0e819e83ed252178f8591ac96dc'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/prototypes/bmad-studio-native/mockups/dashboard-native.html
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-native-views/tickets/epic-accueil-dashboard/tickets/story-tableau-de-bord-accueil-au-comp-catalogue-flottant-chip-retire-plan.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Le tableau de bord peint « Bonjour, Gilles » (surface E14-REQ-01) avec « Gilles »
codé en dur — constante `UTILISATEUR` (`bmad-ui/src/dashboard.rs:48`), décision S1 tracée
« mono-utilisateur, aucune source de nom dans l'app ». Gilles a tranché le 2026-12-28 : le nom
doit être **récupéré de l'utilisateur connecté à la session Ubuntu**.

**Approach:** Supprimer la constante ; résoudre le nom de session une fois (cache) :
`getpwuid(uid réel du processus)` (nom /etc/passwd de l'utilisateur qui a lancé l'app) →
repli `$USER` → `$LOGNAME`. Mise en forme : première lettre en majuscule, suite verbatim
(« gilles » → « Gilles » — la voix du comp `dashboard-native.html:297` « Bonsoir, Gilles » et
la table Voix d'EXPERIENCE.md gardent leur casse). Si aucune source ne répond : salutation
honnête sans nom (« Bonjour » seul — jamais de nom inventé, idiome repo « jamais de faux »).

Signal de succès : lancé par l'utilisateur de la session, le dashboard peint
« Bonjour/Bonsoir, <nom de la session> » (ici « Gilles »), et plus aucune occurrence du nom
codé en dur dans le code.

Décisions tracées (Gilles 2026-12-28 — remplace la note Design du plan S1 « constante
mono-utilisateur ») : source = session OS ; majuscule initiale conservée (comp) ; repli =
salutation sans nom (état honnête).

</frozen-after-approval>

## Implementation Notes

- Route oneshot : ~60 lignes, un seul fichier (`bmad-ui/src/dashboard.rs`), aucun test ne
  pinnait la chaîne « Gilles » (vérifié : `UTILISATEUR` n'est consommé qu'en dashboard.rs:516).
- 2026-12-28 — implémenté : `UTILISATEUR` retirée ; `nom_utilisateur_session()`
  (`getpwuid(uid réel)` → `$USER` → `$LOGNAME`, cache `OnceLock`) + purs `titre_salutation` /
  `majuscule_initiale` ; `peindre` échantonne. Tests ajoutés : `titre_salutation_nom_de_session`,
  `majuscule_initiale_suite_verbatim`, `nom_utilisateur_session_sans_panique` — verts
  (`cargo test -p bmad-ui` 297/297 ; `cargo check --workspace` 0 warning).
- Décisions appliquées (frozen Intent) : majuscule initiale (voix du comp conservée :
  « gilles » → « Gilles ») ; repli salutation seule si aucune source de nom ne répond.
- Preuve visuelle AGENTS.md : `cargo run -p bmad-ui` lancé (fenêtre BMAStudio 1280×800),
  capture `_bmad-output/evidence-salutation-nom-session/capture-dashboard-salutation.png` —
  topbar peint « Bonjour, Gilles » (09:20 → « Bonjour »), géométrie topbar inchangée, reste du
  dashboard intact ; source OS confirmée séparément : `getent passwd 1000` → `gilles`. App fermée
  après capture (instance de cette session tuée ; l'instance préexistante d'une session antérieure
  est laissée intacte).
- Surprise : `cargo run` à la racine ambiguë (bins `bmad-ui` + `gate-capacite`) → `cargo run -p bmad-ui`.
- Artefacts non suivis par git (non code) : ce plan + la capture d'évidence ; le diff de revue
  couvre le seul changement de code (`bmad-ui/src/dashboard.rs`).

## Plan Change Log

## Review Triage Log

### 2026-12-28 — Review pass (quick, 1 lente Bionic indépendante `285a1d54`)
- verdicts: 5 findings — high 0, medium 0, low 4, false 1, maybe-false 0 ; patches appliqués (2 groupes), rejects 2.
- findings:
  - `[low]` `[patch]` F1/F2 `resoudre_nom_session` : commentaire SAFETY faux (« `pw_name` garanti non NULL » — POSIX ne le garantit pas) + UB latente si `pw_name` NULL ; contrainte thread-safety de `getpwuid` (stockage statique, sûr seulement via l'appel unique `OnceLock`) non tracée. Fix = garde NULL explicite sur `(*pw).pw_name` (dégradation honnête vers `$USER`/`$LOGNAME`, miroir du style `localtime_r`) + commentaires SAFETY/CONTRAINTE corrigés.
  - `[low]` `[patch]` F3 `titre_salutation` : un nom blanc seul (`" "`) passait le filtre `is_empty` et peignait « Bonjour,  » — ni forme nommée ni salutation seule du contrat figé. Fix = filtre sur `trim().is_empty()` + assert de test (« blanc seul → état honnête »).
  - `[low]` `[reject]` F4 clone `String` par frame malgré le cache : coût négligeable face aux allocations inhérentes d'egui par frame ; le cache remplit son rôle (requêtes NSS) ; restructurer en titre pré-formaté ajouterait de la complexité au-delà d'une correction simple (règle reject low).
  - `[false]` `[reject]` F5 « chaîne de résolution sans test observationnel » : le contrat du repo tranche déjà — règle AGENTS.md : la revue visuelle EST la vérification contractuelle du rendu (precedent S1, finding I2 rejeté) ; les helpers purs pincent la sémantique en dessous ; la dégradation silencieuse en salutation sans nom est le contrat honnête voulu par l'Intent figé, pas un trou.
- KEEP : purge de `UTILISATEUR` sans consommateur restant ; ordre `getpwuid → $USER → $LOGNAME` conforme à l'Intent ; majuscule initiale alignée sur la voix du comp (`dashboard-native.html:297`) ; preuve visuelle AGENTS.md effectuée et référencée (`_bmad-output/evidence-salutation-nom-session/`).

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: SUCCESS, dont les nouveaux tests `titre_salutation_*` / `majuscule_initiale_*` et la non-régression `salutation_bornes`
- `cargo check --workspace` -- expected: SUCCESS, 0 warning (aucunecrate cassée par le retrait de `UTILISATEUR`)

**Manual checks (if no CLI):**
- Revue visuelle AGENTS.md (obligatoire — surface peinte) : lancer l'app (`cargo run`), capture
  de la fenêtre dashboard via computer-use-linux (recette E12 S3) — la salutation affiche le nom
  de la session (« Bonjour, Gilles » ou « Bonsoir, Gilles » selon l'heure), géométrie/topbar
  inchangées ; capture référencée dans les notes ci-dessous.