use super::*;

/// `cvtpi2pd`（寄存器、内存）
#[mlir::op(
    "x86.cvtpi2pd_rm",
    asmfmt = "cvtpi2pd $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 2A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtpi2pdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
