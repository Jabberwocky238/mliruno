//! 执行器的 dyn 形式：`moremath::Executor` 的 `execute` 是泛型方法，不能做成 dyn；
//! 解析、打印与 pass 都改传 [`Exec`]，任意 `Executor` 自动实现它。

use alloc::boxed::Box;
use alloc::vec::Vec;

use moremath::Executor;

/// 一个任务：没有返回值，结果由任务自己写进它借用的位置
pub type Task<'t> = Box<dyn FnOnce() + Send + 't>;

/// 能以 dyn 形式传递的执行器。任务可以再调用 [`Exec::run`]（嵌套并行），由执行器统一调度。
pub trait Exec: Sync {
    /// 同时可跑的任务数
    fn threads(&self) -> usize;

    /// 跑完全部任务才返回；任务可借用调用方的任何东西
    fn run<'t>(&self, tasks: Vec<Task<'t>>);
}

impl<E: Executor + Sync> Exec for E {
    #[inline]
    fn threads(&self) -> usize {
        Executor::threads(self)
    }

    #[inline]
    fn run<'t>(&self, tasks: Vec<Task<'t>>) {
        self.execute(tasks);
    }
}
