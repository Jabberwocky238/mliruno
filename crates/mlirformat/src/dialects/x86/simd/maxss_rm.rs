use super::*;

/// `maxss`（寄存器、内存）
#[mlir::op(
    "x86.maxss_rm",
    asmfmt = "maxss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 5F /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MaxssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
