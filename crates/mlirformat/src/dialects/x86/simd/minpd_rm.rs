use super::*;

/// `minpd`（寄存器、内存）
#[mlir::op(
    "x86.minpd_rm",
    asmfmt = "minpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 5D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MinpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
