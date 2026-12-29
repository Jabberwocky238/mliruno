use super::*;

/// `hsubpd`（寄存器、内存）
#[mlir::op(
    "x86.hsubpd_rm",
    asmfmt = "hsubpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 7D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct HsubpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
