//! Zero-dependency persistent scoped worker pool for low-latency deterministic parallelism.
//!
//! Spawns `available_parallelism().clamp(1, 16) - 1` persistent background threads once per
//! process (with the calling thread acting as worker `0`), eliminating per-frame OS thread
//! creation (`CreateThread` / `pthread_create`) overhead across wave PDE substeps, lighting,
//! particles, spacetime geodesics, and 3D SPH hydrodynamics.

use std::cell::UnsafeCell;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::{self, JoinHandle};

pub const MAX_POOL_WORKERS: usize = 32;

#[repr(align(64))]
struct WorkerChannel {
    gen: AtomicUsize,
    parked: AtomicBool,
    park_mtx: Mutex<()>,
    park_cvar: Condvar,
    trampoline: AtomicUsize,
    data_ptr: AtomicUsize,
    total_workers: AtomicUsize,
}

impl WorkerChannel {
    fn new() -> Self {
        Self {
            gen: AtomicUsize::new(0),
            parked: AtomicBool::new(false),
            park_mtx: Mutex::new(()),
            park_cvar: Condvar::new(),
            trampoline: AtomicUsize::new(0),
            data_ptr: AtomicUsize::new(0),
            total_workers: AtomicUsize::new(1),
        }
    }
}

struct PoolShared {
    channels: Vec<WorkerChannel>,
    remaining: AtomicUsize,
    shutdown: AtomicBool,
    panic_flag: AtomicBool,
}

struct SyncSlot<T>(UnsafeCell<Option<T>>);
// Safety: each slot index `tid` is written exclusively by worker `tid` while `par_scope_index`
// holds the synchronization barrier, and read only on the calling thread after all workers finish.
unsafe impl<T: Send> Sync for SyncSlot<T> {}

/// Persistent worker pool reusing background threads across frames and physics steps.
pub struct WorkerPool {
    max_workers: usize,
    shared: Arc<PoolShared>,
    dispatch_lock: Mutex<()>,
    handles: Vec<JoinHandle<()>>,
}

impl WorkerPool {
    pub fn new(max_workers: usize) -> Self {
        #[cfg(target_arch = "wasm32")]
        let max_workers = {
            let _ = max_workers;
            1usize
        };
        #[cfg(not(target_arch = "wasm32"))]
        let max_workers = max_workers.clamp(1, MAX_POOL_WORKERS);
        let bg_count = max_workers.saturating_sub(1);
        let mut channels = Vec::with_capacity(bg_count);
        for _ in 0..bg_count {
            channels.push(WorkerChannel::new());
        }
        let shared = Arc::new(PoolShared {
            channels,
            remaining: AtomicUsize::new(0),
            shutdown: AtomicBool::new(false),
            panic_flag: AtomicBool::new(false),
        });

        let mut handles = Vec::with_capacity(bg_count);
        for w_idx in 0..bg_count {
            let shared_c = Arc::clone(&shared);
            let tid = w_idx + 1;
            let handle = thread::Builder::new()
                .name(format!("bg-fx-worker-{tid}"))
                .spawn(move || worker_loop(shared_c, w_idx, tid))
                .expect("spawn persistent worker thread");
            handles.push(handle);
        }

        Self {
            max_workers,
            shared,
            dispatch_lock: Mutex::new(()),
            handles,
        }
    }

    pub fn max_workers(&self) -> usize {
        self.max_workers
    }

