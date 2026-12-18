SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
COYOTE_APPLE ?= $(COYOTE)
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif
OUT_DIR ?= artifacts
AUDIT_DIR ?= artifacts/audit
DEMO_4K := demo/hologram_rev_showcase_4k60.mp4
DEMO_1080 := demo/hologram_rev_showcase.mp4
VERILOG := tools/verilog_export/target/release/hologram-verilog

.PHONY: all build gen fonts demo demo_1080 demo_hq prove flight-gates audit tmr-verilog iverilog \
        prove_ads_cft prove_page_curve prove_scrambler_unitary prove_ads_mesh \
        prove_ane_latency prove_verilog prove_tmr_seu prove_gate8 prove_hologram \
        prove_static_bounds prove_fault_injection prove_ccsds prove_provenance prove_traceability \
        prove_demo prove_demo_hq update_receipts audit_bundle verify_audit prove_zero_alloc prove_operational clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs artifacts/ccsds
	rustc -O -C panic=abort tools/gen_hologram.rs -o build/gen_hologram
	rustc -O -C panic=abort tools/hologram_witness.rs -o build/hologram_witness
	rustc -O -C panic=abort tools/static_bounds.rs -o build/static_bounds
	rustc -O -C panic=abort tools/fault_gate.rs -o build/fault_gate
	rustc -O -C panic=abort tools/provenance.rs -o build/provenance
	rustc -O -C panic=abort tools/trace_gate.rs -o build/trace_gate
	rustc -O -C panic=abort tools/json_check.rs -o build/json_check
	rustc -O -C panic=abort tools/ccsds_frame.rs -o build/ccsds_frame
	rustc --crate-type lib --emit=obj -C panic=abort -O tools/ccsds_core_nostd.rs -o build/ccsds_core_nostd.o
	rustc -O -C panic=abort tests/inject_seu.rs -o build/inject_seu
	rustc -O -C panic=abort tools/tmr_tb.rs -o build/tmr_tb
	rustc -O --edition 2021 tools/operational_physics.rs -o build/operational_physics
	rustc -O --edition 2021 demo/render_hq.rs -o build/render_hq
	cd tools/ane_hologram && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh tools/build_iverilog.sh

iverilog:
	bash tools/build_iverilog.sh

gen: build
	./build/gen_hologram "$(ROOT)" > /dev/null

fonts:
	@if [ ! -f demo/fonts/display.bin ] || [ ! -f demo/fonts/medium.bin ] || [ ! -f demo/fonts/mono.bin ]; then \
		swift demo/gen_font_atlas.swift demo/fonts; \
	fi

$(DEMO_4K): demo/render_hq.rs demo/hq/scenes.rs demo/hq/gfx.rs demo/hq/audio.rs | build
	@if [ ! -f demo/fonts/display.bin ] || [ ! -f demo/fonts/medium.bin ] || [ ! -f demo/fonts/mono.bin ]; then \
		swift demo/gen_font_atlas.swift demo/fonts; \
	fi
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render_hq $(DEMO_4K)
	FFMPEG="$(FFMPEG)" bash tests/prove_demo_hq.sh

demo: build $(DEMO_4K)

$(DEMO_1080): $(DEMO_4K) | build
	mkdir -p demo
	@if [ -n "$(FFMPEG)" ]; then \
		"$(FFMPEG)" -y -loglevel error -i $(DEMO_4K) -vf scale=1920:1080 -r 30 \
			-c:v libx264 -preset medium -crf 18 -profile:v high -pix_fmt yuv420p \
			-c:a aac -b:a 192k -ar 48000 -ac 2 -shortest -movflags +faststart $(DEMO_1080); \
	else echo "ffmpeg not found; set FFMPEG"; exit 1; fi
	FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh

demo_1080: build $(DEMO_1080)
demo_hq: demo

prove_ads_cft: build
	COYOTE="$(COYOTE)" bash tests/prove_ads_cft.sh

prove_page_curve: build
	COYOTE="$(COYOTE)" bash tests/prove_page_curve.sh

prove_scrambler_unitary: build
	COYOTE="$(COYOTE)" bash tests/prove_scrambler_unitary.sh

prove_ads_mesh: build
	COYOTE="$(COYOTE)" bash tests/prove_ads_mesh.sh

