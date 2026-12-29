use super::*;

/// `adc`（寄存器、内存）
#[mlir::op(
    "x86.adc_rm",
    asmfmt = "adc $dst:r16, $addr:m16 \
        | adc $dst:r32, $addr:m32 \
        | adc $dst:r64, $addr:m64 \
        | adc $dst:r8, $addr:m8",
    mcfmt = "66 13 /r({dst, src1}, addr) o16 \
        | 13 /r({dst, src1}, addr) o32 \
        | REX.W 13 /r({dst, src1}, addr) \
        | 12 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcRm {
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
