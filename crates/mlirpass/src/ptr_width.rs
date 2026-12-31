//! 目标的指针宽度。

use mlirformat::dialects::llvm::LlvmLayout;

/// 指针宽度（目标差异，SPEC e0329abf6：做成类型参数，公共部分写在 `impl<P: PtrWidth>` 里）
pub trait PtrWidth: 'static {
    /// 指针（与 `index`）的位数
    const BITS: u32;

    /// 这个指针宽度下 LLVM 的数据布局
    const LAYOUT: LlvmLayout = LlvmLayout::new(Self::BITS);
}

/// 32 位指针（RV32 等）
#[derive(Debug, Clone, Copy, Default)]
pub struct P32;

impl PtrWidth for P32 {
    const BITS: u32 = 32;
}

/// 64 位指针
#[derive(Debug, Clone, Copy, Default)]
pub struct P64;

impl PtrWidth for P64 {
    const BITS: u32 = 64;
}
