#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.maskedstore`: stores elements from a vector into memory as defined by a mask vector
///
/// The masked store operation writes elements from a vector into memory
/// as defined by a base with indices and a mask vector. When the mask is
/// set, the corresponding element from the vector is written to memory. Otherwise,
/// no action is taken for the element. Informally the semantics are:
/// ```text
/// if (mask[0]) base[i+0] = value[0]
/// if (mask[1]) base[i+1] = value[1]
/// etc.
/// ```
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, no value
/// is stored regardless of the index, and the index is allowed to be
/// out-of-bounds.
///
/// The masked store can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a masked store. The semantics of the operation
/// closely correspond to those of the `llvm.masked.store`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-store-intrinsics).
///
/// Examples:
///
/// ```mlir
/// vector.maskedstore %base[%i], %mask, %value
///   : memref<?xf32>, vector<8xi1>, vector<8xf32>
///
/// vector.maskedstore %base[%i, %j], %mask, %value
///   : memref<?x?xf32>, vector<16xi1>, vector<16xf32>
/// ```
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// store operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
#[mlir::op("vector.maskedstore", format = "$base `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($mask) `,` type($valueToStore)", effects(write(operand = 0)))]
pub struct MaskedStoreOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_to_store_ty: Type<'a>,
}
