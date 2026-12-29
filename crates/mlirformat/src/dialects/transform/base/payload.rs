use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.payload",
    format = "attr-dict-with-keyword regions",
    traits(NoRegionArguments, NoTerminator)
)]
pub struct PayloadOp {
    pub normal_forms: Attr,
    pub body: RegionId,
}
