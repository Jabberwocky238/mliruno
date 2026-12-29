use super::*;

/// `sub`（寄存器、寄存器）
#[mlir::op(
    "x86.sub_nf_rr",
    asmfmt = "{nf} sub $dst:r16, $src2:r16 \
        | {nf} sub $dst:r32, $src2:r32 \
        | {nf} sub $dst:r64, $src2:r64 \
        | {nf} sub $dst:r8, $src2:r8 \
        | {nf} sub $dst:r16, $src2:r16 \
        | {nf} sub $dst:r32, $src2:r32 \
        | {nf} sub $dst:r64, $src2:r64 \
        | {nf} sub $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 28 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0.NF 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 2A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
