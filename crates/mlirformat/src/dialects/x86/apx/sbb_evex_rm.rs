use super::*;

/// `sbb`（寄存器、内存）
#[mlir::op(
    "x86.sbb_evex_rm",
    asmfmt = "{evex} sbb $dst:r16, $addr:m16 \
        | {evex} sbb $dst:r32, $addr:m32 \
        | {evex} sbb $dst:r64, $addr:m64 \
        | {evex} sbb $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 1B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 1B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 1B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 1A /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbEvexRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
