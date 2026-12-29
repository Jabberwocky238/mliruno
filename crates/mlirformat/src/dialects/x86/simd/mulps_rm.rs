use super::*;

/// `mulps`（寄存器、内存）
#[mlir::op(
    "x86.mulps_rm",
    asmfmt = "mulps $dst:xmm1, $addr:m128",
    mcfmt = "0F 59 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
