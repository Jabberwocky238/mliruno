use super::*;

/// `subss`（寄存器、内存）
#[mlir::op(
    "x86.subss_rm",
    asmfmt = "subss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 5C /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
