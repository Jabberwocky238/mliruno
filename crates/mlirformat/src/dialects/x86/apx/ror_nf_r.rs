use super::*;

/// `ror`（寄存器）
#[mlir::op(
    "x86.ror_nf_r",
    asmfmt = "{nf} ror $dst:r16 \
        | {nf} ror $dst:r32 \
        | {nf} ror $dst:r64 \
        | {nf} ror $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D0 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
