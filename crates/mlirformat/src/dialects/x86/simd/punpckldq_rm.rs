use super::*;

/// `punpckldq`（寄存器、内存）
#[mlir::op(
    "x86.punpckldq_rm",
    asmfmt = "punpckldq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 62 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckldqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
