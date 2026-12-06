use super::*;

#[mlir::op(
    "tensor.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BitcastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub dest: Type<'static>,
}
