use super::*;

/// `vmovq`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovq_rr",
    asmfmt = "vmovq $dst:xmm1, $src1:xmm2 \
        | vmovq $dst:xmm1, $src1:xmm2",
    mcfmt = "VEX.128.F3.0F.WIG 7E /r(dst, src1) \
        | EVEX.128.F3.0F.W1 7E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovqRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
