use super::*;

#[mlir::op(
    "rocdl.wavefrontsize",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WavefrontSizeOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
