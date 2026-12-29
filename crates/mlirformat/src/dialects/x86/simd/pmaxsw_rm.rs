use super::*;

/// `pmaxsw`（寄存器、内存）
#[mlir::op(
    "x86.pmaxsw_rm",
    asmfmt = "pmaxsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F EE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
