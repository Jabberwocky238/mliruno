use super::*;

#[mlir::op(
    "tensor.gather",
    asm_name = "gather",
    format = "$source `[` $indices `]` `gather_dims` `(` $gather_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $indices, $result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GatherOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub gather_dims: Attribute<'static>,
    pub unique: bool,
    pub source_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}
