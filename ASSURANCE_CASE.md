# HOLOGRAM-REV Assurance Case

This assurance case maps every `.cy` kernel and verification artifact in `hologram-rev` to NASA-STD-7009A (Models and Simulations Credibility Assessment) and NASA NPR 7150.2D (NASA Software Engineering Requirements, Class A/B). The machine-readable companion is `nasa_compliance.json`. This document is evidence and mapping, not a statement of NASA certification or flight qualification.

## 1. Scope and configuration

- Software under assessment: exact-reversible AdS/CFT bulk reconstruction, Page-curve evaporation, Yao-garbled Hayden-Preskill decoding, and a two-shard boundary mesh.
- Kernel sources: `src/ads_cft.cy`, `src/page_curve.cy`, `src/scrambler_unitary.cy`, `src/ads_mesh.cy` (generated from `tools/gen_hologram.rs`).
- Configuration lock: deterministic seed `SEED=0x4E41534152455631`; all generated sources, fixtures, vectors, and VM wrappers are reproduced byte-for-byte by `make gen` and checked by `tests/prove_static_bounds.sh`.
- Audit and provenance: `artifacts/audit/SHA256SUMS.txt`, `artifacts/provenance/manifest.sha256`, `artifacts/provenance/chain.tsv`, and `artifacts/provenance/root.sha256`.

## 2. NPR 7150.2D Class A/B mapping

| Requirement | Implementation | Evidence |
| --- | --- | --- |
| Zero dynamic heap allocation | All Coyote kernels use fixed lanes and static fields. Static analyzer scans generated sources for `malloc`/`calloc`/`realloc`/`free`/`Vec`/`Box` tokens. The CCSDS parser core is `#![no_std]` and its object has zero undefined heap symbols. | `artifacts/logs/static_bounds.log`: `dynamic_alloc 0`, `fixed_memory_ok 1`; `artifacts/logs/ccsds_verify.log`: `zero_alloc_symbols 0`; `nm -u build/ccsds_core_nostd.o` is empty for malloc/free. |
| Bounded loop counts, T = 64 hard static upper bound | Every kernel loop is statically bounded; `tools/static_bounds.rs` parses each loop and rejects bounds above 64. Observed maximum is 32. | `artifacts/logs/static_bounds.log`: `t_static_bound 64`, `max_loop_bound 32`, `bounded_loops_ok 1`, `unbounded_loops 0`. |
| 100% MC/DC-equivalent branch coverage across reversible paths | All seven reversible functions are straight-line, branchless rotation-pair networks (`rev_fn_branches 0`, `rev_fn_loops 0`). A branchless reversible path has no data-dependent branch outcomes to miss, which is the MC/DC-equivalent condition. Host-side invariant reporting is covered by deterministic fixtures and both forward and `uncall` paths. | `artifacts/logs/static_bounds.log`: `branchless_rev_fns 1`, `branch_coverage_mcdc_equivalent 100`; `artifacts/logs/*_revcheck.log`: `max|Δ| 0.000000`; three-plane parity in `artifacts/logs/prove_verilog.out`. |
| Configuration management and traceability | Bidirectional matrix in `docs/TRACEABILITY.md` from `requirements.tsv`; each row is checked by `tools/trace_gate.rs` against design symbol, proof script, evidence file, and assertion. | `artifacts/logs/trace_gate.log`: `trace_unlinked 0`; `make prove_traceability`. |
| Offline auditability | Audit bundle verified with `shasum -a 256 -c` and an offline SHA-256 hash chain over sources, logs, certificates, and audit root. | `artifacts/logs/verify_audit.log`: `PASS verify_audit`; `artifacts/logs/provenance.log`: `provenance_offline_verify 1`, `tamper_detected 1`. |

## 3. NASA-STD-7009A mapping

### 3.1 Verification

- Bit-exact three-plane parity: structural Verilog simulation equals the Coyote VM equals the bare ANE HWX/e5rt execution for every checked kernel function, with 0 ULP numerical drift and exact integer equality.
- Structural Verilog has exactly one `assign` per gate and zero behavioral constructs (`always`/`initial`).
- `coyote-apple revcheck` proves `inv ∘ f = id` with `max|Δ| 0.000000` on every reversible pair.
- `rev_emit` reports `garbage_bits_max 0` and `landauer_floor_joules 0.0` (`0.000e0 J`).
- Evidence: `artifacts/logs/prove_verilog.out`, `artifacts/certs/*_energy_cert.json`, `artifacts/logs/*_revcheck.log`.

### 3.2 Validation

- Exact discrete Ryu-Takayanagi entanglement-wedge bounds and energy invariants are checked over 100,000 cycles in `tools/static_bounds.rs`; energy drift and discrete symplectic volume drift are exactly zero.
- `ads_cft`: RT area starts at 24, after bulk/RT step remains bounded, energy is conserved (`energy_initial 1389`, `energy_final 1389`, `energy_delta 0`).
- `page_curve`: entropy rises 8 -> 16 at Page time 16, then falls 16 -> 8 -> 0, with `unitarity_preserved true` and `energy_delta 0`.
- `ads_mesh`: 128 qubits in two shards, 16-lane seam `seam_state_max_delta 0`, SHA-256 mutual witness verified, single-bit tamper detected.
- Evidence: `artifacts/logs/static_bounds.log` (`validation_cycles 100000`, `validation_energy_drift 0`, `symplectic_volume_drift 0`, `ryu_takayanagi_bounds_ok 1`), `artifacts/logs/page_curve_run.log`, `artifacts/logs/ads_mesh_run.log`, `artifacts/logs/ads_mesh_witness.log`.

