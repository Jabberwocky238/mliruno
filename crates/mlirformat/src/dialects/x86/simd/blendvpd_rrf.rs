use super::*;

/// `blendvpd`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.blendvpd_rrf",
    asmfmt = "blendvpd $dst:xmm1, $src2:xmm2, <xmm0>",
    mcfmt = "66 0F 38 15 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct BlendvpdRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub xmm0: ValueId,
    #[dtype]
    pub dst: Vreg,
}
