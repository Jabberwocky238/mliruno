use super::*;

/// `str`（寄存器）
#[mlir::op(
    "x86.str_r",
    asmfmt = "str $dst:r16 \
        | str $dst:r32 \
        | str $dst:r64",
    mcfmt = "w16: 66 0F 00 /1({dst, src1}) o16 \
        | w32: 0F 00 /1(dst) o32 \
        | w64: REX.W 0F 00 /1(dst)"
)]
#[derive(PartialEq)]
pub struct StrR {
    pub src1: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
