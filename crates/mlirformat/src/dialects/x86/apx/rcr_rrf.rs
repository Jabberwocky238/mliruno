use super::*;

/// `rcr`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.rcr_rrf",
    asmfmt = "rcr $dst:r8, $src2:r8, <cl> \
        | rcr $dst:r16, $src2:r16, <cl> \
        | rcr $dst:r32, $src2:r32, <cl> \
        | rcr $dst:r64, $src2:r64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) D2 /3(src2) rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D3 /3(src2) rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND(dst) D3 /3(src2) rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND(dst) D3 /3(src2) rcx=cl"
)]
#[derive(PartialEq)]
pub struct RcrRrf {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub rcx: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
