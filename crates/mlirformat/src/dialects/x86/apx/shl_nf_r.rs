use super::*;

/// `shl`（寄存器）
#[mlir::op(
    "x86.shl_nf_r",
    asmfmt = "{nf} shl $dst:r16 \
        | {nf} shl $dst:r32 \
        | {nf} shl $dst:r64 \
        | {nf} shl $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D0 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
