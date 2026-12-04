#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.is`: Constraints an attribute/type to be a specific attribute instance
///
/// `irdl.is` defines a constraint that only accepts a specific instance of a
/// type or attribute.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex_i32 {
///     %0 = irdl.is i32
///     irdl.parameters(%0)
///   }
/// }
/// ```
///
/// The above program defines a `complex_i32` type inside the dialect `cmath`
/// that can only have a `i32` as its parameter.
#[mlir::op("irdl.is", format = "$expected ` ` attr-dict", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [TypeOp, AttributeOp, OperationOp]), effects())]
pub struct IsOp<'a> {
    pub expected: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
