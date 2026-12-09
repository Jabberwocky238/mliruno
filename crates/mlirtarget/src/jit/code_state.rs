//! 代码的状态机（同 HotSpot nmethod）

/// 装进代码缓存的一块的状态：`Live` → `NotEntrant` → `Retired` → `Freed`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeState {
    /// 入口槽指向它，可以调用
    Live,
    /// 入口槽已改指别处（新版本或解析 / 编译桩），新调用不再进来；正在执行的照常跑完
    NotEntrant,
    /// 调用方声明不再有执行中的，等 [`CodeCache::collect`](crate::CodeCache::collect) 释放
    Retired,
    /// 已释放：内存填成陷阱指令，还回空闲表
    Freed,
}
