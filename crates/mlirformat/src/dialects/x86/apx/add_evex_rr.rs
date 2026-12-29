use super::*;

/// `add`（寄存器、寄存器）
#[mlir::op(
    "x86.add_evex_rr",
    asmfmt = "{evex} add $dst:r16, $src2:r16 \
        | {evex} add $dst:r32, $src2:r32 \
        | {evex} add $dst:r64, $src2:r64 \
        | {evex} add $dst:r8, $src2:r8 \
        | {evex} add $dst:r16, $src2:r16 \
        | {evex} add $dst:r32, $src2:r32 \
        | {evex} add $dst:r64, $src2:r64 \
        | {evex} add $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 01 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 00 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 03 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 02 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
