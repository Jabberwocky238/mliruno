use super::*;

/// `dec`（寄存器）
#[mlir::op(
    "x86.dec_nf_r",
    asmfmt = "{nf} dec $dst:r16 \
        | {nf} dec $dst:r32 \
        | {nf} dec $dst:r64 \
        | {nf} dec $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF FF /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF FF /1({dst, src1}) \
        | EVEX.128.MAP4.W1.NF FF /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF FE /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct DecNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
