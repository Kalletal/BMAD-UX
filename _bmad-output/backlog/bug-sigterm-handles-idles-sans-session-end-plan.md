---
title: 'SIGTERM sur handles idles : aucune ligne session_end au ledger — la trace de clôture manque'
type: bugfix
ticket: '11'
created: '2026-12-28'
status: done
baseline_revision: 'd199e07e73828fe6c6ed73e63de8b4eb7afb25f1'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/main.rs
  - _bmad-output/evidence-e09-s3-demo-concurrence/README.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** INV-3 (ticket) ; l'AC du ticket est sa section « Ce qui trancherait » : lire le chemin shutdown — si SIGTERM/app_exit n'écrit pas `session_end` par conception, le contrat doit le nommer OU écrire la ligne (raison `app_exit`/`sigterm`) ; test discriminant shutdown avec handle idle ouvert.

**Problem:** Vérifié à l'investigation 2026-12-28 (l'état du backlog est périmé — plusieurs bugs « ouverts » sont déjà corrigés) : le chemin shutdown propre DU MOTEUR écrit bien `session_end{raison:"app_exit"}` par session ouverte — y compris les handles idles — sur `EngineCommand::Quitter` (`shutdown()`, lib.rs, test discriminant existant `shutdown_ecrire_session_end_avant_arret` integration.rs:1148). MAIS aucun gestionnaire SIGTERM n'existe côté app (vérifié : nil dans bmad-ui et bmad-engine) — SIGTERM tue le processus par défaut, `shutdown()` ne tourne jamais, aucune ligne `session_end` : l'observation F-DEMO-12 (démo concurrence E09 S3, handles A/B idles) se reproduit encore à HEAD. E12 S1 (`07c2fa8`) a borné l'arrêt des serveurs MCP (« discipline bug id 11 ») mais pas câblé le signal applicatif.

**Approach:** câbler SIGTERM → fermeture gracieuse côté bmad-ui (seule crate qui possède le processus et le canal moteur) : blocage process-wide de SIGTERM au boot (`pthread_sigmask`, libc déjà dépendance directe), thread gardien `sigwait` qui — au premier signal — lit les canaux moteur COURANTS (registre mis à jour par `ligaturer_racine`, point de création unique boot + switch), poste `EngineCommand::Quitter` (même idiom que le ✕/Drop : main.rs:975), attend l'acquit `fini` borné 3 s (même idiom), puis `process::exit(0)`. Le moteur écrit alors `session_end` par session ouverte avant son arrêt (garanti + testé côté engine). Zéro nouvelle dépendance (libc uniquement ; PAS de feature tokio `signal` — le gardien vit hors runtime). Le premier SIGTERM gagne ; les suivants restent pendants (masque persistant) — pas de double-shutdown.

