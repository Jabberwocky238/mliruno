#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.dma_wait`: blocking DMA operation that waits for transfer completion
///
/// DmaWaitOp blocks until the completion of a DMA operation associated with the
/// tag element '%tag[%index]'. %tag is a memref, and %index has to be an index
/// with the same restrictions as any load/store index. %num_elements is the
/// number of elements associated with the DMA operation.
///
/// Example:
///
/// ```mlir
///  memref.dma_start %src[%i, %j], %dst[%k, %l], %num_elements, %tag[%index] :
///    memref<2048 x f32, affine_map<(d0) -> (d0)>, 0>,
///    memref<256 x f32, affine_map<(d0) -> (d0)>, 1>,
///    memref<1 x i32, affine_map<(d0) -> (d0)>, 2>
///  ...
///  ...
///  dma_wait %tag[%index], %num_elements : memref<1 x i32, affine_map<(d0) -> (d0)>, 2>
/// ```
#[mlir::op("memref.dma_wait", format = "$tagMemRef `[` $tagIndices `]` `,` $numElements attr-dict `:` type($tagMemRef)")]
pub struct DmaWaitOp<'a> {
    #[slot(tag_mem_ref_ty, name = "tagMemRef")]
    pub tag_mem_ref: ValueId,
    #[slot(tag_indices_ty, name = "tagIndices")]
    pub tag_indices: Vec<ValueId>,
    #[slot(num_elements_ty, name = "numElements")]
    pub num_elements: ValueId,
    pub tag_mem_ref_ty: Type<'a>,
    #[dtype(is = index)]
    pub tag_indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub num_elements_ty: Type<'a>,
}
