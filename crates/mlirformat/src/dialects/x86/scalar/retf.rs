use super::*;

/// `retf`（无操作数）
#[mlir::op(
    "x86.retf",
    asmfmt = "retf \
        | retf",
    mcfmt = "66 CB o16 \
        | CB o32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Retf {
    pub enc: EncVariant,
}
