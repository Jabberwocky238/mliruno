use super::*;

/// `vmulsh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vmulsh_rrr",
    asmfmt = "vmulsh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W0(src1) 59 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmulshRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
