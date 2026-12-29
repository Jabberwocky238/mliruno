use super::*;

/// `psubw`（寄存器、内存）
#[mlir::op(
    "x86.psubw_rm",
    asmfmt = "psubw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
