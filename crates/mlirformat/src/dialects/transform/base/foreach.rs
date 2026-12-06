use super::*;

#[mlir::op(
    "transform.foreach",
    terminator = "transform.yield",
    format = "$targets oilist(`with_zip_shortest` $with_zip_shortest) `:` type($targets) (`->` type($results)^)? $body attr-dict",
    traits(SingleBlock)
)]
pub struct ForeachOp {
    pub targets: Vec<ValueId>,
    #[attr]
    pub with_zip_shortest: bool,
    #[region]
    pub body: RegionId,
    pub results: Vec<Type<'static>>,
}
