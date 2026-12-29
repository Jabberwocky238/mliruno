use super::*;

/// `vcomisbf16`（寄存器、内存）
#[mlir::op(
    "x86.vcomisbf16_rm",
    asmfmt = "vcomisbf16 $src1:xmm1, $addr:m16",
    mcfmt = "EVEX.LIG.66.MAP5.W0 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcomisbf16Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
