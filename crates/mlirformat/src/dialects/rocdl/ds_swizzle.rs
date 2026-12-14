use super::*;

#[mlir::op(
    "rocdl.ds_swizzle",
    format = "$src `,` $offset attr-dict `:` `(` type($src) `,` type($offset) `)` `->` type($res)",
    traits(I32(src), I32(offset), I32(res))
)]
pub struct DsSwizzleOp {
    pub src: ValueId,
    pub offset: ValueId,
    pub res: Type<'static>,
}
