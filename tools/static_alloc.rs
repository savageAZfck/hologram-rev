// Fixed static-wired arena allocator for flight host tools.
// No dynamic heap: Rust and libc allocation symbols resolve to this fixed
// .bss arena. dealloc/free are no-ops; the arena is sized for one CLI run.
#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

const ARENA_SIZE: usize = 1024 * 1024 * 1024;

struct Arena {
    mem: UnsafeCell<[u8; ARENA_SIZE]>,
    pos: AtomicUsize,
}
unsafe impl Sync for Arena {}
static ARENA: Arena = Arena {
    mem: UnsafeCell::new([0; ARENA_SIZE]),
    pos: AtomicUsize::new(0),
};

unsafe fn bump(size: usize, align: usize) -> *mut u8 {
    let a = align.max(16);
    loop {
        let cur = ARENA.pos.load(Ordering::Relaxed);
        let p = (cur + a - 1) & !(a - 1);
        let end = p.checked_add(size.max(1)).unwrap_or(usize::MAX);
        if end > ARENA_SIZE {
            std::process::abort();
        }
        if ARENA
            .pos
            .compare_exchange_weak(cur, end, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            return (ARENA.mem.get() as *mut u8).add(p);
        }
    }
}

struct StaticAlloc;
unsafe impl GlobalAlloc for StaticAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump(layout.size(), layout.align())
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = bump(layout.size(), layout.align());
        std::ptr::write_bytes(p, 0, layout.size());
        p
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let q = bump(new_size, layout.align());
        let n = layout.size().min(new_size);
        if n > 0 {
            std::ptr::copy_nonoverlapping(ptr, q, n);
        }
        q
    }
}
#[global_allocator]
static GLOBAL: StaticAlloc = StaticAlloc;

unsafe fn c_malloc(n: usize) -> *mut u8 {
    let total = n.saturating_add(16);
    let base = bump(total, 16);
    *(base as *mut usize) = n;
    base.add(16)
}
#[no_mangle]
pub unsafe extern "C" fn malloc(n: usize) -> *mut u8 {
    c_malloc(n)
}
#[no_mangle]
pub unsafe extern "C" fn calloc(n: usize, s: usize) -> *mut u8 {
    let total = n.saturating_mul(s);
    let p = c_malloc(total);
    std::ptr::write_bytes(p, 0, total);
    p
}
#[no_mangle]
pub unsafe extern "C" fn realloc(p: *mut u8, n: usize) -> *mut u8 {
    if p.is_null() {
        return c_malloc(n);
    }
    let old = *((p.sub(16)) as *const usize);
    let q = c_malloc(n);
    let m = old.min(n);
    if m > 0 {
        std::ptr::copy_nonoverlapping(p, q, m);
    }
    q
}
#[no_mangle]
pub unsafe extern "C" fn free(_p: *mut u8) {}
