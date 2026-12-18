# hologram-rev

Exact-reversible AdS/CFT holographic bulk reconstruction and black-hole Page-curve unitarity proof suite, hardened with aerospace flight-grade verification gates. Pure Rust + `coyote-apple` (`.cy`) kernels with no Python, no CoreML, and no external scientific libraries.

- `ads_cft.cy`: boundary CFT scrambler, bulk reconstruction, Ryu-Takayanagi minimal-surface ledger.
- `page_curve.cy`: 16 Hawking radiation cells, 8 horizon cells, reversible evaporation and Page turnover.
- `scrambler_unitary.cy`: Hayden-Preskill secret scrambling, Hawking extraction, Yao garbled `cft_scramble`/`hp_decode` (`enc_rev`), backward `uncall` recovery.
- `ads_mesh.cy`: 128-qubit two-shard boundary mesh with 16-lane seam, SHA-256 mutual witness, single-bit tamper detection.

Flight-grade additions:

- `ASSURANCE_CASE.md` + `nasa_compliance.json`: mapping to NASA-STD-7009A and NPR 7150.2D Class A/B.
- `docs/TRACEABILITY.md`: machine-checked bidirectional requirements matrix (`requirements.tsv`).
- `tools/static_bounds.rs`: fixed lanes, no dynamic allocation, loop bound `T <= 64`, branchless reversible paths (100% MC/DC-equivalent), 100,000-cycle exact invariant validation, deterministic seed lock `0x4E41534152455631`.
- `tools/verilog_export ... --tmr`: triplicate structural cones, majority voters, `tmr_scrub_flag` for radiation-hardened FPGA flows.
- `tools/tmr_tb.rs` + `tools/build_iverilog.sh`: Icarus Verilog 12.0 Gate 7 testbench (1,000 forced-wire upsets, baseline and scrub-flag checks) and offline build from vendored `third_party/iverilog-12_0-src.tar.gz`.
- `tests/inject_seu.rs`: 1,000 single-lane SEU campaign (0 SDC, 0 extra cycles) and `ads_mesh` MBU `E_WITNESS_TAMPER` + checkpoint rollback.
- `tools/static_alloc.rs` + `tests/prove_zero_alloc.sh`: fixed 1024 MiB static `.bss` arena for all 12 flight host binaries; zero undefined allocator symbols in them and the no_std CCSDS core.
- `tools/ccsds_core.rs` / `tools/ccsds_frame.rs`: CCSDS 133.0-B-2 Space Packet framing with 6-byte Primary Header, 6-byte CUC timecode, APID/sequence/tick fields, ISO/IEC 13239 CRC-16-CCITT, zero-copy no_std parser core.
- `tools/provenance.rs`: offline SHA-256 manifest + hash chain with tamper detection; `tools/vendor/`, `third_party/`, and `.cargo/config.toml` support air-gapped IV&V builds.
- `docs/QUALIFICATION_PLAN.md`: external certification, place-and-route, radiation test, and CCSDS integration steps that remain outside this repository's IV&V boundary.
- `tools/operational_physics.rs` + `tests/prove_operational.sh`: pure-Rust operational physics engine: explicit Poincare-disk hyperbolic graph with discrete Ollivier-Ricci curvature and exact Dinic RT min-cuts, a 32-qubit Clifford/stabilizer fast scrambler computing `S(A)=rank_2(G_A)-|A|` with a genuine Page turnover, and a synthesized Clifford Hayden-Preskill decoder recovering secret qubits from radiation.

## Build and prove

```sh
make build                  # pure-Rust tools + ANE/Verilog helpers
make iverilog               # offline build of Icarus Verilog 12.0 from vendored source
make gen                    # regenerate src/*.cy, fixtures, vectors, VM wrappers
make prove_operational      # hyperbolic RT min-cut, Clifford Page curve, Hayden-Preskill decoder
make prove                  # operational physics + 8-gate harness + receipts + traceability + audit + provenance
make tmr-verilog            # emit TMR RTL for scrambler_unitary.cy and ads_mesh.cy
make flight-gates           # prove + tmr-verilog + iverilog Gate 7 + Gate 8
make audit                  # receipts + provenance + traceability + SHA256SUMS audit
```

Individual targets: `prove_operational`, `prove_ads_cft`, `prove_page_curve`, `prove_scrambler_unitary`, `prove_ads_mesh`, `prove_ane_latency`, `prove_verilog`, `tmr-verilog`, `prove_tmr_seu`, `prove_zero_alloc`, `prove_gate8`, `prove_static_bounds`, `prove_fault_injection`, `prove_ccsds`, `prove_provenance`, `prove_traceability`, `demo`, `demo_1080`, `demo_hq`, `audit_bundle`, `verify_audit`, `update_receipts`, `iverilog`.

