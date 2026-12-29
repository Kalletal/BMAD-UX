---
tracker_id: ""
id: 1
type: story
title: "Le script produit le .deb"
parent: "epic-packaging-deb"
covers: ["REQ-01", "REQ-02", "REQ-03", "REQ-04", "REQ-08", "REQ-09"]
okrs: ["OKR-1"]
invariants: ["INV-1"]
context: ["_bmad-output/epic-packaging-deb/epic-packaging-deb.md", "_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md", "bmad-ui/Cargo.toml", "packaging/icons/BMas_logo_256.png"]
after: []
refined: true
hitl: false
risk: high
---

# Le script produit le .deb

## Description

Une seule commande (`packaging/build-deb.sh`) construit le binaire release, stage le paquet
et produit un `.deb` BMAStudio prêt à installer. C'est le premier maillon de l'OKR-1 :
le repackaging devient une commande, pas une procédure.

## Requirements

- **REQ-01 (OKR-1) — Commande unique :** WHEN le script de paquetage est invoqué, il shall
  produire un `.deb` depuis le code source sans étape manuelle intermédiaire.
- **REQ-02 — Version automatique :** WHEN le script s'exécute, il shall lire la version du
  paquet depuis `bmad-ui/Cargo.toml`.
- **REQ-03 — Contenu du paquet :** WHEN le `.deb` est construit, il shall contenir le binaire
  release `bmad-ui` en `/usr/bin/bmad-ui` et `bmadstudio.desktop` avec `Name=BMAStudio`,
  `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`.
- **REQ-04 — Icônes hicolor :** WHEN le `.deb` est construit, il shall contenir les icônes
  `bmadstudio` en 48, 256 et 512 sous `/usr/share/icons/hicolor/`, copiées depuis
  `packaging/icons/BMas_logo_{48,256,512}.png`.
- **REQ-08 — Dépendances runtime :** WHEN le `control` du paquet est écrit, il shall déclarer
  `Depends: libc6` et aucune autre dépendance.
- **REQ-09 — Métadonnées AppStream :** WHEN le `.deb` est construit, il shall contenir
  `bmadstudio.metainfo.xml` sous `/usr/share/metainfo/`.
- **REQ-01 — Échec visible :** IF `dpkg-deb --build` échoue, THEN le script shall quitter
  avec un code non nul et ne pas présenter d'artefact comme produit.

## Invariants & Boundaries

- Binding invariants: `INV-1` (repackaging automatisé : un seul raccourci de build)
- Must not change: pas de dépendance d'outillage nouvelle (`cargo-deb` refusé) ; le paquet
  ne modifie pas les favoris du poste ; signature GPG hors périmètre.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-01 | `packaging/build-deb.sh` depuis la racine | Un `.deb` produit, code de sortie 0 | CLI |
| REQ-02 | Version `bmad-ui/Cargo.toml` modifiée puis restaurée | Version du paquet suit `Cargo.toml` | `dpkg-deb -f` |
| REQ-03 | `.deb` produit | `/usr/bin/bmad-ui`, `bmadstudio.desktop` avec `Name=BMAStudio` | `dpkg-deb --contents` + grep |
| REQ-04 | `.deb` produit | Icônes 48/256/512 sous hicolor | `dpkg-deb --contents` |
| REQ-08 | `control` extrait | `Depends: libc6` uniquement | `dpkg-deb -f` |
| REQ-09 | `.deb` produit | `bmadstudio.metainfo.xml` présent | `dpkg-deb --contents` |
| REQ-01 (échec) | Build cassé simulé | Code non nul, aucun artefact « prêt » | CLI |

Verify: une commande produit un `.deb` ; `dpkg-deb --contents` liste binaire, `.desktop`
et les trois icônes ; `dpkg-deb -f` montre la version de `Cargo.toml` et `Depends: libc6`.

## References

- parent — `_bmad-output/epic-packaging-deb/epic-packaging-deb.md`, section Requirements
- architecture — `_bmad-output/epic-packaging-deb/tech-evaluation-packaging.md` (script maison, layout du paquet)

## Notes

- Check beyond criteria (risque high) : `ldd` du binaire release ne montre que libc/libm/libgcc_s.