#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== verify_audit =="
AUD="$ROOT/artifacts/audit"
[ -s "$AUD/SHA256SUMS.txt" ] || fail "missing artifacts/audit/SHA256SUMS.txt (run make audit_bundle)"
(
  cd "$AUD"
  shasum -a 256 -c SHA256SUMS.txt > "$ART/logs/verify_audit.log" 2>&1
) || { tail -20 "$ART/logs/verify_audit.log" >&2 || true; fail "audit bundle checksum verification failed"; }
files="$(wc -l < "$AUD/SHA256SUMS.txt" | tr -d ' ')"
ok="$(grep -c ': OK$' "$ART/logs/verify_audit.log" || true)"
[ "$ok" = "$files" ] || fail "verified $ok of $files audit files"
echo "PASS verify_audit: $ok/$files files OK (offline shasum -a 256 -c)" | tee -a "$ART/logs/verify_audit.log"
echo "result ok" | tee -a "$ART/logs/verify_audit.log"
echo "== verify_audit PASS =="
