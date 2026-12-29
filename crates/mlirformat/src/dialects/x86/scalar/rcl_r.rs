use super::*;

/// `rcl`（寄存器）
#[mlir::op(
    "x86.rcl_r",
    asmfmt = "rcl $dst:r16 \
        | rcl $dst:r32 \
        | rcl $dst:r64 \
        | rcl $dst:r8",
    mcfmt = "66 D1 /2({dst, src1}) o16 \
        | D1 /2({dst, src1}) o32 \
        | REX.W D1 /2({dst, src1}) \
        | D0 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RclR {
    pub src1: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
