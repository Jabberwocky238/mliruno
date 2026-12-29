use super::*;

/// `sha256msg2`（寄存器、内存）
#[mlir::op(
    "x86.sha256msg2_rm",
    asmfmt = "sha256msg2 $dst:xmm1, $addr:m128",
    mcfmt = "0F 38 CD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha256msg2Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
