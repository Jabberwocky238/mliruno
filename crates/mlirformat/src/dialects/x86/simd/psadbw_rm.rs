use super::*;

/// `psadbw`（寄存器、内存）
#[mlir::op(
    "x86.psadbw_rm",
    asmfmt = "psadbw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F6 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsadbwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
