#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.reduction`: reduction operation
///
/// Reduces an 1-D vector "horizontally" into a scalar using the given
/// operation: `add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`/`and`/`or`/`xor` for
/// integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`/`maximumf` for
/// floats. Reductions also allow an optional fused accumulator.
///
/// Note that these operations are restricted to 1-D vectors to remain
/// close to the corresponding LLVM intrinsics:
///
/// http://llvm.org/docs/LangRef.html#vector-reduction-intrinsics
///
/// Example:
///
/// ```mlir
/// %1 = vector.reduction <add>, %0 : vector<16xf32> into f32
///
/// %3 = vector.reduction <xor>, %2 : vector<4xi32> into i32
///
/// %4 = vector.reduction <mul>, %0, %1 : vector<16xf32> into f32
/// ```
#[mlir::op("vector.reduction", format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)", results(dest), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("kind" = C::DialectCases("vector.kind", Pick::OneOf(&["add", "mul", "minui", "minsi", "minnumf", "maxui", "maxsi", "maxnumf", "and", "or", "xor", "maximumf", "minimumf"])), "fastmath" = C::Dialect("arith.fastmath")))]
pub struct ReductionOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(dest)]
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub vector_ty: Type<'a>,
    pub dest: Type<'a>,
}
