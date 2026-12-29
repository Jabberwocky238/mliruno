use super::*;

/// `paddd`（寄存器、内存）
#[mlir::op(
    "x86.paddd_rm",
    asmfmt = "paddd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F FE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PadddRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
