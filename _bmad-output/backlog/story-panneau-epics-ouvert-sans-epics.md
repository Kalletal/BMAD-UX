---
tracker_id: ""
id: 15
type: story
title: "Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours"
parent: ""
covers: []
okrs: []
invariants: ["INV-2"]
context:
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
after: []
refined: true
hitl: false
risk: low
---

# Le panneau épics s'ouvre et reste ouvert même sans épic ni projet en cours

## Description

Gilles, 2026-12-28 : « le panneau à droite, celui des épics, j'aimerais qu'il s'ouvre, même quand
il n'y a aucun épics ou projet en cours. » Vérification live (captures Sofia, 2026-12-28) : au
repos le dock affiche « ÉPICS · 0 » et le panneau s'ouvre bien au survol même vide (« Aucun épic
non terminé. ») — mais le clic sur la languette ne fait rien (sense hover uniquement) et, en état
vide, le panneau se referme dès que la souris quitte la languette (il ne reste pas ouvert sous la
souris dans le panneau, contrairement au cas non vide). Ce ticket unifie le comportement :
ouverture au survol OU au clic, maintien ouvert tant que la souris vit dans le panneau, vide ou
non vide.

## Requirements

- **REQ-01 — Ouverture au clic :** WHEN Gilles clique la languette « ÉPICS », THEN le dashboard shall ouvrir le panneau des épics, avec ou sans épic non terminé.
- **REQ-02 — Ouverture au survol :** WHEN la souris survole la languette « ÉPICS », THEN le dashboard shall ouvrir le panneau des épics (comportement existant, conservé).
- **REQ-03 — Maintien dans le panneau :** WHEN le panneau est ouvert et la souris y vit, THEN le dashboard shall le garder ouvert, avec ou sans épic non terminé.
- **REQ-04 — Fermeture à la sortie :** WHEN la souris quitte la languette et le panneau, THEN le dashboard shall refermer le panneau des épics (contrat v1, conservé).
- **REQ-05 — État vide honnête :** WHEN aucun épic non terminé n'existe, THEN le panneau ouvert shall afficher « Aucun épic non terminé. » (INV-2, rien d'inventé).
- **REQ-06 — Uniformité :** IF le store ne contient aucun épic ni projet en cours, THEN le panneau shall adopter le même comportement qu'avec des épics non terminés.

## Invariants & Boundaries

