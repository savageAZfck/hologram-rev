# HOLOGRAM-REV Aerospace / Flight-Grade Hardening

This package adds flight-grade verification layers on top of the exact-reversible `hologram-rev` kernels. It maps evidence to NASA-STD-7009A and NPR 7150.2D Class A/B, emits radiation-hardened TMR Verilog, wraps witness traffic in CCSDS 133.0-B-2 packets, and provides an offline IV&V reproducibility kit.

## Build and gates

```sh
make build                 # all pure-Rust tools + ANE/Verilog helpers
make gen                   # deterministic kernel/fixture generation
make tmr-verilog           # emit triplicated TMR RTL with voters + scrub flags
make prove                 # 8-gate harness + receipts + audit + provenance
make flight-gates          # prove + TMR emission + Gate 7/8 flight checks
make audit                 # receipts + provenance + traceability + SHA256SUMS audit
```

## Gate layout

1. `tests/prove_ads_cft.sh`: exact bulk reconstruction + Ryu-Takayanagi ledger + ANE parity.
2. `tests/prove_page_curve.sh`: reversible evaporation, Page turnover, unitarity + ANE parity.
3. `tests/prove_scrambler_unitary.sh`: Yao garbled `cft_scramble`/`hp_decode` (`enc_rev`), exact rewind, ANE single tick under 50 us.
4. `tests/prove_ads_mesh.sh`: 2-shard boundary mesh, 16-lane seam continuity, SHA-256 mutual witness, tamper detection.
5. `tests/prove_ane_latency.sh`: single-tick and 10,000-tick tail latency on bare e5rt with wired IOSurface buffers.
6. `tests/prove_verilog.sh`: structural Verilog, energy certificates, three-plane parity (Verilog == VM == ANE).
7. `tests/prove_tmr_seu.sh`: TMR RTL emission, 1000 single-lane SEU campaign, MBU `E_WITNESS_TAMPER` + `uncall` rollback.
8. `tests/prove_gate8.sh`: CCSDS framing, zero-alloc symbol check, static bounds/MC/DC, traceability, SHA256SUMS, NASA-STD-7009A bundle.

`tests/prove_hologram.sh` runs Gates 1-8 in order and fails closed on any missing assertion.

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

Host limitation: `iverilog` is not installed on the build host. The emitted TMR Verilog is structurally checked (cone wire counts, voters, scrub flags, no behavioral constructs) and the 1000-upset campaign uses the pure-Rust gate-IR simulator with identical gate semantics.

## CCSDS 133.0-B-2 framing

- `tools/ccsds_core.rs`: `#![no_std]`-compatible packet encoder, CRC-16-CCITT (ISO/IEC 13239, init `0xFFFF`, reflected `0x8408`, xorout `0xFFFF`, self-test `0x906E`), zero-copy parser returning a borrowing `PacketView`.
- `tools/ccsds_core_nostd.rs`: `#![no_std]` wrapper compiled to `build/ccsds_core_nostd.o`; `nm -u` has zero malloc/calloc/realloc/free symbols.
- `tools/ccsds_frame.rs`: frames `ads_mesh` Shard_A APID `0x0A1`, Shard_B APID `0x0A2`, telemetry APID `0x0A3` with 6-byte Primary Header, 6-byte CUC timecode, deterministic tick timestamps, sequence counters, and trailing CRC-16.

## Offline provenance and IV&V kit

- `tools/provenance.rs build|verify` creates/checks a sorted SHA-256 manifest and a chained SHA-256 transcript over sources, docs, fixtures, proof logs, certificates, CCSDS packets, and audit roots; `verify` also runs an in-memory tamper test.
- `tools/trace_gate.rs` checks `requirements.tsv` bidirectionally and emits `docs/TRACEABILITY.md`.
- `tests/audit_bundle.sh` packages the audit directory and `tests/verify_audit.sh` checks `shasum -a 256 -c`.
- Cargo dependencies for the ANE and Verilog helper tools are vendored under `tools/vendor` with `.cargo/config.toml`, so `make flight-gates && make audit` can run without network access on an IV&V host.

## Honest limits

- This is an assurance mapping and verification package, not a NASA certification.
- TMR RTL targets are emitted structural Verilog; vendor place-and-route timing/area and physical SEE testing remain external IV&V activities.
- The Rust std host CLIs use the standard runtime allocator for file I/O; the zero-heap symbol gate applies to the no_std CCSDS core object, and `.cy` kernels use fixed static lanes.
- The Page curve and Ryu-Takayanagi quantities are discrete exact-integer models, not continuum GR simulations.
