use super::*;

/// `sha256msg1`（寄存器、内存）
#[mlir::op(
    "x86.sha256msg1_rm",
    asmfmt = "sha256msg1 $dst:xmm1, $addr:m128",
    mcfmt = "0F 38 CC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha256msg1Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
