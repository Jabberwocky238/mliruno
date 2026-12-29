use super::*;

/// `not`（寄存器）
#[mlir::op(
    "x86.not_r",
    asmfmt = "not $dst:r16 \
        | lock not $dst:r16 \
        | not $dst:r32 \
        | lock not $dst:r32 \
        | not $dst:r64 \
        | lock not $dst:r64 \
        | not $dst:r8 \
        | lock not $dst:r8",
    mcfmt = "66 F7 /2({dst, src1}) o16 \
        | F0 66 F7 /2({dst, src1}) o16 \
        | F7 /2({dst, src1}) o32 \
        | F0 F7 /2({dst, src1}) o32 \
        | REX.W F7 /2({dst, src1}) \
        | F0 REX.W F7 /2({dst, src1}) \
        | F6 /2({dst, src1}) \
        | F0 F6 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct NotR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
