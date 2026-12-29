use super::*;

/// `vfrczps`（寄存器、寄存器）
#[mlir::op(
    "x86.vfrczps_rr",
    asmfmt = "vfrczps $dst:xmm1, $src1:xmm2 \
        | vfrczps $dst:ymm1, $src1:ymm2",
    mcfmt = "XOP.128.09.W0 80 /r(dst, src1) \
        | XOP.256.09.W0 80 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VfrczpsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
