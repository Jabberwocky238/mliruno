use super::*;

/// `andnps`（寄存器、内存）
#[mlir::op(
    "x86.andnps_rm",
    asmfmt = "andnps $dst:xmm1, $addr:m128",
    mcfmt = "0F 55 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndnpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
