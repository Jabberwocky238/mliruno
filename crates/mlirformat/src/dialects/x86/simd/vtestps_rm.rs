use super::*;

/// `vtestps`（寄存器、内存）
#[mlir::op(
    "x86.vtestps_rm",
    asmfmt = "vtestps $src1:xmm1, $addr:m128 \
        | vtestps $src1:ymm1, $addr:m256",
    mcfmt = "VEX.128.66.0F38.W0 0E /r(src1, addr) \
        | VEX.256.66.0F38.W0 0E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VtestpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
