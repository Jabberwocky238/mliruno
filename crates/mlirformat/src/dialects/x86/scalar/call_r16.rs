use super::*;

/// `call`（寄存器）
#[mlir::op(
    "x86.call_r16",
    asmfmt = "call $src1:r16 \
        | notrack call $src1:r16",
    mcfmt = "66 FF /2(src1) o16 N.E. \
        | 3E 66 FF /2(src1) o16 N.E."
)]
#[derive(PartialEq)]
pub struct CallR16 {
    pub src1: ValueId,
    pub esp: ValueId,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}
