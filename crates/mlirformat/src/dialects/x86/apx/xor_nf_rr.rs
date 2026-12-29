use super::*;

/// `xor`（寄存器、寄存器）
#[mlir::op(
    "x86.xor_nf_rr",
    asmfmt = "{nf} xor $dst:r16, $src2:r16 \
        | {nf} xor $dst:r32, $src2:r32 \
        | {nf} xor $dst:r64, $src2:r64 \
        | {nf} xor $dst:r8, $src2:r8 \
        | {nf} xor $dst:r16, $src2:r16 \
        | {nf} xor $dst:r32, $src2:r32 \
        | {nf} xor $dst:r64, $src2:r64 \
        | {nf} xor $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 30 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0.NF 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 32 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct XorNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
