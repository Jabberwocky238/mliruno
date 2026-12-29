use super::*;

/// `cvttps2pi`（寄存器、内存）
#[mlir::op(
    "x86.cvttps2pi_rm",
    asmfmt = "cvttps2pi $dst:mm1, $addr:m64",
    mcfmt = "0F 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvttps2piRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
