use super::*;

#[mlir::op(
    "rocdl.ds_swizzle",
    format = "$src `,` $offset attr-dict `:` `(` type($src) `,` type($offset) `)` `->` type($res)"
)]
pub struct DsSwizzleOp {
    pub src: ValueId,
    pub offset: ValueId,
    pub res: Type<'static>,
}
