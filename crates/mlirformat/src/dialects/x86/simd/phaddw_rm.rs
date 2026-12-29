use super::*;

/// `phaddw`（寄存器、内存）
#[mlir::op(
    "x86.phaddw_rm",
    asmfmt = "phaddw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 01 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhaddwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
