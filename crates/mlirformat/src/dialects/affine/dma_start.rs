#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.dma_start`: affine dma start operation
///
/// The `affine.dma_start` op starts a non-blocking DMA operation that
/// transfers data from a source memref to a destination memref. The source and
/// destination memref need not be of the same dimensionality, but need to have
/// the same elemental type. The operands include the source and destination
/// memref's each followed by its indices, size of the data transfer in terms of
/// the number of elements (of the elemental type of the memref), a tag memref
/// with its indices, and optionally at the end, a stride and a
/// number_of_elements_per_stride arguments. The tag location is used by an
/// `affine.dma_wait` to check for completion. The indices of the source memref,
/// destination memref, and the tag memref have the same restrictions as any
/// affine.load/store. In particular, index for each memref dimension must be an
/// affine expression of loop induction variables and symbols.
///
/// The optional stride arguments should be of 'index' type, and specify a
/// stride for the slower memory space (memory space with a lower memory space
/// id), transferring chunks of number_of_elements_per_stride every stride until
/// %num_elements are transferred. Either both or no stride arguments should be
/// specified. The value of 'num_elements' must be a multiple of
/// 'number_of_elements_per_stride'. If the source and destination locations
/// overlap the behavior of this operation is not defined.
///
/// Example:
///
/// ```mlir
/// %num_elements = arith.constant 256
/// %idx = arith.constant 0 : index
/// %tag = memref.alloc() : memref<1xi32, 4>
/// affine.dma_start %src[%i + 3, %j], %dst[%k + 7, %l], %tag[%idx],
///   %num_elements :
///     memref<40x128xf32, 0>, memref<2x1024xf32, 1>, memref<1xi32, 2>
///
/// // If %stride and %num_elt_per_stride are specified, the DMA is expected to
/// // transfer %num_elt_per_stride elements every %stride elements apart from
/// // memory space 0 until %num_elements are transferred.
/// affine.dma_start %src[%i, %j], %dst[%k, %l], %tag[%idx], %num_elements,
///   %stride, %num_elt_per_stride : ...
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.dma_start", traits(MemRefsNormalizable), effects(custom))]
pub struct AffineDmaStartOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub src_map: Attribute<'a>,
    pub dst_map: Attribute<'a>,
    pub tag_map: Attribute<'a>,
    pub operand_ty: Vec<Type<'a>>,
}
