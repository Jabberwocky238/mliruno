use super::*;

/// `bts`（寄存器、寄存器）
#[mlir::op(
    "x86.bts_rr",
    asmfmt = "bts $dst:r16, $src2:r16 \
        | lock bts $dst:r16, $src2:r16 \
        | bts $dst:r32, $src2:r32 \
        | lock bts $dst:r32, $src2:r32 \
        | bts $dst:r64, $src2:r64 \
        | lock bts $dst:r64, $src2:r64",
    mcfmt = "66 0F AB /r(src2, {dst, src1}) o16 \
        | F0 66 0F AB /r(src2, {dst, src1}) o16 \
        | 0F AB /r(src2, {dst, src1}) o32 \
        | F0 0F AB /r(src2, {dst, src1}) o32 \
        | REX.W 0F AB /r(src2, {dst, src1}) \
        | F0 REX.W 0F AB /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct BtsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
