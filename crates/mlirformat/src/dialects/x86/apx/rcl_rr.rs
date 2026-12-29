use super::*;

/// `rcl`（寄存器、寄存器）
#[mlir::op(
    "x86.rcl_rr",
    asmfmt = "rcl $dst:r16, $src2:r16 \
        | rcl $dst:r32, $src2:r32 \
        | rcl $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D1 /2(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) D1 /2(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) D1 /2(src2)"
)]
#[derive(PartialEq)]
pub struct RclRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