    /// Execute `f(worker_id, num_workers)` across `requested_threads` workers (main thread = `0`).
    /// Blocks until every participating worker finishes before returning.
    pub fn par_scope_index<F>(&self, requested_threads: usize, f: F)
    where
        F: Fn(usize, usize) + Sync,
    {
        let workers = requested_threads.clamp(1, self.max_workers);
        if workers <= 1 {
            f(0, 1);
            return;
        }

        unsafe fn call_trampoline<F: Fn(usize, usize) + Sync>(
            data: *const (),
            tid: usize,
            total: usize,
        ) {
            let func = &*(data as *const F);
            func(tid, total);
        }

        let _dispatch_guard = self.dispatch_lock.lock().unwrap_or_else(|e| e.into_inner());
        let bg_active = workers - 1;
        self.shared.panic_flag.store(false, Ordering::Relaxed);
        self.shared.remaining.store(bg_active, Ordering::Release);

        let fn_addr = call_trampoline::<F> as *const () as usize;
        let data_addr = (&f as *const F) as usize;

        for w_idx in 0..bg_active {
            let ch = &self.shared.channels[w_idx];
            ch.trampoline.store(fn_addr, Ordering::Relaxed);
            ch.data_ptr.store(data_addr, Ordering::Relaxed);
            ch.total_workers.store(workers, Ordering::Relaxed);
            ch.gen.fetch_add(1, Ordering::SeqCst);
            if ch.parked.load(Ordering::SeqCst) {
                let _g = ch.park_mtx.lock().unwrap_or_else(|e| e.into_inner());
                ch.park_cvar.notify_one();
            }
        }

        // Calling thread executes worker 0 immediately while background workers wake.
        let main_res = catch_unwind(AssertUnwindSafe(|| f(0, workers)));

        // Strictly wait until every background worker finishes before `&f` can leave scope.
        let mut spins = 0u32;
        while self.shared.remaining.load(Ordering::Acquire) != 0 {
            if spins < 4096 {
                std::hint::spin_loop();
                spins += 1;
            } else {
                thread::yield_now();
            }
        }

        if let Err(payload) = main_res {
            resume_unwind(payload);
        }
        if self.shared.panic_flag.load(Ordering::Acquire) {
            panic!("worker thread panicked during parallel execution");
        }
    }

    /// Split `slice` into up to `requested_threads` disjoint chunks aligned to `unit_len`
    /// elements and invoke `f(chunk_idx, start_elem, chunk)` in parallel.
    /// Returns per-chunk outputs in deterministic index order `0..num_chunks`.
    pub fn par_chunks_mut<T, R, F>(
        &self,
        requested_threads: usize,
        slice: &mut [T],
        unit_len: usize,
        f: F,
    ) -> Vec<R>
    where
        T: Send,
        R: Send,
        F: Fn(usize, usize, &mut [T]) -> R + Sync,
    {
        if slice.is_empty() {
            return Vec::new();
        }
        let unit_len = unit_len.max(1);
        let n_units = slice.len().div_ceil(unit_len);
        let workers = requested_threads.clamp(1, self.max_workers).min(n_units.max(1));
        if workers <= 1 {
            return vec![f(0, 0, slice)];
        }

        let units_per = n_units.div_ceil(workers);
        let base_ptr = slice.as_mut_ptr() as usize;
        let total_len = slice.len();
        let mut ranges = [(0usize, 0usize); MAX_POOL_WORKERS];
        let mut num_chunks = 0usize;

        for c in 0..workers {
            let start = c * units_per * unit_len;
            if start >= total_len {
                break;
            }
            let end = ((c + 1) * units_per * unit_len).min(total_len);
            ranges[num_chunks] = (start, end - start);
            num_chunks += 1;
        }

        let results: Vec<SyncSlot<R>> = (0..num_chunks)
            .map(|_| SyncSlot(UnsafeCell::new(None)))
            .collect();

        self.par_scope_index(num_chunks, |tid, _| {
            let (start, len) = ranges[tid];
            // Safety: ranges[0..num_chunks] partition `slice` into strictly disjoint sub-slices,
            // and `par_scope_index` joins all workers before returning.
            let sub = unsafe {
                let ptr = (base_ptr as *mut T).add(start);
                std::slice::from_raw_parts_mut(ptr, len)
            };
            let out = f(tid, start, sub);
            unsafe {
                *results[tid].0.get() = Some(out);
            }
        });

        results
            .into_iter()
            .map(|slot| slot.0.into_inner().expect("worker result populated"))
            .collect()
    }

