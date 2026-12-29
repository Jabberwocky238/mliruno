use super::*;

/// `and`（寄存器、寄存器）
#[mlir::op(
    "x86.and_nf_rr",
    asmfmt = "{nf} and $dst:r16, $src2:r16 \
        | {nf} and $dst:r32, $src2:r32 \
        | {nf} and $dst:r64, $src2:r64 \
        | {nf} and $dst:r8, $src2:r8 \
        | {nf} and $dst:r16, $src2:r16 \
        | {nf} and $dst:r32, $src2:r32 \
        | {nf} and $dst:r64, $src2:r64 \
        | {nf} and $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 20 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0.NF 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 22 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
