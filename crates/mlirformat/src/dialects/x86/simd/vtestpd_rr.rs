use super::*;

/// `vtestpd`（寄存器、寄存器）
#[mlir::op(
    "x86.vtestpd_rr",
    asmfmt = "vtestpd $src1:xmm1, $src2:xmm2 \
        | vtestpd $src1:ymm1, $src2:ymm2",
    mcfmt = "VEX.128.66.0F38.W0 0F /r(src1, src2) \
        | VEX.256.66.0F38.W0 0F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VtestpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
