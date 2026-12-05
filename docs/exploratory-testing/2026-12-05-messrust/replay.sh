#!/bin/bash
# Replays this pass. Run it only in the development container (see CLAUDE.md),
# after `cargo build --release --locked`:
#   docker exec "$name" bash docs/exploratory-testing/2026-12-05-messrust/replay.sh
# All temporary files go below $TMPDIR (default /tmp in the container).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
B=${MESSRUST:-$HERE/../../../target/release/messrust}
B=$(cd "$(dirname "$B")" && pwd)/$(basename "$B")
W=$(mktemp -d "${TMPDIR:-/tmp}/replay.XXXXXX")
trap 'rm -rf "$W"' EXIT
cp -R "$HERE/fixtures/." "$W/"

run() { echo "\$ messrust $*"; "$B" "$@" 2>&1; echo "[exit=$?]"; }

echo "=== Journey 1: CI gate and report formats"
cd "$W/journey1" || exit 1
printf 'pub fn q() {\n    let spare = 1;\n}\n' > 'src/a&b <c>"d.rs'
printf 'fn broken( {\n' > src/broken.rs
printf '\xff\xfe\x00garbage\n' > src/binary.rs
for format in text json xml ansi github gitlab sarif checkstyle html; do run src "$format" rust; done
run src text rust --ignore-errors-on-exit
run src text rust --ignore-errors-on-exit --ignore-violations-on-exit
run src json rust --reportfile "$W/report.json"
python3 -c 'import json,sys; json.load(open(sys.argv[1])); print("valid json")' "$W/report.json"
run src json rust --reportfile /nonexist/dir/r.json
run src/lib.rs json rust --reportfile reports/new/r.json
run src,src/lib.rs text rust
run src/lib.rs text rust extra
run src/lib.rs text rust --minimumpriority abc
run src/lib.rs text rust --minimumpriority
run src/lib.rs text rust --reportfile
run src/lib.rs text rust --reportfile --strict
ls -- --strict
run src/lib.rs text rust --only Nope
run src/lib.rs text rust --disable Nope
run src/lib.rs text rust --exclude ""
run src/lib.rs text rust --suffixes ""
run src text rust --suffixes rs
run nope.rs text rust
run src/lib.rs, text rust
run src/lib.rs text rust,
run src/lib.rs TEXT rust
run . text rust --ignore-tests
run tests/it.rs text rust --ignore-tests

echo "=== Journey 2: team policy, suppressions, test filtering"
cd "$W/journey2" || exit 1
run src text policy/team.xml
run src text policy/team.xml --strict
run src text policy/team.xml --ignore-tests
run src text policy/team.xml --maximumpriority 2
run src text policy/team.xml --minimumpriority 1
for policy in props typo val excl partial prio; do
  run src text "policy/$policy.xml" --only ShortVariable
  run src text "policy/$policy.xml"
done
run src text policy/partial.xml -v
cd policy || exit 1
run ../src/lib.rs text team.xml --only ExcessiveParameterList

echo "=== Journey 3: rule accuracy"
cd "$W/journey3" || exit 1
run a.rs text rust,opinionated
run a.rs text rust --strict
run b.rs text rust --ignore-tests
run c.rs text design

echo "=== Bugs #244 and #245"
for checkout in runnerA runnerB; do
  mkdir -p "$W/$checkout/src"
  cd "$W/$checkout" || exit 1
  printf 'pub fn run() { let first = 1; let second = 2; }\n' > src/lib.rs
  run src gitlab rust --reportfile gl.json
  python3 - gl.json <<'PY'
import json, sys
entries = json.load(open(sys.argv[1]))
print("findings", len(entries), "unique fingerprints", len({e["fingerprint"] for e in entries}))
for e in entries:
    print(e["location"]["path"], bytes.fromhex(e["fingerprint"]).decode())
PY
done

echo "=== Bug #246"
mkdir -p "$W/readme/src"
cd "$W/readme" || exit 1
printf 'pub fn run() -> u32 { 1 }\n' > src/lib.rs
run src sarif rust --ignore-tests --reportfile reports/messrust.sarif
mkdir reports
run src sarif rust --ignore-tests --reportfile reports/messrust.sarif

echo "=== Bugs #247 and #248"
cd "$W/bugs" || exit 1
run cfg.rs text unusedcode --ignore-tests
run cfg_prod.rs text unusedcode --ignore-tests
run cfg_field.rs text unusedcode --ignore-tests
run cfg.rs text rust --ignore-tests
run lcom.rs text design
run lcom_named.rs text design
run lcom_match.rs text design
run lcom_control.rs text design
