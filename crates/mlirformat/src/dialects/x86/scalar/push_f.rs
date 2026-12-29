use super::*;

/// `push`（写死的操作数）
#[mlir::op(
    "x86.push_f",
    asmfmt = "push <cs> \
        | {alt} push <cs> \
        | push <ds> \
        | {alt} push <ds> \
        | push <es> \
        | {alt} push <es> \
        | push <fs> \
        | {alt} push <fs> \
        | {alt} push <fs> \
        | push <gs> \
        | {alt} push <gs> \
        | {alt} push <gs> \
        | push <ss> \
        | {alt} push <ss>",
    mcfmt = "66 0E o16 N.E. \
        | 0E o32 N.E. \
        | 66 1E o16 N.E. \
        | 1E o32 N.E. \
        | 66 06 o16 N.E. \
        | 06 o32 N.E. \
        | 66 0F A0 o16 \
        | 0F A0 o32 N.E. \
        | 0F A0 o32 \
        | 66 0F A8 o16 \
        | 0F A8 o32 N.E. \
        | 0F A8 o32 \
        | 66 16 o16 N.E. \
        | 16 o32 N.E."
)]
#[derive(PartialEq)]
pub struct PushF {
    pub enc: EncVariant,
}
