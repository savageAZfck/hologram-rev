#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_ccsds =="
mkdir -p "$ART/ccsds"
glog="$ART/logs/ccsds_gen.log"
vlog="$ART/logs/ccsds_verify.log"
./build/ccsds_frame gen "$ART/logs/ads_mesh_run.log" "$ART/ccsds/ads_mesh_witness.pkt" > "$glog" || { cat "$glog" >&2; fail "CCSDS generate failed"; }
./build/ccsds_frame verify "$ART/ccsds/ads_mesh_witness.pkt" 17 > "$vlog" || { cat "$vlog" >&2; fail "CCSDS verify failed"; }
for log in "$glog" "$vlog"; do
  assert_line "$log" "ccsds_packets 17"
  assert_line "$log" "ccsds_primary_header_bytes 6"
  assert_line "$log" "ccsds_secondary_timecode_bytes 6"
  assert_line "$log" "ccsds_cuc_timecode 1"
  assert_line "$log" "ccsds_apid_count 3"
  assert_line "$log" "ccsds_header_ok 17"
  assert_line "$log" "ccsds_crc16_ccitt_ok 17"
  assert_line "$log" "ccsds_sequence_ok 17"
  assert_line "$log" "ccsds_timecode_ok 17"
  assert_line "$log" "ccsds_crc16_selftest 1"
  assert_line "$log" "ccsds_zero_copy_parser 1"
  assert_line "$log" "ccsds_zero_alloc_core 1"
  assert_line "$log" "result ok"
done
# Zero heap allocation symbol check on the no_std CCSDS core object.
need_file build/ccsds_core_nostd.o
heap_syms="$(nm -u build/ccsds_core_nostd.o | grep -Ei 'malloc|calloc|realloc|free' || true)"
if [ -n "$heap_syms" ]; then
  echo "$heap_syms" >&2
  fail "heap allocation symbols found in no_std CCSDS core"
fi
echo "zero_alloc_symbols 0" >> "$vlog"
echo "nm_object build/ccsds_core_nostd.o" >> "$vlog"
echo "PASS CCSDS 133.0-B-2: 17 packets (Shard_A APID 0x0A1, Shard_B APID 0x0A2, telemetry APID 0x0A3), 6-byte primary header + 6-byte CUC timecode, 17/17 CRC-16-CCITT, zero-copy parser, 0 heap symbols in no_std core"
echo "== prove_ccsds PASS =="
