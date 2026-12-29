use super::*;

/// `vmovmskps`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovmskps_rr",
    asmfmt = "vmovmskps $dst:r32, $src1:xmm2 \
        | vmovmskps $dst:r32, $src1:ymm2",
    mcfmt = "VEX.128.0F.WIG 50 /r(dst, src1) \
        | VEX.256.0F.WIG 50 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovmskpsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
