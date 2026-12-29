use super::*;

/// `sha1nexte`（寄存器、内存）
#[mlir::op(
    "x86.sha1nexte_rm",
    asmfmt = "sha1nexte $dst:xmm1, $addr:m128",
    mcfmt = "0F 38 C8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha1nexteRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
