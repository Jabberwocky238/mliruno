use super::*;

/// `inc`（寄存器）
#[mlir::op(
    "x86.inc_nf_r",
    asmfmt = "{nf} inc $dst:r16 \
        | {nf} inc $dst:r32 \
        | {nf} inc $dst:r64 \
        | {nf} inc $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF FF /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF FF /0({dst, src1}) \
        | EVEX.128.MAP4.W1.NF FF /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF FE /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct IncNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
