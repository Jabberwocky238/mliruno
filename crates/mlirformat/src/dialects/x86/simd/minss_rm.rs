use super::*;

/// `minss`（寄存器、内存）
#[mlir::op(
    "x86.minss_rm",
    asmfmt = "minss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 5D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MinssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
