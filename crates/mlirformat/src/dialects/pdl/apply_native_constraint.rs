#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from pdl.gen.rs ----

/// `pdl.apply_native_constraint`: Apply a native constraint to a set of provided entities
///
/// `pdl.apply_native_constraint` operations apply a native C++ constraint, that
/// has been registered externally with the consumer of PDL, to a given set of
/// entities and optionally return a number of values.
///
/// Example:
///
/// ```mlir
/// // Apply `myConstraint` to the entities defined by `input`, `attr`, and `op`.
/// pdl.apply_native_constraint "myConstraint"(%input, %attr, %op : !pdl.value, !pdl.attribute, !pdl.operation)
/// // Apply constraint `with_result` to `root`. This constraint returns an attribute.
/// %attr = pdl.apply_native_constraint "with_result"(%root : !pdl.operation) : !pdl.attribute
/// ```
#[mlir::op("pdl.apply_native_constraint", format = "$name `(` $args `:` type($args) `)` (`:` type($results)^)? attr-dict", results(results), traits(HasParent = [PatternOp]), ods("name" = C::Str, "isNegated" = C::Bool))]
pub struct ApplyNativeConstraintOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "isNegated", default = "false")]
    pub is_negated: Option<Attribute<'a>>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
