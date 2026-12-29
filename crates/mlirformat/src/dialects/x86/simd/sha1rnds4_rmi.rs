use super::*;

/// `sha1rnds4`（寄存器、内存、立即数）
#[mlir::op(
    "x86.sha1rnds4_rmi",
    asmfmt = "sha1rnds4 $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "0F 3A CC /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha1rnds4Rmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
