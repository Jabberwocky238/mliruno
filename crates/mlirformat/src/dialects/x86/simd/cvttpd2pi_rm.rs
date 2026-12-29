use super::*;

/// `cvttpd2pi`（寄存器、内存）
#[mlir::op(
    "x86.cvttpd2pi_rm",
    asmfmt = "cvttpd2pi $dst:mm1, $addr:m128",
    mcfmt = "66 0F 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvttpd2piRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
