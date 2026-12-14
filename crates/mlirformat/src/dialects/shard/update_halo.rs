use super::*;

/// Update halo data.
#[mlir::op(
    "shard.update_halo",
    format = "$destination `on` $grid `split_axes` `=` $split_axes (`halo_sizes` `=` index_list($halo_sizes, $static_halo_sizes)^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), AnyTypeOf<(AnyNon0RankedMemRef, AnyNon0RankedTensor)>(destination, result), I64(halo_sizes), DenseI64ArrayAttr(static_halo_sizes), TypesMatchWith<SameAsDestination>(destination, result))
)]
pub struct UpdateHaloOp {
    pub destination: ValueId,
    pub grid: Attribute<'static>,
    pub split_axes: Attribute<'static>,
    #[dtype(is = i64)]
    pub halo_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
