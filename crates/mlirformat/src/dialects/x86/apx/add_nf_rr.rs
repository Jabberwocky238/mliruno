use super::*;

/// `add`（寄存器、寄存器）
#[mlir::op(
    "x86.add_nf_rr",
    asmfmt = "{nf} add $dst:r16, $src2:r16 \
        | {nf} add $dst:r32, $src2:r32 \
        | {nf} add $dst:r64, $src2:r64 \
        | {nf} add $dst:r8, $src2:r8 \
        | {nf} add $dst:r16, $src2:r16 \
        | {nf} add $dst:r32, $src2:r32 \
        | {nf} add $dst:r64, $src2:r64 \
        | {nf} add $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF 00 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0.NF 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1.NF 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0.NF 02 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddNfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
