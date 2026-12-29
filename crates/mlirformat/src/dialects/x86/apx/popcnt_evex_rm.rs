use super::*;

/// `popcnt`（寄存器、内存）
#[mlir::op(
    "x86.popcnt_evex_rm",
    asmfmt = "{evex} popcnt $dst:r16, $addr:m16 \
        | {evex} popcnt $dst:r32, $addr:m32 \
        | {evex} popcnt $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 88 /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0 88 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 88 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PopcntEvexRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
