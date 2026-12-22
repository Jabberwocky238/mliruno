//! [`ThreadMulti`]: the pool side of [`ThreadSingle`](crate::ThreadSingle) — the same
//! [`Executor`], lock-free, over a pool of OS threads started once and reused by every
//! [`execute`](Executor::execute).
//!
//! Calls nest: a task may call [`execute`](Executor::execute) again, so work splits into smaller
//! tasks as deep as it likes. Every call in flight is a *batch* listed in a fixed table; a
//! thread with nothing to do takes the next untaken task of any listed batch. The caller of a
//! batch takes its own tasks first, then helps the other batches until its own are done, so a
//! nested call never idles a worker.
//!
//! Nothing locks or spins: tasks are handed out and batches listed with compare-and-swap, and
//! threads sleep and wake with `park` / `unpark`. A call returns once all its tasks are done, so
//! tasks may borrow anything that outlives the call. It need not wait for threads that merely
//! look at its place in the table: they touch a batch only after taking one of its tasks, and a
//! ticket that names the batch lets them take none of a batch that is gone.
//!
//! [`execute_ordered`](Executor::execute_ordered) streams: every slot has its own done flag, and
//! the caller hands each output to the callback as soon as it and every earlier one are done,
//! helping with tasks (its own batch first) while the next one in order still runs.

use functable::{Execute, Executor};
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::num::NonZeroUsize;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::thread::{JoinHandle, Thread};

/// A task's panic, carried to the caller.
type Panic = Box<dyn Any + Send>;

/// ⭐ A thread pool as an [`Executor`]. `n` workers: `n − 1` pool threads and whichever thread
/// calls. Calls nest (a task may [`execute`](Executor::execute) more tasks); each worker takes
/// the next task not yet taken, so uneven tasks spread over them.
pub struct ThreadMulti {
    shared: Arc<Shared>,
    pool: Vec<JoinHandle<()>>,
}

/// 线程池线程的栈大小（256 MiB；同 rustc 给自己的线程留大栈的做法）
const POOL_STACK: usize = 256 << 20;

impl Default for ThreadMulti {
    /// The configured worker count: `MOREMATH_THREADS` at build time (the workspace sets it in
    /// `.cargo/config.toml`), else one worker per CPU.
    fn default() -> Self {
        match option_env!("MOREMATH_THREADS").and_then(|n| n.parse().ok()).and_then(NonZeroUsize::new) {
            Some(n) => Self::from(n),
            None => Self::from(std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN)),
        }
    }
}

impl From<NonZeroUsize> for ThreadMulti {
    /// Starts `n − 1` pool threads.
    fn from(n: NonZeroUsize) -> Self {
        let shared = Arc::new(Shared::default());
        let pool = (1..n.get())
            .map(|_| {
                let shared = Arc::clone(&shared);
                // 栈留大：编译器的 pass 在大函数、深嵌套的 IR 上有递归（缺省 2 MiB 会溢出，macOS 上表现为 SIGBUS）；只占虚拟地址
                std::thread::Builder::new().stack_size(POOL_STACK).spawn(move || shared.serve()).expect("起线程池的线程")
            })
            .collect();
        Self { shared, pool }
    }
}

impl Executor for ThreadMulti {
    /// The pool and the calling thread.
    #[inline]
    fn threads(&self) -> usize {
        self.pool.len() + 1
    }

    fn execute<'x, 't, E: Execute<'t>>(&'x self, tasks: Vec<E>) -> Vec<E::Output> {
        if self.pool.is_empty() || tasks.len() <= 1 {
            return tasks.into_iter().map(Execute::execute).collect();
        }
        let batch = Batch::from(tasks);
        // With the table full, the caller runs its batch alone.
        if let Some(listed) = self.shared.list(&batch) {
            for t in &self.pool {
                t.thread().unpark();
            }
            drop(listed);
        } else {
            batch.run_alone();
        }
        batch.outputs()
    }

    fn execute_ordered<'x, 't, E: Execute<'t>, F: FnMut(E::Output)>(&'x self, tasks: Vec<E>, mut each: F) {
        if self.pool.is_empty() || tasks.len() <= 1 {
            return tasks.into_iter().map(Execute::execute).for_each(each);
        }
        let mut batch = Batch::from(tasks);
        batch.ordered = true;
        // Dropped — even if `each` panics — it waits for every task and unlists the batch.
        if let Some(listed) = self.shared.list(&batch) {
            for t in &self.pool {
                t.thread().unpark();
            }
            for slot in &batch.slots {
                while !slot.done.load(Ordering::Acquire) {
                    if !listed.entry.help() && !self.shared.help() {
                        std::thread::park();
                    }
                }
                // A panicked task leaves no output: stop; the panic is resumed below.
                let Some(out) = slot.take() else { break };
                each(out);
            }
            drop(listed);
        } else {
            batch.run_alone();
            for slot in &batch.slots {
                let Some(out) = slot.take() else { break };
                each(out);
            }
        }
        batch.resume_panic();
    }
}

