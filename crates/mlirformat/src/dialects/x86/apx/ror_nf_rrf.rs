use super::*;

/// `ror`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.ror_nf_rrf",
    asmfmt = "{nf} ror $dst:r8, $src2:r8, <cl> \
        | {nf} ror $dst:r16, $src2:r16, <cl> \
        | {nf} ror $dst:r32, $src2:r32, <cl> \
        | {nf} ror $dst:r64, $src2:r64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) D2 /1(src2) rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D3 /1(src2) rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D3 /1(src2) rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D3 /1(src2) rcx=cl"
)]
#[derive(PartialEq)]
pub struct RorNfRrf {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub rcx: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
