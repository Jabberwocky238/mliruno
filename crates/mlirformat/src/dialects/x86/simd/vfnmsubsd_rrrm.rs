use super::*;

/// `vfnmsubsd`（寄存器、寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfnmsubsd_rrrm",
    asmfmt = "vfnmsubsd $dst:xmm1, $src1:xmm2, $src2:xmm3, $addr:m64",
    mcfmt = "VEX.LIG.66.0F3A.W1(src1) 7F /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfnmsubsdRrrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
