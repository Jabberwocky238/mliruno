use super::*;

/// `vmovq`（通用寄存器、寄存器）
#[mlir::op(
    "x86.vmovq_gr",
    asmfmt = "vmovq $dst:r64, $src1:xmm2 \
        | vmovq $dst:r64, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.W1 7E /r(src1, dst) \
        | EVEX.128.66.0F.W1 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct VmovqGr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
