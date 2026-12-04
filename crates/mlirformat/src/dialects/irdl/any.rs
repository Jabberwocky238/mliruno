#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.any`: Accept any type or attribute
///
/// `irdl.any` defines a constraint that accepts any type or attribute.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex_flexible {
///     %0 = irdl.any
///     irdl.parameters(%0)
///   }
/// }
/// ```
///
/// The above program defines a type `complex_flexible` inside the dialect
/// `cmath` that has a single parameter that can be any attribute.
#[mlir::op("irdl.any", format = "attr-dict", results(output), traits(HasParent = [TypeOp, AttributeOp, OperationOp]))]
pub struct AnyOp<'a> {
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
