#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.dma_wait`: affine dma wait operation
///
/// The `affine.dma_wait` op blocks until the completion of a DMA operation
/// associated with the tag element `%tag[%index]`. `%tag` is a memref, and
/// `%index` has to be an index with the same restrictions as any load/store
/// index. In particular, index for each memref dimension must be an affine
/// expression of loop induction variables and symbols. `%num_elements` is the
/// number of elements associated with the DMA operation.
///
/// Example:
///
/// ```mlir
/// affine.dma_start %src[%i, %j], %dst[%k, %l], %tag[%index], %num_elements :
///   memref<2048xf32, 0>, memref<256xf32, 1>, memref<1xi32, 2>
/// ...
/// affine.dma_wait %tag[%index], %num_elements : memref<1xi32, 2>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.dma_wait", traits(MemRefsNormalizable), effects(custom))]
pub struct AffineDmaWaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub tag_map: Attribute<'a>,
    pub operand_ty: Vec<Type<'a>>,
}
