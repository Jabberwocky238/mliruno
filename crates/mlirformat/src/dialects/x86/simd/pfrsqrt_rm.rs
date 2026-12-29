use super::*;

/// `pfrsqrt`（寄存器、内存）
#[mlir::op(
    "x86.pfrsqrt_rm",
    asmfmt = "pfrsqrt $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 97",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfrsqrtRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
