use super::*;

/// `vmovq`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vmovq_rg",
    asmfmt = "vmovq $dst:xmm1, $src1:r64 \
        | vmovq $dst:xmm1, $src1:r64",
    mcfmt = "VEX.128.66.0F.W1 6E /r(dst, src1) \
        | EVEX.128.66.0F.W1 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovqRg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
