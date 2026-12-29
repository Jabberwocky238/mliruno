use super::*;

/// `vcvtsd2sh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtsd2sh_rrm",
    asmfmt = "vcvtsd2sh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "EVEX.LIG.F2.MAP5.W1(src1) 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsd2shRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
