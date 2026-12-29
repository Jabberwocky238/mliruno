use super::*;

/// `vcomish`（寄存器、内存）
#[mlir::op(
    "x86.vcomish_rm",
    asmfmt = "vcomish $src1:xmm1, $addr:m16",
    mcfmt = "EVEX.LIG.MAP5.W0 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcomishRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
