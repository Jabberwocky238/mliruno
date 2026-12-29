use super::*;

/// `rol`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rol_nf_rf",
    asmfmt = "{nf} rol $dst:r16, <cl> \
        | {nf} rol $dst:r32, <cl> \
        | {nf} rol $dst:r64, <cl> \
        | {nf} rol $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W1.NF D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W0.NF D2 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolNfRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
