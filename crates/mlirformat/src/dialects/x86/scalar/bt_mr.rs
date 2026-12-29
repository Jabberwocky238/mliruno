use super::*;

/// `bt`（内存、寄存器）
#[mlir::op(
    "x86.bt_mr",
    asmfmt = "bt $addr:m16, $src1:r16 \
        | bt $addr:m32, $src1:r32 \
        | bt $addr:m64, $src1:r64",
    mcfmt = "66 0F A3 /r(src1, addr) o16 \
        | 0F A3 /r(src1, addr) o32 \
        | REX.W 0F A3 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
