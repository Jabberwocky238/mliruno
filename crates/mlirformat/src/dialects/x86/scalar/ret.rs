use super::*;

/// `ret`（无操作数）
#[mlir::op(
    "x86.ret",
    asmfmt = "ret \
        | ret \
        | ret",
    mcfmt = "66 C3 o16 \
        | C3 o32 N.E. \
        | C3 o32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Ret {
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub enc: EncVariant,
}
