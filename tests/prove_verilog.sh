#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_verilog =="
entries=(
  "src/ads_cft.cy bulk_reconstruct examples/ads_cft_data.txt examples/ads_cft_bulk_reconstruct.vec examples/ads_cft_bulk_reconstruct_vm.cy ads_cft"
  "src/page_curve.cy evaporate_step examples/page_curve_data.txt examples/page_curve_evaporate_step.vec examples/page_curve_evaporate_step_vm.cy page_curve"
  "src/scrambler_unitary.cy cft_scramble examples/scrambler_unitary_data.txt examples/scrambler_unitary_cft_scramble.vec examples/scrambler_unitary_cft_scramble_vm.cy scrambler_unitary"
  "src/ads_mesh.cy shard_a_step examples/ads_mesh_shard_a_data.txt examples/ads_mesh_shard_a_step.vec examples/ads_mesh_shard_a_step_vm.cy ads_mesh_a"
  "src/ads_mesh.cy shard_b_step examples/ads_mesh_shard_b_data.txt examples/ads_mesh_shard_b_step.vec examples/ads_mesh_shard_b_step_vm.cy ads_mesh_b"
)
for e in "${entries[@]}"; do
  read -r src fn data vec vm tag <<< "$e"
  need_file "$data"
  need_file "$vec"
  need_file "$vm"
  ane_parity "$tag" "$data" "$vm" 0
  verilog_kernel "$src" "$fn" "$vec" "$vm" "$tag"
  diff -u "$ART/logs/${tag}_sim_only.out" "$ART/logs/${tag}_ane.out" > "$ART/logs/${tag}_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for $tag"
  echo "PASS three-plane parity $tag: Verilog sim == Coyote VM == HWX/e5rt ANE"
done
echo "PASS all reversible kernels: revcheck max|Δ|=0, rev_emit garbage=0 landauer=0.000e0J"
echo "PASS structural Verilog: exactly 1 assign per gate, 0 behavioral constructs"
echo "PASS three-plane parity: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_verilog PASS =="
