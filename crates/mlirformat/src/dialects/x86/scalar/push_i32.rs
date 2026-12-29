use super::*;

/// `push`（立即数）
#[mlir::op(
    "x86.push_i32",
    asmfmt = "{alt} push $imm:imm16 \
        | {alt} push $imm:imm16 \
        | push $imm:imm32 \
        | push $imm:imm32",
    mcfmt = "66 68 iw(imm) o16 \
        | 66 6A ib(imm) o16 \
        | 68 id(imm) o32 N.E. \
        | 6A ib(imm) o32 N.E."
)]
#[derive(PartialEq)]
pub struct PushI32 {
    pub esp: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub esp_out: Gpr,
}
