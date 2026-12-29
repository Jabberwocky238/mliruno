use super::*;

/// `phaddd`（寄存器、内存）
#[mlir::op(
    "x86.phaddd_rm",
    asmfmt = "phaddd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 02 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhadddRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
