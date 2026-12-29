use super::*;

/// `call`（寄存器）
#[mlir::op(
    "x86.call_r64",
    asmfmt = "call $src1:r64 \
        | notrack call $src1:r64",
    mcfmt = "FF /2(src1) \
        | 3E FF /2(src1)"
)]
#[derive(PartialEq)]
pub struct CallR64 {
    pub src1: ValueId,
    pub rsp: ValueId,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}
