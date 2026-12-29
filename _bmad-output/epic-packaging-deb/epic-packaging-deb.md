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
refined: false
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

Aucun OKR déclaré à ce stade — à fixer au raffinement, après la passe Winston.

## Invariants

- **INV-1 — Repackaging automatisé :** un seul raccourci de build shall produire le `.deb` depuis le code source.
- **INV-2 — Jamais de faux vert :** IF le paquet ne passe pas la preuve d'installation, THEN le build shall échouer, jamais livrer un paquet « prêt » non vérifié.
- **INV-3 — Mise à jour sans casse :** l'installation d'un paquet plus récent shall préserver les données et les raccourcis de l'installation précédente.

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
- Open question: outillage de paquetage (`cargo-deb` vs script maison) et métadonnées
  AppStream pour la recherche GNOME — Winston tranche.
- Decision: 2026-12-29 — nom d'affichage GNOME : « BMAStudio » (titre de fenêtre existant) ; icône : l'orbe dégradé `deep → glow` du `logo-mark` des comps, générée en 48/256/512 (`packaging/icons/bmadstudio-*.png`, Sally).