use super::*;

/// `cvtps2pi`（寄存器、内存）
#[mlir::op(
    "x86.cvtps2pi_rm",
    asmfmt = "cvtps2pi $dst:mm1, $addr:m64",
    mcfmt = "0F 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtps2piRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
