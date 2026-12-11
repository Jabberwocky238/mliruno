use super::*;

#[mlir::op(
    "rocdl.wave.id",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WaveIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
