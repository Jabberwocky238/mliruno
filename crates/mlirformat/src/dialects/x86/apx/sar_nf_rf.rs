use super::*;

/// `sar`（寄存器、写死的操作数）
#[mlir::op(
    "x86.sar_nf_rf",
    asmfmt = "{nf} sar $dst:r16, <cl> \
        | {nf} sar $dst:r32, <cl> \
        | {nf} sar $dst:r64, <cl> \
        | {nf} sar $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D2 /7({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SarNfRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
