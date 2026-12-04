#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.min`: Elementwise minimum
///
/// Computes the elementwise minimum of two sizes or shapes with equal ranks.
/// If either operand is an error, then an error will be propagated to the
/// result. If the input types mismatch or the ranks do not match, then the
/// result is an error.
#[mlir::op("shape.min", format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MinOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
