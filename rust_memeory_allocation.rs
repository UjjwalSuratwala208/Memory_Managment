use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAlloc;

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(layout.size(), Ordering::SeqCst);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

fn calculate_sum(arr: &Vec<i32>) -> i32 {
    let mut total = 0;
    for num in arr {
        total += *num;
    }
    total
}

fn main() {
    println!("Allocated bytes (start): {}", ALLOCATED.load(Ordering::SeqCst));

    let numbers = vec![1, 2, 3, 4, 5];
    let result = calculate_sum(&numbers);

    println!("Sum in Rust: {}", result);
    println!("Allocated bytes (after vec): {}", ALLOCATED.load(Ordering::SeqCst));
}
