use super::*;

/// `pblendvb`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.pblendvb_rrf",
    asmfmt = "pblendvb $dst:xmm1, $src2:xmm2, <xmm0>",
    mcfmt = "66 0F 38 10 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PblendvbRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub xmm0: ValueId,
    #[dtype]
    pub dst: Vreg,
}
