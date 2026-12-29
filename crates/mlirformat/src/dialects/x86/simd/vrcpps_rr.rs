use super::*;

/// `vrcpps`（寄存器、寄存器）
#[mlir::op(
    "x86.vrcpps_rr",
    asmfmt = "vrcpps $dst:xmm1, $src1:xmm2 \
        | vrcpps $dst:ymm1, $src1:ymm2",
    mcfmt = "VEX.128.0F.WIG 53 /r(dst, src1) \
        | VEX.256.0F.WIG 53 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VrcppsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
