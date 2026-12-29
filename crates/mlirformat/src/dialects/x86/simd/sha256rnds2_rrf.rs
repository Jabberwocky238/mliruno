use super::*;

/// `sha256rnds2`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.sha256rnds2_rrf",
    asmfmt = "sha256rnds2 $dst:xmm1, $src2:xmm2, <xmm0>",
    mcfmt = "0F 38 CB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha256rnds2Rrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub xmm0: ValueId,
    #[dtype]
    pub dst: Vreg,
}
