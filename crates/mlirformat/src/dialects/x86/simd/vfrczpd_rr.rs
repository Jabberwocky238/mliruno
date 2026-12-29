use super::*;

/// `vfrczpd`（寄存器、寄存器）
#[mlir::op(
    "x86.vfrczpd_rr",
    asmfmt = "vfrczpd $dst:xmm1, $src1:xmm2 \
        | vfrczpd $dst:ymm1, $src1:ymm2",
    mcfmt = "XOP.128.09.W0 81 /r(dst, src1) \
        | XOP.256.09.W0 81 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VfrczpdRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
