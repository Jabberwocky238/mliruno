use super::*;

#[mlir::op(
    "transform.payload",
    format = "attr-dict-with-keyword regions",
    traits(NoRegionArguments, NoTerminator)
)]
pub struct PayloadOp {
    pub normal_forms: Attribute<'static>,
    #[region]
    pub body: RegionId,
}
