#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.atomic_rmw`: Atomic read-modify-write operation on the TensorDesc.
///
/// The `xegpu.atomic_rmw` operation provides a way to perform a read-modify-write
/// operation on the region described by the `TensorDesc` free from data races. The
/// `kind` enumeration specifies the modification to be performed, The `mask` operand
/// has the same shape with `TensorDesc`, and is used to enable or disable specific
/// data points of the `TensorDesc`. The `value` operand represents the new value to
/// be applied during the modification.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `kind`: An attribute that specifies the atomic operation to be performed
///   (e.g., add, min, max, exchange, etc.).
///
/// - `tensorDesc`: A `TensorDesc` describing the memory region on which the atomic
///   read-modify-write is performed.
///
/// - `mask`: A predicate mask with the same shape as `tensorDesc`. Only elements
///   with a true (non-zero) mask value participate in the atomic operation;
///   masked-out elements are not modified.
///
/// - `value`: The input values used by the atomic operation. It must have the same
///   shape and element type as `tensorDesc` and `result`.
///
/// - `layout`: [optional] An attribute that identifies the operation as an anchor,
///   enabling users to assign a layout that governs distribution at the subgroup
///   and/or lane level. Only valid at workgroup and subgroup levels.
#[mlir::op("xegpu.atomic_rmw", format = "$kind $tensorDesc `,` $mask `,` $value attr-dict `:` qualified(type($tensorDesc)) `,` type($mask) `,` type($value) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(read(op), write(op)), ods("kind" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) }), kinds(operands = [K::Any, K::Vector, K::Vector], results = [K::Vector]))]
pub struct AtomicRMWOp<'a> {
    #[slot(tensor_desc_ty, name = "tensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}
