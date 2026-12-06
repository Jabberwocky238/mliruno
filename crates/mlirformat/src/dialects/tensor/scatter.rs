use super::*;

#[mlir::op(
    "tensor.scatter",
    asm_name = "scatter",
    format = "$source `into` $dest `[` $indices `]` `scatter_dims` `(` $scatter_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $dest $indices, $result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ScatterOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub scatter_dims: Attribute<'static>,
    pub unique: bool,
    pub source_ty: Type<'static>,
    pub dest_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}
