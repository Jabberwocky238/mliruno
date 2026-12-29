use super::*;

/// `rol`（寄存器）
#[mlir::op(
    "x86.rol_nf_r",
    asmfmt = "{nf} rol $dst:r16 \
        | {nf} rol $dst:r32 \
        | {nf} rol $dst:r64 \
        | {nf} rol $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D0 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
