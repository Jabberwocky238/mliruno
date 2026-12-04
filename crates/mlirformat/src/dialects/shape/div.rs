#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.div`: Division of sizes and indices
///
/// Divides two sizes or indices. If either operand is an error it will be
/// propagated to the result. The operands can be of type `size` or `index`.
/// If at least one of the operands can hold an error, i.e. if it is of type
/// `size`, the result must be of type `size`. If error propagation is not
/// possible because both operands are of type `index` then the result may be
/// of type  `size` or `index`. If both operands and result are of type
/// `index`, their runtime values could be negative. The result is rounded
/// toward negative infinity, i.e. floor(lhs / rhs), such that
///
/// ```text
/// div(lhs, rhs) * rhs + mod(lhs, rhs) = lhs
/// ```
///
/// always holds. If any of the values is of type `size`, the behavior for
/// negative value is undefined.
#[mlir::op("shape.div", format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct DivOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
