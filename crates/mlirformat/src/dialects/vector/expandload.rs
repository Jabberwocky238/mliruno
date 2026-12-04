#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.expandload`: reads elements from memory and spreads them into a vector as defined by a mask
///
/// The expand load reads elements from memory into a vector as defined by a
/// base with indices and a mask vector. Expansion only applies to the innermost
/// dimension. When the mask is set, the next element is read from memory.
/// Otherwise, the corresponding element is taken from a pass-through vector.
/// Informally the semantics are:
///
/// ```text
/// index = i
/// result[0] := if mask[0] then base[index++] else pass_thru[0]
/// result[1] := if mask[1] then base[index++] else pass_thru[1]
/// etc.
/// ```
///
/// Note that the index increment is done conditionally.
///
/// If a mask bit is set and the corresponding index is out-of-bounds for the
/// given base, the behavior is undefined. If a mask bit is not set, the value
/// comes from the pass-through vector regardless of the index, and the index is
/// allowed to be out-of-bounds.
///
/// The expand load can be used directly where applicable, or can be used
/// during progressively lowering to bring other memory operations closer to
/// hardware ISA support for an expand. The semantics of the operation closely
/// correspond to those of the `llvm.masked.expandload`
/// [intrinsic](https://llvm.org/docs/LangRef.html#llvm-masked-expandload-intrinsics).
///
/// An optional `alignment` attribute allows to specify the byte alignment of the
/// load operation. It must be a positive power of 2. The operation must access
/// memory at an address aligned to this boundary. Violating this requirement
/// triggers immediate undefined behavior.
///
/// Note, at the moment this Op is only available for fixed-width vectors.
///
/// Examples:
///
/// ```mlir
/// %0 = vector.expandload %base[%i], %mask, %pass_thru
///    : memref<?xf32>, vector<8xi1>, vector<8xf32> into vector<8xf32>
///
/// %1 = vector.expandload %base[%i, %j], %mask, %pass_thru
///    : memref<?x?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
/// ```
#[mlir::op("vector.expandload", format = "$base `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($mask) `,` type($pass_thru) `into` type($result)", results(result), effects(read(operand = 0)), kinds(results = [K::Vector]))]
pub struct ExpandLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub pass_thru_ty: Type<'a>,
    pub result: Type<'a>,
}
