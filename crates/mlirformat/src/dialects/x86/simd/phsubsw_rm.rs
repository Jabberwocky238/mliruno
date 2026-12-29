use super::*;

/// `phsubsw`（寄存器、内存）
#[mlir::op(
    "x86.phsubsw_rm",
    asmfmt = "phsubsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 07 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhsubswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
