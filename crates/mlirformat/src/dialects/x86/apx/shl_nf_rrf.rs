use super::*;

/// `shl`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shl_nf_rrf",
    asmfmt = "{nf} shl $dst:r8, $src2:r8, <cl> \
        | {nf} shl $dst:r16, $src2:r16, <cl> \
        | {nf} shl $dst:r32, $src2:r32, <cl> \
        | {nf} shl $dst:r64, $src2:r64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) D2 /4(src2) rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D3 /4(src2) rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D3 /4(src2) rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D3 /4(src2) rcx=cl"
)]
#[derive(PartialEq)]
pub struct ShlNfRrf {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub rcx: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
