use super::*;

/// `ud1`（寄存器、内存）
#[mlir::op(
    "x86.ud1_rm",
    asmfmt = "ud1 $src1:r32, $addr:m32 \
        | ud1 $src1:r64, $addr:m64 \
        | ud1 $src1:r16, $addr:m16",
    mcfmt = "0F B9 /r(src1, addr) o32 \
        | REX.W 0F B9 /r(src1, addr) \
        | 66 0F B9 /r(src1, addr) o16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Ud1Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
