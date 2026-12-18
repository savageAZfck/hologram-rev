#!/usr/bin/env bash
# HOLOGRAM-REV operational physics proof: hyperbolic RT min-cut + Clifford Page/HP.
source "$(dirname "$0")/lib.sh"
echo "== prove_operational =="

[ -x "$ROOT/build/operational_physics" ] || rustc -O --edition 2021 "$ROOT/tools/operational_physics.rs" -o "$ROOT/build/operational_physics"
oplog="$ART/logs/operational_physics.log"
opjson="$ART/logs/operational_physics.json"
"$ROOT/build/operational_physics" > "$oplog" 2>&1 || fail "operational_physics failed"
"$ROOT/build/operational_physics" --json > "$opjson" 2>&1 || fail "operational_physics --json failed"
./build/json_check "$opjson" > "$ART/logs/operational_json_check.log" || fail "operational_physics.json is not valid JSON"
assert_line "$ART/logs/operational_json_check.log" "json_valid 1"

# --- Hyperbolic graph + exact RT min-cut phase transition ---
assert_line "$oplog" "rt_solver dinic_exact_maxflow"
assert_line "$oplog" "rt_mincut_maxflow_equals_cut 1"
assert_line "$oplog" "rt_rotational_invariance 1"
assert_line "$oplog" "rt_graph_boundary_sites 32"
assert_line "$oplog" "rt_graph_radial_layers 8"
assert_line "$oplog" "rt_graph_nodes 256"
assert_line "$oplog" "rt_graph_edges 928"
assert_line "$oplog" "rt_poincare_ads_radius 3.0"
assert_line "$oplog" "rt_horizon_radius_rho 0.5"
assert_line "$oplog" "rt_curvature_edges 896"
assert_line "$oplog" "rt_curvature_metric hyperbolic_edge_length_x100_shortest_path"
assert_line "$oplog" "rt_curvature_equation kappa=1-W1_hyperbolic/d_hyperbolic"
assert_line "$oplog" "rt_ollivier_ricci_mean 0.079015"
assert_line "$oplog" "rt_ollivier_ricci_min -0.450000"
assert_line "$oplog" "rt_ollivier_ricci_max 0.500000"
assert_line "$oplog" "rt_ollivier_ricci_negative_fraction 0.321429"
assert_line "$oplog" "rt_complement_symmetry 1"
assert_line "$oplog" "rt_horizon_transition_verified 1"
assert_line "$oplog" "rt_horizon_plateau_two_leg_symmetric 1"
assert_line "$oplog" "rt_horizon_transition_legs 2"
assert_line "$oplog" "rt_horizon_transition_leg_edges 21"
assert_line "$oplog" "rt_horizon_transition_leg_cost 1485"
assert_line "$oplog" "rt_horizon_transition_leg_horizon_edges 3"
assert_line "$oplog" "rt_control_no_horizon_edges 1"
assert_line "$oplog" "rt_control_no_horizon_k11_area 3014"
assert_line "$oplog" "rt_control_no_horizon_plateau_absent 1"
assert_line "$oplog" "rt_phase_transition 1"
assert_line "$oplog" "rt_phase_transition_interval 11"
assert_line "$oplog" "rt_phase_transition_area_before 2850"
assert_line "$oplog" "rt_phase_transition_area_after 2970"
assert_line "$oplog" "rt_phase_transition_cut_edges_after 42"
assert_line "$oplog" "rt_phase_transition_horizon_edges_after 6"
assert_line "$oplog" "rt_horizon_plateau_intervals 11"
assert_line "$oplog" "rt_max_cut_area 2970"
assert_line "$oplog" "rt_interval 1 area 342 cut_edges 3 bulk_edges 3 horizon_touch 0 horizon_edges 0"
assert_line "$oplog" "rt_interval 10 area 2850 cut_edges 36 bulk_edges 36 horizon_touch 0 horizon_edges 0"
assert_line "$oplog" "rt_interval 11 area 2970 cut_edges 42 bulk_edges 36 horizon_touch 6 horizon_edges 6"
assert_line "$oplog" "rt_interval 16 area 2970 cut_edges 42 bulk_edges 36 horizon_touch 6 horizon_edges 6"
assert_line "$oplog" "rt_interval 22 area 2850 cut_edges 36 bulk_edges 36 horizon_touch 0 horizon_edges 0"

