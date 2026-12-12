use super::*;

#[mlir::op(
    "tensor.gather",
    asm_name = "gather",
    format = "$source `[` $indices `]` `gather_dims` `(` $gather_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $indices, $result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Gather(source, indices, gather_dims, result))
)]
pub struct GatherOp {
    pub source: ValueId,
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub gather_dims: Attribute<'static>,
    pub unique: bool,
    pub result: Type<'static>,
}
