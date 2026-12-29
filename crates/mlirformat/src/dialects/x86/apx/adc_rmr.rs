use super::*;

/// `adc`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.adc_rmr",
    asmfmt = "adc $dst:r8, $addr:m8, $src3:r8 \
        | adc $dst:r16, $addr:m16, $src3:r16 \
        | adc $dst:r32, $addr:m32, $src3:r32 \
        | adc $dst:r64, $addr:m64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 10 /r(src3, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 11 /r(src3, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 11 /r(src3, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 11 /r(src3, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcRmr {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub flags: ValueId,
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
