#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.store`: writes an n-D vector to an n-D slice of memory
///
/// The 'vector.store' operation writes an n-D vector to an n-D slice of memory.
/// It takes the vector value to be stored, a 'base' memref and an index for
/// each memref dimension. The 'base' memref and indices determine the start
/// memory address from which to write. Each index provides an offset for each
/// memref dimension based on the element type of the memref. The shape of the
/// vector value to store determines the shape of the slice written from the
/// start memory address. The elements along each dimension of the slice are
/// strided by the memref strides. When storing more than 1 element, only unit
/// strides are allowed along the most minor memref dimension. These constraints
/// guarantee that elements written along the first dimension of the slice are
/// contiguous in memory.
///
/// The memref element type can be a scalar or a vector type. If the memref
/// element type is a scalar, it should match the element type of the value
/// to store. If the memref element type is vector, it should match the type
/// of the value to store.
///
/// Example: 0-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<f32>
/// ```
///
/// Example: 1-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<8xf32>
/// ```
///
/// Example: 1-D vector store on a vector memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xvector<8xf32>>, vector<8xf32>
/// ```
///
/// Example:  2-D vector store on a scalar memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xf32>, vector<4x8xf32>
/// ```
///
/// Example:  2-D vector store on a vector memref.
/// ```mlir
/// vector.store %valueToStore, %memref[%i, %j] : memref<200x100xvector<4x8xf32>>, vector<4x8xf32>
/// ```
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// Representation-wise, the 'vector.store' operation permits out-of-bounds
/// writes. Support and implementation of out-of-bounds vector stores are
/// target-specific. No assumptions should be made on the memory written out of
/// bounds. Not all targets may support out-of-bounds vector stores.
///
/// Example:  Potential out-of-bounds vector store.
/// ```mlir
/// vector.store %valueToStore, %memref[%index] : memref<?xf32>, vector<8xf32>
/// ```
///
/// Example:  Explicit out-of-bounds vector store.
/// ```mlir
/// vector.store %valueToStore, %memref[%c0] : memref<7xf32>, vector<8xf32>
/// ```
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
#[mlir::op("vector.store", format = "$valueToStore `,` $base `[` $indices `]` attr-dict `:` type($base) `,` type($valueToStore)", effects(write(operand = 1)), ods("nontemporal" = C::Bool))]
pub struct StoreOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub value_to_store_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}
