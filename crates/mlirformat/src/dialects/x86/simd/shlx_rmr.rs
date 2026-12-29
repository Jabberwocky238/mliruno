use super::*;

/// `shlx`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.shlx_rmr",
    asmfmt = "shlx $dst:r32, $addr:m32, $src1:r32 \
        | shlx $dst:r64, $addr:m64, $src1:r64 \
        | shlx $dst:r32, $addr:m32, $src1:r32 \
        | shlx $dst:r64, $addr:m64, $src1:r64",
    mcfmt = "VEX.128.66.0F38.W0(src1) F7 /r(dst, addr) disp8*1 \
        | VEX.128.66.0F38.W1(src1) F7 /r(dst, addr) disp8*1 \
        | EVEX.128.66.0F38.W0(src1) F7 /r(dst, addr) disp8*1 \
        | EVEX.128.66.0F38.W1(src1) F7 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlxRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
