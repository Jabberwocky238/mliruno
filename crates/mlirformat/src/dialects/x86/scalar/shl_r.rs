use super::*;

/// `shl`（寄存器）
#[mlir::op(
    "x86.shl_r",
    asmfmt = "shl $dst:r16 \
        | shl $dst:r32 \
        | shl $dst:r64 \
        | shl $dst:r8",
    mcfmt = "66 D1 /4({dst, src1}) o16 \
        | D1 /4({dst, src1}) o32 \
        | REX.W D1 /4({dst, src1}) \
        | D0 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
