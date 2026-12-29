use super::*;

/// `vhaddps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vhaddps_rrr",
    asmfmt = "vhaddps $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vhaddps $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.F2.0F.WIG(src1) 7C /r(dst, src2) \
        | VEX.256.F2.0F.WIG(src1) 7C /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VhaddpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
