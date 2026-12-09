//! 表项适配：只记住具体 op 类型 `T`，各行为的表项 trait 为它实现。

/// 注册表里的一项：只记住具体 op 类型 `T`（不占空间）。各行为的表项 trait（`Handler` 等）分别为它实现：
/// 从 `SsaCfg` 取出 `T`，再调该行为的方法
pub struct Typed<T>(core::marker::PhantomData<fn() -> T>);

impl<T: mlircontext::Op<'static>> Typed<T> {
    /// 表项
    pub fn new() -> Self {
        Self(core::marker::PhantomData)
    }

    /// `T` 的完整 op 名（表的键），如 `arith.addi`
    pub fn name() -> alloc::string::String {
        // `concat` 的容量正好：建 op 时名字转成定长的 `Str`，不必再分配一次
        [T::DIALECT, ".", T::NAME].concat()
    }
}
