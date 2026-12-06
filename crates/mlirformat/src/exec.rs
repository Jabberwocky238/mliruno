//! 执行器的 dyn 形式：`moremath::Executor` 的方法是泛型的，不能做成 dyn；
//! 解析、打印与 pass 都改传 [`Exec`]，任意 `Executor` 自动实现它。
//!
//! 并行一律经 [`split`](trait.Exec.html#method.split)（同 `Executor::split`，作用如 `thread::scope`）：
//! 闭包里 `s.spawn(..)` 拆出任务，任务可借用调用方的东西，`split` 返回时全部完成；拆出的任务由空闲线程领走，
//! 任务里还可以再 `split`。

use moremath::{Executor, Split};

/// 能以 dyn 形式传递的执行器。
pub trait Exec: Sync {
    /// 同时可跑的任务数
    fn threads(&self) -> usize;

    /// [`split`](trait.Exec.html#method.split) 的 dyn 形式：`f` 只被调用一次。直接用 `split`。
    fn split_dyn<'t>(&self, f: &mut dyn FnMut(&mut Split<'t>));
}

impl<E: Executor + Sync> Exec for E {
    #[inline]
    fn threads(&self) -> usize {
        Executor::threads(self)
    }

    #[inline]
    fn split_dyn<'t>(&self, f: &mut dyn FnMut(&mut Split<'t>)) {
        Executor::split(self, |s| f(s));
    }
}

impl dyn Exec + '_ {
    /// 拆任务（同 `Executor::split`）：`f` 里 `s.spawn(..)` 的任务都跑完才返回
    #[inline]
    pub fn split<'t, F: FnOnce(&mut Split<'t>)>(&self, f: F) {
        let mut f = Some(f);
        self.split_dyn(&mut |s| {
            if let Some(f) = f.take() {
                f(s);
            }
        });
    }
}
