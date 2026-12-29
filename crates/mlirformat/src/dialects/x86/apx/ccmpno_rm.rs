use super::*;

/// `ccmpno`（寄存器、内存）
#[mlir::op(
    "x86.ccmpno_rm",
    asmfmt = "ccmpno {dfv} $src1:r16, $addr:m16 \
        | ccmpno {dfv} $src1:r32, $addr:m32 \
        | ccmpno {dfv} $src1:r64, $addr:m64 \
        | ccmpno {dfv} $src1:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC1 3B /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC1 3B /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.SC1 3B /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC1 3A /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpnoRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
