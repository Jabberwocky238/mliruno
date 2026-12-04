#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.update_halo`: Update halo data.
///
/// This operation updates halo regions of shards, e.g. if their sharding
/// specified halos and the actual tensor/memref data might have changed
/// on the remote devices. Changes might be caused by mutating operations
/// and/or if the new halo regions are larger than the existing ones.
///
/// Destination is supposed to be initialized with the local data (not halos).
///
/// Assumes all devices hold tensors with same-sized halo data as specified
/// by `source_halo_sizes/static_source_halo_sizes` and
/// `destination_halo_sizes/static_destination_halo_sizes` in source shard
/// and destination/result shard.
///
/// `split_axes` specifies for each tensor axis along which grid axes its halo
/// data is updated.
#[mlir::op("shard.update_halo", format = "$destination `on` $grid `split_axes` `=` $split_axes (`halo_sizes` `=` custom<DynamicIndexList>($halo_sizes, $static_halo_sizes)^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "static_halo_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct UpdateHaloOp<'a> {
    #[slot(result)]
    pub destination: ValueId,
    #[slot(halo_sizes_ty)]
    pub halo_sizes: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dialect = "shard.axisarray")]
    pub split_axes: Attribute<'a>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attribute<'a>>,
    #[dtype(is = i64)]
    pub halo_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}
