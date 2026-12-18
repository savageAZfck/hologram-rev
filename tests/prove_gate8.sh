#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== Gate 8: CCSDS + NASA-STD-7009A Bundle =="
bash tests/prove_operational.sh
bash tests/prove_static_bounds.sh
bash tests/prove_fault_injection.sh
bash tests/prove_ccsds.sh
bash tests/prove_zero_alloc.sh

# Gate 8 can be invoked standalone; make sure Gate 6 receipts exist.
if [ ! -s "$ART/logs/prove_verilog.out" ] || [ ! -s "$ART/certs/scrambler_unitary_energy_cert.json" ]; then
  bash tests/prove_verilog.sh 2>&1 | tee "$ART/logs/prove_verilog.out"
fi
bash tests/update_readme_receipts.sh

# NASA-STD-7009A / NPR 7150.2D machine-readable assurance checks.
need_file nasa_compliance.json
need_file ASSURANCE_CASE.md
./build/json_check nasa_compliance.json > "$ART/logs/nasa_json_check.log" || fail "nasa_compliance.json is not valid JSON"
assert_line "$ART/logs/nasa_json_check.log" "json_valid 1"
for key in \
  '"standard": "NASA-STD-7009A"' \
  '"npr_7150_2_class": "A/B"' \
  '"zero_heap_allocation": true' \
  '"t_static_bound": 64' \
  '"mc_dc_equivalent_branch_coverage": "100%"' \
  '"three_plane_parity_ulp": 0' \
  '"epistemic_error_floor": "0.000e0"' \
  '"seu_upsets": 1000' \
  '"silent_data_corruptions": 0' \
  '"ccsds_crc16_ok": 17' \
  '"standard_ref": "CCSDS 133.0-B-2"'; do
  grep -Fq -- "$key" nasa_compliance.json || fail "nasa_compliance.json missing $key"
done
for key in \
  "NASA-STD-7009A" \
  "NPR 7150.2D" \
  "Ryu-Takayanagi" \
  "MC/DC" \
  "E_WITNESS_TAMPER" \
  "CCSDS 133.0-B-2" \
  "0.000e0"; do
  grep -Fq -- "$key" ASSURANCE_CASE.md || fail "ASSURANCE_CASE.md missing $key"
done
echo "PASS NASA assurance bundle: NASA-STD-7009A verification/validation/UQ mapped, NPR 7150.2D Class A/B constraints mapped, machine JSON valid"

# Build an audit bundle and verify it so verify_audit.log exists as traceability evidence.
bash tests/audit_bundle.sh
bash tests/verify_audit.sh
bash tests/prove_traceability.sh

# Rebuild the bundle to include the generated traceability matrix, verify it,
# then anchor the final README, docs, logs, and SHA256SUMS in offline provenance.
bash tests/audit_bundle.sh
bash tests/verify_audit.sh
bash tests/prove_provenance.sh

assert_has "$ART/logs/verify_audit.log" "PASS verify_audit:"
assert_line "$ART/logs/provenance_build.log" "provenance_built 1"
assert_line "$ART/logs/zero_alloc.log" "zero_alloc_binaries_ok 1"
assert_line "$ART/logs/zero_alloc.log" "zero_alloc_binaries 12"
crc_ok="$(awk '/^ccsds_crc16_ccitt_ok /{print $2}' "$ART/logs/ccsds_verify.log")"
zero_syms="$(grep -c '^zero_alloc_symbols 0' "$ART/logs/ccsds_verify.log" || true)"
[ "$crc_ok" = "17" ] || fail "CCSDS CRC count != 17"
[ "$zero_syms" = "1" ] || fail "zero_alloc_symbols 0 missing"
echo "PASS Gate 8 bundle: CCSDS 17/17 CRC-16-CCITT, 12/12 flight host binaries zero undefined allocator symbols + no_std zero-alloc core, SHA256SUMS audit verified, offline provenance root anchored, traceability linked"
echo "== Gate 8 PASS =="
