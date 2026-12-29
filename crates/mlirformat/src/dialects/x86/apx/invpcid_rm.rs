use super::*;

/// `invpcid`（寄存器、内存）
#[mlir::op(
    "x86.invpcid_rm",
    asmfmt = "invpcid $src1:r32, $addr:m128 \
        | invpcid $src1:r64, $addr:m128 \
        | invpcid $src1:r64, $addr:m128",
    mcfmt = "66 0F 38 82 /r(src1, addr) N.E. disp8*1 \
        | 66 0F 38 82 /r(src1, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W0 F2 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct InvpcidRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
