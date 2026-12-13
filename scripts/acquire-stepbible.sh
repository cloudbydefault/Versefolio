#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/data/sources/stepbible"
UP="$DEST/_upstream"
REPO="https://github.com/STEPBible/STEPBible-Data.git"

if [[ ! -d "$UP/.git" ]]; then
  git clone --depth 1 "$REPO" "$UP"
fi

COMMIT=$(git -C "$UP" rev-parse HEAD)
DATE=$(date -u +"%Y-%m-%d")

copy() {
  local src="$1" dst="$2"
  cp "$UP/$src" "$DEST/$dst"
  shasum -a 256 "$DEST/$dst" | awk '{print $1}'
}

OT="Translators Amalgamated OT+NT"
LEX="Lexicons"
MORPH="Morphology codes"
VERS="Versification"

manifest="$DEST/ACQUISITION.json"
mkdir -p "$DEST"

TAHOT1=$(copy "$OT/TAHOT Gen-Deu - Translators Amalgamated Hebrew OT - STEPBible.org CC BY.txt" "TAHOT-Gen-Deu.txt")
TAHOT2=$(copy "$OT/TAHOT Jos-Est - Translators Amalgamated Hebrew OT - STEPBible.org CC BY.txt" "TAHOT-Jos-Est.txt")
TAHOT3=$(copy "$OT/TAHOT Job-Sng - Translators Amalgamated Hebrew OT - STEPBible.org CC BY.txt" "TAHOT-Job-Sng.txt")
TAHOT4=$(copy "$OT/TAHOT Isa-Mal - Translators Amalgamated Hebrew OT - STEPBible.org CC BY.txt" "TAHOT-Isa-Mal.txt")
TAGNT1=$(copy "$OT/TAGNT Mat-Jhn - Translators Amalgamated Greek NT - STEPBible.org CC-BY.txt" "TAGNT-Mat-Jhn.txt")
TAGNT2=$(copy "$OT/TAGNT Act-Rev - Translators Amalgamated Greek NT - STEPBible.org CC-BY.txt" "TAGNT-Act-Rev.txt")
TBESH=$(copy "$LEX/TBESH - Translators Brief lexicon of Extended Strongs for Hebrew - STEPBible.org CC BY.txt" "TBESH.txt")
TBESG=$(copy "$LEX/TBESG - Translators Brief lexicon of Extended Strongs for Greek - STEPBible.org CC BY.txt" "TBESG.txt")
TEHMC=$(copy "$MORPH/TEHMC - Translators Expansion of Hebrew Morphology Codes - STEPBible.org CC BY.txt" "TEHMC.txt")
TEGMC=$(copy "$MORPH/TEGMC - Translators Expansion of Greek Morphhology Codes - STEPBible.org CC BY.txt" "TEGMC.txt")
TVTMS=$(copy "$VERS/TVTMS - Translators Versification Traditions with Methodology for Standardisation for Eng+Heb+Lat+Grk+Others - STEPBible.org CC BY.txt" "TVTMS.txt")

cat > "$manifest" <<EOF
{
  "upstream_url": "$REPO",
  "upstream_commit": "$COMMIT",
  "retrieved_utc": "$DATE",
  "license": "CC BY 4.0",
  "attribution": "Tyndale House Cambridge; STEP Bible (www.stepbible.org)",
  "parser_version": "0.2-stepbible-1",
  "files": {
    "TAHOT-Gen-Deu.txt": "$TAHOT1",
    "TAHOT-Jos-Est.txt": "$TAHOT2",
    "TAHOT-Job-Sng.txt": "$TAHOT3",
    "TAHOT-Isa-Mal.txt": "$TAHOT4",
    "TAGNT-Mat-Jhn.txt": "$TAGNT1",
    "TAGNT-Act-Rev.txt": "$TAGNT2",
    "TBESH.txt": "$TBESH",
    "TBESG.txt": "$TBESG",
    "TEHMC.txt": "$TEHMC",
    "TEGMC.txt": "$TEGMC",
    "TVTMS.txt": "$TVTMS"
  }
}
EOF

echo "Wrote $manifest (commit $COMMIT)"