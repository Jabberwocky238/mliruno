use super::*;

/// `lzcnt`（寄存器、寄存器）
#[mlir::op(
    "x86.lzcnt_evex_rr",
    asmfmt = "{evex} lzcnt $dst:r16, $src2:r16 \
        | {evex} lzcnt $dst:r32, $src2:r32 \
        | {evex} lzcnt $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 F5 /r({dst, src1}, src2) \
        | w32: EVEX.128.MAP4.W0 F5 /r(dst, src2) \
        | w64: EVEX.128.MAP4.W1 F5 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct LzcntEvexRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