impl Drop for ThreadMulti {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::Release);
        for t in self.pool.drain(..) {
            t.thread().unpark();
            // A pool thread never panics: a task's panic is caught and resumed in its caller.
            let _ = t.join();
        }
    }
}

/// How many batches may be in flight at once; a call past that runs its tasks alone.
const ENTRIES: usize = 64;

/// What the pool threads and every caller share: the batches in flight.
struct Shared {
    entries: Box<[Entry]>,
    quit: AtomicBool,
}

impl Default for Shared {
    fn default() -> Self {
        Self { entries: (0..ENTRIES).map(|_| Entry::default()).collect(), quit: AtomicBool::new(false) }
    }
}

/// One place in the table. It outlives every batch listed in it, so any thread may look at it at
/// any time.
#[derive(Default)]
struct Entry {
    /// A caller has it.
    taken: AtomicBool,
    /// Which batch (upper half: how many were listed here so far) and how many of its tasks are
    /// untaken (lower half). Taking a task is a compare-and-swap of the whole, so it succeeds only
    /// while the batch it was read for is the one listed.
    ticket: AtomicU64,
    batch: AtomicPtr<Header>,
}

impl Entry {
    /// The untaken tasks in a ticket.
    const LEFT: u64 = u32::MAX as u64;

    /// Takes and runs one task of the batch listed here; `false` when none is left untaken.
    fn help(&self) -> bool {
        let mut ticket = self.ticket.load(Ordering::Acquire);
        loop {
            let left = ticket & Self::LEFT;
            if left == 0 {
                return false;
            }
            let batch = self.batch.load(Ordering::Acquire);
            match self.ticket.compare_exchange_weak(ticket, ticket - 1, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    // SAFETY: the ticket was still the one read before `batch`, so `batch` is the
                    // batch it counts: `Shared::list` stores the pointer before the ticket, and
                    // stores another only once every task of this one is done. The task just taken
                    // is not, which keeps the batch alive.
                    unsafe { ((*batch).run)(batch, left as usize) };
                    return true;
                }
                Err(now) => ticket = now,
            }
        }
    }
}

impl Shared {
    /// Lists `batch` in a free entry; `None` when there is none.
    fn list<'s, 'b, 't, E: Execute<'t>>(&'s self, batch: &'b Batch<'t, E>) -> Option<Listed<'s, 'b, 't, E>> {
        let tasks = u64::from(u32::try_from(batch.slots.len()).ok()?);
        let entry = self.entries.iter().find(|e| e.taken.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok())?;
        // The pointer comes from the whole batch, not just its header, so `run` may reach every field.
        entry.batch.store(ptr::from_ref(batch).cast::<Header>().cast_mut(), Ordering::Release);
        // Only who has the entry gives it a new ticket, and the last one has no task left to take.
        let listed = (entry.ticket.load(Ordering::Relaxed) >> 32).wrapping_add(1);
        entry.ticket.store(listed << 32 | tasks, Ordering::Release);
        Some(Listed { shared: self, entry, batch })
    }

    /// Takes and runs one task of any listed batch; `false` when none is left untaken.
    fn help(&self) -> bool {
        self.entries.iter().any(Entry::help)
    }

    /// A pool thread: helps while there is work, sleeps when there is none, until told to quit.
    fn serve(&self) {
        while !self.quit.load(Ordering::Acquire) {
            if !self.help() {
                std::thread::park();
            }
        }
    }
}

/// A batch while it is listed. Dropped — even while unwinding — it waits for the batch's tasks:
/// the caller takes its own untaken ones first, then helps any listed batch (or sleeps, until the
/// last task done wakes it) while its own still run elsewhere; then it gives the entry back.
struct Listed<'s, 'b, 't, E: Execute<'t>> {
    shared: &'s Shared,
    entry: &'s Entry,
    batch: &'b Batch<'t, E>,
}

impl<'t, E: Execute<'t>> Drop for Listed<'_, '_, 't, E> {
    fn drop(&mut self) {
        while self.entry.help() {}
        while !self.batch.done() {
            if !self.shared.help() {
                std::thread::park();
            }
        }
        self.entry.taken.store(false, Ordering::Release);
    }
}

/// What the table holds of a batch: how to run one of its tasks, whatever its type.
struct Header {
    /// [`Batch::run`] of the batch this header starts.
    run: unsafe fn(*const Header, usize),
}

/// One call's tasks, on the caller's stack. `header` comes first, so a `*const Header` from the
/// table is a `*const Batch`.
#[repr(C)]
struct Batch<'t, E: Execute<'t>> {
    header: Header,
    slots: Vec<Slot<'t, E>>,
    /// Tasks not done yet.
    pending: AtomicUsize,
    /// Woken when the last task is done (every task, if `ordered`).
    caller: Thread,
    /// The caller streams outputs in order ([`Executor::execute_ordered`]).
    ordered: bool,
    /// The first panic a task raised (`Box<Panic>` raw, or null).
    panic: AtomicPtr<Panic>,
}

