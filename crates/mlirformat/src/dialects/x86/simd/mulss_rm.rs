use super::*;

/// `mulss`（寄存器、内存）
#[mlir::op(
    "x86.mulss_rm",
    asmfmt = "mulss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 59 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
