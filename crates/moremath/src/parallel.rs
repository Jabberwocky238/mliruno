//! ⭐ Independent work: an [`Execute`] is one task, an [`Executor`] runs a batch of them and
//! hands back their outputs in task order. Two executors implement them side by side:
//! [`ThreadSingle`](crate::ThreadSingle) (the calling thread, `no_std`) and
//! [`ThreadMulti`](crate::ThreadMulti) (a thread pool, `std`).
//!
//! Two lifetimes, unrelated to each other:
//!
//! * `'t`, the tasks': what a task borrows lives for `'t`, and so does its output — at least
//!   (`Output: 't`): the output may be kept as long as anything the task borrowed.
//! * `'x`, the executor's borrow in [`Executor::execute`]: only for the call. Nothing returned
//!   borrows from the executor, so the outputs outlive it if `'t` does.

use alloc::boxed::Box;
use alloc::vec::Vec;

/// One task, living for `'t`, consumed by running it; its output lives at least as long.
pub trait Execute<'t>: Send + 't {
    type Output: Send + 't;

    fn execute(self) -> Self::Output;
}

/// A closure is a task: it lives for `'t`, so must what it returns.
impl<'t, T: Send + 't, F: FnOnce() -> T + Send + 't> Execute<'t> for F {
    type Output = T;

    #[inline]
    fn execute(self) -> T {
        self()
    }
}

/// Runs tasks; the outputs come back in the order the tasks went in.
pub trait Executor {
    /// How many tasks it may run at once.
    fn threads(&self) -> usize;

    /// Runs `tasks`, borrowing the executor for `'x` only: the outputs are the tasks' (`'t`),
    /// not the executor's.
    fn execute<'x, 't, E: Execute<'t>>(&'x self, tasks: Vec<E>) -> Vec<E::Output>;

    /// Runs `tasks` and streams their outputs: each goes to `each`, on the calling thread, in task
    /// order, as soon as it and every earlier one are done — no waiting for the whole batch, no
    /// `Vec` of outputs. Tasks may call the executor again (subtasks) as with
    /// [`execute`](Executor::execute).
    ///
    /// The default collects with [`execute`](Executor::execute) first; executors override it to
    /// stream.
    fn execute_ordered<'x, 't, E: Execute<'t>, F: FnMut(E::Output)>(&'x self, tasks: Vec<E>, each: F) {
        self.execute(tasks).into_iter().for_each(each);
    }

    /// Splits work, as a scope does: `f` hands tasks to [`Split::spawn`]; they may borrow anything
    /// that outlives the call (`'t`), and all of them are done when `split` returns. The tasks go
    /// to the pool as one batch, so any idle thread takes them; a task may `split` again, and its
    /// own tasks are taken the same way.
    fn split<'t, F: FnOnce(&mut Split<'t>)>(&self, f: F) {
        let mut s = Split { tasks: Vec::new() };
        f(&mut s);
        if !s.tasks.is_empty() {
            self.execute(s.tasks);
        }
    }
}

/// One task of a [`Split`]: no output, it writes what it makes where it borrowed.
pub type Task<'t> = Box<dyn FnOnce() + Send + 't>;

/// The tasks one [`Executor::split`] hands out.
pub struct Split<'t> {
    tasks: Vec<Task<'t>>,
}

impl<'t> Split<'t> {
    /// Adds a task: it runs on whichever thread is idle, before `split` returns.
    #[inline]
    pub fn spawn(&mut self, task: impl FnOnce() + Send + 't) {
        self.tasks.push(Box::new(task));
    }

    /// How many tasks are spawned so far.
    #[inline]
    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }
}
