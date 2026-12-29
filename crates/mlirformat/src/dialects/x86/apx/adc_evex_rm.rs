use super::*;

/// `adc`（寄存器、内存）
#[mlir::op(
    "x86.adc_evex_rm",
    asmfmt = "{evex} adc $dst:r16, $addr:m16 \
        | {evex} adc $dst:r32, $addr:m32 \
        | {evex} adc $dst:r64, $addr:m64 \
        | {evex} adc $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 13 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 13 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 13 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 12 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcEvexRm {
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
