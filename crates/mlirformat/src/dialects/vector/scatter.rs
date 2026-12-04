#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scatter`: scatters elements from a vector into memory or ranked tensor as defined by an index vector     and a mask vector
///
/// The scatter operation stores elements from a n-D vector into memory or ranked tensor as
/// defined by a base with indices and an additional n-D index vector, but
/// only if the corresponding bit in a n-D mask vector is set. Otherwise, no
/// action is taken for that element. Informally the semantics are:
/// ```text
/// if (mask[0]) base[index[0]] = value[0]
/// if (mask[1]) base[index[1]] = value[1]
/// etc.
/// ```
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, no value
/// is stored regardless of the index, and the index is allowed to be
/// out-of-bounds.
///
/// If the index vector contains two or more duplicate indices, the behavior is
/// undefined. Underlying implementation may enforce strict sequential
/// semantics.
/// TODO: always enforce strict sequential semantics?
///
/// The scatter operation can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for a scatter. The semantics of the operation closely
/// correspond to those of the `llvm.masked.scatter`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-scatter-intrinsics).
///
/// The memref must have non-negative strides. Negative strides are not supported
/// and will trigger a verification error.
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// scatter operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Examples:
///
/// ```mlir
/// vector.scatter %base[%c0][%v], %mask, %value
///     : memref<?xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
///
/// vector.scatter %base[%i, %j][%v], %mask, %value
///     : memref<16x16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
/// ```
#[mlir::op("vector.scatter", format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($valueToStore) (`->` type($result)^)?", results(result), effects(write(operand = 0)))]
pub struct ScatterOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_to_store_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}