# --- Stabilizer Clifford Page curve from real entanglement ---
assert_line "$oplog" "clifford_qubits 32"
assert_line "$oplog" "clifford_stabilizer_valid 1"
assert_line "$oplog" "clifford_entropy_formula rank_2(G_A)-|A|"
assert_line "$oplog" "clifford_page_turnover_tick 16"
assert_line "$oplog" "clifford_page_entropy_peak 16"
assert_line "$oplog" "clifford_page_rises true"
assert_line "$oplog" "clifford_page_falls true"
assert_line "$oplog" "clifford_entropy_tick8 8"
assert_line "$oplog" "clifford_entropy_tick16 16"
assert_line "$oplog" "clifford_entropy_tick24 8"
assert_line "$oplog" "clifford_entropy_final 0"
assert_line "$oplog" "clifford_entropy_tick 16 16"
assert_line "$oplog" "clifford_entropy_tick 32 0"

# --- Hayden-Preskill Clifford recovery decoder ---
assert_line "$oplog" "hp_scrambler_circuit H,S,CNOT_brickwork"
assert_line "$oplog" "hp_total_qubits 32"
assert_line "$oplog" "hp_secret_qubits 8"
assert_line "$oplog" "hp_radiation_qubits 24"
assert_line "$oplog" "hp_remaining_black_hole_qubits 8"
assert_line "$oplog" "hp_decoder symplectic_clifford_gate_synthesis"
assert_line "$oplog" "hp_logical_z_cleaned 8"
assert_line "$oplog" "hp_logical_x_cleaned 8"
assert_line "$oplog" "hp_logical_algebra_ok 1"
assert_line "$oplog" "hp_decoder_gates 437"
assert_line "$oplog" "hp_measured_output_qubits 8"
assert_line "$oplog" "hp_secret_bits 10110010"
assert_line "$oplog" "hp_recovered_bits 10110010"
assert_line "$oplog" "hp_recovered_qubits 8"
assert_line "$oplog" "hp_recovery_ok 1"
assert_line "$oplog" "hp_below_threshold_recovery_fail 1"
assert_line "$oplog" "result ok"

# --- Cross-validate against the .cy reversible kernels ---
ads_cy="$ART/logs/operational_cy_ads_cft_run.log"
page_cy="$ART/logs/operational_cy_page_curve_run.log"
scr_cy="$ART/logs/operational_cy_scrambler_unitary_run.log"
for k in ads_cft page_curve scrambler_unitary; do
  "$COYOTE" check "src/${k}.cy" > "$ART/logs/operational_cy_${k}_check.log" 2>&1 || fail "coyote check failed for src/${k}.cy"
  "$COYOTE" revcheck "src/${k}.cy" --tol 0 > "$ART/logs/operational_cy_${k}_revcheck.log" 2>&1 || fail "coyote revcheck failed for src/${k}.cy"
  assert_has "$ART/logs/operational_cy_${k}_revcheck.log" "max|Δ| 0.000000"
done
"$COYOTE" run src/ads_cft.cy --cpu > "$ads_cy" 2>&1 || fail "coyote run failed for src/ads_cft.cy"
"$COYOTE" run src/page_curve.cy --cpu > "$page_cy" 2>&1 || fail "coyote run failed for src/page_curve.cy"
"$COYOTE" run src/scrambler_unitary.cy --cpu > "$scr_cy" 2>&1 || fail "coyote run failed for src/scrambler_unitary.cy"
for f in "$ads_cy" "$page_cy" "$scr_cy"; do
  assert_line "$f" "rewind_max_delta 0"
  assert_line "$f" "result ok"
done
assert_line "$ads_cy" "ryu_takayanagi_minimal_surface 1"
assert_line "$scr_cy" "enc_wrong_key_collisions 0"
assert_line "$scr_cy" "enc_rewind_bit_exact 1"
assert_line "$scr_cy" "garbage_bits 0"

