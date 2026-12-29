use super::*;

/// `popcnt`（寄存器、寄存器）
#[mlir::op(
    "x86.popcnt_evex_rr",
    asmfmt = "{evex} popcnt $dst:r16, $src2:r16 \
        | {evex} popcnt $dst:r32, $src2:r32 \
        | {evex} popcnt $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 88 /r({dst, src1}, src2) \
        | w32: EVEX.128.MAP4.W0 88 /r(dst, src2) \
        | w64: EVEX.128.MAP4.W1 88 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct PopcntEvexRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
