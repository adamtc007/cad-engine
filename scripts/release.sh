#!/usr/bin/env bash
# The release candidate's artefact (T4.6 step 3), hand-run on the Mac, never in CI.
#
#   scripts/release.sh
#
# 1. builds cad-mcp in the stripped `dist` profile, locked, and checks that it links nothing of
#    FreeCAD or Python (otool -L: system libraries only);
# 2. runs conformance on the installed FreeCAD against conformance/1.1.4.facts
#    and refuses to package if any fact differs;
# 3. stages the binary, examples/, demos/, substrate/, conformance/ (the facts and
#    this run's report), the README, the licences and the server's page, with the
#    release notes filled in from scripts/release-notes.template.md (their body RELEASES.md's
#    section for this version, where the template leaves the owner's words), and draws the five
#    sub-assemblies' sheets (SVG and PDF) into demos/lathe/sheets/ by `cad-mcp render`;
# 4. writes target/package/cad-engine-<version>-macos-<arch>.tar.gz and its SHA-256;
# 5. runs every demo from the staged tree (`cad-mcp demo all`), as a reader of the
#    tarball would, against the packed facts.
#
# It stops at the artefact. Signing and notarising the binary, the release notes'
# own words and the tag are the owner's steps: nothing here signs, tags or pushes.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(awk -F'"' '/^\[workspace.package\]/ { p = 1 } p && /^version/ { print $2; exit }' Cargo.toml)
arch=$(uname -m)
name="cad-engine-$version-macos-$arch"
dist=target/package
stage="$dist/$name"
commit=$(git rev-parse --short HEAD)
# an artefact of a tree with changes in it says so in its notes
if [[ -n "$(git status --porcelain)" ]]; then
  commit="$commit-dirty"
  echo "release: the working tree is not clean: this artefact is $commit, not a release" >&2
fi

echo "release: building cad-mcp $version at $commit"
cargo build --profile dist --locked -p cad-mcp
bin=target/dist/cad-mcp

# No linking against FreeCAD (or its Python): it is run as a separate program.
libs=$(otool -L "$bin" | tail -n +2 | awk '{ print $1 }')
if grep -Eiv '^(/usr/lib/|/System/Library/)' <<<"$libs" | grep -q .; then
  echo "release: cad-mcp links outside the system libraries:" >&2
  grep -Eiv '^(/usr/lib/|/System/Library/)' <<<"$libs" >&2
  exit 1
fi
if grep -Eiq 'freecad|python|occt|libTK' <<<"$libs"; then
  echo "release: cad-mcp links FreeCAD, Python or OCCT" >&2
  exit 1
fi

echo "release: conformance on the installed FreeCAD"
scripts/conformance.sh
report=target/conformance/1.1.4-vs-1.1.4.md
[[ -f "$report" ]] || { echo "release: no conformance report at $report" >&2; exit 1; }

rm -rf "$stage"
mkdir -p "$stage/conformance" "$stage/docs"
cp "$bin" "$stage/cad-mcp"
cp -R examples demos substrate "$stage/"
# the sub-assemblies' sheets, drawn by the GUI's renderer from this tree: release artefacts,
# not kept in the repository (cad-core-021; the GA's two sheets are, as the README's picture)
mkdir -p "$stage/demos/lathe/sheets"
for s in headstock tailstock carriage feed drive; do
  "$bin" render "examples/$s.cad" --sheet drawing --out "$stage/demos/lathe/sheets/$s.svg"
done
cp conformance/1.1.4.facts "$stage/conformance/"
cp "$report" "$stage/conformance/report-1.1.4.md"
cp README.md LICENSE-MIT LICENSE-APACHE "$stage/"
cp docs/zed-context-server.md "$stage/docs/"
# the build's own outputs never travel: only sources, pins and facts
find "$stage" \( -name '*.FCStd' -o -name '*.FCBak' -o -name '.DS_Store' \) -delete

# The notes: the template with this build's facts in it.
header=$(head -1 conformance/1.1.4.facts)
freecad=$(sed -E 's/.*kernel ([0-9.]+).*/\1/' <<<"$header")
occt=$(sed -E 's/.*OCCT ([0-9.]+).*/\1/' <<<"$header")
macos="macOS $(sw_vers -productVersion)"
rustc_v=$(rustc --version)
REPORT="$report" VERSION="$version" COMMIT="$commit" RUSTC="$rustc_v" MACOS="$macos" ARCH="$arch" \
  FREECAD="$freecad" OCCT="$occt" python3 -I -c '
import os, sys
t = open(sys.argv[1]).read()
r = open(os.environ["REPORT"]).read().split("\n", 1)[1].strip()
for k in ("VERSION", "COMMIT", "RUSTC", "MACOS", "ARCH", "FREECAD", "OCCT"):
    t = t.replace("{{" + k + "}}", os.environ[k])
t = t.replace("{{CONFORMANCE}}", r)
# the body: RELEASES.md'"'"'s section for this version, its heading and its draft marker left out
sec = open("RELEASES.md").read().split("\n## v" + os.environ["VERSION"] + " ", 1)
if len(sec) != 2:
    sys.exit("release: RELEASES.md has no section for v" + os.environ["VERSION"])
body = sec[1].split("\n", 1)[1].split("\n## v", 1)[0].strip()
owner = "<!-- The owner'"'"'s words: what this release is, for the FreeCAD forum and Discord. -->"
if owner not in t:
    sys.exit("release: the template has no place for the notes'"'"' body")
t = t.replace(owner, owner + "\n\n" + body)
open(sys.argv[2], "w").write(t)
' scripts/release-notes.template.md "$stage/RELEASE-NOTES.md"

# the demos from the staged tree, with its own binary and its packed facts
echo "release: the demos, from the staged tree"
(cd "$stage" && ./cad-mcp demo all) >"$dist/$name.demos.txt" 2>&1 || {
  echo "release: a demo is red from the staged tree; see $dist/$name.demos.txt" >&2
  exit 1
}
grep '^demo:' "$dist/$name.demos.txt" | sed 's/^/  /'

tarball="$dist/$name.tar.gz"
tar -C "$dist" -czf "$tarball" "$name"
(cd "$dist" && shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256")

echo "release: $tarball"
echo "release: $(cat "$tarball.sha256")"
echo "release: contents:"
tar -tzf "$tarball" | awk -F/ 'NF <= 4' | sort | sed 's/^/  /'
cat <<EOF
release: stopped at the artefact. The owner's steps:
  codesign --force --options runtime --timestamp --sign "Developer ID Application: …" $stage/cad-mcp
  (notarise, re-tar, write the notes' own words in $stage/RELEASE-NOTES.md, tag $commit)
EOF
