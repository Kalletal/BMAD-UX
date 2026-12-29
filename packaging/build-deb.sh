#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"

VERSION="$(sed -n '/^\[package\]/,/^\[/p' "$ROOT/bmad-ui/Cargo.toml" | sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
if [ -z "$VERSION" ]; then
  echo "build-deb: impossible de lire la version depuis bmad-ui/Cargo.toml" >&2
  exit 1
fi

ARCH="$(dpkg --print-architecture)"

for size in 48 256 512; do
  if [ ! -f "$ROOT/packaging/icons/BMas_logo_${size}.png" ]; then
    echo "build-deb: icône source manquante : packaging/icons/BMas_logo_${size}.png" >&2
    exit 1
  fi
done

if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$ROOT/packaging/bmastudio.desktop"
else
  echo "build-deb: AVERTISSEMENT — desktop-file-validate absent, bmastudio.desktop non validé" >&2
fi
if command -v appstreamcli >/dev/null 2>&1; then
  appstreamcli validate --override=url-homepage-missing=info "$ROOT/packaging/bmastudio.metainfo.xml"
else
  echo "build-deb: AVERTISSEMENT — appstreamcli absent, bmastudio.metainfo.xml non validé" >&2
fi

cargo build --release --manifest-path "$ROOT/Cargo.toml" -p bmad-ui

STAGE="$(mktemp -d)"
chmod 0755 "$STAGE"  # mktemp -d crée 0700 : la racine du paquet doit rester lisible
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/metainfo" \
  "$STAGE/usr/share/icons/hicolor/48x48/apps" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps" \
  "$STAGE/usr/share/icons/hicolor/512x512/apps" \
  "$STAGE/DEBIAN"

install -m 0755 "$ROOT/target/release/bmad-ui" "$STAGE/usr/bin/bmad-ui"
install -m 0644 "$ROOT/packaging/bmastudio.desktop" "$STAGE/usr/share/applications/bmastudio.desktop"
install -m 0644 "$ROOT/packaging/bmastudio.metainfo.xml" "$STAGE/usr/share/metainfo/bmastudio.metainfo.xml"
install -m 0644 "$ROOT/packaging/icons/BMas_logo_48.png" "$STAGE/usr/share/icons/hicolor/48x48/apps/bmastudio.png"
install -m 0644 "$ROOT/packaging/icons/BMas_logo_256.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/bmastudio.png"
install -m 0644 "$ROOT/packaging/icons/BMas_logo_512.png" "$STAGE/usr/share/icons/hicolor/512x512/apps/bmastudio.png"

# Triggers : rafraîchissent les caches icônes/applications à l'installation
# (sinon le dock peut afficher une icône générique après dpkg -i).
cat > "$STAGE/DEBIAN/triggers" <<'TRIGGERS'
interest-noawait /usr/share/icons/hicolor
interest-noawait /usr/share/applications
TRIGGERS
chmod 0644 "$STAGE/DEBIAN/triggers"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: bmastudio
Version: $VERSION
Architecture: $ARCH
Maintainer: BMAStudio
Depends: libc6
Description: BMAStudio
 Cockpit natif BMAStudio.
EOF
chmod 0644 "$STAGE/DEBIAN/control"

mkdir -p "$ROOT/dist"
OUT="$ROOT/dist/bmastudio_${VERSION}_${ARCH}.deb"
rm -f "$ROOT"/dist/bmastudio_*.deb "$ROOT"/dist/bmadstudio_*.deb "$OUT.tmp"
if ! dpkg-deb --build --root-owner-group "$STAGE" "$OUT.tmp"; then
  rm -f "$OUT.tmp"
  exit 1
fi
mv -f "$OUT.tmp" "$OUT"
chmod 0644 "$OUT"

echo "Produit : $OUT"
