#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_traceability =="
log="$ART/logs/trace_gate.log"
./build/trace_gate check requirements.tsv "$ROOT" > "$log" || { cat "$log" >&2; fail "traceability gate failed"; }
assert_line "$log" "trace_standard NPR_7150_2_Class_A / DO_178C_DAL_A"
assert_line "$log" "trace_unlinked 0"
assert_line "$log" "result ok"
total="$(awk '/^trace_requirements /{print $2}' "$log")"
linked="$(awk '/^trace_requirements_linked /{print $2}' "$log")"
[ "$total" = "$linked" ] || fail "trace linked $linked of $total"
mkdir -p docs
./build/trace_gate emit requirements.tsv > docs/TRACEABILITY.md
need_file docs/TRACEABILITY.md
grep -q "^Total requirements: $total\\." docs/TRACEABILITY.md || fail "traceability markdown count mismatch"
echo "PASS traceability: $linked/$total requirements linked to design, proof script, evidence, assertion; docs/TRACEABILITY.md generated"
echo "== prove_traceability PASS =="
