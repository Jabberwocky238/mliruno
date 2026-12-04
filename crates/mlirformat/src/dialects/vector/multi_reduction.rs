#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.multi_reduction`: Multi-dimensional reduction operation
///
/// Reduces an n-D vector into an (n-k)-D vector (or a scalar when k == n)
/// using the given operation: `add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`
/// /`and`/`or`/`xor` for integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`
/// /`maximumf` for floats.
/// Takes an initial accumulator operand.
///
/// Example:
///
/// ```mlir
/// %1 = vector.multi_reduction <add>, %0, %acc0 [1, 3] :
///   vector<4x8x16x32xf32> to vector<4x16xf32>
/// %2 = vector.multi_reduction <add>, %1, %acc1 [0, 1] :
///   vector<4x16xf32> to f32
/// ```
#[mlir::op("vector.multi_reduction", format = "$kind `,` $source `,` $acc attr-dict $reduction_dims `:` type($source) `to` type($dest)", results(dest), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("kind" = C::DialectCases("vector.kind", Pick::OneOf(&["add", "mul", "minui", "minsi", "minnumf", "maxui", "maxsi", "maxnumf", "and", "or", "xor", "maximumf", "minimumf"])), "reduction_dims" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(operands = [K::Vector, K::Any]))]
pub struct MultiDimReductionOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest)]
    pub acc: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(dense = "i64")]
    pub reduction_dims: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}
