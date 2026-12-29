use super::*;

/// `unpckhps`（寄存器、内存）
#[mlir::op(
    "x86.unpckhps_rm",
    asmfmt = "unpckhps $dst:xmm1, $addr:m128",
    mcfmt = "0F 15 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UnpckhpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
