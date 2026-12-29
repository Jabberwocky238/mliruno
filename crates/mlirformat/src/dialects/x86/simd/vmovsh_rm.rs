use super::*;

/// `vmovsh`（寄存器、内存）
#[mlir::op(
    "x86.vmovsh_rm",
    asmfmt = "vmovsh $dst:xmm1 {k1}{z}, $addr:m16",
    mcfmt = "EVEX.LIG.F3.MAP5.W0 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovshRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
