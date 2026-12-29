use super::*;

/// `sar`（寄存器）
#[mlir::op(
    "x86.sar_r",
    asmfmt = "sar $dst:r16 \
        | sar $dst:r32 \
        | sar $dst:r64 \
        | sar $dst:r8",
    mcfmt = "66 D1 /7({dst, src1}) o16 \
        | D1 /7({dst, src1}) o32 \
        | REX.W D1 /7({dst, src1}) \
        | D0 /7({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SarR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
