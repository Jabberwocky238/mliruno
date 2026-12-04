#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Initiates an asynchronous prefetch operation on the tensor data from global
/// memory to L2 cache. This Op supports all the load modes specified in
/// `TMALoadMode`.
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-prefetch-tensor)
#[mlir::op("nvvm.cp.async.bulk.tensor.prefetch", format = "$tmaDescriptor `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]` )? (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($tmaDescriptor)", traits(AttrSizedOperandSegments), ods("mode" = C::DialectCases("nvvm.tma_load_mode", Pick::OneOf(&["tile", "im2col", "im2col_w", "im2col_w_128", "tile_gather4"]))))]
pub struct CpAsyncBulkTensorPrefetchOp<'a> {
    #[slot(tma_descriptor_ty, name = "tmaDescriptor")]
    pub tma_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(im2col_offsets_ty, name = "im2colOffsets")]
    pub im2col_offsets: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[attr(dialect = "nvvm.tma_load_mode", default = "<tile>")]
    pub mode: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr", strip = "llvm.ptr")]
    pub tma_descriptor_ty: Type<'a>,
    #[dtype(is = i32)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i16)]
    pub im2col_offsets_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}
