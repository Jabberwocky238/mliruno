#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.vector_load`: affine vector load operation
///
/// The `affine.vector_load` is the vector counterpart of
/// [affine.load](#affineload-mliraffineloadop). It reads a slice from a
/// [MemRef](Builtin.md/#memreftype), supplied as its first operand,
/// into a [vector](Builtin.md/#vectortype) of the same base elemental type.
/// The index for each memref dimension is an affine expression of loop induction
/// variables and symbols. These indices determine the start position of the read
/// within the memref. The shape of the return vector type determines the shape of
/// the slice read from the memref. This slice is contiguous along the respective
/// dimensions of the shape. Strided vector loads will be supported in the future.
/// An affine expression of loop IVs and symbols must be specified for each
/// dimension of the memref. The keyword `symbol` can be used to indicate SSA
/// identifiers which are symbolic.
///
/// Example 1: 8-wide f32 vector load.
///
/// ```mlir
/// %1 = affine.vector_load %0[%i0 + 3, %i1 + 7] : memref<100x100xf32>, vector<8xf32>
/// ```
///
/// Example 2: 4-wide f32 vector load. Uses `symbol` keyword for symbols `%n` and `%m`.
///
/// ```mlir
/// %1 = affine.vector_load %0[%i0 + symbol(%n), %i1 + symbol(%m)] : memref<100x100xf32>, vector<4xf32>
/// ```
///
/// Example 3: 2-dim f32 vector load.
///
/// ```mlir
/// %1 = affine.vector_load %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
/// ```
///
/// TODOs:
/// * Add support for strided vector loads.
/// * Consider adding a permutation map to permute the slice that is read from memory
/// (see [vector.transfer_read](../Vector/#vectortransfer_read-mlirvectortransferreadop)).
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.vector_load", results(result), traits(MemRefsNormalizable), effects(read(operand = 0)), kinds(results = [K::Vector]))]
pub struct AffineVectorLoadOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}
