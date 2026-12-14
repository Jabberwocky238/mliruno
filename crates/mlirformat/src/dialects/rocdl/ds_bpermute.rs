use super::*;

#[mlir::op(
    "rocdl.ds_bpermute",
    format = "$index `,` $src attr-dict `:` `(` type($index) `,` type($src) `)` `->` type($res)",
    traits(I32(index), I32(src), I32(res))
)]
pub struct DsBpermuteOp {
    pub index: ValueId,
    pub src: ValueId,
    pub res: Type<'static>,
}
