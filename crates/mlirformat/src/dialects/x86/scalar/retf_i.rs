use super::*;

/// `retf`（立即数）
#[mlir::op(
    "x86.retf_i",
    asmfmt = "{alt} retf $imm:imm16 \
        | retf $imm:imm16",
    mcfmt = "66 CA iw(imm) o16 \
        | CA iw(imm) o32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct RetfI {
    pub imm: i64,
    pub enc: EncVariant,
}
