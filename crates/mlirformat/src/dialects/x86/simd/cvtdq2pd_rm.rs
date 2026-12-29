use super::*;

/// `cvtdq2pd`（寄存器、内存）
#[mlir::op(
    "x86.cvtdq2pd_rm",
    asmfmt = "cvtdq2pd $dst:xmm1, $addr:m64",
    mcfmt = "F3 0F E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtdq2pdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
