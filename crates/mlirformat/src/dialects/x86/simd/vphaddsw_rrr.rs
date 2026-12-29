use super::*;

/// `vphaddsw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vphaddsw_rrr",
    asmfmt = "vphaddsw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vphaddsw $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 03 /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) 03 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VphaddswRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
