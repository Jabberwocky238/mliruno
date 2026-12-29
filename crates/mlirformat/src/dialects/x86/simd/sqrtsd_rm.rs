use super::*;

/// `sqrtsd`（寄存器、内存）
#[mlir::op(
    "x86.sqrtsd_rm",
    asmfmt = "sqrtsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 51 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SqrtsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