`make prove_operational` runs the operational physics engine and cross-validates it against the `.cy` reversible kernels. `make prove` runs `prove_operational`, then `tests/prove_hologram.sh` (Gates 1-8, fail-closed), and updates the receipts block below from `artifacts/`.

## Operational physics (`make prove_operational`)

`tools/operational_physics.rs` is a pure-Rust operational engine (no Python, no CoreML, no external crates). It is separate from the exact-integer `.cy` verification kernels and adds:

- **Hyperbolic tensor-network RT graph** (`tools/operational_physics.rs`, `min_cut_for_interval`): 32 boundary sites, 8 radial-angular layers on a Poincare disk (`rho_out=3.0`, horizon `rho=0.5`), 256 nodes, 928 edges (896 cuttable). Edge capacities are scaled hyperbolic lengths; discrete Ollivier-Ricci curvature uses one consistent metric (scaled hyperbolic edge length for all-pairs shortest-path transport costs and the edge-length denominator): mean `0.079015`, min `-0.450000`, max `0.500000`, `32.14%` of edges negative. Exact Dinic max-flow/min-cut gives RT areas: `|A|=1 -> 342`, `|A|=10 -> 2850`, then a topology phase transition at `|A|=11`: the minimal surface jumps onto the horizon (area `2970`, `6` horizon edges) and stays on that plateau through `|A|=21`, before the complement cut takes over. Each plateau cut is verified as two equal boundary-to-horizon legs (21 edges, cost `1485`, 3 horizon edges per leg); complement symmetry, rotational invariance, and max-flow equals cut capacity hold on all 31 intervals. A no-horizon control (horizon edges forbidden) gives `|A|=11` area `3014` and no plateau.
- **Clifford / stabilizer Page curve** (`run_page_curve`, `entropy_of_subset`): 32-qubit stabilizer state with a deterministic `H`/`S`/`CNOT` brickwork fast scrambler and Hawking radiation qubit extraction. Bipartite von Neumann entropy is computed directly as `S(A)=rank_2(G_A)-|A|` at every tick: `0..8..16..8..0` with turnover tick `16`, peak entropy `16`, final entropy `0`; stabilizer commutativity and rank are checked every tick.
- **Hayden-Preskill Clifford recovery** (`attempt_hp`, `synth_decoder`): 8 secret qubits are scrambled with 24 ancilla qubits; from 24 emitted radiation qubits (8 left in the black hole), the decoder cleans all 8 logical Z and X representatives into the radiation, synthesizes a 437-gate Clifford decoder (including swap/sign correction), applies it to the stabilizer state, measures 8 deterministic outputs, and recovers `10110010` exactly (`8/8`). The below-threshold 8-qubit radiation control fails, and the result cross-checks 13 fields against `ads_cft.cy`, `page_curve.cy`, and `scrambler_unitary.cy` (including `revcheck --tol 0` `max|Δ| 0.000000`).

This operational engine is a discrete tensor-network/stabilizer calculation, not a continuum general-relativity solver or a semiclassical QFT-in-curved-spacetime simulation.

## Gate layout

| Gate | Check |
| --- | --- |
| 1 | `ads_cft`: bulk reconstruction, RT ledger, energy delta 0, ANE parity |
| 2 | `page_curve`: reversible evaporation, Page turnover, unitarity, ANE parity |
| 3 | `scrambler_unitary`: Yao garbled `enc_rev`, 0 wrong-key collisions, ANE single tick < 50 us |
| 4 | `ads_mesh`: 128 qubits, 16-lane seam delta 0, SHA-256 mutual witness, tamper detected |
| 5 | ANE single-tick and 10,000-tick tail latency |
| 6 | structural Verilog (1 assign per gate, 0 behavioral) and three-plane parity |
| 7 | TMR RTL + Icarus Verilog 12.0 1000-upset simulation + gate-IR cross-check + MBU `E_WITNESS_TAMPER` + `uncall` rollback |
| 8 | CCSDS framing + zero-alloc symbols on 12 flight host binaries and no_std core + static bounds/MC/DC + traceability + SHA256SUMS + NASA-STD-7009A bundle |

## Receipts

<!-- RECEIPTS:BEGIN -->
### Measured receipts (generated from `artifacts/logs`)

