use super::*;

/// `and`（寄存器、内存）
#[mlir::op(
    "x86.and_evex_rm",
    asmfmt = "{evex} and $dst:r16, $addr:m16 \
        | {evex} and $dst:r32, $addr:m32 \
        | {evex} and $dst:r64, $addr:m64 \
        | {evex} and $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 22 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndEvexRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
