use super::*;

/// `sha1msg1`（寄存器、内存）
#[mlir::op(
    "x86.sha1msg1_rm",
    asmfmt = "sha1msg1 $dst:xmm1, $addr:m128",
    mcfmt = "0F 38 C9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha1msg1Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
