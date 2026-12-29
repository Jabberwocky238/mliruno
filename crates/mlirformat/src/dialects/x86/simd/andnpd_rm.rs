use super::*;

/// `andnpd`（寄存器、内存）
#[mlir::op(
    "x86.andnpd_rm",
    asmfmt = "andnpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 55 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndnpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
