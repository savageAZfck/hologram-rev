#!/usr/bin/env bash
# HOLOGRAM-REV 8-gate flight/correctness harness.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export COYOTE="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
ART="${ARTIFACTS:-$ROOT/artifacts}"
mkdir -p "$ART/logs"

echo "================ HOLOGRAM-REV GATE 1: ADS/CFT ================"
bash tests/prove_ads_cft.sh
echo "================ HOLOGRAM-REV GATE 2: PAGE CURVE ================"
bash tests/prove_page_curve.sh
echo "================ HOLOGRAM-REV GATE 3: SCRAMBLER UNITARY ================"
bash tests/prove_scrambler_unitary.sh
echo "================ HOLOGRAM-REV GATE 4: ADS MESH ================"
bash tests/prove_ads_mesh.sh
echo "================ HOLOGRAM-REV GATE 5: ANE LATENCY ================"
bash tests/prove_ane_latency.sh
echo "================ HOLOGRAM-REV GATE 6: VERILOG / 3-PLANE PARITY ================"
set -o pipefail
bash tests/prove_verilog.sh 2>&1 | tee "$ART/logs/prove_verilog.out"
echo "================ HOLOGRAM-REV GATE 7: RADIATION TMR & SEU SCRUB ================"
bash tests/prove_tmr_seu.sh 2>&1 | tee "$ART/logs/gate7.log"
echo "================ HOLOGRAM-REV GATE 8: CCSDS + NASA-STD-7009A BUNDLE ================"
bash tests/prove_gate8.sh 2>&1 | tee "$ART/logs/gate8.log"
echo "ALL 8 HOLOGRAM-REV FLIGHT GATES PASS"
