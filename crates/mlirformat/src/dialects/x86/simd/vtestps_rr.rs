use super::*;

/// `vtestps`（寄存器、寄存器）
#[mlir::op(
    "x86.vtestps_rr",
    asmfmt = "vtestps $src1:xmm1, $src2:xmm2 \
        | vtestps $src1:ymm1, $src2:ymm2",
    mcfmt = "VEX.128.66.0F38.W0 0E /r(src1, src2) \
        | VEX.256.66.0F38.W0 0E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VtestpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
