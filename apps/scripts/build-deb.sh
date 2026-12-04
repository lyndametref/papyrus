#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: apps/scripts/build-deb.sh --version <X.Y.Z> --out <dir>

Build the three Papyrus Debian packages for one final release version.

  --version <X.Y.Z>  Final release version; prerelease and RC versions are rejected.
  --out <dir>        Output directory. It must not already exist.
  --help             Print this help.

Output:
  <out>/papyrus-core_<version>_amd64.deb
  <out>/papyrus_<version>_amd64.deb
  <out>/papyrus-browser_<version>_amd64.deb
  <out>/SHA256SUMS

The script is deterministic for one commit: it honours SOURCE_DATE_EPOCH, uses
git HEAD's commit time when unset, normalises package timestamps and ownership,
and compresses man pages with gzip -9n.
EOF
}

fail() {
  printf 'build-deb: %s\n' "$*" >&2
  exit 1
}

version=""
out=""

while (($# > 0)); do
  case "$1" in
    --version)
      (($# >= 2)) || fail "--version requires a value"
      version="$2"
      shift 2
      ;;
    --out)
      (($# >= 2)) || fail "--out requires a value"
      out="$2"
      shift 2
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      fail "unknown argument: $1"
      ;;
  esac
done

[[ -n "$version" ]] || fail "--version is required"
[[ -n "$out" ]] || fail "--out is required"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "version must be final SemVer MAJOR.MINOR.PATCH: $version"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

out="$(realpath -m -- "$out")"
case "$out" in
  /|"$root"|"$root/apps"|"$root/docs"|"$root/backlog"|"$root/.opencode")
    fail "refusing unsafe output directory: $out"
    ;;
esac
if [[ -e "$out" ]]; then
  fail "output directory already exists: $out"
fi

for tool in cargo dpkg-deb gzip sha256sum python3 groff git realpath; do
  command -v "$tool" >/dev/null 2>&1 || fail "missing required tool: $tool"
done

[[ -f apps/Cargo.toml ]] || fail "missing apps/Cargo.toml"
[[ -f apps/scripts/md2man.py ]] || fail "missing apps/scripts/md2man.py required by TECH-024"
for page in papyrus.1 papyrus-config.5 papyrus-browser.1; do
  [[ -f "docs/man/$page.md" ]] || fail "missing man-page source: docs/man/$page.md"
done
[[ -d apps/browser/web/vendor ]] || fail "missing vendored browser assets: apps/browser/web/vendor"
[[ -f apps/browser/web/vendor/MANIFEST.md ]] || fail "missing vendor manifest: apps/browser/web/vendor/MANIFEST.md"

for pkg in papyrus-core papyrus papyrus-browser; do
  [[ -d "packaging/deb/$pkg/DEBIAN" ]] || fail "missing control tree: packaging/deb/$pkg/DEBIAN"
  [[ -f "packaging/deb/$pkg/DEBIAN/control" ]] || fail "missing control file: packaging/deb/$pkg/DEBIAN/control"
  [[ -f "packaging/deb/$pkg/usr/share/doc/$pkg/copyright" ]] || fail "missing copyright file: packaging/deb/$pkg/usr/share/doc/$pkg/copyright"
done

source_date_epoch="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
export SOURCE_DATE_EPOCH="$source_date_epoch"
umask 022

created_out=0
cleanup() {
  if ((created_out == 1)); then
    rm -rf -- "$out"
  fi
}
trap cleanup EXIT

mkdir -p -- "$out"
created_out=1
work="$out/.build"
mkdir -p -- "$work/man1" "$work/man5"

printf 'build-deb: version %s\n' "$version" >&2
printf 'build-deb: building release binaries\n' >&2
(
  cd apps
  cargo build --release --locked -p papyrus-cli -p papyrus-browser -p papyrus-core
)

[[ -x apps/target/release/papyrus ]] || fail "missing binary: apps/target/release/papyrus"
[[ -x apps/target/release/papyrus-browser ]] || fail "missing binary: apps/target/release/papyrus-browser"
[[ -f apps/target/release/libpapyrus_core.rlib ]] || fail "missing library: apps/target/release/libpapyrus_core.rlib"

printf 'build-deb: generating man pages\n' >&2
mkdir -p -- apps/target/man/man1 apps/target/man/man5
python3 apps/scripts/md2man.py --source docs/man/papyrus.1.md --section 1 --output apps/target/man/man1/papyrus.1
python3 apps/scripts/md2man.py --source docs/man/papyrus-config.5.md --section 5 --output apps/target/man/man5/papyrus-config.5
python3 apps/scripts/md2man.py --source docs/man/papyrus-browser.1.md --section 1 --output apps/target/man/man1/papyrus-browser.1

for page in apps/target/man/man1/papyrus.1 apps/target/man/man5/papyrus-config.5 apps/target/man/man1/papyrus-browser.1; do
  [[ -s "$page" ]] || fail "empty man page: $page"
  groff -man -Tutf8 "$page" >/dev/null 2>"$work/groff.err" || {
    cat "$work/groff.err" >&2
    fail "man page failed groff rendering: $page"
  }
  if [[ -s "$work/groff.err" ]]; then
    cat "$work/groff.err" >&2
    fail "man page produced groff warnings: $page"
  fi
done

gzip -9n -c apps/target/man/man1/papyrus.1 >"$work/man1/papyrus.1.gz"
gzip -9n -c apps/target/man/man5/papyrus-config.5 >"$work/man5/papyrus-config.5.gz"
gzip -9n -c apps/target/man/man1/papyrus-browser.1 >"$work/man1/papyrus-browser.1.gz"

stage_package() {
  local pkg="$1"
  local stage="$work/stage/$pkg"
  local control="$stage/DEBIAN/control"

  mkdir -p -- "$stage"
  cp -a "packaging/deb/$pkg/." "$stage/"

  sed -i -E "s/__VERSION__/$version/g; s/^Version:.*/Version: $version/; s/^Architecture:.*/Architecture: amd64/" "$control"

  grep -q "^Package: $pkg$" "$control" || fail "control Package must be $pkg: $control"
  grep -q "^Version: $version$" "$control" || fail "control Version must be $version: $control"
  grep -q "^Architecture: amd64$" "$control" || fail "control Architecture must be amd64: $control"

  case "$pkg" in
    papyrus-core)
      if grep -q '^Depends: papyrus' "$control"; then
        fail "papyrus-core must not depend on another Papyrus package"
      fi
      install -D -m 644 apps/target/release/libpapyrus_core.rlib "$stage/usr/lib/papyrus/libpapyrus_core.rlib"
      ;;
    papyrus)
      install -D -m 755 apps/target/release/papyrus "$stage/usr/bin/papyrus"
      install -D -m 644 "$work/man1/papyrus.1.gz" "$stage/usr/share/man/man1/papyrus.1.gz"
      install -D -m 644 "$work/man5/papyrus-config.5.gz" "$stage/usr/share/man/man5/papyrus-config.5.gz"
      ;;
    papyrus-browser)
      install -D -m 755 apps/target/release/papyrus-browser "$stage/usr/bin/papyrus-browser"
      install -D -m 644 "$work/man1/papyrus-browser.1.gz" "$stage/usr/share/man/man1/papyrus-browser.1.gz"
      ;;
    *)
      fail "unknown package: $pkg"
      ;;
  esac

  local dep="Depends: papyrus-core (= $version)"
  if [[ "$pkg" != "papyrus-core" ]]; then
    grep -qF "$dep" "$control" || fail "control must declare: $dep"
  fi

  find "$stage" -exec touch -h -d "@$source_date_epoch" {} +
  dpkg-deb --build --root-owner-group "$stage" "$out/${pkg}_${version}_amd64.deb" >/dev/null
}

printf 'build-deb: staging packages\n' >&2
stage_package papyrus-core
stage_package papyrus
stage_package papyrus-browser

printf 'build-deb: writing checksums\n' >&2
(
  cd "$out"
  sha256sum ./*.deb >SHA256SUMS
)

for deb in "$out"/*.deb; do
  dpkg-deb --info "$deb" >/dev/null
  dpkg-deb --contents "$deb" >/dev/null
  printf '%s\n' "$deb"
done

created_out=0
trap - EXIT
rm -rf -- "$work"
