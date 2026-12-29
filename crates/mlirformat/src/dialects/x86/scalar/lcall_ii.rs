use super::*;

/// `lcall`（立即数、立即数）
#[mlir::op(
    "x86.lcall_ii",
    asmfmt = "lcall $imm2:imm16, $imm:imm16 \
        | lcall $imm2:imm16, $imm:imm32",
    mcfmt = "66 9A iw(imm) iw(imm2) o16 N.E. \
        | 9A id(imm) iw(imm2) o32 N.E."
)]
#[derive(PartialEq)]
pub struct LcallIi {
    pub esp: ValueId,
    pub imm: i64,
    pub imm2: i64,
    pub enc: EncVariant,
}
