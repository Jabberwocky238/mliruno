//! 执行器的 dyn 形式：`functable::Executor` 的方法是泛型的，不能做成 dyn；
//! 解析、打印与 pass 都改传 [`Exec`]，任意 `Executor` 自动实现它。
//!
//! 并行一律经 [`split`](trait.Exec.html#method.split)（同 `Executor::split`，作用如 `thread::scope`）：
//! 闭包里 `s.spawn(..)` 拆出任务，任务可借用调用方的东西，`split` 返回时全部完成；拆出的任务由空闲线程领走，
//! 任务里还可以再 `split`。

use std::any::Any;

use functable::{Executor, Split};

/// [`execute_ordered`](trait.Exec.html#method.execute_ordered) 的类型擦除任务
type ErasedTask<'t> = Box<dyn FnOnce() -> Box<dyn Any + Send> + Send + 't>;

/// 能以 dyn 形式传递的执行器。
pub trait Exec: Sync {
    /// 同时可跑的任务数
    fn threads(&self) -> usize;

    /// [`split`](trait.Exec.html#method.split) 的 dyn 形式：`f` 只被调用一次。直接用 `split`。
    fn split_dyn<'t>(&self, f: &mut dyn FnMut(&mut Split<'t>));

    /// [`execute_ordered`](trait.Exec.html#method.execute_ordered) 的 dyn 形式。直接用 `execute_ordered`。
    fn execute_ordered_dyn<'t>(&self, tasks: Vec<ErasedTask<'t>>, each: &mut dyn FnMut(Box<dyn Any + Send>));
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

    #[inline]
    fn execute_ordered_dyn<'t>(&self, tasks: Vec<ErasedTask<'t>>, each: &mut dyn FnMut(Box<dyn Any + Send>)) {
        Executor::execute_ordered(self, tasks, each);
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

    /// 按顺序回调（同 `Executor::execute_ordered`）：任务并行跑，结果按任务顺序逐个交给 `each`，
    /// 调用方可以编好一块写一块（流式输出）
    pub fn execute_ordered<'t, R: Send + 'static, T: FnOnce() -> R + Send + 't>(&self, tasks: Vec<T>, mut each: impl FnMut(R)) {
        let tasks = tasks.into_iter().map(|t| Box::new(move || Box::new(t()) as Box<dyn Any + Send>) as ErasedTask<'t>).collect();
        self.execute_ordered_dyn(tasks, &mut |r| each(*r.downcast::<R>().expect("execute_ordered：结果就是任务返回的类型")));
    }
}
