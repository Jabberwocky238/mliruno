use super::*;

/// `vsm3msg2`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsm3msg2_rrm",
    asmfmt = "vsm3msg2 $dst:xmm1, $src2:xmm2, $addr:m128",
    mcfmt = "VEX.128.66.0F38.W0(src2) DA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsm3msg2Rrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
