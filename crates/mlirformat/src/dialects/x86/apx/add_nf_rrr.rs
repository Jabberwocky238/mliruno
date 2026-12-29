use super::*;

/// `add`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.add_nf_rrr",
    asmfmt = "{nf} add $dst:r8, $src2:r8, $src3:r8 \
        | {nf} add $dst:r8, $src2:r8, $src3:r8 \
        | {nf} add $dst:r16, $src2:r16, $src3:r16 \
        | {nf} add $dst:r16, $src2:r16, $src3:r16 \
        | {nf} add $dst:r32, $src2:r32, $src3:r32 \
        | {nf} add $dst:r32, $src2:r32, $src3:r32 \
        | {nf} add $dst:r64, $src2:r64, $src3:r64 \
        | {nf} add $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 00 /r(src3, src2) \
        | w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 02 /r(src2, src3) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 01 /r(src3, src2) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 03 /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 01 /r(src3, src2) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 03 /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 01 /r(src3, src2) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 03 /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct AddNfRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
