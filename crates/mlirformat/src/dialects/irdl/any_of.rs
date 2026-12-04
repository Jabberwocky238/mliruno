#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.any_of`: Constraints to the union of the provided constraints
///
/// `irdl.any_of` defines a constraint that accepts any type or attribute that
/// satisfies at least one of its provided type constraints.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex {
///     %0 = irdl.is i32
///     %1 = irdl.is i64
///     %2 = irdl.is f32
///     %3 = irdl.is f64
///     %4 = irdl.any_of(%0, %1, %2, %3)
///     irdl.parameters(%4)
///   }
/// }
/// ```
///
/// The above program defines a type `complex` inside the dialect `cmath` that
/// has a single type parameter that can be either `i32`, `i64`, `f32` or
/// `f64`.
#[mlir::op("irdl.any_of", format = "`(` $args `)` ` ` attr-dict", results(output), traits(HasParent = [TypeOp, AttributeOp, OperationOp], SameOperandsAndResultType))]
pub struct AnyOfOp<'a> {
    #[slot(output)]
    pub args: Vec<ValueId>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
