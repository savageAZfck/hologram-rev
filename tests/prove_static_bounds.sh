#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_static_bounds =="
log="$ART/logs/static_bounds.log"
./build/static_bounds "$ROOT" > "$log" || { cat "$log" >&2; fail "static bounds gate failed"; }
assert_line "$log" "seed 0x4E41534152455631"
assert_line "$log" "static_sources 4"
assert_line "$log" "static_rev_functions 7"
assert_line "$log" "rev_fn_loops 0"
assert_line "$log" "rev_fn_branches 0"
assert_line "$log" "branchless_rev_fns 1"
assert_line "$log" "branch_coverage_mcdc_equivalent 100"
assert_line "$log" "t_static_bound 64"
assert_line "$log" "unbounded_loops 0"
assert_line "$log" "bounded_loops_ok 1"
assert_line "$log" "dynamic_alloc 0"
assert_line "$log" "bound_ok 1"
assert_line "$log" "fixed_memory_ok 1"
assert_line "$log" "result ok"
[ "$(grep -c '^kernel ' "$log")" = "5" ] || fail "expected 5 kernel bound records"
if grep -q 'bound_ok 0' "$log"; then fail "fp16 exact bound exceeded"; fi
max_bound="$(awk '/^max_loop_bound /{print $2}' "$log")"
awk -v v="$max_bound" 'BEGIN{exit !(v > 0 && v <= 64)}' || fail "max loop bound $max_bound violates T=64"
echo "PASS static bounds: fixed state lanes=$(awk '/^static_total_lanes /{print $2}' "$log") bytes_vm=$(awk '/^static_total_bytes_vm /{print $2}' "$log") max_loop_bound=$max_bound <= T=64, dynamic_alloc 0, rev_fn_branches 0"

# Deterministic generator: two fresh directories must be byte-identical.
det="$ART/determinism"
rm -rf "$det"
mkdir -p "$det/run1" "$det/run2"
./build/gen_hologram "$det/run1" > /dev/null
./build/gen_hologram "$det/run2" > /dev/null
diff -r "$det/run1/src" "$det/run2/src" > "$ART/logs/generator_determinism.diff" || fail "generator src not deterministic"
diff -r "$det/run1/examples" "$det/run2/examples" >> "$ART/logs/generator_determinism.diff" || fail "generator examples not deterministic"
echo "generator_deterministic 1" >> "$log"
# Deterministic VM replay: same kernel twice yields byte-identical output.
"$COYOTE" run src/ads_cft.cy --cpu > "$ART/logs/ads_cft_det1.log" 2>&1 || fail "det run 1 failed"
"$COYOTE" run src/ads_cft.cy --cpu > "$ART/logs/ads_cft_det2.log" 2>&1 || fail "det run 2 failed"
diff -u "$ART/logs/ads_cft_det1.log" "$ART/logs/ads_cft_det2.log" > "$ART/logs/ads_cft_det.diff" || fail "deterministic replay mismatch"
echo "deterministic_run 1" >> "$log"
echo "PASS deterministic generator and replay: seed 0x4E41534152455631 bit-identical outputs"
echo "== prove_static_bounds PASS =="
