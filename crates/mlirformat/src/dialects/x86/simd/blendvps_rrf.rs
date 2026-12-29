use super::*;

/// `blendvps`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.blendvps_rrf",
    asmfmt = "blendvps $dst:xmm1, $src2:xmm2, <xmm0>",
    mcfmt = "66 0F 38 14 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct BlendvpsRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub xmm0: ValueId,
    #[dtype]
    pub dst: Vreg,
}
