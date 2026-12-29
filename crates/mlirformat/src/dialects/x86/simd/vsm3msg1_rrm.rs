use super::*;

/// `vsm3msg1`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsm3msg1_rrm",
    asmfmt = "vsm3msg1 $dst:xmm1, $src2:xmm2, $addr:m128",
    mcfmt = "VEX.128.0F38.W0(src2) DA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsm3msg1Rrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
