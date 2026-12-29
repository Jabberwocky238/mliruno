use super::*;

/// `add`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.add_rrm",
    asmfmt = "add $dst:r8, $src2:r8, $addr:m8 \
        | add $dst:r16, $src2:r16, $addr:m16 \
        | add $dst:r32, $src2:r32, $addr:m32 \
        | add $dst:r64, $src2:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 02 /r(src2, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 03 /r(src2, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND(dst) 03 /r(src2, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND(dst) 03 /r(src2, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddRrm {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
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