cross="$ART/logs/operational_crosscheck.log"
: > "$cross"
n=0
get_field() {
  awk -v k="$2" '$1==k {print $2; exit}' "$1"
}
eq_field() {
  local label="$1" f1="$2" k1="$3" f2="$4" k2="$5" a b
  a="$(get_field "$f1" "$k1")"
  b="$(get_field "$f2" "$k2")"
  [ -n "$a" ] && [ -n "$b" ] || fail "crosscheck missing field $label: $k1='$a' $k2='$b'"
  [ "$a" = "$b" ] || fail "crosscheck $label mismatch: $k1=$a vs $k2=$b"
  n=$((n + 1))
  echo "PASS cross_${label} cy=${a} operational=${b}" >> "$cross"
}
num_eq_field() {
  local label="$1" f1="$2" k1="$3" f2="$4" k2="$5" a b
  a="$(get_field "$f1" "$k1")"
  b="$(get_field "$f2" "$k2")"
  [ -n "$a" ] && [ -n "$b" ] || fail "crosscheck missing field $label: $k1='$a' $k2='$b'"
  awk -v a="$a" -v b="$b" 'BEGIN { exit !(a+0 == b+0) }' || fail "crosscheck $label mismatch: $k1=$a vs $k2=$b"
  n=$((n + 1))
  echo "PASS cross_${label} cy=${a} operational=${b}" >> "$cross"
}
num_eq_field ads_radius "$ads_cy" ads_radius "$oplog" rt_poincare_ads_radius
eq_field rt_minimal_surface "$ads_cy" ryu_takayanagi_minimal_surface "$oplog" rt_mincut_maxflow_equals_cut
ads_rt_a="$(get_field "$ads_cy" rt_area_initial)"
ads_rt_b="$(get_field "$ads_cy" rt_target_final)"
[ -n "$ads_rt_a" ] && [ "$ads_rt_a" = "$ads_rt_b" ] || fail "cy ads RT ledger mismatch: $ads_rt_a vs $ads_rt_b"
echo "PASS cy_ads_rt_ledger_consistent area=${ads_rt_a}" >> "$cross"
eq_field page_turnover "$page_cy" page_time "$oplog" clifford_page_turnover_tick
eq_field page_entropy_peak "$page_cy" page_entropy_peak "$oplog" clifford_page_entropy_peak
eq_field page_entropy_tick8 "$page_cy" entropy_rad_tick8 "$oplog" clifford_entropy_tick8
eq_field page_entropy_tick16 "$page_cy" entropy_rad_page "$oplog" clifford_entropy_tick16
eq_field page_entropy_tick24 "$page_cy" entropy_rad_tick24 "$oplog" clifford_entropy_tick24
eq_field page_entropy_final "$page_cy" entropy_rad_final "$oplog" clifford_entropy_final
eq_field page_rises "$page_cy" page_curve_rises "$oplog" clifford_page_rises
eq_field page_falls "$page_cy" page_curve_falls "$oplog" clifford_page_falls
eq_field scrambler_secret_qubits "$scr_cy" secret_qubits "$oplog" hp_secret_qubits
eq_field scrambler_decoder_bits "$scr_cy" decoder_output_bits "$oplog" hp_recovered_qubits
eq_field scrambler_rewind_bit_exact "$scr_cy" enc_rewind_bit_exact "$oplog" hp_recovery_ok
echo "operational_crosschecks $n" >> "$cross"
echo "result ok" >> "$cross"
assert_line "$cross" "operational_crosschecks 13"
assert_line "$cross" "result ok"

echo "PASS operational physics: RT min-cut area 342->2850->horizon plateau 2970 at |A|=11 as two symmetric horizon legs (Dinic exact, consistent hyperbolic Ollivier-Ricci mean 0.079015; no-horizon control area 3014, no plateau); Clifford stabilizer Page curve 8->16->8->0 with turnover 16; Hayden-Preskill decoder recovered 8/8 bits from 24 radiation qubits; 13 .cy cross-checks"
echo "== prove_operational PASS =="
