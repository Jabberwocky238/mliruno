use super::*;

/// `cvtsd2ss`（寄存器、内存）
#[mlir::op(
    "x86.cvtsd2ss_rm",
    asmfmt = "cvtsd2ss $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 5A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtsd2ssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
