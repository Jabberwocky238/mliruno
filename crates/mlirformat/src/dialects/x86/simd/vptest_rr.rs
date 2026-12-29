use super::*;

/// `vptest`（寄存器、寄存器）
#[mlir::op(
    "x86.vptest_rr",
    asmfmt = "vptest $src1:xmm1, $src2:xmm2 \
        | vptest $src1:ymm1, $src2:ymm2",
    mcfmt = "VEX.128.66.0F38.WIG 17 /r(src1, src2) \
        | VEX.256.66.0F38.WIG 17 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VptestRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
