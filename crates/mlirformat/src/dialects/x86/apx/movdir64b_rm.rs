use super::*;

/// `movdir64b`（寄存器、内存）
#[mlir::op(
    "x86.movdir64b_rm",
    asmfmt = "movdir64b $src1:r16, $addr:m512 \
        | movdir64b $src1:r32, $addr:m512 \
        | movdir64b $src1:r64, $addr:m512 \
        | movdir64b $src1:r32, $addr:m512 \
        | movdir64b $src1:r64, $addr:m512",
    mcfmt = "66 0F 38 F8 /r(src1, addr) N.E. a16 disp8*1 \
        | 67 66 0F 38 F8 /r(src1, addr) disp8*1 \
        | 66 0F 38 F8 /r(src1, addr) disp8*1 \
        | 67 EVEX.128.66.MAP4.W0 F8 /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 F8 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Movdir64bRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
