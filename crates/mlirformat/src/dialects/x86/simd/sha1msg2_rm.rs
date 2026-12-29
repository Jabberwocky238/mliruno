use super::*;

/// `sha1msg2`（寄存器、内存）
#[mlir::op(
    "x86.sha1msg2_rm",
    asmfmt = "sha1msg2 $dst:xmm1, $addr:m128",
    mcfmt = "0F 38 CA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha1msg2Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
