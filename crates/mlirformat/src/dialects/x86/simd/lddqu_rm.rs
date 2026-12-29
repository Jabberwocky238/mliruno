use super::*;

/// `lddqu`（寄存器、内存）
#[mlir::op(
    "x86.lddqu_rm",
    asmfmt = "lddqu $dst:xmm1, $addr:m128",
    mcfmt = "F2 0F F0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LddquRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
