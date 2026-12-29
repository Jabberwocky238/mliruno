use super::*;

/// `cvtps2pd`（寄存器、内存）
#[mlir::op(
    "x86.cvtps2pd_rm",
    asmfmt = "cvtps2pd $dst:xmm1, $addr:m64",
    mcfmt = "0F 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtps2pdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