impl<'t, E: Execute<'t>> From<Vec<E>> for Batch<'t, E> {
    fn from(tasks: Vec<E>) -> Self {
        let pending = AtomicUsize::new(tasks.len());
        let slots = tasks.into_iter().map(Slot::from).collect();
        Self { header: Header { run: Self::run }, slots, pending, caller: std::thread::current(), ordered: false, panic: AtomicPtr::new(ptr::null_mut()) }
    }
}

impl<'t, E: Execute<'t>> Batch<'t, E> {
    /// Runs a task just taken, the first of the last `left`. A panic is kept for the caller; the last
    /// task done wakes it.
    ///
    /// # Safety
    /// `h` is the header of a live `Batch<'t, E>`, and nobody else has or gets this task.
    unsafe fn run(h: *const Header, left: usize) {
        let this = h.cast::<Self>();
        {
            // SAFETY: `#[repr(C)]` with `header` first; alive as long as this task is pending.
            let batch = unsafe { &*this };
            let slot = &batch.slots[batch.slots.len() - left];
            if let Err(p) = catch_unwind(AssertUnwindSafe(|| slot.run())) {
                batch.keep(p);
            }
            slot.done.store(true, Ordering::Release);
            if batch.ordered {
                batch.caller.unpark();
            }
        }
        // SAFETY: as above. Once `pending` is counted down the batch may be gone, so no reference to
        // the whole of it is held, and the last task takes the caller's handle out before.
        unsafe {
            let pending = &(*this).pending;
            let mut n = pending.load(Ordering::Acquire);
            loop {
                let caller = (n == 1).then(|| (*this).caller.clone());
                match pending.compare_exchange_weak(n, n - 1, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => {
                        if let Some(caller) = caller {
                            caller.unpark();
                        }
                        return;
                    }
                    Err(now) => n = now,
                }
            }
        }
    }

    /// Runs every task on this thread, in order. Only for a batch that is not listed.
    fn run_alone(&self) {
        for left in (1..=self.slots.len()).rev() {
            // SAFETY: not listed, so nobody else takes any of its tasks.
            unsafe { Self::run(ptr::from_ref(self).cast(), left) };
        }
    }

    fn done(&self) -> bool {
        self.pending.load(Ordering::Acquire) == 0
    }

    /// Keeps `p` unless a panic is kept already.
    fn keep(&self, p: Panic) {
        let p = Box::into_raw(Box::new(p));
        if self.panic.compare_exchange(ptr::null_mut(), p, Ordering::AcqRel, Ordering::Acquire).is_err() {
            // SAFETY: `p` came from `Box::into_raw` just above and was never shared.
            drop(unsafe { Box::from_raw(p) });
        }
    }

    /// The outputs in task order, or the first panic resumed. Every task is done.
    fn outputs(self) -> Vec<E::Output> {
        self.resume_panic();
        self.slots.into_iter().map(Slot::output).collect()
    }

    /// Resumes the first panic a task raised, if any. Every task is done.
    fn resume_panic(&self) {
        let p = self.panic.swap(ptr::null_mut(), Ordering::Acquire);
        if !p.is_null() {
            // SAFETY: a non-null `panic` came from `Box::into_raw` in `keep`; the swap took it.
            resume_unwind(*unsafe { Box::from_raw(p) });
        }
    }
}

/// A task until a worker runs it, then its output. The ticket hands each slot to one worker;
/// `done` is set (release) once that worker no longer touches the cell.
struct Slot<'t, E: Execute<'t>> {
    stage: UnsafeCell<Stage<'t, E>>,
    done: AtomicBool,
}

enum Stage<'t, E: Execute<'t>> {
    Task(E),
    Running,
    Done(E::Output),
}

// SAFETY: a slot is touched only by the one worker its index was handed to, and read back by
// the caller only after its `done` flag (acquire) or after every task is done; the task and its
// output are `Send`.
unsafe impl<'t, E: Execute<'t>> Sync for Slot<'t, E> {}

impl<'t, E: Execute<'t>> From<E> for Slot<'t, E> {
    #[inline]
    fn from(task: E) -> Self {
        Self { stage: UnsafeCell::new(Stage::Task(task)), done: AtomicBool::new(false) }
    }
}

impl<'t, E: Execute<'t>> Slot<'t, E> {
    /// Runs the task in place of its output. Only the worker the slot was handed to calls it.
    fn run(&self) {
        // SAFETY: see `Slot`: no other reference to the cell exists while this one does.
        let stage = unsafe { &mut *self.stage.get() };
        let Stage::Task(task) = core::mem::replace(stage, Stage::Running) else { unreachable!("each task is taken once") };
        *stage = Stage::Done(task.execute());
    }

    /// Takes the output out of a done slot; `None` if its task panicked. Only the caller, after
    /// `done` (acquire), calls it.
    fn take(&self) -> Option<E::Output> {
        // SAFETY: `done` is set, so the worker is finished with the cell; only the caller is here.
        let stage = unsafe { &mut *self.stage.get() };
        match core::mem::replace(stage, Stage::Running) {
            Stage::Done(o) => Some(o),
            _ => None,
        }
    }

    fn output(self) -> E::Output {
        match self.stage.into_inner() {
            Stage::Done(o) => o,
            _ => unreachable!("every task ran"),
        }
    }
}
