//! 第一次用时才建的缓存，几个线程可以同时读。

use alloc::boxed::Box;
use core::marker::PhantomData;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};

/// 可由别的内容重新推出的 `T`。没有锁，也不等待：几个线程撞上时各建一份，先放进去的算数，其余的丢掉。
///
/// 指针非空时来自 [`Box::into_raw`]，归这里所有；只读期间只会由空变为非空，清空、换掉都要 `&mut`，所以借出的 `&T` 一直有效。
pub(crate) struct Lazy<T: Send + Sync>(AtomicPtr<T>, PhantomData<Box<T>>);

impl<T: Send + Sync> Lazy<T> {
    pub(crate) fn new() -> Self {
        Self(AtomicPtr::new(ptr::null_mut()), PhantomData)
    }

    /// 取出内容，没有就用 `make` 建
    #[inline]
    pub(crate) fn get(&self, make: impl FnOnce() -> T) -> &T {
        let p = self.0.load(Ordering::Acquire);
        if p.is_null() {
            return self.fill(make());
        }
        // SAFETY: 见类型说明
        unsafe { &*p }
    }

    #[cold]
    fn fill(&self, made: T) -> &T {
        let new = Box::into_raw(Box::new(made));
        let p = match self.0.compare_exchange(ptr::null_mut(), new, Ordering::Release, Ordering::Acquire) {
            Ok(_) => new,
            Err(first) => {
                // SAFETY: `new` 没放进去，只有这里有
                drop(unsafe { Box::from_raw(new) });
                first
            }
        };
        // SAFETY: 见类型说明
        unsafe { &*p }
    }

    /// 已经建了的内容
    #[inline]
    pub(crate) fn get_mut(&mut self) -> Option<&mut T> {
        // SAFETY: 见类型说明；`&mut self` 期间没有别的引用
        unsafe { self.0.get_mut().as_mut() }
    }

    /// 拿走内容，留下空的
    #[inline]
    pub(crate) fn take(&mut self) -> Option<Box<T>> {
        let p = core::mem::replace(self.0.get_mut(), ptr::null_mut());
        // SAFETY: 见类型说明；这里已清空，不会再有人取到它
        (!p.is_null()).then(|| unsafe { Box::from_raw(p) })
    }

    /// 换成 `v`
    #[inline]
    pub(crate) fn put(&mut self, v: Option<Box<T>>) {
        self.take();
        *self.0.get_mut() = v.map_or(ptr::null_mut(), Box::into_raw);
    }
}

impl<T: Send + Sync> Drop for Lazy<T> {
    fn drop(&mut self) {
        self.take();
    }
}

/// 缓存不跟着复制，副本用到时自己建
impl<T: Send + Sync> Clone for Lazy<T> {
    fn clone(&self) -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use alloc::sync::Arc;
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn first_one_wins_and_nothing_leaks() {
        let live = Arc::new(());
        let mut cell = Lazy::new();
        let start = std::sync::Barrier::new(8);
        let seen: Vec<usize> = std::thread::scope(|s| {
            let run = |i: usize| {
                let (cell, live, start) = (&cell, &live, &start);
                s.spawn(move || {
                    start.wait();
                    cell.get(|| (i, live.clone())).0
                })
            };
            (0..8).map(run).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(seen.iter().all(|&x| x == seen[0]), "各线程看到的是同一份");
        assert_eq!(Arc::strong_count(&live), 2, "没放进去的都丢了");
        // 已有内容就不再建；副本是空的
        assert_eq!(cell.get(|| unreachable!()).0, seen[0]);
        assert_eq!(cell.clone().get(|| (99, live.clone())).0, 99);
        let had = cell.take();
        assert!(had.is_some() && cell.take().is_none());
        cell.put(had);
        cell.put(None);
        assert_eq!(Arc::strong_count(&live), 1);
    }
}
