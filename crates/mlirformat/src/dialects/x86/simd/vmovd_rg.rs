use super::*;

/// `vmovd`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vmovd_rg",
    asmfmt = "vmovd $dst:xmm1, $src1:r32 \
        | vmovd $dst:xmm1, $src1:r32",
    mcfmt = "VEX.128.66.0F.W0 6E /r(dst, src1) \
        | EVEX.128.66.0F.W0 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovdRg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