| Kernel / proof | Measured |
| --- | --- |
| `ads_cft` bulk_reconstruct / ryu_takayanagi | 132108 gates, 32 lanes, RT area 24, energy delta 0, rewind max delta 0 |
| `page_curve` evaporate_step | 132108 gates, 16 radiation + 8 horizon cells, Page time 16, entropy 8->16->8->0, energy delta 0 |
| `scrambler_unitary` cft_scramble / hp_decode | 127463 gates, enc_rev 2 fns 0 wrong-key collisions, ANE single tick 45.459 us, p99 129.500 us (p50 86.041 us), zero garbage / 0.000e0 J |
| `ads_mesh` shard_a_step / shard_b_step | 301376 / 301376 gates, 128 qubits, seam delta 0, SHA-256 mutual witness, tamper detected 1 |
| Static bounds & MC/DC-equivalent | 224 fixed lanes / 1792 VM bytes, max loop bound 32 <= T=64, branchless rev fns, dynamic_alloc 0, 12/12 flight host binaries zero undefined allocator symbols |
| TMR / SEU campaign | 3x replicated cones, 1000/1000 single-lane SEUs corrected in gate-IR and Icarus Verilog 12.0 (0 extra cycles, 0 SDC), 64/64 MBUs flagged E_WITNESS_TAMPER, SDC 0 |
| CCSDS 133.0-B-2 | 17 packets, 6-byte primary header + 6-byte CUC timecode, 17/17 CRC-16-CCITT, zero-copy parser, 0 heap symbols in no_std core |
| Operational RT min-cut (hyperbolic tensor graph) | Dinic exact max-flow on 256 nodes / 928 edges, Poincare rho 3.0, consistent hyperbolic Ollivier-Ricci mean 0.079015; area |A|=1 342, |A|=10 2850 -> horizon plateau 2970 at |A|=11 as two symmetric legs (21 edges, cost 1485, 3 horizon edges each); verified 1, no-horizon control |A|=11 area 3014 plateau_absent=1; max 2970 |
| Operational Clifford Page curve | N=32 stabilizer H/S/CNOT brickwork; S(A)=rank_2(G_A)-|A| ticks 8/16/24/32 = 8-16-8-0, turnover tick 16, peak 16 |
| Hayden-Preskill Clifford decoder | 8 secret qubits from 24 radiation qubits, Z/X logical rep cleaning, synthesized decoder 437 Clifford gates, recovered 8/8 bits (10110010), below-threshold fails, 13 .cy cross-checks |
| Offline provenance | SHA-256 manifest + hash chain + tamper detector verified offline (files/root in artifacts/logs/provenance.log) |
| 4K60 showcase film | `demo/hologram_rev_showcase_4k60.mp4`, 14519964 bytes, 3840x2160 60 fps 30 s AAC stereo |
<!-- RECEIPTS:END -->

## Showcase

- `demo/hologram_rev_showcase_4k60.mp4`: 3840x2160, 60 fps, 30 s, H.264 High + AAC stereo 48 kHz.
- `demo/hologram_rev_showcase.mp4`: 1920x1080, 30 fps, 30 s, transcoded from the 4K master.
- Scenes: AdS/CFT bulk reconstruction, Page curve, Hayden-Preskill scrambler/decoder, `ads_mesh` TMR/CCSDS/assurance.

## Honest scope

- The `.cy` kernels are exact-integer linear reversible maps over fixed fields. `coyote-apple check`, `revcheck --tol 0` (`max|Δ| 0.000000`), `rev_emit` (`garbage_bits_max 0`, `landauer_floor_joules 0.0`), and three-plane parity are verified for the functions and fixtures named in proof logs.
- The `.cy` Page curve and Ryu-Takayanagi quantities are discrete exact-integer verification/ledger models. `make prove_operational` adds a separate discrete hyperbolic tensor-network min-cut and stabilizer Clifford entropy/decoder calculation. Neither replaces continuum general-relativity or semiclassical curved-spacetime QFT simulation.
- `ASSURANCE_CASE.md` and `nasa_compliance.json` map evidence to NASA-STD-7009A and NPR 7150.2D objectives. They are reproducible IV&V evidence, not a NASA certification or flight qualification report; `docs/QUALIFICATION_PLAN.md` states the external certification, place-and-route, and radiation test steps.
- Gate 7 runs Icarus Verilog 12.0 built offline from `third_party/iverilog-12_0-src.tar.gz` (`make iverilog`) on the emitted structural TMR netlist: 1000 forced single-wire upsets give `errors=0`, `baseline_ok=1`, `scrub_flags=301`, 0 SDC, 0 extra cycles. `tests/inject_seu.rs` runs the gate-IR cross-check and also verifies MBU tamper rollback.
- All 12 flight host binaries (10 `rustc` tools, `hologram-verilog`, `hologram-ane`) use a fixed 1024 MiB static `.bss` arena (`tools/static_alloc.rs`) with defined `malloc`/`calloc`/`realloc`/`free` and zero undefined allocator symbols. The `#![no_std]` CCSDS core object also has zero heap symbols. The demo renderer and operational physics engine are validation/presentation tools outside the flight build.
- ANE latency is measured on this Mac's bare `HWX`/`e5rt` path with wired `IOSurface` buffers (`external_model_runtime 0`); single-tick < 50 us is measured, the 10,000-tick bench uses wider tail gates.
- No Python, CoreML, or external scientific library is used in kernels, proofs, generator, witnesses, Verilog/TMR, CCSDS, provenance, operational physics, or renderer. `ffmpeg` is used only for final MP4 encoding and decode checks.