prove_ane_latency: build
	COYOTE="$(COYOTE)" bash tests/prove_ane_latency.sh

prove_verilog: build
	@mkdir -p artifacts/logs
	COYOTE="$(COYOTE)" bash -o pipefail -c 'bash tests/prove_verilog.sh 2>&1 | tee artifacts/logs/prove_verilog.out'

tmr-verilog: build
	@test -s artifacts/verilog/scrambler_unitary.net.json || $(COYOTE) rev_emit src/scrambler_unitary.cy --json > artifacts/verilog/scrambler_unitary.net.json
	@test -s artifacts/verilog/ads_mesh.net.json || $(COYOTE) rev_emit src/ads_mesh.cy --json > artifacts/verilog/ads_mesh.net.json
	$(VERILOG) emit artifacts/verilog/scrambler_unitary.net.json $(OUT_DIR)/verilog/scrambler_unitary_cft_scramble_tmr.v cft_scramble --tmr > artifacts/logs/scrambler_unitary_cft_scramble_tmr_emit.log
	$(VERILOG) emit artifacts/verilog/scrambler_unitary.net.json $(OUT_DIR)/verilog/scrambler_unitary_hp_decode_tmr.v hp_decode --tmr > artifacts/logs/scrambler_unitary_hp_decode_tmr_emit.log
	$(VERILOG) emit artifacts/verilog/ads_mesh.net.json $(OUT_DIR)/verilog/ads_mesh_shard_a_step_tmr.v shard_a_step --tmr > artifacts/logs/ads_mesh_shard_a_step_tmr_emit.log
	$(VERILOG) emit artifacts/verilog/ads_mesh.net.json $(OUT_DIR)/verilog/ads_mesh_shard_b_step_tmr.v shard_b_step --tmr > artifacts/logs/ads_mesh_shard_b_step_tmr_emit.log
	@echo "tmr_verilog_emitted 4"

prove_static_bounds: build
	COYOTE="$(COYOTE)" bash tests/prove_static_bounds.sh

prove_fault_injection: build
	COYOTE="$(COYOTE)" bash tests/prove_fault_injection.sh

prove_ccsds: build
	COYOTE="$(COYOTE)" bash tests/prove_ccsds.sh

prove_provenance: build
	COYOTE="$(COYOTE)" bash tests/prove_provenance.sh

prove_traceability: build
	COYOTE="$(COYOTE)" bash tests/prove_traceability.sh

prove_tmr_seu: build tmr-verilog
	COYOTE="$(COYOTE)" bash tests/prove_tmr_seu.sh

prove_gate8: build
	COYOTE="$(COYOTE)" bash tests/prove_gate8.sh

prove_zero_alloc: build
	bash tests/prove_zero_alloc.sh

prove_operational: build
	COYOTE="$(COYOTE)" bash tests/prove_operational.sh

prove_demo: build
	COYOTE="$(COYOTE)" bash tests/prove_demo.sh

prove_demo_hq: build
	COYOTE="$(COYOTE)" bash tests/prove_demo_hq.sh

update_receipts: build
	bash tests/update_readme_receipts.sh

audit_bundle: build
	bash tests/audit_bundle.sh

verify_audit: build
	bash tests/verify_audit.sh

prove_hologram: build
	COYOTE="$(COYOTE)" bash tests/prove_hologram.sh

prove: build demo demo_1080
	COYOTE="$(COYOTE)" bash tests/prove_operational.sh
	COYOTE="$(COYOTE)" bash tests/prove_hologram.sh
	@echo "ALL HOLOGRAM-REV PROOFS PASS"

flight-gates: prove tmr-verilog
	COYOTE="$(COYOTE)" bash tests/prove_tmr_seu.sh
	@echo "FLIGHT-GATES PASS"

audit: build
	bash tests/prove_operational.sh
	bash tests/prove_static_bounds.sh
	bash tests/prove_provenance.sh
	bash tests/prove_traceability.sh
	bash tests/update_readme_receipts.sh
	bash tests/audit_bundle.sh
	bash tests/verify_audit.sh
	bash tests/prove_provenance.sh
	@echo "AUDIT PASS"

clean:
	rm -rf build artifacts
