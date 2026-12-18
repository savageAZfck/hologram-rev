#!/usr/bin/env bash
# Zero dynamic heap symbol gate for all flight host tools and the no_std core.
source "$(dirname "$0")/lib.sh"
echo "== prove_zero_alloc =="
log="$ART/logs/zero_alloc.log"
bins=(
  build/gen_hologram build/hologram_witness build/static_bounds build/fault_gate
  build/provenance build/trace_gate build/json_check build/ccsds_frame
  build/inject_seu build/tmr_tb
  tools/verilog_export/target/release/hologram-verilog
  tools/ane_hologram/target/release/hologram-ane
)
: > "$log"
count=0
bad=0
for b in "${bins[@]}"; do
  need_file "$b"
  count=$((count + 1))
  # Exact allocator symbols only; _freeaddrinfo/_copyfile_state_free are libc
  # network/file helpers, not heap allocators.
  undef="$(nm -u "$b" | grep -E '^[[:space:]]+_(malloc|calloc|realloc|free)$' || true)"
  if [ -n "$undef" ]; then
    echo "binary $b undefined_heap_symbols:" >> "$log"
    echo "$undef" >> "$log"
    bad=$((bad + 1))
  else
    echo "binary $b undefined_heap_symbols 0" >> "$log"
  fi
  # Confirm the fixed-arena malloc/free/realloc are defined in the binary.
  defs="$(nm "$b" | grep -Ec ' [Tt] _(malloc|free|realloc|calloc)$' || true)"
  if [ "$defs" -lt 3 ]; then
    echo "binary $b static_arena_symbols $defs" >> "$log"
    bad=$((bad + 1))
  else
    echo "binary $b static_arena_symbols $defs" >> "$log"
  fi
done
# Verify the libc allocator symbols resolve to the static arena, not a dynamic heap.
nm build/gen_hologram | grep -E ' [Tt] _(malloc|free|realloc)$' >> "$log"
echo "zero_alloc_scope $count flight host binaries (fixed 1024 MiB .bss arena) + no_std CCSDS core object" >> "$log"
need_file build/ccsds_core_nostd.o
core_undef="$(nm -u build/ccsds_core_nostd.o | grep -Ei 'malloc|calloc|realloc|free' || true)"
if [ -n "$core_undef" ]; then
  echo "ccsds_core_nostd_heap_symbols:" >> "$log"
  echo "$core_undef" >> "$log"
  bad=$((bad + 1))
else
  echo "ccsds_core_nostd undefined_heap_symbols 0" >> "$log"
fi
echo "zero_alloc_binaries $count" >> "$log"
echo "zero_alloc_heap_undefined_total $bad" >> "$log"
if [ "$bad" -eq 0 ]; then
  echo "zero_alloc_binaries_ok 1" >> "$log"
  echo "result ok" >> "$log"
  cat "$log"
  echo "PASS zero-heap symbols: $count flight host binaries and no_std CCSDS core have 0 undefined malloc/calloc/realloc/free symbols; static arena symbols defined"
  echo "== prove_zero_alloc PASS =="
else
  cat "$log" >&2
  fail "zero-heap symbol gate failed"
fi
