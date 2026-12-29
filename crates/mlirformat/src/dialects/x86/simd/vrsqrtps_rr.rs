use super::*;

/// `vrsqrtps`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrtps_rr",
    asmfmt = "vrsqrtps $dst:xmm1, $src1:xmm2 \
        | vrsqrtps $dst:ymm1, $src1:ymm2",
    mcfmt = "VEX.128.0F.WIG 52 /r(dst, src1) \
        | VEX.256.0F.WIG 52 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VrsqrtpsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
