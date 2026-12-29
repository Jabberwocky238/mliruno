use super::*;

/// `vmovd`（通用寄存器、寄存器）
#[mlir::op(
    "x86.vmovd_gr",
    asmfmt = "vmovd $dst:r32, $src1:xmm2 \
        | vmovd $dst:r32, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.W0 7E /r(src1, dst) \
        | EVEX.128.66.0F.W0 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmovdGr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
