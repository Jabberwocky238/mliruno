#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CompositeConstruct`: Construct a new composite object from a set of constituent objects.
///
/// Result Type must be a composite type, whose top-level
/// members/elements/components/columns have the same type as the types of
/// the operands, with one exception. The exception is that for constructing
/// a vector, the operands may also be vectors with the same component type
/// as the Result Type component type. When constructing a vector, the total
/// number of components in all the operands must equal the number of
/// components in Result Type.
///
/// Constituents will become members of a structure, or elements of an
/// array, or components of a vector, or columns of a matrix. There must be
/// exactly one Constituent for each top-level
/// member/element/component/column of the result, with one exception. The
/// exception is that for constructing a vector, a contiguous subset of the
/// scalars consumed can be represented by a vector operand instead. The
/// Constituents must appear in the order needed by the definition of the
/// type of the result. When constructing a vector, there must be at least
/// two Constituent operands.
///
/// #### Example:
///
/// ```mlir
/// %a = spirv.CompositeConstruct %1, %2, %3 : vector<3xf32>
/// %b = spirv.CompositeConstruct %a, %1 : (vector<3xf32>, f32) -> vector<4xf32>
///
/// %c = spirv.CompositeConstruct %1 :
///   (f32) -> !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>
///
/// %d = spirv.CompositeConstruct %a, %4, %5 :
///   (vector<3xf32>, !spirv.array<4xf32>, !spirv.struct<(f32)>) ->
///     !spirv.struct<(vector<3xf32>, !spirv.array<4xf32>, !spirv.struct<(f32)>)>
/// ```
#[mlir::op("spirv.CompositeConstruct", format = "$constituents attr-dict `:` `(` qualified(type($constituents)) `)` `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CompositeConstructOp<'a> {
    #[slot(constituents_ty)]
    pub constituents: Vec<ValueId>,
    pub constituents_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
