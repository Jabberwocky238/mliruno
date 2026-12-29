use super::*;

/// `addss`（寄存器、内存）
#[mlir::op(
    "x86.addss_rm",
    asmfmt = "addss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 58 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
