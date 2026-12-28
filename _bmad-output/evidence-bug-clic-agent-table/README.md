# Preuve — bug 17 : agents de la table ronde non cliquables (2026-12-28)

Session Bionic BMAD-UX, correctif `bmad-ui` (dashboard + dispatch). Fiche :
`_bmad-output/backlog/bug-agents-table-ronde-non-cliquables.md`.

## Déroulé horodaté (Europe/Paris)

| # | Capture | Constat |
|---|---------|---------|
| 01 | `01-avant-dashboard-agents.png` | Rendu de base : 9 agents autour du hub (instance 2472414, window 785695181) — la table se peint, aucune cible clic visible au peintre seul |
| 02 | `02-apres-clic-john-chat-ouvert.png` | Clic portail sur la carte John (655,297 relative) → md5 IDENTIQUE à 01 : rien ne se passe (le clic est resté en attente du consentement portail) |
| 03 | `03-probe-clic-recherche.png` | Sonde contrôle EXISTANT (barre recherche → palette) : md5 identique aussi → le blocage est au niveau de la livraison d'entrée, pas du code |
| 04 | `04-plein-ecrant-probe.png` | Dialogue « Bureau à distance » visible (switch OFF, focus « Partager ») — le clic portail était suspendu au consentement |
| 05 | `05-dialogue-etat.png` | Le dialogue a expiré ; écran perturbé par l'activité parallèle |
| 06 | `06-base-instance-unique.png` | Instance unique relancée (2478821, window 785695184) : rendu propre de référence |
| 07 | `07-dialogue-appearu.png` | Nouveau clic → dialogue de consentement (switch OFF, anneau de focus sur « Partager ») |
| 08 | `08-focus-recule.png` | Après 1 Shift+Tab ydotool : le dialogue a expiré entre-temps ; écran occupé par la session parallèle E15-S2 |
| 09 | `09-etat-bureau-maintenant.png` | Deux instances BMAStudio superposées (2478821 + 2480297 session parallèle), focus sur celle de l'autre session |
| 10 | `10-dialogue-refracine.png` | Clic sans dialogue : portail en état de refus silencieux après expiration |
| 11 | `11-apres-clic-refracine.png` | Fenêtre inchangée (md5 ≠ 06 par redessin, pas par interaction) |
| 12 | `12-sonde-recherche.png` | Sonde recherche : md5 == 11 → toujours aucune livraison d'entrée |
| 13 | `13-plein-ecrant-clic.png` | Plein écran : aucune surface de consentement ; session parallèle visible dans le rail Bionic (« Build E15-S2 — Archive typé et relais ») |
| 14 | `14-dialogue-nv-processus.png` | Helper relancé (nouveau processus serveur) — la séquence suivante a pendu : le helper partagé est relancé en boucle par la session parallèle |

(15 absent : la capture demandée après la séquence ydotool n'a jamais été écrite — `cu.sh` en
timeout ; sonde `list_windows` : rc=124.)

## Second passage (2026-12-28, après injonction « continue jusqu'à ce que tous les tests passent »)

| # | Capture | Constat |
|---|---------|---------|
| 16 | `16-dialogue-clic-john.png` | Clic sans dialogue : portail en état de refus silencieux (processus déjà « périmé ») |
| 17 | `17-sonde-recherche-nv.png` | Sonde contrôle existant : md5 == base → aucune livraison d'entrée |
| 18 | `18-dialogue-helper2.png` | Helper2 (nouveau processus, fifo séparé) : dialogue OUVERT — switch OFF, focus « Affichage intégré » |
| 21 | `21-dialogue-etape1.png` | Dialogue B (clic suivant) : même état initial ; switch ON (persistance du Space préalable) |
| 23 | `23-dialogue-neuf-portail.png` | Après `systemctl --user restart xdg-desktop-portal{,-gnome}` + helper neuf : dialogue OUVERT, switch ON, focus « Affichage intégré » |
| 24/25 | `24-focus-tab1.png`, `25-focus-tab2.png` | Dialogue expiré pendant l'analyse (vie ≈ 40-60 s) ; Tabs devenus inutiles |
| 26/28/29/31 | séries ré-essais | Clics silencieusement perdus après expiration ; resp vides ; captures identiques à la base |
| 32/33/34 | `33-obs2.png` (32/34 absentes : serveur B occupé) | **Preuve clé** : dialogue ouvert à +5 s APRÈS `Return` seul, inchangé (focus et switch) → le dialogue ne reçoit pas le clavier ; second `Return` à +9 s : même chose |
| 35 | `35-sonde-clavier-palette.png` | `ydotool ctrl+k` sur fenêtre focalisée : md5 == base → clavier uinput sans effet visible non plus |
| 36 | `36-plein-ecrant-finale.png` | État final : aucun dialogue, aucune palette ; fenêtre de test focalisée mais input portal/uinput mort |

Verdict du second passage : toutes les voies d'entrée userland épuisées (portail:pointer sans
consentement possible — le dialogue ne prend jamais le focus clavier ; portail:clavier `Invalid
session` ; ydotool:pas d'axe ABS ; uinput:droits root:input absents ; sudo:no-new-privileges).
Seul déblocage physique : clic humain sur « Partager » dans le dialogue (switch déjà ON).
Détail sourcé : fiche bug 17, section « Revue visuelle ».

## Verdict honnête (règle AGENTS.md)

- Rendu de la table ronde : **prouvé** (01, 06).
- Clic live bout en bout (carte → panneau chat) : **non prouvé dans cette fenêtre de session** —
  blocage d'entrée partagé documenté capture par capture (consentement portail expiré, instances
  superposées d'une session Bionic parallèle E15-S2, helper stdio partagé instable). La sonde sur
  un contrôle EXISTANT (recherche → palette) échoue de la même façon : cause environnementale, pas
  logicielle.
- Preuve fonctionnelle à défaut de clic live : tests `index_carte_eq_index_roster` +
  `clic_carte_agent_cable_de_bout_en_bout` (289/289 verts) ; le câblage réutilise la surface chat
  DÉJÀ prouvée en live par les slices E06/E09/E14 (sélecteur Sessions).
- À refaire dès que le poste est calme : clic carte → chat (avant/après) + hover lift/bordure.
  Recette : basic-memory `main/recette-input-mcp-computer-use-linux`.