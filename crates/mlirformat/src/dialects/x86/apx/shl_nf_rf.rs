use super::*;

/// `shl`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shl_nf_rf",
    asmfmt = "{nf} shl $dst:r16, <cl> \
        | {nf} shl $dst:r32, <cl> \
        | {nf} shl $dst:r64, <cl> \
        | {nf} shl $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D2 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlNfRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
