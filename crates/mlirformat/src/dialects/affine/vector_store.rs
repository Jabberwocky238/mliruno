#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.vector_store`: affine vector store operation
///
/// The `affine.vector_store` is the vector counterpart of
/// [affine.store](#affinestore-mliraffinestoreop). It writes a
/// [vector](Builtin.md/#vectortype), supplied as its first operand,
/// into a slice within a [MemRef](Builtin.md/#memreftype) of the same base
/// elemental type, supplied as its second operand.
/// The index for each memref dimension is an affine expression of loop
/// induction variables and symbols. These indices determine the start position
/// of the write within the memref. The shape of the input vector determines the
/// shape of the slice written to the memref. This slice is contiguous along the
/// respective dimensions of the shape. Strided vector stores will be supported
/// in the future.
/// An affine expression of loop IVs and symbols must be specified for each
/// dimension of the memref. The keyword `symbol` can be used to indicate SSA
/// identifiers which are symbolic.
///
/// Example 1: 8-wide f32 vector store.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0 + 3, %i1 + 7] : memref<100x100xf32>, vector<8xf32>
/// ```
///
/// Example 2: 4-wide f32 vector store. Uses `symbol` keyword for symbols `%n` and `%m`.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0 + symbol(%n), %i1 + symbol(%m)] : memref<100x100xf32>, vector<4xf32>
/// ```
///
/// Example 3: 2-dim f32 vector store.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
/// ```
///
/// TODOs:
/// * Add support for strided vector stores.
/// * Consider adding a permutation map to permute the slice that is written to memory
/// (see [vector.transfer_write](../Vector/#vectortransfer_write-mlirvectortransferwriteop)).
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.vector_store", traits(MemRefsNormalizable), effects(write(operand = 1)))]
pub struct AffineVectorStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}