**Hors périmètre (consigné) :** SIGINT/Ctrl+C (même famille, ticket muet) ; la raison ledger reste `app_exit` (c'est la vérité à la fermeture de l'app — idiom E12 S1, pas de raison distincte `sigterm` : le contrat n'en porte aucune).
</frozen-after-approval>

## Implementation Notes

Mode (b) — **approbation anticipée Gilles 2026-12-28** (lot « tous les bugs du backlog », 8 plans pré-approuvés ; checkpoint 1 sauté sur ce motif — halt seulement si Open Question). Origine du lot : ticket 9 vérifié DÉJÀ corrigé (E11 S1 `d4ab74a`, AD-21) ; tickets 12 et 17 vérifiés DÉJÀ corrigés (backlog 16 `2471138` ; `931fe63`) — ce plan est le premier correctif réel du lot révisé.

2026-12-28 — implémentation : garde SIGTERM dans `bmad-ui/src/main.rs` (blocage process-wide `pthread_sigmask` en tête de `main()` + thread gardien `sigwait` → drapeau `SIGTERM_RECU` + `request_repaint` via `CTX_UI` rangé à la construction ; `update()` en tête : one-shot `sigterm_traite` → `Quitter` + acquit borné 3 s (idiome ✕/Drop) → `ViewportCommand::Close`). Zéro nouvelle dépendance (libc déjà directe). Tests : `bloquer_sigterm_pose_le_masque` (behavior libc) + `pinning_sigterm_ritourne_vers_quitter_avec_acquit` (glue texte source) ; 299/299 verts, 0 warning.

Preuve runtime (reproduction du ticket) — app lancée sous `XDG_CONFIG_HOME` isolé (mémoire `projet.toml` + config QUOTÉE `modele = "sonde-e11"` chargée proprement — reconfirmation runtime du ticket 18 côté app), roster « Sonde de test » via `roster.toml` sonde ; flux UI computer-use (Sessions → « ＋ Nouvelle conversation » → Sonde → composeur → Entrée) ; ledger : `session_start` + `message{role:user, contenu exact « sonde E11 test SIGTERM ticket 11 »}` + `turn_error{serveur_eteint}` (port 9 fermé, timeout 2 s) → session IDLE ouverte → **SIGTERM** au processus → `session_end{raison:"app_exit"}` Écrit AVANT la sortie propre du processus. AVANT correctif (baseline) : SIGTERM = kill par défaut → AUCUNE ligne `session_end` (observation F-DEMO-12). Chemin de sortie sans session aussi vérifié (première instance : SIGTERM → sortie propre, pas de hang). Captures intermédiaires 01→12 au scratchpad de session (sonde, pas un artefact à conserver — le ledger est la preuve).

Précedent tri : le triage sweep 2026-12-26 avait deferé ce bug vers « famille E12 rétro AI-2 » (laissée ouverte hors périmètre à la clôture E12) ; la demande explicite de Gilles 2026-12-28 (« traites tous les bugs du backlog ») prime sur ce defer de clôture programme.

## Plan Change Log

2026-12-28 — déviation d'implémentation consignée (revue quick QR-1) : l'Approach frozen décrivait « registre des canaux moteur + `process::exit(0)` » dans la garde ; le shipped route par drapeau `SIGTERM_RECU` + `request_repaint` (contexte UI `CTX_UI`) + routage `Quitter`+acquit+Close dans `update()`. Raison : conflit de propriété du `Receiver` d'acquit — le registre ET le switch/Drop de l'app doivent le tenir (un seul propriétaire possible) ; le drapeau+repaint garde le routage dans l'app (même idiom que ✕/Drop) sans registre ni exit brutal. Fermeture bornée (acquit 3 s) ; Drop skippe son second wait si `sigterm_traite` (patch QR-3). Verification corrigée : tests shipped = `bloquer_sigterm_pose_le_masque` + `pinning_sigterm_ritourne_vers_quitter_avec_acquit` (module `bug11_garde_sigterm`) — pas de « router/registre ».

## Review Triage Log

2026-12-28 — quick, lens `quick` (reviewer = session Bionic indépendante `b574d9d6`, modèle par défaut de l'appareil, règle repo `regle-revue-code-sous-agents-bionic`). Diff : `_bmad-output/.tmp-build/e11-bug11-sigterm-review.diff` (16,2 ko ; baseline `d199e07` → worktree, plan inclus via `git add -N`). 6 findings : 6 patch, 0 defer, 0 false.

- QR-1 Verification périmée + déviation Approach non consignée — **medium → patch** : claim vérifié (l'Approach frozen décrivait registre+exit ; le shipped = drapeau+repaint+routage update ; Change Log vide au moment de la revue). Fix : entrée Change Log ci-dessus + wording Verification corrigé.
- QR-2 pin repaint non scopé — **low → patch** : claim vérifié (`ctx.request_repaint();` existe aussi dans les pumps de réveil — l'assert global ne pourrait pas échouer sur une régression garde→repaint). Fix : pin scopé à la fenêtre `fn demarrer_garde_sigterm()` (1200 caractères).
- QR-3 second wait enchaîné au Drop après timeout 3 s — **low → patch** : claim vérifié (borne ≈ 6 s sur la pathologie moteur bloqué, `session_end` jamais écrit dans ce cas-là de toute façon). Fix : Drop skippe send+wait si `sigterm_traite` ; chemin ✕/Drop inchangé.
- QR-4 message d'assert sur-claim + masque non restauré — **low → patch** : claim vérifié (`pthread_sigmask` est par-thread ; le test ne prouve que le masque du thread appelant). Fix : message reformulé (ce que le test prouve + renvoi au pinning du site d'appel) + restauration du masque (`SIG_SETMASK`).
- QR-5 placement des tests dans `tests_backlog16` — **low → patch** : claim vérifié. Fix : module dédié `bug11_garde_sigterm`.
- QR-6 newline final manquant au plan — **low → patch** : claim vérifié (diff `\ No newline at end of file`). Fix : newline ajouté (idiome bug 5 BH-F2).

Groupes : A (QR-1+QR-6) hygiène plan ; B (QR-2+QR-4+QR-5) qualité des tests bug 11 ; C (QR-3) code Drop. Chacun patch ; pas de HALT, pas de defer.

Revue visuelle AGENTS.md : exemption DITE EXPLICITEMENT — correctif sans surface rendue (chemin de signal) ; la preuve runtime passe par le ledger (Implementation Notes), pas par des captures de rendu.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: 0 failed, dont les nouveaux tests de la garde SIGTERM (`tests_backlog16::bug11_garde_sigterm::bloquer_sigterm_pose_le_masque` + `::pinning_sigterm_ritourne_vers_quitter_avec_acquit`) ; les tests existants (dont `ligaturer_racine_vide_etat_degenere_inerte`) toujours verts.
- `cargo test -p bmad-engine` -- expected: 0 failed (le moteur est INTACT — aucune modification de bmad-engine ; `shutdown_ecrire_session_end_avant_arret` prouve le guarantee côté engine).
- `cargo build -p bmad-ui 2>&1 | grep -c "^warning" || true` -- expected: `0`.

**Manual checks:**
- Preuve runtime (reproduction du ticket) : app lancée avec racine isolée, session ouverte (tour envoyé), SIGTERM sur le processus → relecture `_bmad-output/chat/*.jsonl` : ligne `session_end{raison:"app_exit"}` présente pour la session ; processus sorti proprement (exit 0). Capture de la sortie dans les notes.
- Revue visuelle AGENTS.md : non requise pour le correctif lui-même (aucune surface visuelle touchée — chemin de signal) ; la preuve runtime passe par le ledger, pas par des captures de rendu.
