#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from irdl.gen.rs ----

/// `irdl.all_of`: Constraints to the intersection of the provided constraints
///
/// `irdl.all_of` defines a constraint that accepts any type or attribute that
/// satisfies all of its provided constraints.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex_f32 {
///     %0 = irdl.is i32
///     %1 = irdl.is f32
///     %2 = irdl.any_of(%0, %1) // is 32-bit
///
///     %3 = irdl.is f32
///     %4 = irdl.is f64
///     %5 = irdl.any_of(%3, %4) // is a float
///
///     %6 = irdl.all_of(%2, %5) // is a 32-bit float
///     irdl.parameters(%6)
///   }
/// }
/// ```
///
/// The above program defines a type `complex` inside the dialect `cmath` that
/// has one parameter that must be 32-bit long and a float (in other
/// words, that must be `f32`).
#[mlir::op("irdl.all_of", format = "`(` $args `)` ` ` attr-dict", results(output), traits(HasParent = [TypeOp, AttributeOp, OperationOp], SameOperandsAndResultType))]
pub struct AllOfOp<'a> {
    #[slot(output)]
    pub args: Vec<ValueId>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
