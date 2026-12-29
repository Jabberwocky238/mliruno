use super::*;

/// `ljmp`（立即数、立即数）
#[mlir::op(
    "x86.ljmp_ii",
    asmfmt = "ljmp $imm2:imm16, $imm:imm16 \
        | ljmp $imm2:imm16, $imm:imm32",
    mcfmt = "66 EA iw(imm) iw(imm2) o16 N.E. \
        | EA id(imm) iw(imm2) o32 N.E.",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct LjmpIi {
    pub imm: i64,
    pub imm2: i64,
    pub enc: EncVariant,
}
