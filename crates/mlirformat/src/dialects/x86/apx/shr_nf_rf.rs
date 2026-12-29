use super::*;

/// `shr`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shr_nf_rf",
    asmfmt = "{nf} shr $dst:r16, <cl> \
        | {nf} shr $dst:r32, <cl> \
        | {nf} shr $dst:r64, <cl> \
        | {nf} shr $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D2 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrNfRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
