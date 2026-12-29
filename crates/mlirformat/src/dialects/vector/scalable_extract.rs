use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.scalable.extract",
    format = "$source `[` $pos `]` attr-dict `:` type($result) `from` type($source)",
    traits(Pure, AllElementTypesMatch(source, result), ScalableExtract(pos, result))
)]
pub struct ScalableExtractOp {
    pub source: ValueId,
    #[attr(int = "i64")]
    pub pos: Attr,
    pub result: Ty,
}
