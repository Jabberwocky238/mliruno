use super::*;

/// `vprotw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vprotw_rrr",
    asmfmt = "vprotw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vprotw $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 91 /r(dst, src1) \
        | XOP.128.09.W1(src1) 91 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VprotwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
