use super::*;

/// `shld`（寄存器、内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_rmrf",
    asmfmt = "shld $dst:r16, $addr:m16, $src3:r16, <cl> \
        | shld $dst:r32, $addr:m32, $src3:r32, <cl> \
        | shld $dst:r64, $addr:m64, $src3:r64, <cl>",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) A5 /r(src3, addr) disp8*1 rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) A5 /r(src3, addr) disp8*1 rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) A5 /r(src3, addr) disp8*1 rcx=cl",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldRmrf {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub rcx: ValueId,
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
