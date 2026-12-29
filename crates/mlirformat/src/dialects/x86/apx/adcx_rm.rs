use super::*;

/// `adcx`（寄存器、内存）
#[mlir::op(
    "x86.adcx_rm",
    asmfmt = "adcx $dst:r32, $addr:m32 \
        | adcx $dst:r64, $addr:m64 \
        | adcx $dst:r32, $addr:m32 \
        | adcx $dst:r64, $addr:m64",
    mcfmt = "66 0F 38 F6 /r({dst, src1}, addr) disp8*1 \
        | 66 REX.W 0F 38 F6 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 66 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.66.MAP4.W1 66 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcxRm {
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
