use super::*;

/// `shld`（寄存器、寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_rrrf",
    asmfmt = "shld $dst:r16, $src2:r16, $src3:r16, <cl> \
        | shld $dst:r32, $src2:r32, $src3:r32, <cl> \
        | shld $dst:r64, $src2:r64, $src3:r64, <cl>",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) A5 /r(src3, src2) rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) A5 /r(src3, src2) rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) A5 /r(src3, src2) rcx=cl"
)]
#[derive(PartialEq)]
pub struct ShldRrrf {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub rcx: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
