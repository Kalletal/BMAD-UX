---
tracker_id: ""
type: epic
title: "L'app s'installe comme une application Ubuntu"
parent: ""
covers: []
okrs: []
invariants: ["INV-1", "INV-2", "INV-3"]
sources: []
companions: []
after: []
refined: true
risk: high
---

# L'app s'installe comme une application Ubuntu

## Description

Un `.deb` Ubuntu est produit par une commande unique, depuis le code source. Installé sur
un poste, l'app est retrouvable via la recherche de GNOME Shell, lançable depuis le dock,
et épinglable dessus. Le repackaging est automatisé : chaque mise à jour de l'app produit
un nouveau paquet sans étape manuelle, et l'installation d'un paquet plus récent par-dessus
l'ancien ne casse rien.

## Outcome

Gilles (et tout utilisateur) installe BMAStudio comme n'importe quelle application Ubuntu :
recherche GNOME, dock, mises à jour par paquet — sans compiler, sans `target/debug/`.

## OKRs

- **OKR-1 — Repackaging sans étape manuelle :** chaque mise à jour de l'app est livrée
  via un `.deb` produit par la commande unique (cible : 100 % des mises à jour).

## Invariants

- **INV-1 — Repackaging automatisé :** un seul raccourci de build shall produire le `.deb` depuis le code source.
- **INV-2 — Jamais de faux vert :** IF le paquet ne passe pas la preuve d'installation, THEN le build shall échouer, jamais livrer un paquet « prêt » non vérifié.
- **INV-3 — Mise à jour sans casse :** l'installation d'un paquet plus récent shall préserver les données et les raccourcis de l'installation précédente.

## Requirements

- **REQ-01 (OKR-1) — Commande unique :** WHEN un seul raccourci de build est invoqué, le
  script de paquetage shall produire un `.deb` depuis le code source. (INV-1)
- **REQ-02 — Version automatique :** WHEN le script de paquetage s'exécute, il shall lire la
  version du paquet depuis `bmad-ui/Cargo.toml`. (INV-1)
- **REQ-03 — Contenu du paquet :** WHEN le `.deb` est construit, il shall contenir le binaire
  `bmad-ui` en `/usr/bin/bmad-ui` et `bmadstudio.desktop` avec `Name=BMAStudio`,
  `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`.
- **REQ-04 — Icônes hicolor :** WHEN le `.deb` est construit, il shall contenir les icônes
  `bmadstudio` en 48, 256 et 512 sous `/usr/share/icons/hicolor/`.
- **REQ-05 — Recherche GNOME :** WHEN l'app est installée, la recherche de GNOME Shell shall
  remonter « BMAStudio » avec son icône.
- **REQ-05 — Lancement :** WHEN l'utilisateur choisit « BMAStudio » dans la recherche, le
  lancement shall ouvrir l'app.
- **REQ-06 — Dock :** WHEN l'app est lancée depuis le dock, elle shall s'y afficher ; l'épinglage
  reste un geste utilisateur, le paquet ne modifie pas les favoris du poste.
- **REQ-07 — Mise à jour sans casse :** WHEN un `.deb` plus récent s'installe par-dessus
  l'ancien, l'installation shall préserver les données et les raccourcis existants. (INV-3)
- **REQ-08 — Dépendances runtime :** WHEN le `control` du paquet est écrit, il shall déclarer
  `Depends: libc6` et aucune autre dépendance.
- **REQ-09 — Métadonnées AppStream :** WHEN le `.deb` est construit, il shall contenir
  `bmadstudio.metainfo.xml` sous `/usr/share/metainfo/`.
- **REQ-10 — Jamais de faux vert :** IF la preuve d'installation échoue, THEN le build shall
  échouer et ne livrera pas de paquet « prêt ». (INV-2)

## Boundaries

- Hors périmètre : AppImage, Flatpak/Snap, autres distributions ; signature GPG du paquet
  (à trancher par Winston) ; publication sur un dépôt tiers.
- Aucun paquetage n'existe aujourd'hui : pas de `.desktop`, binaire `bmad-ui` 0.1.0 en
  `target/debug/` uniquement.

## Done when

Une commande produit un `.deb` ; installé sur un poste, l'app apparaît dans la recherche
GNOME Shell, se lance et s'épingle sur le dock ; un paquet plus récent s'installe par-dessus
sans casse.

## Notes

- Decision: 2026-12-29 — repackaging automatisé imposé (plusieurs repackagings prévus avec
  les mises à jour) : version automatique, une commande, mise à jour par-dessus sans casse.
- Decision: 2026-12-29 — outillage tranché par Winston (`tech-evaluation-packaging.md`) :
  script maison `packaging/build-deb.sh` + `dpkg-deb`, pas `cargo-deb` ; métadonnées
  AppStream incluses.
- Decision: 2026-12-29 — nom d'affichage GNOME : « BMAStudio » (titre de fenêtre existant,
  confirmé par Gilles) ; icône définitive : `BMas_logo_{48,256,512}.png` (Gemini, committée
  `c5ca95e`) dans `packaging/icons/`.
- Decision: 2026-12-29 — découpe en 2 stories : S1 « Le script produit le `.deb` », S2
  « La preuve d'installation GNOME ».