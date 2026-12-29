use super::*;

/// `xor`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.xor_nf_rrr",
    asmfmt = "{nf} xor $dst:r8, $src2:r8, $src3:r8 \
        | {nf} xor $dst:r8, $src2:r8, $src3:r8 \
        | {nf} xor $dst:r16, $src2:r16, $src3:r16 \
        | {nf} xor $dst:r16, $src2:r16, $src3:r16 \
        | {nf} xor $dst:r32, $src2:r32, $src3:r32 \
        | {nf} xor $dst:r32, $src2:r32, $src3:r32 \
        | {nf} xor $dst:r64, $src2:r64, $src3:r64 \
        | {nf} xor $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 30 /r(src3, src2) \
        | w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 32 /r(src2, src3) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 31 /r(src3, src2) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 33 /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 31 /r(src3, src2) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 33 /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 31 /r(src3, src2) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 33 /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct XorNfRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