- Binding invariants: `INV-2` (jamais de faux vert — l'état vide est honnête, aucun état inventé).
- Must not change: contrat v1 (ouverture au survol, fermeture à la sortie de souris) ; contenu des cartes épics et leur clic vers la couche Sprint ; le compte « ÉPICS · N ».

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| [REQ-01] | Clic sur « ÉPICS · 0 » en état vide | Le panneau ouvert affiche « Aucun épic non terminé. » | Revue visuelle (capture) + test état |
| [REQ-02] | Souris sur la languette, état vide ou non | Panneau ouvert | Revue visuelle (capture) |
| [REQ-03] | Souris dans le panneau, état vide | Panneau reste ouvert | Revue visuelle (capture) |
| [REQ-04] | Souris hors languette et panneau | Panneau refermé | Revue visuelle (capture) |
| [REQ-05/06] | Store sans épic non terminé vs avec | Même comportement ; message vide honnête | `cargo test` + revue visuelle |

Verify: lancer l'app, cliquer « ÉPICS · 0 » → panneau ouvert avec « Aucun épic non terminé. » ;
amener la souris dans le panneau → il reste ouvert ; la sortir → il se referme. Captures
avant/après consignées (règle AGENTS.md).

## References

- design — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section Dashboard (dock épics `.epictab` / `.epicpanel`)
- design — _bmad-output/prototypes/bmad-studio/DESIGN.md, Shapes / Motion
- source — message Gilles 2026-12-28 (session Bionic BMAD-UX) ; captures Sofia `_bmad-output/.tmp-build/sofia-dock-*`

## Notes

- Decision: 2026-12-28 — mandat autonome Gilles (« ne me pose aucune question », choix les plus adaptés) : critères arrêtés ici sans revue supplémentaire ; clic = ouverture simple (pas de mode épinglé), fermeture à la sortie selon le contrat v1.
- Decision: 2026-12-28 — vérification live faite avant ticket (principe « si le comportement tient déjà, montrer la preuve et ne rien créer ») : le survol-ouvre-vide tient déjà ; les deux vrais trous (clic inerte, maintien asymétrique en état vide) motivent le ticket.
- Decision: 2026-12-28 — relecture des artefacts Sally après remarque de Gilles (`dashboard-native.html` lignes 113-126/339-361/713-724) : le clic sur la languette = état épinglé `.open` du mockup (`.dockwrap.open .epicpanel`, ouvert SANS survol ; clic suivant = dé-épingle ; clic carte épics = dé-épingle). La première version du fix (« clic amorce le maintien ») était un demi-mesure de son `.open` ; alignée.
- Decision: 2026-12-28 — zone hover/clic élargie invisible (languette peinte 30 px + 26 px vers l'intérieur, ±60 px verticalement, bornée au dashboard) : la bande de 30 px en bord de fenêtre n'était jamais atteinte par le pointeur réel de Gilles (« ni au clic ni au survol ») ; dessin inchangé.
- Decision: 2026-12-28 — correction géométrique d'après la remarque de Gilles sur `_bmad-output/prototypes/bmad-studio-native/mockups/captures/dock.png` (occurrence n° 2 de la règle `main/regle-mockups-desc-reference-tous-tickets` : ouvrir le comp, pas le déduire du HTML) : dock déplié ⇒ languette ÉPICS **attenante à gauche du panel** et **glissant en même temps que le dock** (unité unique). Le mockup HTML `dashboard-native.html` épingle la languette au bord de fenêtre avec le panel à sa droite — la spec de Gilles surcharge le HTML, tracé ici. Implémentation : décalage unique de l'unité `dock_slide_offset(w_panel, p, e) = (1−e)·w_panel·p` (caché = languette seule au bord ; au repos = panel [right−316, right] + languette à sa gauche), glisse .3 s cubic-bezier(.4,0,.2,1) (DESIGN.md `motion.slide`) ; fonction pure pinnée par test `dock_slide_offset_pins`.
- Decision: 2026-12-28 — hauteurs (Gilles, après coup géométrique) : « la hauteur de la languette ne correspond pas à la hauteur du dock ; il faut que la hauteur du dock actuel soit multipliée par 3 sans en modifier son comportement » ⇒ hauteur du panel du dock = 3× la hauteur actuelle (vide 62 → 186 px) ; la languette garde sa hauteur d'origine (base contenu ≈ 163 px) — « n'augmente pas la taille de la languette » (Gilles) : le ×3 et les +10 px visent le dock, pas la languette ; l'écart initial = la languette dépassait un dock trop petit ; colonne de caractères recentrée (ancrage équivalent à l'original) ; garde-fou plafond = hauteur utile du dashboard (la formule brute débordait l'écran à 3 cartes). Comportement (hover/clic/épingle/glisse) inchangé. Captures 10→11 `_bmad-output/evidence-backlog-15-dock/`. Précisions ultérieures du même jour : +10 px en haut et +10 px en bas du dock (« Rajoute 10 pixels en haut et en bas du dock ») ⇒ panel vide 206 px ; puis « n'augmente pas la taille de la languette » ⇒ languette remise à sa hauteur d'origine, recentrée verticalement face au panel. État final : captures 15→16 (10→14 décrivent les étapes intermédiaires, languette pleine hauteur rejetée).
- Open question: 2026-12-28 — le « table shifts −185px » à l'ouverture du dock (DESIGN.md v1, section « Epics dock ») n'est PAS implémenté : les artefacts natifs (`dock.png`, `dashboard-native.html`, EXPERIENCE.md natif « panel glisse, sortie → recentre ») montrent le dock en superposition sans déplacement de la table ; appliquer un shift −185 px modifierait la mise en page du dashboard sur l'autorité d'un document v1 que le comp natif surcharge — trou tracé ici pour Sally/Gilles, pas inventé en silence.