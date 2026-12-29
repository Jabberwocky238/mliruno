use super::*;

/// `xor`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.xor_rmr",
    asmfmt = "xor $dst:r8, $addr:m8, $src3:r8 \
        | xor $dst:r16, $addr:m16, $src3:r16 \
        | xor $dst:r32, $addr:m32, $src3:r32 \
        | xor $dst:r64, $addr:m64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 30 /r(src3, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 31 /r(src3, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 31 /r(src3, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 31 /r(src3, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorRmr {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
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
