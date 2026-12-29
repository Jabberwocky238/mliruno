use super::*;

/// `packsswb`（寄存器、内存）
#[mlir::op(
    "x86.packsswb_rm",
    asmfmt = "packsswb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 63 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PacksswbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
