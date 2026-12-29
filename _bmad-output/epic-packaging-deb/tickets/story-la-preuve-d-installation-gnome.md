---
tracker_id: ""
id: 2
type: story
title: "La preuve d'installation GNOME"
parent: "epic-packaging-deb"
covers: ["REQ-05", "REQ-06", "REQ-07", "REQ-10"]
okrs: ["OKR-1"]
invariants: ["INV-2", "INV-3"]
context: ["_bmad-output/epic-packaging-deb/epic-packaging-deb.md", "_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md"]
after: [1]
refined: true
hitl: true
risk: high
---

# La preuve d'installation GNOME

## Description

Un humain installe le `.deb` produit par la story 1 sur un poste Ubuntu, le retrouve dans
la recherche de GNOME Shell, le lance depuis le dock, puis installe un paquet plus récent
par-dessus sans casse. Sans cette preuve, le paquet n'est pas « prêt » (INV-2).

## Requirements

- **REQ-05 — Recherche GNOME :** WHEN l'utilisateur tape « BMAStudio » dans la recherche de
  GNOME Shell, l'app shall apparaître avec son icône.
- **REQ-05 — Lancement :** WHEN l'utilisateur choisit « BMAStudio » dans la recherche, le
  lancement shall ouvrir l'app.
- **REQ-06 — Dock :** WHEN l'app est lancée, elle shall apparaître dans le dock.
- **REQ-06 — Épinglage :** l'épinglage (clic droit → « Épingler au Dock ») shall être possible
  par l'utilisateur ; le paquet ne modifie pas les favoris du poste.
- **REQ-07 — Mise à jour sans casse :** WHEN un `.deb` plus récent s'installe par-dessus
  l'ancien, l'installation shall réussir sans supprimer les données ni les raccourcis existants.
- **REQ-10 — Jamais de faux vert :** IF la preuve d'installation échoue, THEN le build
  de paquetage shall être marqué en échec et ne livrera pas de paquet « prêt ».

## Invariants & Boundaries

- Binding invariants: `INV-2` (jamais de faux vert), `INV-3` (mise à jour sans casse)
- Must not change: le paquet ne modifie pas les favoris du poste (épinglage = geste utilisateur) ;
  pas de signature GPG dans cette story.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-05 | Installation du `.deb`, recherche « BMAStudio » | Entrée avec icône, lancement ouvre l'app | Manuel (HITL) + capture |
| REQ-06 | Lancement puis épinglage depuis le dock | App visible dans le dock, épinglable | Manuel (HITL) + capture |
| REQ-07 | Installation d'un `.deb` plus récent par-dessus | Installation réussit, raccourcis et données présents, app lançable | Manuel (HITL) |
| REQ-10 | Preuve volontairement en échec (si le harness le permet) | Build marqué en échec, pas de paquet « prêt » | CLI / rapport |

Verify: sur un poste Ubuntu, le `.deb` s'installe, « BMAStudio » se retrouve dans la
recherche GNOME, l'app se lance et s'épingle au dock, et une version plus récente
s'installe par-dessus sans casse.

## References

- parent — `_bmad-output/epic-packaging-deb/epic-packaging-deb.md`, section Requirements
- architecture — `_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md` (recherche GNOME et dock)

## Notes

- HITL : installation, recherche GNOME, épinglage au dock et mise à jour par-dessus sont des
  gestes humains sur un poste réel, à consigner avec captures dans le plan de la story.