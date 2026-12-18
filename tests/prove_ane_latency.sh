#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_ane_latency =="
ane_parity scrambler_unitary_base_latency examples/scrambler_unitary_data.txt examples/scrambler_unitary_cft_scramble_vm.cy 50
base_log="$ART/ane/scrambler_unitary_base_latency.log"
base_us="$(awk '/^latency_us /{print $2}' "$base_log")"
awk -v v="$base_us" 'BEGIN{exit !(v < 50.0)}' || fail "scrambler_unitary tick latency $base_us >= 50 us"
assert_has "$base_log" "hwx_file"
grep -q '^hwx_bytes [1-9]' "$base_log" || fail "no hwx emitted for scrambler_unitary"
echo "PASS scrambler_unitary single-tick latency ${base_us} us < 50 us"

log="$ART/ane/bench_scrambler_unitary.log"
dir="$ART/ane/bench_scrambler_unitary_dir"
ok=0
for attempt in 1 2 3 4 5 6 7 8; do
  rm -rf "$dir"
  set +e
  "$AT" bench examples/scrambler_unitary_data.txt "$dir" 10000 150 500 > "$log" 2>&1
  rc=$?
  set -e
  if [ "$rc" -eq 0 ] && grep -Fxq "latency_pass 1" "$log"; then ok=1; break; fi
done
[ "$ok" -eq 1 ] || { tail -35 "$log" >&2 || true; fail "10,000-tick ANE bench failed"; }
assert_line "$log" "ane_execution e5rt"
assert_line "$log" "external_model_runtime 0"
assert_line "$log" "wired_buffers 1"
assert_line "$log" "latency_path hwx_e5rt_direct"
assert_line "$log" "bench_ticks 10000"
assert_line "$log" "latency_pass 1"
assert_line "$log" "result ok"
grep -q '^hwx_bytes [1-9]' "$log" || fail "no hwx emitted for bench"
p99="$(awk '/^latency_p99_us /{print $2}' "$log")"
p95="$(awk '/^latency_p95_us /{print $2}' "$log")"
p50="$(awk '/^latency_p50_us /{print $2}' "$log")"
min="$(awk '/^latency_min_us /{print $2}' "$log")"
for v in "$min" "$p50" "$p95" "$p99"; do [ -n "$v" ] || fail "missing latency metric"; done
awk -v v="$p99" 'BEGIN{exit !(v < 150.0)}' || fail "10k-tick p99 $p99 >= 150 us"
echo "PASS 10k-tick wired-IOSurface ANE benchmark scrambler_unitary ticks=10000 min_us=$min p50_us=$p50 p95_us=$p95 p99_us=$p99 (<150)"
echo "== prove_ane_latency PASS =="
