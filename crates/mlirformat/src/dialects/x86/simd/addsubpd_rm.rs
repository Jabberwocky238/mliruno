use super::*;

/// `addsubpd`（寄存器、内存）
#[mlir::op(
    "x86.addsubpd_rm",
    asmfmt = "addsubpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F D0 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddsubpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
