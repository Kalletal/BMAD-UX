# Tech evaluation — paquetage .deb Ubuntu (Winston, 2026-12-29)

## Faits vérifiés

- `cargo-deb` : absent du poste. `dpkg-deb` et `dpkg-buildpackage` : présents.
- `bmad-ui` 0.1.0, profile release `lto = true` ; `ldd target/debug/bmad-ui` ne montre
  que libc/libm/libgcc_s — le rendu GL (glow) charge ses bibliothèques dynamiquement.
- Aucun asset d'icône ni fichier `.desktop` dans le dépôt.

## Décision : script maison, pas `cargo-deb`

- **Binds:** epic-packaging-deb, INV-1 (repackaging automatisé).
- **Prevents:** une dépendance d'outillage (cargo plugin) à installer, mettre à jour et
  déboguer à chaque repackaging.
- **Rule:** un script unique (`packaging/build-deb.sh`) stage le binaire release, le
  `.desktop`, l'icône et `DEBIAN/control`, puis `dpkg-deb --build`. La version du paquet
  est lue depuis `bmad-ui/Cargo.toml`.
- **Why:** un seul binaire + un `.desktop` + une icône ne justifient pas un générateur ;
  le script est lisible, reproductible, et tourne avec ce qui est déjà installé.

## Layout du paquet

| Élément | Destination |
|---|---|
| Binaire `bmad-ui` | `/usr/bin/bmad-ui` |
| Fichier `.desktop` | `/usr/share/applications/bmadstudio.desktop` (`Name=BMAStudio`, `Exec=/usr/bin/bmad-ui`, `Icon=bmadstudio`, `Categories=Development;`) |
| Icône | `/usr/share/icons/hicolor/256x256/apps/bmadstudio.png` (+ 48/512 si Sally en fournit) |
| Métadonnées AppStream | `/usr/share/metainfo/bmadstudio.metainfo.xml` (recommandé : améliore la recherche GNOME ; le `.desktop` seul suffit à la recherche) |

## Recherche GNOME et dock

- Recherche GNOME Shell : le `.desktop` dans `/usr/share/applications` suffit ; l'icône
  et les métadonnées AppStream l'améliorent.
- Dock : l'app y apparaît au lancement ; l'épinglage est un geste utilisateur
  (clic droit → « Épingler au Dock »). Le paquet ne modifie pas les favoris du poste —
  c'est un réglage personnel, pas une propriété de l'app.

## Dépendances runtime

Aucune à déclarer au-delà de libc : le GL est chargé dynamiquement par glow. Le
`control` déclare `Depends: libc6` et rien de plus, à confirmer par la preuve
d'installation sur un poste propre.

## Différé

Signature GPG du paquet : non traitée dans cet epic (décision ultérieure, avant toute
publication sur un dépôt tiers). AppImage/Flatpak/Snap : hors périmètre.