    /// Split four equal-length mutable slices on identical `unit_len` boundaries and process
    /// each disjoint stripe in parallel. Returns per-chunk results in deterministic order.
    #[allow(clippy::too_many_arguments)]
    pub fn par_chunks_4_mut<A, B, C, D, R, F>(
        &self,
        requested_threads: usize,
        a: &mut [A],
        b: &mut [B],
        c: &mut [C],
        d: &mut [D],
        unit_len: usize,
        f: F,
    ) -> Vec<R>
    where
        A: Send,
        B: Send,
        C: Send,
        D: Send,
        R: Send,
        F: Fn(usize, usize, &mut [A], &mut [B], &mut [C], &mut [D]) -> R + Sync,
    {
        let total_len = a.len();
        assert_eq!(b.len(), total_len);
        assert_eq!(c.len(), total_len);
        assert_eq!(d.len(), total_len);
        if total_len == 0 {
            return Vec::new();
        }
        let unit_len = unit_len.max(1);
        let n_units = total_len.div_ceil(unit_len);
        let workers = requested_threads.clamp(1, self.max_workers).min(n_units.max(1));
        if workers <= 1 {
            return vec![f(0, 0, a, b, c, d)];
        }

        let units_per = n_units.div_ceil(workers);
        let pa = a.as_mut_ptr() as usize;
        let pb = b.as_mut_ptr() as usize;
        let pc = c.as_mut_ptr() as usize;
        let pd = d.as_mut_ptr() as usize;

        let mut ranges = [(0usize, 0usize); MAX_POOL_WORKERS];
        let mut num_chunks = 0usize;
        for idx in 0..workers {
            let start = idx * units_per * unit_len;
            if start >= total_len {
                break;
            }
            let end = ((idx + 1) * units_per * unit_len).min(total_len);
            ranges[num_chunks] = (start, end - start);
            num_chunks += 1;
        }

        let results: Vec<SyncSlot<R>> = (0..num_chunks)
            .map(|_| SyncSlot(UnsafeCell::new(None)))
            .collect();

        self.par_scope_index(num_chunks, |tid, _| {
            let (start, len) = ranges[tid];
            // Safety: ranges[0..num_chunks] partition each slice into strictly disjoint sub-slices.
            let (sa, sb, sc, sd) = unsafe {
                (
                    std::slice::from_raw_parts_mut((pa as *mut A).add(start), len),
                    std::slice::from_raw_parts_mut((pb as *mut B).add(start), len),
                    std::slice::from_raw_parts_mut((pc as *mut C).add(start), len),
                    std::slice::from_raw_parts_mut((pd as *mut D).add(start), len),
                )
            };
            let out = f(tid, start, sa, sb, sc, sd);
            unsafe {
                *results[tid].0.get() = Some(out);
            }
        });

        results
            .into_iter()
            .map(|slot| slot.0.into_inner().expect("worker result populated"))
            .collect()
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        for ch in &self.shared.channels {
            ch.gen.fetch_add(1, Ordering::SeqCst);
            let _g = ch.park_mtx.lock().unwrap_or_else(|e| e.into_inner());
            ch.park_cvar.notify_one();
        }
        for h in self.handles.drain(..) {
            let _ = h.join();
        }
    }
}

