#!/usr/bin/env bash
# Preuve d'installation GNOME (epic-packaging-deb, story 2) — à exécuter par
# l'humain dans son propre terminal : l'installation exige sudo, et la
# recherche GNOME / le dock / l'épinglage sont des gestes humains.
# Jamais de faux vert (REQ-10 / INV-2) : toute assertion en échec quitte
# avec un code non nul et aucun rapport de preuve n'est écrit.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"
ARCH="$(dpkg --print-architecture 2>/dev/null || true)"
[ -n "$ARCH" ] || { echo "verify-install: ÉCHEC — architecture introuvable (dpkg --print-architecture)" >&2; exit 1; }
[ $# -le 1 ] || { echo "verify-install: ÉCHEC — un seul argument accepté (le .deb de base)" >&2; exit 1; }
DEB="${1:-$ROOT/dist/bmastudio_0.1.0_${ARCH}.deb}"
UPGRADE_VERSION="0.1.1"
CARGO_TOML="$ROOT/bmad-ui/Cargo.toml"
CARGO_LOCK="$ROOT/Cargo.lock"
DATA_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/bma-studio"
REPORT_DIR="$ROOT/_bmad-output/evidence-packaging-deb"
REPORT="$REPORT_DIR/proof-report.md"
WORK="$(mktemp -d)"
CARGO_BACKUP="$WORK/Cargo.toml.bak"
LOCK_BACKUP="$WORK/Cargo.lock.bak"
RESTORED=1

fail() {
  echo "verify-install: ÉCHEC — $*" >&2
  exit 1
}

pass() { echo "verify-install: OK — $*"; }

cleanup() {
  local rc=$?
  if [ "$RESTORED" -eq 0 ] && [ -f "$CARGO_BACKUP" ]; then
    cp -f "$CARGO_BACKUP" "$CARGO_TOML"
    [ -f "$LOCK_BACKUP" ] && cp -f "$LOCK_BACKUP" "$CARGO_LOCK"
    echo "verify-install: Cargo.toml/Cargo.lock restaurés (version initiale)" >&2
  fi
  rm -f "$WORK/report.tmp"
  rm -rf "$WORK"
  if [ "$rc" -ne 0 ]; then
    # Jamais de faux vert : un rapport d'une preuve précédente ne doit pas
    # survivre à un échec de la preuve en cours.
    rm -f "$REPORT"
    echo "verify-install: échec — aucun rapport de preuve écrit ; le paquet installé (s'il y en a un) est laissé tel quel pour diagnostic" >&2
  fi
}
trap cleanup EXIT

# Test négatif REQ-10 : échec volontaire, avant tout effet de bord
# (le trap ci-dessus purge un éventuel rapport périmé).
if [ "${BMAD_VERIFY_FORCE_FAIL:-}" = "1" ]; then
  echo "verify-install: ÉCHEC volontaire (BMAD_VERIFY_FORCE_FAIL=1) — test négatif REQ-10" >&2
  exit 1
fi

assert_eq() { # assert_eq <attendu> <obtenu> <libellé>
  [ "$1" = "$2" ] || fail "$3 : attendu « $1 », obtenu « $2 »"
  pass "$3"
}

assert_file() { # assert_file <chemin> <libellé>
  [ -f "$1" ] || fail "fichier absent : $1 ($2)"
  pass "présent : $1"
}

snapshot_data() { # snapshot_data <fichier de sortie> — échec bruyant, jamais masqué
  if [ -d "$DATA_DIR" ]; then
    {
      (cd "$DATA_DIR" && find . -mindepth 1 -printf '%y %m %p -> %l\n' | sort)
      (cd "$DATA_DIR" && find . -type f -print0 | sort -z | xargs -0 -r sha256sum)
    } > "$1" || fail "snapshot des données $DATA_DIR impossible"
  else
    : > "$1"
  fi
}

installed_version() {
  dpkg-query -W -f='${Version}' bmastudio 2>/dev/null || true
}

check_installed_files() { # check_installed_files <version attendue>
  dpkg -s bmastudio 2>/dev/null | grep -q '^Status: install ok installed' \
    || fail "dpkg -s : bmastudio non installé proprement"
  assert_eq "$1" "$(installed_version)" "version installée"
  [ -x /usr/bin/bmad-ui ] || fail "/usr/bin/bmad-ui absent ou non exécutable"
  pass "binaire /usr/bin/bmad-ui exécutable"
  assert_file /usr/share/applications/bmastudio.desktop "raccourci GNOME"
  assert_file /usr/share/metainfo/bmastudio.metainfo.xml "métadonnées AppStream"
  for size in 48 256 512; do
    assert_file "/usr/share/icons/hicolor/${size}x${size}/apps/bmastudio.png" "icône hicolor ${size}"
  done
  grep -qx 'Name=BMAStudio' /usr/share/applications/bmastudio.desktop \
    || fail "Name=BMAStudio absent du .desktop installé"
  grep -qx 'Exec=/usr/bin/bmad-ui' /usr/share/applications/bmastudio.desktop \
    || fail "Exec=/usr/bin/bmad-ui absent du .desktop installé"
  grep -qx 'Icon=bmastudio' /usr/share/applications/bmastudio.desktop \
    || fail "Icon=bmastudio absent du .desktop installé"
  grep -qx 'Categories=Development;' /usr/share/applications/bmastudio.desktop \
    || fail "Categories=Development; absent du .desktop installé"
  grep -qx 'StartupWMClass=bmastudio' /usr/share/applications/bmastudio.desktop \
    || fail "StartupWMClass=bmastudio absent du .desktop installé (dock/icône/épinglage)"
  pass "champs du .desktop installé conformes (Name/Exec/Icon/Categories/StartupWMClass)"
  desktop-file-validate /usr/share/applications/bmastudio.desktop \
    || fail "desktop-file-validate rejette le .desktop installé"
  pass "desktop-file-validate : .desktop installé valide"
}

# --- Prérequis -------------------------------------------------------------
for cmd in sudo dpkg dpkg-deb gsettings sha256sum cargo git desktop-file-validate; do
  command -v "$cmd" >/dev/null 2>&1 || fail "outil manquant : $cmd"
done
[ -f "$DEB" ] || fail ".deb introuvable : $DEB (lancer packaging/build-deb.sh d'abord)"
BASE_VERSION="$(dpkg-deb -f "$DEB" Version 2>/dev/null || true)"
[ -n "$BASE_VERSION" ] || fail "version illisible dans $DEB"
dpkg --compare-versions "$BASE_VERSION" lt "$UPGRADE_VERSION" \
  || fail "version de base $BASE_VERSION non inférieure à la version de mise à jour $UPGRADE_VERSION"
[ -z "$(installed_version)" ] || fail "bmastudio déjà installé (version $(installed_version)) : la preuve suppose un poste sans le paquet, désinstallez-le d'abord"
git -C "$ROOT" diff --quiet -- bmad-ui/Cargo.toml \
  || fail "bmad-ui/Cargo.toml modifié localement : le bump temporaire de la preuve refuserait de l'écraser"
sudo -v || fail "sudo indisponible (mot de passe ? droits ?) — la preuve ne simule pas l'installation"
pass "prérequis OK (.deb $BASE_VERSION, sudo, outils présents)"

FAVORITES_BEFORE="$(gsettings get org.gnome.shell favorite-apps)"
DATA_EXISTED_BEFORE=0
[ -d "$DATA_DIR" ] && DATA_EXISTED_BEFORE=1
mkdir -p "$REPORT_DIR"

# --- Installation de la version de base ------------------------------------
echo "verify-install: installation de $DEB (version $BASE_VERSION)…"
sudo dpkg -i "$DEB" || fail "dpkg -i a échoué pour $DEB"
check_installed_files "$BASE_VERSION"
assert_eq "$FAVORITES_BEFORE" "$(gsettings get org.gnome.shell favorite-apps)" \
  "favoris inchangés par l'installation (REQ-06 : le paquet ne modifie pas les favoris)"

# --- Point de contrôle humain : gestes visuels (Gilles seul) ---------------
cat <<'EOF'

verify-install: POINT DE CONTRÔLE HUMAIN — gestes visuels (à faire vous-même) :
  1. Ouvrez la recherche GNOME Shell et tapez « BMAStudio » : l'entrée avec
     icône doit apparaître.
  2. Choisissez-la : la fenêtre « BMAStudio » doit s'ouvrir.
  3. Vérifiez que l'app apparaît dans le dock.
  4. Clic droit sur l'app dans le dock → « Épingler au Dock ».
  5. Fermez la fenêtre de l'app.
EOF
read -r -p "Gilles, recherche + lancement + dock + épinglage vérifiés ? Tapez « ok » pour continuer : " CONFIRM || true
[ "${CONFIRM:-}" = "ok" ] || fail "attestation visuelle refusée ou absente — preuve incomplète"
pass "attestation visuelle de Gilles (recherche, lancement, dock, épinglage)"
FAVORITES_AFTER_PIN="$(gsettings get org.gnome.shell favorite-apps)"
case "$FAVORITES_AFTER_PIN" in
  *bmastudio.desktop*) ;;
  *) fail "bmastudio.desktop absent de favorite-apps après épinglage" ;;
