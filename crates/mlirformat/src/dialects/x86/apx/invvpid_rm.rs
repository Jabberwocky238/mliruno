use super::*;

/// `invvpid`（寄存器、内存）
#[mlir::op(
    "x86.invvpid_rm",
    asmfmt = "invvpid $src1:r32, $addr:m128 \
        | invvpid $src1:r64, $addr:m128 \
        | invvpid $src1:r64, $addr:m128",
    mcfmt = "66 0F 38 81 /r(src1, addr) N.E. disp8*1 \
        | 66 0F 38 81 /r(src1, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W0 F1 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct InvvpidRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
