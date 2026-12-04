#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scan`: Scan operation
///
/// Performs an inclusive/exclusive scan on an n-D vector along a single
/// dimension returning an n-D result vector using the given
/// operation (`add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`/`and`/`or`/`xor` for
/// integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`/`maximumf` for
/// floats), and a specified value for the initial value. The operator returns
/// the result of scan as well as the result of the last reduction in the scan.
///
/// Example:
///
/// ```mlir
/// %1:2 = vector.scan <add>, %0, %acc {inclusive = false, reduction_dim = 1 : i64} :
///   vector<4x8x16x32xf32>, vector<4x16x32xf32>
/// ```
#[mlir::op("vector.scan", format = "$kind `,` $source `,` $initial_value attr-dict `:` type($source) `,` type($initial_value)", results(dest, accumulated_value), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("kind" = C::DialectCases("vector.kind", Pick::OneOf(&["add", "mul", "minui", "minsi", "minnumf", "maxui", "maxsi", "maxnumf", "and", "or", "xor", "maximumf", "minimumf"])), "reduction_dim" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "inclusive" = C::Bool), kinds(operands = [K::Vector, K::Vector], results = [K::Vector, K::Vector]))]
pub struct ScanOp<'a> {
    #[slot(dest)]
    pub source: ValueId,
    #[slot(accumulated_value)]
    pub initial_value: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(int = "i64")]
    pub reduction_dim: Attribute<'a>,
    pub inclusive: Attribute<'a>,
    pub dest: Type<'a>,
    pub accumulated_value: Type<'a>,
}
