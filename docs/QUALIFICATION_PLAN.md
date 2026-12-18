# HOLOGRAM-REV Qualification and Certification Path

`hologram-rev` is reproducible verification and validation evidence. It does not claim a NASA certification or a flight qualification. This plan lists the concrete external activities that turn the evidence package into a qualified flight item.

## 1. Independent verification and validation (IV&V)

1. Transfer the repository to an air-gapped IV&V host with no network route.
2. Verify the delivered SHA-256 manifest offline:
   `./build/provenance verify . artifacts/provenance`
3. Verify the audit bundle:
   `cd artifacts/audit && shasum -a 256 -c SHA256SUMS.txt`
4. Rebuild the EDA dependency offline:
   `make iverilog` (source: `third_party/iverilog-12_0-src.tar.gz`).
5. Re-run every gate and the audit:
   `make flight-gates && make audit`
6. Confirm the seed lock `0x4E41534152455631` and compare `artifacts/provenance/root.sha256`, `artifacts/seu_scrub.json`, `artifacts/logs/iverilog_tmr.log`, and `artifacts/audit/SHA256SUMS.txt` against the delivered values.
7. Independent reviewer signs an IV&V closure record that maps each row of `requirements.tsv` and `docs/TRACEABILITY.md` to reviewed evidence.

## 2. Software assurance (NPR 7150.2D Class A/B)

- Run `tests/prove_static_bounds.sh` and review the static loop bounds (`T <= 64`), branchless reversible paths, fixed lane allocation, and 100,000-cycle invariant validation.
- Review the hazard and failure analysis for the `ads_mesh` seam and `E_WITNESS_TAMPER` rollback path.
- Confirm zero undefined allocator symbols with `tests/prove_zero_alloc.sh`.
- Establish configuration control for seeded generator outputs and pin the audit root in the project change record.
- Complete the NASA center's software classification, safety, and mission-assurance review; this repository supplies evidence input only.

## 3. RTL implementation and timing closure

1. Import the emitted TMR modules into the target rad-hard toolchain (Microchip RTG4, Xilinx XQRKU060, or NanoXplore BRAVE).
2. Apply vendor synthesis constraints and run static timing analysis at the target clock.
3. Run vendor netlist simulation with the generated testbench plus a gate-level netlist.
4. Generate place-and-route reports (timing, area, power, clock/reset, routing congestion) and archive them in the mission configuration index.
5. Review voter placement and single-event transient (SET) filtering; the current TMR model covers single-event upsets on one replica wire, not analog SET/clock-domain faults.

## 4. Radiation test campaign (external accredited facility)

- Part and lot selection with radiation hardness assurance (RHA) plan.
- Total ionizing dose (TID): target 100 krad(Si) minimum (or mission requirement); biased and unbiased irradiation, functional and parametric checks at dose steps and post-anneal.
- Single-event effects (SEE): heavy-ion and proton campaigns; measure SEL, SEU, MBU, and SET cross-sections versus LET/energy; verify the majority voter and scrub logic at the device output pins.
- Destructive single-event gate rupture (SEGR) and single-event burnout (SEB) assessment for selected devices.
- Radiation test report with cross-section curves, rate predictions, and waiver or mitigation records.

## 5. CCSDS / flight interface integration

- Verify the CCSDS 133.0-B-2 packet stream against the mission cFS/ground decoder in a hardware-in-the-loop bench.
- Confirm APID allocation, sequence accounting, CUC epoch/timecode configuration, and CRC-16-CCITT settings with the mission interface control document.
- Run end-to-end witness exchange over the mission bus at the specified rate and archive captures.

## 6. Acceptance record

A qualified flight item needs signed records for IV&V closure, software assurance, timing closure, radiation testing, interface verification, and configuration control. Those records are produced by the mission's assurance organization and accredited laboratories; `hologram-rev` provides the reproducible evidence inputs for them.
