//! 一批任务边放边做：放任务的线程不等，做任务的线程有活才起、没活就退出。不用锁，也不等待、不轮询。
//!
//! 每个任务一个槽。`state` 一个字里记着"放好还没人领的任务数"和"在跑的线程数"，两个数一起改：线程只在没有待领任务的那一刻退出，
//! 放任务的只在线程数没到上限时起新线程，所以不会有放好了却没人做的任务。

use std::sync::atomic::{AtomicPtr, AtomicU64, Ordering};
use std::thread::Scope;

/// 做任务的线程（pass → 发射）的栈大小：256 MiB，同线程池。栈留大（只占虚拟地址）：pass 在大函数、深嵌套的 IR 上有递归，
/// 缺省的 2 MiB 会溢出（macOS 上表现为 SIGBUS）
const WORKER_STACK: usize = 256 << 20;

/// `state` 的高 32 位是待领的任务数，低 32 位是在跑的线程数
const TASK: u64 = 1 << 32;

pub(crate) struct Workers<T, R, F> {
    tasks: Slots<T>,
    results: Slots<R>,
    state: AtomicU64,
    /// 最多同时跑几个线程
    limit: u64,
    work: F,
}

impl<T: Send, R: Send, F: Fn(T) -> R + Sync> Workers<T, R, F> {
    /// `n` 个序号，最多 `limit` 个线程同时做 `work`
    pub(crate) fn new(n: usize, limit: usize, work: F) -> Self {
        Self { tasks: Slots::new(n), results: Slots::new(n), state: AtomicU64::new(0), limit: limit.clamp(1, u32::MAX as usize) as u64, work }
    }

    /// 放序号 `i` 的任务（一个序号只放一次），线程不够时起一个；系统不给线程（地址空间或线程数有限制）时本线程自己做到没有为止
    pub(crate) fn put<'s>(&'s self, s: &'s Scope<'s, '_>, i: usize, t: T)
    where
        T: 's,
        R: 's,
        F: 's,
    {
        self.tasks.put(i, t);
        let more = |v: u64| if v % TASK < self.limit { v + TASK + 1 } else { v + TASK };
        let before = self.state.update(Ordering::AcqRel, Ordering::Acquire, more);
        if before % TASK < self.limit && std::thread::Builder::new().stack_size(WORKER_STACK).spawn_scoped(s, || self.run()).is_err() {
            self.run();
        }
    }

    /// 一个线程：领到没有为止
    fn run(&self) {
        while self.claim() {
            // 领到的数不超过放好的任务数，所以一定有一个槽是满的
            let (i, t) = loop {
                if let Some(found) = (0..self.tasks.0.len()).find_map(|i| self.tasks.take(i).map(|t| (i, t))) {
                    break found;
                }
            };
            self.results.put(i, (self.work)(t));
        }
    }

    /// 有待领的就领一个；没有就把自己从在跑的线程里减掉
    fn claim(&self) -> bool {
        let before = self.state.update(Ordering::AcqRel, Ordering::Acquire, |v| if v >= TASK { v - TASK } else { v - 1 });
        before >= TASK
    }

    /// 全部结果，按序号；没放过任务的序号没有结果。在放任务的 `thread::scope` 结束后调用，那时放过的都做完了
    pub(crate) fn into_results(self) -> Vec<R> {
        assert_eq!(self.state.load(Ordering::Acquire), 0, "有放好却没做的任务，或线程没退出");
        (0..self.results.0.len()).filter_map(|i| self.results.take(i)).collect()
    }
}

/// 各放一次、各取一次的槽；空的是空指针
struct Slots<T>(Vec<AtomicPtr<T>>);

impl<T> Slots<T> {
    fn new(n: usize) -> Self {
        Self((0..n).map(|_| AtomicPtr::new(core::ptr::null_mut())).collect())
    }

    fn put(&self, i: usize, t: T) {
        let old = self.0[i].swap(Box::into_raw(Box::new(t)), Ordering::AcqRel);
        debug_assert!(old.is_null(), "一个序号只放一次");
    }

    fn take(&self, i: usize) -> Option<T> {
        let p = self.0[i].swap(core::ptr::null_mut(), Ordering::AcqRel);
        // SAFETY: 非空的由 `put` 的 Box::into_raw 得来；swap 换成空指针，只有这一个线程拿到它
        (!p.is_null()).then(|| *unsafe { Box::from_raw(p) })
    }
}

impl<T> Drop for Slots<T> {
    fn drop(&mut self) {
        for i in 0..self.0.len() {
            drop(self.take(i));
        }
    }
}
