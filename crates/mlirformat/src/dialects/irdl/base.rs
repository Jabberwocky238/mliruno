#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.base`: Constraints an attribute/type base
///
/// `irdl.base` defines a constraint that only accepts a single type
/// or attribute base, e.g. an `IntegerType`. The attribute base is defined
/// either by a symbolic reference to the corresponding IRDL definition,
/// or by the name of the base. Named bases are prefixed with `!` or `#`
/// respectively for types and attributes.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex {
///     %0 = irdl.base "!builtin.integer"
///     irdl.parameters(%0)
///   }
///
///   irdl.type @complex_wrapper {
///     %0 = irdl.base @cmath::@complex
///     irdl.parameters(%0)
///   }
/// }
/// ```
///
/// The above program defines a `cmath.complex` type that expects a single
/// parameter, which is a type with base name `builtin.integer`, which is the
/// name of an `IntegerType` type.
/// It also defines a `cmath.complex_wrapper` type that expects a single
/// parameter, which is a type of base type `cmath.complex`.
#[mlir::op("irdl.base", format = "($base_ref^)? ($base_name^)? ` ` attr-dict", results(output), traits(HasParent = [TypeOp, AttributeOp, OperationOp]), ods("base_ref" = C::SymbolRef, "base_name" = C::Str))]
pub struct BaseOp<'a> {
    pub base_ref: Option<Attribute<'a>>,
    pub base_name: Option<Attribute<'a>>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}
