#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from pdl_interp.gen.rs ----

/// `pdl_interp.apply_constraint`: Apply a constraint to a set of positional values
///
/// `pdl_interp.apply_constraint` operations apply a generic constraint, that
/// has been registered with the interpreter, with a given set of positional
/// values.
/// The constraint function may return any number of results.
/// On success, this operation branches to the true destination,
/// otherwise the false destination is taken. This behavior can be reversed
/// by setting the attribute `isNegated` to true.
///
/// Example:
///
/// ```mlir
/// // Apply `myConstraint` to the entities defined by `input`, `attr`, and
/// // `op`.
/// pdl_interp.apply_constraint "myConstraint"(%input, %attr, %op : !pdl.value, !pdl.attribute, !pdl.operation) -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.apply_constraint", format = "$name `(` $args `:` type($args) `)` (`:` type($results)^)? attr-dict `->` $trueDest `,` $falseDest", results(results), traits(IsTerminator), ods("name" = C::Str, "isNegated" = C::Bool))]
pub struct ApplyConstraintOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "isNegated", default = "false")]
    pub is_negated: Option<Attribute<'a>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
