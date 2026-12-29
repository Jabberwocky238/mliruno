use super::*;

/// `punpckhdq`（寄存器、内存）
#[mlir::op(
    "x86.punpckhdq_rm",
    asmfmt = "punpckhdq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 6A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhdqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
