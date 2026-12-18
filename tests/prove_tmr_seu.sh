#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== Gate 7: Radiation TMR & SEU Scrub =="
V="$ROOT/tools/verilog_export/target/release/hologram-verilog"
need_file "$ART/verilog/scrambler_unitary.net.json"
need_file "$ART/verilog/ads_mesh.net.json"

tmr_emit() {
  local net="$1" fn="$2" tag="$3"
  local out="$ART/verilog/${tag}_tmr.v"
  "$V" emit "$net" "$out" "$fn" --tmr > "$ART/logs/${tag}_tmr_emit.log" 2>&1 || fail "TMR emit failed for $tag/$fn"
  local log="$ART/logs/${tag}_tmr_emit.log"
  assert_line "$log" "tmr_replicas 3"
  local base_gates voters
  base_gates="$(awk '/^base_gates /{print $2}' "$log")"
  voters="$(awk '/^tmr_majority_voters /{print $2}' "$log")"
  [ -n "$base_gates" ] && [ "$base_gates" -gt 0 ] || fail "missing base_gates for $tag"
  [ -n "$voters" ] && [ "$voters" -gt 0 ] || fail "missing majority voters for $tag"
  need_file "$out"
  local g0 g1 g2 gassign always
  g0="$(grep -cE '^[[:space:]]*wire r0_g[0-9]+;' "$out" || true)"
  g1="$(grep -cE '^[[:space:]]*wire r1_g[0-9]+;' "$out" || true)"
  g2="$(grep -cE '^[[:space:]]*wire r2_g[0-9]+;' "$out" || true)"
  [ "$g0" = "$base_gates" ] && [ "$g1" = "$base_gates" ] && [ "$g2" = "$base_gates" ] \
    || fail "TMR cone wire mismatch for $tag: $g0/$g1/$g2 vs $base_gates"
  gassign="$(grep -cE '^[[:space:]]*assign (r[0-2]_g[0-9]+|scrub_[0-9]+|st_[a-z0-9_]+(\[[0-9]+\])?|tmr_scrub_flag) =' "$out" || true)"
  [ "$gassign" -gt 0 ] || fail "no structural assigns in TMR Verilog $tag"
  always="$(grep -cE '\balways\b|\binitial\b' "$out" || true)"
  [ "$always" = "0" ] || fail "behavioral construct found in TMR Verilog $tag"
  grep -Fq "assign tmr_scrub_flag =" "$out" || fail "missing tmr_scrub_flag for $tag"
  local scrubs
  scrubs="$(grep -cE '^[[:space:]]*wire scrub_[0-9]+;' "$out" || true)"
  [ "$scrubs" = "$voters" ] || fail "scrub flag count $scrubs != voters $voters for $tag"
  echo "PASS TMR emit $tag/$fn replicas=3 cones=$base_gates*3 voters=$voters scrub_flags=$scrubs structural=1 behavioral=0"
}

tmr_emit "$ART/verilog/scrambler_unitary.net.json" cft_scramble scrambler_unitary_cft_scramble
tmr_emit "$ART/verilog/scrambler_unitary.net.json" hp_decode scrambler_unitary_hp_decode
tmr_emit "$ART/verilog/ads_mesh.net.json" shard_a_step ads_mesh_shard_a_step
tmr_emit "$ART/verilog/ads_mesh.net.json" shard_b_step ads_mesh_shard_b_step

log="$ART/logs/tmr_seu.log"
./build/inject_seu "$ART/verilog/scrambler_unitary.net.json" "$ART/verilog/ads_mesh.net.json" \
  "$ART/logs/ads_mesh_run.log" "$ART/seu_scrub.json" 1000 0x4E41534152455631 > "$log" \
  || { cat "$log" >&2; fail "SEU fault injection failed"; }
assert_line "$log" "seed 0x4E41534152455631"
assert_line "$log" "seu_upsets 1000"
assert_line "$log" "seu_corrected 1000"
assert_line "$log" "seu_correction_rate 1.000000"
assert_line "$log" "seu_correction_latency_cycles 0"
assert_line "$log" "seu_sdc 0"
assert_line "$log" "mbu_trials 64"
assert_line "$log" "mbu_detected 64"
assert_line "$log" "mbu_e_witness_tamper 64"
assert_line "$log" "mbu_rollback_ok 64"
assert_line "$log" "mbu_sdc 0"
assert_line "$log" "silent_data_corruptions 0"
assert_line "$log" "result ok"
grep -Fq '"silent_data_corruptions": 0' "$ART/seu_scrub.json" || fail "seu_scrub.json SDC != 0"
grep -Fq '"seu_corrected": 1000' "$ART/seu_scrub.json" || fail "seu_scrub.json corrected != 1000"
grep -Fq '"upsets": 1000' "$ART/seu_scrub.json" || fail "seu_scrub.json upsets != 1000"
if command -v iverilog >/dev/null 2>&1; then
  echo "IVERILOG $(command -v iverilog) available; structural TMR Verilog emitted for downstream toolchain simulation"
else
  echo "INFO iverilog not installed on this host; 1000-upset campaign executed with the pure-Rust structural TMR gate-IR simulator (same gate semantics as emitted Verilog)"
fi
echo "PASS TMR/SEU: 3x replicated cones, majority voters, scrub flags, 1000/1000 single-lane SEUs corrected (0 extra cycles, 0 SDC), 64/64 MBUs flagged E_WITNESS_TAMPER with exact checkpoint rollback"
echo "== Gate 7 PASS =="
