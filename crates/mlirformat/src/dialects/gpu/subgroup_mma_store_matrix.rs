#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_store_matrix`: GPU warp synchronous matrix store
///
/// The `gpu.subgroup_mma_store_matrix` operation stores a matrix collectively
/// using all the threads in a subgroup.
///
/// This operation takes a `!gpu.mma_matrix` and a memref as operands.
/// `!gpu.mma_matrix` is the source value containing the data to be stored into the
/// destination memref which can be in global or shared memory.  The store address
/// is determined using the indices provided. The `leadDimension` attribute
/// specifies the leading dimension of the destination matrix. If the
/// `transpose` attribute is present then the op does a transposed store.
///
/// This op is often meant to be used along with `gpu.subgroup_mma_load_matrix` and
/// `gpu.subgroup_mma_compute`.
///
/// The memory indices along each dimension must be in-bounds for that dimension
/// as with an ordinary `memref.load`.
///
/// Example:
///
/// ```mlir
/// gpu.subgroup_mma_store_matrix %D, %sg[%i,%j] : { leadDimension = 32 : i32}
///                 : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, 3>
/// ```
#[mlir::op("gpu.subgroup_mma_store_matrix", format = "$src`,` $dstMemref`[`$indices`]` attr-dict `:` type($src)`,` type($dstMemref)", effects(write(op), write(operand = 1)), ods("leadDimension" = C::Index, "transpose" = C::Unit))]
pub struct SubgroupMmaStoreMatrixOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(dst_memref_ty, name = "dstMemref")]
    pub dst_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "leadDimension", int = "index")]
    pub lead_dimension: Attribute<'a>,
    pub transpose: bool,
    pub src_ty: Type<'a>,
    pub dst_memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}
