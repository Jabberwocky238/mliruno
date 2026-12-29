use super::*;

/// `vmovhlps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vmovhlps_rrr",
    asmfmt = "vmovhlps $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vmovhlps $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "VEX.128.0F.WIG(src1) 12 /r(dst, src2) \
        | EVEX.128.0F.W0(src1) 12 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VmovhlpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
