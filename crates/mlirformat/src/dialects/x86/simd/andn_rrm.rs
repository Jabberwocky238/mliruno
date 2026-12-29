use super::*;

/// `andn`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.andn_rrm",
    asmfmt = "andn $dst:r32, $src1:r32, $addr:m32 \
        | andn $dst:r64, $src1:r64, $addr:m64 \
        | andn $dst:r32, $src1:r32, $addr:m32 \
        | andn $dst:r64, $src1:r64, $addr:m64",
    mcfmt = "VEX.128.0F38.W0(src1) F2 /r(dst, addr) disp8*1 \
        | VEX.128.0F38.W1(src1) F2 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W0(src1) F2 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W1(src1) F2 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndnRrm {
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