### 3.3 Uncertainty quantification (UQ)

- Epistemic numerical error floor is `0.000e0`: kernels are exact integer reversible maps. No floating-point operations occur inside the `.cy` kernels, so IEEE-754 non-associativity across heterogeneous flight processors is eliminated.
- Deterministic seed lock `0x4E41534152455631`; generator and VM replay are byte-identical on re-run.
- TMR/SEU campaign: triplicate structural cones with majority voters and scrub flags; 1000 single-lane SEUs corrected in 0 extra clock cycles, 0 silent data corruptions (SDC). Multi-bit upsets on `ads_mesh.cy` raise `E_WITNESS_TAMPER` and restore the last attested checkpoint via `uncall` rollback.
- CCSDS 133.0-B-2 framing: 17 packets with 6-byte Primary Header, 6-byte CUC timecode, APID/sequence/tick fields, ISO/IEC 13239 CRC-16-CCITT all valid, zero-copy zero-heap parser core.
- Evidence: `artifacts/logs/tmr_seu.log`, `artifacts/seu_scrub.json`, `artifacts/logs/ccsds_verify.log`, `artifacts/logs/gate7.log`, `artifacts/logs/gate8.log`.

## 4. Radiation-hardened TMR RTL

- `tools/verilog_export` `emit ... --tmr` emits triplicate structural logic cones (`r0_g*`, `r1_g*`, `r2_g*`), per-output majority voters, `scrub_*` disagreement flags, and `tmr_scrub_flag`. No behavioral constructs are emitted.
- TMR targets for `scrambler_unitary.cy` (`cft_scramble`, `hp_decode`) and `ads_mesh.cy` (`shard_a_step`, `shard_b_step`) are emitted to `artifacts/verilog/*_tmr.v`.
- SEU campaign: `tests/inject_seu.rs` flips random state bits mid-flight in the structural gate-IR simulation of the TMR netlist. Results: 1000/1000 single-lane upsets corrected, 0 extra clock cycles, 0 SDC. MBU campaign: 64/64 multi-bit upsets on `ads_mesh` detected with `E_WITNESS_TAMPER`, 64/64 exact rollback restorations.
- Honest limitation: `iverilog` was not installed on this build host, so the 1000-upset campaign ran with the pure-Rust structural TMR simulator over the same gate IR. The TMR Verilog is emitted for simulation with iverilog/Vivado/rad-hard FPGA toolchains.

## 5. CCSDS Space Packet and flight bus framing

- Standard: CCSDS 133.0-B-2 Space Packet Protocol with 6-byte Primary Header and 6-byte CUC timecode, wrapping `ads_mesh` Shard_A/Shard_B witness messages and telemetry.
- APIDs: `0x0A1` Shard_A witness, `0x0A2` Shard_B witness, `0x0A3` telemetry summary.
- Checksum: ISO/IEC 13239 CRC-16-CCITT (self-test `0x906E`); 17/17 packets valid, sequence contiguous, timecodes deterministic.
- Parser: `tools/ccsds_core.rs` is `#![no_std]`, operates on borrowed slices with zero payload copies; the compiled object has zero heap symbols.

## 6. Gate summary

| Gate | Check | Receipt |
| --- | --- | --- |
| 1 | `ads_cft` bulk reconstruction and RT ledger | `artifacts/logs/ads_cft_run.log` |
| 2 | `page_curve` evaporation, turnover, unitarity | `artifacts/logs/page_curve_run.log` |
| 3 | `scrambler_unitary` enc_rev and ANE < 50 us | `artifacts/logs/scrambler_unitary_run.log`, `artifacts/logs/scrambler_unitary_enc_rev.log` |
| 4 | `ads_mesh` seam, SHA-256 witness, tamper | `artifacts/logs/ads_mesh_run.log`, `artifacts/logs/ads_mesh_witness.log` |
| 5 | ANE single-tick and 10k tail latency | `artifacts/ane/scrambler_unitary_base_latency.log` |
| 6 | Structural Verilog and three-plane parity | `artifacts/logs/prove_verilog.out` |
| 7 | Radiation TMR and SEU scrub | `artifacts/logs/gate7.log`, `artifacts/logs/tmr_seu.log` |
| 8 | CCSDS + NASA-STD-7009A bundle | `artifacts/logs/gate8.log`, `nasa_compliance.json` |

## 7. Limitations and independence

- This is a self-contained verification package; independent IV&V must re-run `make flight-gates` and `make audit` on the target host in an air-gapped facility.
- No claim is made that these discrete exact-integer models replace continuum numerical relativity or hardware radiation testing.
- `ffmpeg` is used only for final MP4 encoding and decode checks; no Python or CoreML is used.
