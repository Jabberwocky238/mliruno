#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Initiates an asynchronous reduction operation of tensor data in
/// global memory with tensor data in shared memory.
///
/// The `mode` attribute indicates whether the copy mode is tile or im2col.
/// The `redOp` attribute specifies the reduction operations applied.
/// The supported reduction operations are:
/// {add, min, max, inc, dec, and, or, xor}
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-reduce-async-bulk-tensor)
#[mlir::op("nvvm.cp.async.bulk.tensor.reduce", format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)", traits(AttrSizedOperandSegments), ods("redKind" = C::DialectCases("nvvm.tma_redux_kind", Pick::OneOf(&["add", "max", "min", "inc", "dec", "and", "or", "xor"])), "mode" = C::DialectCases("nvvm.tma_store_mode", Pick::OneOf(&["tile", "im2col", "tile_scatter4"]))))]
pub struct CpAsyncBulkTensorReduceOp<'a> {
    #[slot(tma_descriptor_ty, name = "tmaDescriptor")]
    pub tma_descriptor: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[attr(name = "redKind", dialect = "nvvm.tma_redux_kind")]
    pub red_kind: Attribute<'a>,
    #[attr(dialect = "nvvm.tma_store_mode", default = "<tile>")]
    pub mode: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub tma_descriptor_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = i32)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}
