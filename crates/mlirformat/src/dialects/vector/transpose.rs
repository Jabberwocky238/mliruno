#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.transpose`: vector transpose operation
///
/// Takes a n-D vector and returns the transposed n-D vector defined by
/// the permutation of ranks in the n-sized integer array attribute (in case
/// of 0-D vectors the array attribute must be empty).
///
/// In the operation
///
/// ```mlir
/// %1 = vector.transpose %0, [i_1, .., i_n]
///   : vector<d_1 x .. x d_n x f32>
///   to vector<d_trans[0] x .. x d_trans[n-1] x f32>
/// ```
///
/// the `permutation` array [i_1, .., i_n] must be a permutation of [0, .., n-1].
///
/// Example:
///
/// ```mlir
/// %1 = vector.transpose %0, [1, 0] : vector<2x3xf32> to vector<3x2xf32>
///
///  [ [a, b, c],       [ [a, d],
///    [d, e, f] ]  ->    [b, e],
///                       [c, f] ]
/// ```
#[mlir::op("vector.transpose", format = "$vector `,` $permutation attr-dict `:` type($vector) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("permutation" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct TransposeOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[attr(dense = "i64")]
    pub permutation: Attribute<'a>,
    pub vector_ty: Type<'a>,
    pub result: Type<'a>,
}
