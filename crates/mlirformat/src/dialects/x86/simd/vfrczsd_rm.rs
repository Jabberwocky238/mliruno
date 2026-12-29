use super::*;

/// `vfrczsd`（寄存器、内存）
#[mlir::op(
    "x86.vfrczsd_rm",
    asmfmt = "vfrczsd $dst:xmm1, $addr:m64",
    mcfmt = "XOP.128.09.W0 83 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfrczsdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
