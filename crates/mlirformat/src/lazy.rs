//! 用到时才算、只算一次的值，不加锁：并发时各算各的，先挂上的算数，输家释放自己那份（同驻留表建块的做法）。
//! 注册表随 [`Dialects`](crate::Dialects) 走、可以跨线程共用，所以不能用 `core::cell::OnceCell`。

use alloc::boxed::Box;
use core::marker::PhantomData;
use core::ptr;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering::{AcqRel, Acquire};

/// 用到时才算的值
pub(crate) struct Lazy<T> {
    at: AtomicPtr<T>,
    own: PhantomData<Box<T>>,
}

impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Self { at: AtomicPtr::new(ptr::null_mut()), own: PhantomData }
    }
}

impl<T: Send + Sync> Lazy<T> {
    /// 已经算好的值
    pub(crate) fn get(&self) -> Option<&T> {
        // SAFETY: 不为空时是 [`Lazy::get_or`] 由 `Box` 转来、写好才发布的，只在 `drop`（独占）时释放
        unsafe { self.at.load(Acquire).as_ref() }
    }

    /// 取值，还没有就用 `f` 算
    pub(crate) fn get_or(&self, f: impl FnOnce() -> T) -> &T {
        if let Some(v) = self.get() {
            return v;
        }
        let fresh = Box::into_raw(Box::new(f()));
        match self.at.compare_exchange(ptr::null_mut(), fresh, AcqRel, Acquire) {
            // SAFETY: 刚发布，同 [`Lazy::get`]
            Ok(_) => unsafe { &*fresh },
            Err(won) => {
                // SAFETY: `fresh` 刚由上面的 `Box` 转来，没有发布出去
                drop(unsafe { Box::from_raw(fresh) });
                // SAFETY: `won` 是别的线程发布的，同 [`Lazy::get`]
                unsafe { &*won }
            }
        }
    }
}

impl<T> Drop for Lazy<T> {
    fn drop(&mut self) {
        let p = *self.at.get_mut();
        if !p.is_null() {
            // SAFETY: 由 `Box` 转来，这里独占，只释放一次
            drop(unsafe { Box::from_raw(p) });
        }
    }
}

impl<T> core::fmt::Debug for Lazy<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Lazy")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    /// 释放时记一次
    struct Counted<'a>(&'a AtomicUsize, usize);

    impl Drop for Counted<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    #[test]
    fn computed_once_when_asked() {
        let drops = AtomicUsize::new(0);
        let v = Lazy::default();
        assert!(v.get().is_none());
        assert_eq!(v.get_or(|| Counted(&drops, 7)).1, 7);
        assert_eq!(v.get_or(|| unreachable!("已经有了，不再算")).1, 7);
        assert_eq!(drops.load(Relaxed), 0);
        drop(v);
        assert_eq!(drops.load(Relaxed), 1);
        drop(Lazy::<Counted<'_>>::default());
        assert_eq!(drops.load(Relaxed), 1);
    }

    /// 几个线程同时要：都拿到同一份，算了几份就释放几份
    #[test]
    fn raced() {
        for _ in 0..200 {
            let (made, drops) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let v = Lazy::default();
            let seen: alloc::vec::Vec<(usize, usize)> = std::thread::scope(|s| {
                let hs: alloc::vec::Vec<_> = (0..4)
                    .map(|_| {
                        s.spawn(|| {
                            let x: &Counted<'_> = v.get_or(|| Counted(&drops, made.fetch_add(1, Relaxed)));
                            (ptr::from_ref(x) as usize, x.1)
                        })
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            assert!(seen.iter().all(|x| *x == seen[0]), "{seen:?}");
            drop(v);
            assert_eq!(made.load(Relaxed), drops.load(Relaxed));
        }
    }
}
