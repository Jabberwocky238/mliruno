use super::*;

/// `ror`（寄存器、写死的操作数）
#[mlir::op(
    "x86.ror_nf_rf",
    asmfmt = "{nf} ror $dst:r16, <cl> \
        | {nf} ror $dst:r32, <cl> \
        | {nf} ror $dst:r64, <cl> \
        | {nf} ror $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D2 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorNfRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
