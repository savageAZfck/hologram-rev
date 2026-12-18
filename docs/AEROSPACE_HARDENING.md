# HOLOGRAM-REV Aerospace / Flight-Grade Hardening

This package adds flight-grade verification layers on top of the exact-reversible `hologram-rev` kernels. It maps evidence to NASA-STD-7009A and NPR 7150.2D Class A/B, emits radiation-hardened TMR Verilog, wraps witness traffic in CCSDS 133.0-B-2 packets, and provides an offline IV&V reproducibility kit.

## Build and gates

```sh
make build                 # all pure-Rust tools + ANE/Verilog helpers
make iverilog              # offline build of Icarus Verilog 12.0 from third_party source
make gen                   # deterministic kernel/fixture generation
make tmr-verilog           # emit triplicated TMR RTL with voters + scrub flags
make prove                 # 8-gate harness + receipts + audit + provenance
make flight-gates          # prove + TMR emission + Gate 7 iverilog + Gate 8 flight checks
make audit                 # receipts + provenance + traceability + SHA256SUMS audit
```

## Gate layout

1. `tests/prove_ads_cft.sh`: exact bulk reconstruction + Ryu-Takayanagi ledger + ANE parity.
2. `tests/prove_page_curve.sh`: reversible evaporation, Page turnover, unitarity + ANE parity.
3. `tests/prove_scrambler_unitary.sh`: Yao garbled `cft_scramble`/`hp_decode` (`enc_rev`), exact rewind, ANE single tick under 50 us.
4. `tests/prove_ads_mesh.sh`: 2-shard boundary mesh, 16-lane seam continuity, SHA-256 mutual witness, tamper detection.
5. `tests/prove_ane_latency.sh`: single-tick and 10,000-tick tail latency on bare e5rt with wired IOSurface buffers.
6. `tests/prove_verilog.sh`: structural Verilog, energy certificates, three-plane parity (Verilog == VM == ANE).
7. `tests/prove_tmr_seu.sh`: TMR RTL emission, Icarus Verilog 12.0 simulation with 1000 forced single-lane upsets, gate-IR cross-check, MBU `E_WITNESS_TAMPER` + `uncall` rollback.
8. `tests/prove_gate8.sh`: CCSDS framing, zero-alloc symbol check on all 12 flight host binaries and no_std core, static bounds/MC/DC, traceability, SHA256SUMS, NASA-STD-7009A bundle.

`tests/prove_hologram.sh` runs Gates 1-8 in order and fails closed on any missing assertion.

## Operational physics validation

`make prove_operational` runs `tools/operational_physics.rs` (pure Rust, no external crates) and `tests/prove_operational.sh`. It builds a 32-boundary-site, 8-layer Poincare-disk hyperbolic tensor-network graph with discrete Ollivier-Ricci curvature on one consistent hyperbolic shortest-path metric (mean 0.079015, min -0.450000, max 0.500000, 32.14% negative edges), solves exact Dinic max-flow/min-cut RT surfaces (area 342 at |A|=1, 2850 at |A|=10, horizon phase transition at |A|=11 with area 2970 and 6 horizon edges), and verifies the |A|=11..21 plateau as two equal boundary-to-horizon legs (21 edges, cost 1485, 3 horizon edges each) with complement symmetry and a no-horizon control (|A|=11 area 3014, no plateau). It computes the 32-qubit Clifford/stabilizer Page curve from `S(A)=rank_2(G_A)-|A|` (8 -> 16 -> 8 -> 0, turnover tick 16), and executes a synthesized Hayden-Preskill Clifford decoder recovering 8/8 secret bits from 24 radiation qubits. It cross-validates 13 fields against the `.cy` reversible kernels (`ads_cft.cy`, `page_curve.cy`, `scrambler_unitary.cy`, including `revcheck --tol 0` `max|Δ| 0.000000`).

This is a discrete operational model, not a continuum general-relativity or semiclassical QFT-in-curved-spacetime simulation. The engine is the second Rust tool outside the 12-binary flight zero-heap gate (the demo renderer is the other).

## Deterministic static bounds and seed lock

- Seed: `0x4E41534152455631` ("NASA REV1").
- `tools/static_bounds.rs` computes fixed lane/state bytes, rejects dynamic allocation tokens in `.cy` sources, verifies every loop has a numeric bound <= 64, verifies reversible functions are branchless, and simulates 100,000 cycles checking exact energy/symplectic volume drift 0.
- `tests/prove_static_bounds.sh` also regenerates all kernels into two fresh directories and compares byte-for-byte, and re-runs a kernel twice comparing logs.

