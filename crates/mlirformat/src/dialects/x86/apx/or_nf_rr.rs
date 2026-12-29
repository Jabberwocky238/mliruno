use super::*;

/// `or`（寄存器、寄存器）
#[mlir::op(
    "x86.or_nf_rr",
    asmfmt = "{nf} or $dst:r16, $src2:r16 \
        | {nf} or $dst:r32, $src2:r32 \
        | {nf} or $dst:r64, $src2:r64 \
        | {nf} or $dst:r8, $src2:r8 \
        | {nf} or $dst:r16, $src2:r16 \
        | {nf} or $dst:r32, $src2:r32 \
        | {nf} or $dst:r64, $src2:r64 \
        | {nf} or $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 08 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0.NF 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 0A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct OrNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
