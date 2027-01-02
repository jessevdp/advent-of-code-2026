use std::alloc::{GlobalAlloc, Layout, System};
use std::env;
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct CountingAlloc {
    active: AtomicBool,
    live: AtomicUsize,
    peak: AtomicUsize,
    churn: AtomicUsize,
    allocs: AtomicUsize,
    grows: AtomicUsize,
}

impl CountingAlloc {
    const fn new() -> Self {
        Self {
            active: AtomicBool::new(false),
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            churn: AtomicUsize::new(0),
            allocs: AtomicUsize::new(0),
            grows: AtomicUsize::new(0),
        }
    }

    fn reset(&self) {
        self.live.store(0, Ordering::Relaxed);
        self.peak.store(0, Ordering::Relaxed);
        self.churn.store(0, Ordering::Relaxed);
        self.allocs.store(0, Ordering::Relaxed);
        self.grows.store(0, Ordering::Relaxed);
    }

    fn add_live(&self, bytes: usize) {
        let live = self.live.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak.fetch_max(live, Ordering::Relaxed);
    }

    fn sub_live(&self, bytes: usize) {
        let _ = self
            .live
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |live| {
                Some(live.saturating_sub(bytes))
            });
    }

    fn record_alloc(&self, size: usize) {
        if self.active.load(Ordering::Relaxed) {
            self.allocs.fetch_add(1, Ordering::Relaxed);
            self.churn.fetch_add(size, Ordering::Relaxed);
            self.add_live(size);
        }
    }

    fn record_dealloc(&self, size: usize) {
        if self.active.load(Ordering::Relaxed) {
            self.sub_live(size);
        }
    }

    fn record_realloc(&self, old_size: usize, new_size: usize) {
        if !self.active.load(Ordering::Relaxed) {
            return;
        }

        if new_size >= old_size {
            let diff = new_size - old_size;
            self.grows.fetch_add(1, Ordering::Relaxed);
            self.churn.fetch_add(diff, Ordering::Relaxed);
            self.add_live(diff);
        } else {
            self.sub_live(old_size - new_size);
        }
    }

    fn snapshot(&self) -> MemoryStats {
        MemoryStats {
            peak: self.peak.load(Ordering::Relaxed),
            churn: self.churn.load(Ordering::Relaxed),
            allocs: self.allocs.load(Ordering::Relaxed),
            grows: self.grows.load(Ordering::Relaxed),
        }
    }
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.record_alloc(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        self.record_alloc(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.record_dealloc(layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        self.record_realloc(layout.size(), new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc::new();

struct MemoryStats {
    peak: usize,
    churn: usize,
    allocs: usize,
    grows: usize,
}

fn measure<T>(f: impl FnOnce() -> T) -> MemoryStats {
    ALLOC.reset();
    ALLOC.active.store(true, Ordering::SeqCst);
    let result = f();
    black_box(result);
    ALLOC.active.store(false, Ordering::SeqCst);
    ALLOC.snapshot()
}

fn format_bytes(bytes: usize) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;

    let value = bytes as f64;
    let (scaled, unit) = if value >= GB {
        (value / GB, "GB")
    } else if value >= MB {
        (value / MB, "MB")
    } else if value >= KB {
        (value / KB, "KB")
    } else {
        return format!("{bytes} B");
    };

    if scaled >= 10.0 {
        format!("{scaled:.1} {unit}")
    } else {
        format!("{scaled:.2} {unit}")
    }
}

fn format_count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn run_entry(name: &str, filters: &[String], day: u8, f: impl FnOnce(&str)) {
    if !filters.is_empty() && !filters.iter().all(|filter| name.contains(filter)) {
        return;
    }

    let input = aoc::input::read(day);
    let stats = measure(|| f(black_box(&input)));

    println!(
        "{:<16} {:>10} {:>10} {:>10} {:>8}",
        name,
        format_bytes(stats.peak),
        format_bytes(stats.churn),
        format_count(stats.allocs),
        format_count(stats.grows),
    );
}

macro_rules! bench_day {
    ($filters:expr, $mod:ident, $day:literal) => {
        run_entry(
            concat!(stringify!($mod), "::part1"),
            $filters,
            $day,
            |input| {
                black_box(aoc::solutions::$mod::part1(input));
            },
        );
        run_entry(
            concat!(stringify!($mod), "::part2"),
            $filters,
            $day,
            |input| {
                black_box(aoc::solutions::$mod::part2(input));
            },
        );
    };
    ($filters:expr, $mod:ident, $day:literal, part1_only) => {
        run_entry(
            concat!(stringify!($mod), "::part1"),
            $filters,
            $day,
            |input| {
                black_box(aoc::solutions::$mod::part1(input));
            },
        );
    };
}

fn main() {
    let filters: Vec<String> = env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .collect();

    println!(
        "{:<16} {:>10} {:>10} {:>10} {:>8}",
        "Benchmark", "Peak live", "Churned", "Allocs", "Grows"
    );
    println!("{}", "-".repeat(58));

    bench_day!(&filters, day01, 1);
    bench_day!(&filters, day02, 2);
    bench_day!(&filters, day03, 3);
    bench_day!(&filters, day04, 4);
    bench_day!(&filters, day05, 5);
    bench_day!(&filters, day06, 6);
    bench_day!(&filters, day07, 7, part1_only);
    bench_day!(&filters, day08, 8);
    bench_day!(&filters, day09, 9);
    bench_day!(&filters, day10, 10);
    bench_day!(&filters, day11, 11);
}
