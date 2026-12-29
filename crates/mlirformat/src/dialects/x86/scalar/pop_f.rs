use super::*;

/// `pop`（写死的操作数）
#[mlir::op(
    "x86.pop_f",
    asmfmt = "pop <ds> \
        | {alt} pop <ds> \
        | pop <es> \
        | {alt} pop <es> \
        | pop <fs> \
        | {alt} pop <fs> \
        | {alt} pop <fs> \
        | pop <gs> \
        | {alt} pop <gs> \
        | {alt} pop <gs> \
        | pop <ss> \
        | {alt} pop <ss>",
    mcfmt = "66 1F o16 N.E. \
        | 1F o32 N.E. \
        | 66 07 o16 N.E. \
        | 07 o32 N.E. \
        | 66 0F A1 o16 \
        | 0F A1 o32 N.E. \
        | 0F A1 o32 \
        | 66 0F A9 o16 \
        | 0F A9 o32 N.E. \
        | 0F A9 o32 \
        | 66 17 o16 N.E. \
        | 17 o32 N.E."
)]
#[derive(PartialEq)]
pub struct PopF {
    pub enc: EncVariant,
}
