use super::*;

/// `psubsw`（寄存器、内存）
#[mlir::op(
    "x86.psubsw_rm",
    asmfmt = "psubsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
