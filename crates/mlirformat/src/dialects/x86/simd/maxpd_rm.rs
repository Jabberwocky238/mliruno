use super::*;

/// `maxpd`（寄存器、内存）
#[mlir::op(
    "x86.maxpd_rm",
    asmfmt = "maxpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 5F /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MaxpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