fn worker_loop(shared: Arc<PoolShared>, w_idx: usize, tid: usize) {
    let ch = &shared.channels[w_idx];
    let mut seen_gen = 0usize;

    loop {
        // Short user-space spin avoids immediate kernel park without starving P/E cores under load.
        let mut cur_gen = ch.gen.load(Ordering::Acquire);
        if cur_gen == seen_gen {
            for _ in 0..256 {
                std::hint::spin_loop();
                cur_gen = ch.gen.load(Ordering::Acquire);
                if cur_gen != seen_gen {
                    break;
                }
            }
        }
        if cur_gen == seen_gen {
            ch.parked.store(true, Ordering::SeqCst);
            let mut guard = ch.park_mtx.lock().unwrap_or_else(|e| e.into_inner());
            while ch.gen.load(Ordering::SeqCst) == seen_gen
                && !shared.shutdown.load(Ordering::SeqCst)
            {
                guard = ch.park_cvar.wait(guard).unwrap_or_else(|e| e.into_inner());
            }
            drop(guard);
            ch.parked.store(false, Ordering::SeqCst);
            cur_gen = ch.gen.load(Ordering::Acquire);
        }

        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        seen_gen = cur_gen;

        let fn_addr = ch.trampoline.load(Ordering::Relaxed);
        let data_addr = ch.data_ptr.load(Ordering::Relaxed);
        let total = ch.total_workers.load(Ordering::Relaxed);
        // Safety: `fn_addr` and `data_addr` were written by `par_scope_index` before publishing
        // `ch.gen`, and remain valid until `remaining` reaches 0.
        let res = catch_unwind(AssertUnwindSafe(|| unsafe {
            let trampoline: unsafe fn(*const (), usize, usize) = std::mem::transmute(fn_addr);
            trampoline(data_addr as *const (), tid, total);
        }));
        if res.is_err() {
            shared.panic_flag.store(true, Ordering::Release);
        }
        shared.remaining.fetch_sub(1, Ordering::Release);
    }
}

/// Process-wide persistent worker pool sized to host logical CPUs (up to 16 workers).
pub fn global_pool() -> &'static WorkerPool {
    static POOL: OnceLock<WorkerPool> = OnceLock::new();
    POOL.get_or_init(|| {
        #[cfg(target_arch = "wasm32")]
        {
            WorkerPool::new(1)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let cores = thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .clamp(1, 16);
            WorkerPool::new(cores)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_pool_chunk_dispatch_is_exact_and_deterministic() {
        let pool = WorkerPool::new(8);
        let mut ref_buf: Vec<u64> = (0..10_000u64).collect();
        pool.par_chunks_mut(1, &mut ref_buf, 10, |_, start, chunk| {
            for (i, v) in chunk.iter_mut().enumerate() {
                *v = v.wrapping_mul(31).wrapping_add((start + i) as u64);
            }
        });

        for threads in [2usize, 3, 4, 8] {
            let mut buf: Vec<u64> = (0..10_000u64).collect();
            for _ in 0..4 {
                let mut tmp: Vec<u64> = (0..10_000u64).collect();
                pool.par_chunks_mut(threads, &mut tmp, 10, |_, start, chunk| {
                    for (i, v) in chunk.iter_mut().enumerate() {
                        *v = v.wrapping_mul(31).wrapping_add((start + i) as u64);
                    }
                });
                buf = tmp;
            }
            assert_eq!(buf, ref_buf, "mismatch at threads={threads}");
        }
    }

    #[test]
    fn persistent_pool_4_slice_dispatch_covers_every_element_once() {
        let pool = WorkerPool::new(6);
        let len = 64 * 32;
        let mut a = vec![0usize; len];
        let mut b = vec![0usize; len];
        let mut c = vec![0usize; len];
        let mut d = vec![0usize; len];
        let sums = pool.par_chunks_4_mut(
            6,
            &mut a,
            &mut b,
            &mut c,
            &mut d,
            64,
            |_, start, sa, sb, sc, sd| {
                let mut acc = 0usize;
                for i in 0..sa.len() {
                    let g = start + i;
                    sa[i] = g;
                    sb[i] = g * 2;
                    sc[i] = g * 3;
                    sd[i] = g * 4;
                    acc += 1;
                }
                acc
            },
        );
        assert_eq!(sums.into_iter().sum::<usize>(), len);
        for i in 0..len {
            assert_eq!(a[i], i);
            assert_eq!(b[i], i * 2);
            assert_eq!(c[i], i * 3);
            assert_eq!(d[i], i * 4);
        }
    }
}