esac
[ "$(printf '%s' "$FAVORITES_AFTER_PIN" | grep -o 'bmastudio\.desktop' | wc -l)" -eq 1 ] \
  || fail "épinglage attendu une seule fois dans favorite-apps"
pass "épinglage visible une seule fois dans favorite-apps (geste utilisateur)"

# --- Mise à jour sans casse : .deb plus récent par-dessus -------------------
snapshot_data "$WORK/data-before-upgrade.txt"
cp -f "$CARGO_TOML" "$CARGO_BACKUP"
cp -f "$CARGO_LOCK" "$LOCK_BACKUP"
RESTORED=0
sed -i '/^\[package\]/,/^\[/{s/^version = ".*"/version = "'"$UPGRADE_VERSION"'"/}' "$CARGO_TOML"
grep -q "^version = \"$UPGRADE_VERSION\"" "$CARGO_TOML" \
  || fail "bump temporaire vers $UPGRADE_VERSION impossible"
echo "verify-install: build du .deb $UPGRADE_VERSION (bump temporaire de Cargo.toml)…"
"$ROOT/packaging/build-deb.sh" || fail "build du .deb $UPGRADE_VERSION a échoué"
cp -f "$CARGO_BACKUP" "$CARGO_TOML"
cp -f "$LOCK_BACKUP" "$CARGO_LOCK"
RESTORED=1
git -C "$ROOT" diff --quiet -- bmad-ui/Cargo.toml Cargo.lock \
  || fail "Cargo.toml/Cargo.lock non restaurés après le bump temporaire"
