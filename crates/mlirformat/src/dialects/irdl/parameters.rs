#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.parameters`: Define the constraints on parameters of a type/attribute definition
///
/// `irdl.parameters` defines the constraints on parameters of a type or
/// attribute definition. Each parameter is named after an identifier.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex {
///     %0 = irdl.is i32
///     %1 = irdl.is i64
///     %2 = irdl.any_of(%0, %1)
///     irdl.parameters(elem: %2)
///   }
/// }
/// ```
///
/// The above program defines a type `complex` inside the dialect `cmath`. The
/// type has a single parameter `elem` that should be either `i32` or `i64`.
#[mlir::op("irdl.parameters", format = "`` custom<NamedValueList>($args, $names) attr-dict", traits(HasParent = [AttributeOp, TypeOp]))]
pub struct ParametersOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
}
