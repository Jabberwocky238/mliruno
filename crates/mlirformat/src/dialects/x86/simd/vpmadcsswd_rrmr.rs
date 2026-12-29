use super::*;

/// `vpmadcsswd`（寄存器、寄存器、内存、寄存器）
#[mlir::op(
    "x86.vpmadcsswd_rrmr",
    asmfmt = "vpmadcsswd $dst:xmm1, $src1:xmm2, $addr:m128, $src2:xmm4",
    mcfmt = "XOP.128.08.W0(src1) A6 /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmadcsswdRrmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
