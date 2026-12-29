use super::*;

/// `psubusw`（寄存器、内存）
#[mlir::op(
    "x86.psubusw_rm",
    asmfmt = "psubusw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F D9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubuswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
