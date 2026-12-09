//! Counts heap-allocation calls on the test thread only.
use bulkmath::prelude::*;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

struct CountingAllocator;
thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}
fn record() {
    let _ = ACTIVE.try_with(|active| {
        if active.get() {
            let _ = COUNT.try_with(|n| n.set(n.get() + 1));
        }
    });
}
// SAFETY: forwards the original pointer/layout to System unchanged; counters
// use non-allocating, thread-local Cells and do not affect ownership.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}
#[global_allocator]
static ALLOC: CountingAllocator = CountingAllocator;

fn count<T>(f: impl FnOnce() -> T) -> (T, usize) {
    COUNT.with(|n| n.set(0));
    ACTIVE.with(|b| b.set(true));
    let value = f();
    ACTIVE.with(|b| b.set(false));
    (value, COUNT.with(Cell::get))
}

#[test]
fn allocation_contracts() {
    let a = vec![2.0_f64; 4096];
    let mut out = vec![0.0; a.len()];
    let expr = a.math().mul_scalar(3.0).add_scalar(1.0);
    let (_, n) = count(|| expr.eval_into(&mut out).unwrap());
    assert_eq!(n, 0);
    let (sum, n) = count(|| expr.sum().unwrap());
    assert_eq!(n, 0);
    assert_eq!(sum, 28672.0);
    let (result, n) = count(|| std::hint::black_box(expr.eval().unwrap()));
    assert!(n <= 1, "expected at most one allocation, got {n}");
    assert_eq!(result, out);
    let (_, n) = count(|| out.math_mut().add_scalar(1.0).unwrap());
    assert_eq!(n, 0);
}