## TMR RTL and SEE injection

`tools/verilog_export emit <netlist.json> <out.v> [fn] --tmr` emits three independent structural cones (`r0_g*`, `r1_g*`, `r2_g*`), majority-voter output assigns, scrub wires, and `tmr_scrub_flag`, with zero `always`/`initial` blocks.

`tests/inject_seu.rs` is a pure-Rust fault injector:

- Evaluates the structural TMR netlist under deterministic random single-lane upsets sampled from the seed lock.
- Checks majority-voter output equals the golden datapath, reporting `seu_corrected`, `seu_correction_latency_cycles 0`, `silent_data_corruptions`.
- Injects multi-bit upsets into `ads_mesh` shard state, checks SHA-256 witness mismatch, reports `E_WITNESS_TAMPER`, and restores via attested checkpoint rollback.
- Writes `artifacts/seu_scrub.json`.

Icarus Verilog 12.0: `make iverilog` builds it offline from `third_party/iverilog-12_0-src.tar.gz` (pre-generated parser files; only make and a C++ compiler are needed) into `.tools/iverilog`. `tools/tmr_tb.rs` generates a testbench that forces 1000 random replica wires in the emitted structural netlist and checks majority-voted outputs each trial. Measured: `IVERILOG_TMR upsets=1000 errors=0 scrub_flags=301 baseline_ok=1`, 0 SDC, 0 extra cycles. The pure-Rust gate-IR campaign runs as a cross-check and also covers `ads_mesh` MBU rollback.

## CCSDS 133.0-B-2 framing

- `tools/ccsds_core.rs`: `#![no_std]`-compatible packet encoder, CRC-16-CCITT (ISO/IEC 13239, init `0xFFFF`, reflected `0x8408`, xorout `0xFFFF`, self-test `0x906E`), zero-copy parser returning a borrowing `PacketView`.
- `tools/ccsds_core_nostd.rs`: `#![no_std]` wrapper compiled to `build/ccsds_core_nostd.o`; `nm -u` has zero malloc/calloc/realloc/free symbols.
- `tools/ccsds_frame.rs`: frames `ads_mesh` Shard_A APID `0x0A1`, Shard_B APID `0x0A2`, telemetry APID `0x0A3` with 6-byte Primary Header, 6-byte CUC timecode, deterministic tick timestamps, sequence counters, and trailing CRC-16.

## Static arena and zero-heap symbols

- `tools/static_alloc.rs` provides a fixed 1024 MiB `.bss` arena. It implements `GlobalAlloc` and exports `malloc`/`calloc`/`realloc`/`free` (`free` is a no-op), so libc allocation references resolve to the fixed arena instead of a dynamic heap.
- `tests/prove_zero_alloc.sh` checks all 12 flight host binaries: the 10 `rustc` tools plus `hologram-verilog` and `hologram-ane`. Each has 0 undefined `_malloc`/`_calloc`/`_realloc`/`_free` symbols and defines the static-arena symbols.
- `build/ccsds_core_nostd.o` remains `#![no_std]` with 0 undefined heap symbols.
- The demo renderer (`render_hq`) is a presentation tool and `operational_physics` is a validation/analysis tool; both are excluded from the flight zero-heap gate, which covers the 12 flight host binaries and the no_std CCSDS core.

## Offline provenance and IV&V kit

- `tools/provenance.rs build|verify` creates/checks a sorted SHA-256 manifest and a chained SHA-256 transcript over sources, docs, fixtures, proof logs, certificates, CCSDS packets, and audit roots; `verify` also runs an in-memory tamper test.
- `tools/trace_gate.rs` checks `requirements.tsv` bidirectionally and emits `docs/TRACEABILITY.md`.
- `tests/audit_bundle.sh` packages the audit directory and `tests/verify_audit.sh` checks `shasum -a 256 -c`.
- Cargo dependencies for the ANE and Verilog helper tools are vendored under `tools/vendor` with `.cargo/config.toml`, so `make flight-gates && make audit` can run without network access on an IV&V host.

## Certification and qualification boundary

- This is reproducible IV&V evidence and assurance mapping, not a NASA certification or flight qualification report. `docs/QUALIFICATION_PLAN.md` lists the external certification, place-and-route, and radiation test steps.
- TMR RTL targets are emitted structural Verilog; vendor place-and-route timing/area and physical SEE (heavy-ion/proton) and TID testing remain external accredited-laboratory activities.
- The Page curve and Ryu-Takayanagi quantities are discrete exact-integer models, not continuum GR simulations.
