use super::*;

/// `rcl`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rcl_rf",
    asmfmt = "rcl $dst:r16, <cl> \
        | rcl $dst:r32, <cl> \
        | rcl $dst:r64, <cl> \
        | rcl $dst:r8, <cl>",
    mcfmt = "66 D3 /2({dst, src1}) o16 \
        | D3 /2({dst, src1}) o32 \
        | REX.W D3 /2({dst, src1}) \
        | D2 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RclRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
