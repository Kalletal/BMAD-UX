# Preuves visuelles — Story « Rail nu, invitation chez soi » (S1, epic flux-conversation-sans-sessions)

Vérification visuelle/fonctionnelle via MCP computer-use-linux (fenêtre BMAStudio,
window_id 785695329, capture fenêtre 1280×800), le 2026-12-28.

## Captures

| Fichier | Preuve | Critère |
|---|---|---|
| `01-boot.png` / `01-boot-rail-crop.png` | Rail = exactement 6 icônes (5 en haut + Réglages ancré bas), ni « Sessions » ni emplacement fantôme ; table 9/12, pill « + Inviter un agent · 9/12 » | REQ-01 |
| `02-popover-vide.png` | Clic pill → popover ouvert au-dessus de la table, microcopy honnête « Aucun candidat au siège pour l'instant — les agents du disque sont déjà à la table. », aucune ligne candidat (roster 9/9 assis) | REQ-03 POPOVER_EMPTY |
| `03-clic-hors-ferme.png` | Clic hors popover/panel → fermeture | REQ-03 |
| `04-toggle-ferme.png`, `06-probe-toggle.png` | Probes de la phase précédente (helper dupliqué — voir « anomalie ») | REQ-03 |
| `05-clic-tuile.png` | Clic tuile → fenêtre agent ouverte, ligne d'honnêteté « rien n'est envoyé avant ton premier message », sans « Sessions » | REQ-09 |
| `07-toggle-ouvert.png` (291 494 o) → `08-toggle-ferme.png` (281 969 o) → `09-toggle-reouvert.png` (291 494 o) | Test toggle propre, helper unique : re-clic pill ferme puis rouvre le popover (tailles de captures alternées, état vérifié visuellement) | REQ-03 |
| `10-final-ferme.png` (282 072 o) | État final propre : popover fermé | — |
| `11-demo-boot.png` | Démo #22 (binaire patché, run final) : dashboard au boot — rail 6 entrées, table 9/12, pill « + Inviter un agent · 9/12 », dots FAINT | REQ-01 / SEED_BOOT |
| `12-demo-popover-vide.png` | Démo #22 : clic pill → état vide honnête (roster réel 9/9 assis), corps compact | REQ-03 POPOVER_EMPTY |
| `13-demo-popover-candidat.png` | Démo #22 : module roster jetable installé en cours de run → clic pill → « Candidats au siège » + candidat « Demo Jetable S1 », corps = hauteur des lignes peintes (P8) | REQ-03 POPOVER_OPEN |
| `14-demo-assis.png` | Démo #22 : clic candidat → tuile ajoutée (« Demo Jetable S1 »), ellipse agrandie, hub « 0 travaillent · 10 à la table », pill « 10/12 », popover fermé | REQ-03 SEAT_AGENT |

## INV-1 (zéro token)

- `inv1-journal-moteur.log` (copie conservée du journal moteur de l'app — original éphémère
  dans `/tmp`, copie dans `_bmad-output/` selon la règle anti-prompts 2026-12-27) : uniquement
  des lignes `[bmad-watch]` (consolidation ledger), aucune requête modèle pendant tous les
  clics rail/popover.
- `_bmad-output/chat/` : aucun `.jsonl` créé après le lancement de l'app (dernère écriture
  13:39, lancement 20:30).

## INV-2

Dots des tuiles FAINT (captures 01/05), aucun accent pulsé — aucun handle moteur ne prouve
de session vivante.

## Anomalies résolvues / constatées

1. **Toggle « figé » pendant la phase de probes (captures 04/06)** : deux processus
   cu-helper fighting sur le fifo `/tmp/cu-in` → clics coalescés/perdus. Aidé propre
   (helper unique) : toggle parfait (07→08→09). Ce n'était pas un bug de code.
2. **Fenêtre chat « dockée à droite » + en-tête « Brouillon / Rôle »** observées pendant
   la phase de probes : artefact transitoire de capture (fenêtres superposées / capture
   périmée). Les captures propres (05, 07-10) et l'ancienne preuve
   `evidence-bug-clic-agent-table/02-apres-clic-john-chat-ouvert.png` montrent le rendu
   normal. Rien à corriger ; sans lien avec le présent diff.

## Démo live SEAT_AGENT — DEMO #22 (revue step-04, 2026-12-28)

Chemin d'assise exercé en live sur le binaire patché (règle AGENTS.md revue visuelle) :

- **Mécanique** : module jetable `.agents/skills/bmad-demo-jetable/roster.toml` (membre
  `demo-jetable-s1`, skill pointant son propre répertoire — filtre `installed` satisfait), installé
  en cours de run puis supprimé après la preuve ; sièges d'état session-seule → état projet restauré
  exactement. Gestes : pill + candidat uniquement (INV-1).
- **Finding P8 attrapé par la démo** (daté, localisé) : le corps du popover se peignait à la hauteur
  de la CAPACITÉ (`n_lignes × h_row`) au lieu du nombre de candidats peints — un seul candidat
  ouvrait un corps de N lignes vides (capture 13 pré-fix, invisible aux pins texte/purs). Correctif
  dashboard.rs : `(candidates.len().min(n_lignes) as f32) * h_row` + pin source
  `corps_popover_hauteur_des_candidats_non_de_la_capacite`. Run final : 316 passed.
- **Nuance rescan (préexistante E14, pas une régression S1)** : le roster dashboard se rescanne aux
  snapshots ARBRES (`_bmad-output`) et en fin de tour — pas au snapshot Catalog de `.agents/skills`
  seul (mêmes 4 sites de rescan au baseline e48b47f). La démo a donc exigé un événement
  `_bmad-output/` (écriture de transit `.tmp-build/`) pour rafraîchir le pool après installation du
  module. Tracé dans deferred-work.md (contexte rescan S2).
- **INV-1 démo** : `inv1-demo22-journal-moteur.log` (copie conservée du journal de l'app de la démo,
  règle anti-prompts 2026-12-27) : uniquement des lignes `[bmad-watch]` ; `_bmad-output/chat/` : aucun
  `.jsonl` créé après le lancement (dernière écriture 13:39, démo 21:04).
- **Helper** : une seule instance cu-helper laissée vivante après la démo (recette persistante
  AGENTS.md ; consentement pointer par processus serveur — éviter les deux helpers en course, cf.
  anomalie 1).

## Tests

- `cargo test -p bmad-ui` : 313 passed à l'audit matrice step-03 (les 310 de l'implémentation + 3
  ajoutés : `panneau_sessions_absent_du_code` REQ-02, `invopop_toggle_et_fermeture_cables`
  REQ-03 POPOVER_OPEN, `invitation_zero_emission_moteur` INV-1).
- Run final après patches revue P1–P7 + P8 (démo #22) : **316 passed, 0 failed**.
- `cargo build` : SUCCESS, 0 warning (run final inclus).
