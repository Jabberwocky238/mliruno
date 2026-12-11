use super::*;

#[mlir::op(
    "rocdl.ds_bpermute",
    format = "$index `,` $src attr-dict `:` `(` type($index) `,` type($src) `)` `->` type($res)"
)]
pub struct DsBpermuteOp {
    pub index: ValueId,
    pub src: ValueId,
    pub res: Type<'static>,
}
