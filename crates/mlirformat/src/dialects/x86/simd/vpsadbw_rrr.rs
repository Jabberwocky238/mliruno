use super::*;

/// `vpsadbw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpsadbw_rrr",
    asmfmt = "vpsadbw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpsadbw $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpsadbw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpsadbw $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpsadbw $dst:zmm1, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) F6 /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) F6 /r(dst, src2) \
        | EVEX.128.66.0F.W0(src1) F6 /r(dst, src2) \
        | EVEX.256.66.0F.W0(src1) F6 /r(dst, src2) \
        | EVEX.512.66.0F.W0(src1) F6 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpsadbwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
