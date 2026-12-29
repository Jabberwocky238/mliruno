use super::*;

/// `sha256rnds2`（寄存器、内存、写死的操作数）
#[mlir::op(
    "x86.sha256rnds2_rmf",
    asmfmt = "sha256rnds2 $dst:xmm1, $addr:m128, <xmm0>",
    mcfmt = "0F 38 CB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Sha256rnds2Rmf {
    pub src1: ValueId,
    pub xmm0: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
