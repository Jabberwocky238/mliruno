#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.parametric`: Constraints an attribute/type base and its parameters
///
/// `irdl.parametric` defines a constraint that accepts only a single type
/// or attribute base. The attribute base is defined by a symbolic reference
/// to the corresponding definition. It will additionally constraint the
/// parameters of the type/attribute.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   irdl.operation @norm {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.operands(%1)
///     irdl.results(%0)
///   }
/// }
/// ```
///
/// The above program defines an operation `norm` inside the dialect `cmath` that
/// for any `T` takes a `cmath.complex` with parameter `T` and returns a `T`.
#[mlir::op("irdl.parametric", format = "$base_type `<` $args `>` ` ` attr-dict", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [TypeOp, AttributeOp, OperationOp]), effects(), ods("base_type" = C::SymbolRef))]
pub struct ParametricOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub base_type: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
