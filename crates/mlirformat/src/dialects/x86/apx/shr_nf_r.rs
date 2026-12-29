use super::*;

/// `shr`（寄存器）
#[mlir::op(
    "x86.shr_nf_r",
    asmfmt = "{nf} shr $dst:r16 \
        | {nf} shr $dst:r32 \
        | {nf} shr $dst:r64 \
        | {nf} shr $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D0 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
