use super::*;

/// `vmovw`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vmovw_rg",
    asmfmt = "vmovw $dst:xmm1, $src1:r32 \
        | vmovw $dst:xmm1, $src1:r64",
    mcfmt = "EVEX.128.66.MAP5.W0 6E /r(dst, src1) \
        | EVEX.128.66.MAP5.W1 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovwRg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
