use super::*;

/// `sub`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.sub_nf_rrr",
    asmfmt = "{nf} sub $dst:r8, $src2:r8, $src3:r8 \
        | {nf} sub $dst:r8, $src2:r8, $src3:r8 \
        | {nf} sub $dst:r16, $src2:r16, $src3:r16 \
        | {nf} sub $dst:r16, $src2:r16, $src3:r16 \
        | {nf} sub $dst:r32, $src2:r32, $src3:r32 \
        | {nf} sub $dst:r32, $src2:r32, $src3:r32 \
        | {nf} sub $dst:r64, $src2:r64, $src3:r64 \
        | {nf} sub $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 28 /r(src3, src2) \
        | w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 2A /r(src2, src3) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 29 /r(src3, src2) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 2B /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 29 /r(src3, src2) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 2B /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 29 /r(src3, src2) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 2B /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct SubNfRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