pass "Cargo.toml/Cargo.lock restaurés (git diff vide)"
UPGRADE_DEB="$ROOT/dist/bmastudio_${UPGRADE_VERSION}_${ARCH}.deb"
[ -f "$UPGRADE_DEB" ] || fail ".deb $UPGRADE_VERSION introuvable : $UPGRADE_DEB"
echo "verify-install: installation par-dessus de $UPGRADE_DEB…"
sudo dpkg -i "$UPGRADE_DEB" || fail "dpkg -i de la mise à jour a échoué"
check_installed_files "$UPGRADE_VERSION"
cat <<'EOF'

verify-install: POINT DE CONTRÔLE HUMAIN (mise à jour) — relancez l'app
  depuis le dock (ou la recherche) : la fenêtre « BMAStudio » de la
  version mise à jour doit s'ouvrir, puis fermez-la.
EOF
read -r -p "Gilles, app relancée après la mise à jour ? Tapez « ok » pour continuer : " CONFIRM2 || true
[ "${CONFIRM2:-}" = "ok" ] || fail "attestation de relance post-mise-à-jour refusée ou absente"
pass "attestation de relance de Gilles après la mise à jour (REQ-07)"
snapshot_data "$WORK/data-after-upgrade.txt"
diff -q "$WORK/data-before-upgrade.txt" "$WORK/data-after-upgrade.txt" >/dev/null \
  || fail "données $DATA_DIR modifiées par la mise à jour (INV-3)"
pass "données $DATA_DIR intactes après la mise à jour (INV-3)"
assert_eq "$FAVORITES_AFTER_PIN" "$(gsettings get org.gnome.shell favorite-apps)" \
  "favoris inchangés par la mise à jour"

# --- Désinstallation finale (décision 3 : données conservées) --------------
echo "verify-install: désinstallation finale du paquet…"
sudo dpkg -r bmastudio || fail "dpkg -r bmastudio a échoué"
if dpkg-query -W bmastudio >/dev/null 2>&1; then fail "paquet encore présent après dpkg -r"; fi
if [ "$DATA_EXISTED_BEFORE" -eq 1 ] && [ ! -d "$DATA_DIR" ]; then
  fail "données $DATA_DIR supprimées par la désinstallation"
fi
pass "paquet désinstallé, données $DATA_DIR conservées"

# --- Rapport de preuve : écrit uniquement en succès total ------------------
{
  echo "# Preuve d'installation GNOME — epic-packaging-deb, story 2"
  echo
  echo "- Date : $(date -Iseconds)"
  echo "- Poste : $(hostname) — $(grep '^PRETTY_NAME=' /etc/os-release | cut -d= -f2- | tr -d '\"')"
  echo "- Version de base installée : $BASE_VERSION"
  echo "- Version de mise à jour installée par-dessus : $UPGRADE_VERSION"
  echo "- Découvrabilité : champs du .desktop installé + desktop-file-validate (ce poste : \`gio\` sans sous-commande \`app-info\`) ; recherche GNOME attestée par Gilles au point de contrôle."
  echo "- Favoris avant installation : \`$FAVORITES_BEFORE\`"
  echo "- Favoris après épinglage (geste utilisateur) : \`$FAVORITES_AFTER_PIN\`"
  echo "- Données $DATA_DIR : intactes après la mise à jour, conservées après désinstallation."
  echo "- État final : paquet désinstallé."
  echo
  echo "Tous les contrôles du harnais sont passés et l'attestation visuelle de Gilles a été recueillie."
} > "$WORK/report.tmp"
mv -f "$WORK/report.tmp" "$REPORT"
echo "verify-install: PREUVE RÉUSSIE — rapport : $REPORT"
