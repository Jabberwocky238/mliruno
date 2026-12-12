use super::*;

#[mlir::op(
    "tensor.scatter",
    asm_name = "scatter",
    format = "$source `into` $dest `[` $indices `]` `scatter_dims` `(` $scatter_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $dest $indices, $result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Scatter(source, dest, indices, scatter_dims, unique))
)]
pub struct ScatterOp {
    pub source: ValueId,
    pub dest: ValueId,
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub scatter_dims: Attribute<'static>,
    pub unique: bool,
    pub result: Type<'static>,
}
