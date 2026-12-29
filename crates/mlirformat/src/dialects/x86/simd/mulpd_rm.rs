use super::*;

/// `mulpd`（寄存器、内存）
#[mlir::op(
    "x86.mulpd_rm",
    asmfmt = "mulpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 59 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
