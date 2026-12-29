use super::*;

/// `dec`（寄存器）
#[mlir::op(
    "x86.dec_r",
    asmfmt = "dec $dst:r16 \
        | lock dec $dst:r16 \
        | dec $dst:r16 \
        | dec $dst:r32 \
        | lock dec $dst:r32 \
        | dec $dst:r32 \
        | dec $dst:r64 \
        | lock dec $dst:r64 \
        | dec $dst:r8 \
        | lock dec $dst:r8",
    mcfmt = "66 FF /1({dst, src1}) o16 \
        | F0 66 FF /1({dst, src1}) o16 \
        | 66 48+rd({dst, src1}) o16 N.E. \
        | FF /1({dst, src1}) o32 \
        | F0 FF /1({dst, src1}) o32 \
        | 48+rd({dst, src1}) o32 N.E. \
        | REX.W FF /1({dst, src1}) \
        | F0 REX.W FF /1({dst, src1}) \
        | FE /1({dst, src1}) \
        | F0 FE /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct DecR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
