use super::*;

/// `push`（寄存器）
#[mlir::op(
    "x86.push_r",
    asmfmt = "push $src1:r16 \
        | push $src1:r32",
    mcfmt = "66 50+rd(src1) o16 \
        | 50+rd(src1) o32 N.E."
)]
#[derive(PartialEq)]
pub struct PushR {
    pub src1: ValueId,
    pub esp: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub esp_out: Gpr,
}
