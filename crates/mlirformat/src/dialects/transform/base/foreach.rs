use super::*;

#[mlir::op(
    "transform.foreach",
    default_dialect = "transform",
    terminator = "transform.yield",
    format = "$targets oilist(`with_zip_shortest` $with_zip_shortest) `:` type($targets) (`->` type($results)^)? $body attr-dict",
    results(results),
    traits(SingleBlock)
)]
pub struct ForeachOp {
    #[slot(targets_ty)]
    pub targets: Vec<ValueId>,
    #[attr]
    pub with_zip_shortest: bool,
    #[region]
    pub body: RegionId,
    pub targets_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
