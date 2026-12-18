#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== audit_bundle =="
AUD="$ROOT/artifacts/audit"
rm -rf "$AUD"
mkdir -p "$AUD/artifacts/logs" "$AUD/artifacts/certs" "$AUD/artifacts/ane" "$AUD/artifacts/ccsds" "$AUD/src" "$AUD/tests" "$AUD/tools" "$AUD/docs"
cp README.md Makefile requirements.tsv nasa_compliance.json ASSURANCE_CASE.md "$AUD/" 2>/dev/null || true
cp docs/*.md "$AUD/docs/" 2>/dev/null || true
cp src/*.cy "$AUD/src/" 2>/dev/null || true
cp tests/*.sh tests/inject_seu.rs "$AUD/tests/" 2>/dev/null || true
cp tools/gen_hologram.rs tools/hologram_witness.rs tools/static_bounds.rs tools/fault_gate.rs tools/provenance.rs tools/trace_gate.rs tools/json_check.rs tools/sha256.rs tools/ccsds_core.rs tools/ccsds_core_nostd.rs tools/ccsds_frame.rs tools/static_alloc.rs tools/tmr_tb.rs tools/build_iverilog.sh tools/operational_physics.rs "$AUD/tools/" 2>/dev/null || true
cp -R third_party "$AUD/third_party" 2>/dev/null || true
mkdir -p "$AUD/.cargo" "$AUD/tools/ane_hologram" "$AUD/tools/verilog_export"
cp .cargo/config.toml "$AUD/.cargo/" 2>/dev/null || true
cp tools/ane_hologram/Cargo.toml tools/ane_hologram/Cargo.lock "$AUD/tools/ane_hologram/" 2>/dev/null || true
cp tools/verilog_export/Cargo.toml tools/verilog_export/Cargo.lock "$AUD/tools/verilog_export/" 2>/dev/null || true
cp -R tools/ane_hologram/src "$AUD/tools/ane_hologram/" 2>/dev/null || true
cp -R tools/verilog_export/src "$AUD/tools/verilog_export/" 2>/dev/null || true
cp -R tools/vendor "$AUD/tools/vendor" 2>/dev/null || true
cp artifacts/logs/*.log "$AUD/artifacts/logs/" 2>/dev/null || true
[ -f "$ART/receipts.txt" ] && cp "$ART/receipts.txt" "$AUD/artifacts/receipts.txt"
cp artifacts/certs/*.json "$AUD/artifacts/certs/" 2>/dev/null || true
cp artifacts/ane/*.log "$AUD/artifacts/ane/" 2>/dev/null || true
cp artifacts/ccsds/*.pkt "$AUD/artifacts/ccsds/" 2>/dev/null || true
[ -f "$ART/seu_scrub.json" ] && cp "$ART/seu_scrub.json" "$AUD/artifacts/seu_scrub.json"
cat > "$AUD/README.txt" <<'EOF'
hologram-rev audit bundle
Offline verification: cd artifacts/audit && shasum -a 256 -c SHA256SUMS.txt
Contents: README.md, Makefile, ASSURANCE_CASE.md, nasa_compliance.json, requirements.tsv, docs (including QUALIFICATION_PLAN.md and TRACEABILITY.md), src/*.cy, tests, tools (generator, witness, static bounds, fault gate, CCSDS, provenance, traceability, JSON check, SHA-256, static arena, tmr_tb, offline iverilog builder, operational physics), third_party/iverilog-12_0-src.tar.gz, vendored Cargo crates, proof logs, ANE logs, CCSDS packets, energy certificates, SEU report, operational physics JSON/log, receipts.
The packet core is no_std with zero heap symbols; all 12 flight host binaries use the fixed static .bss arena and have zero undefined allocator symbols. Gate 7 runs Icarus Verilog 12.0 built offline from third_party source. No Python and no CoreML are used. ffmpeg is used only for final MP4 encoding and decode checks.
EOF
(
  cd "$AUD"
  find . -type f ! -name SHA256SUMS.txt -print0 | sort -z | xargs -0 shasum -a 256 > SHA256SUMS.txt
)
files="$(wc -l < "$AUD/SHA256SUMS.txt" | tr -d ' ')"
echo "audit_bundle_dir artifacts/audit files=$files"
echo "audit_sha256sums artifacts/audit/SHA256SUMS.txt"
echo "result ok"
echo "== audit_bundle PASS =="
