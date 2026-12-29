use super::*;

/// `haddps`（寄存器、内存）
#[mlir::op(
    "x86.haddps_rm",
    asmfmt = "haddps $dst:xmm1, $addr:m128",
    mcfmt = "F2 0F 7C /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct HaddpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
