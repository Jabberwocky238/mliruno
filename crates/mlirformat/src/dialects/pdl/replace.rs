#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.replace`: Mark an input operation as `replaced`
///
/// `pdl.replace` operations are used within `pdl.rewrite` regions to specify
/// that an input operation should be marked as replaced. The semantics of this
/// operation correspond with the `replaceOp` method on a `PatternRewriter`. The
/// set of replacement values can be either:
/// * a single `Operation` (`replOperation` should be populated)
///   - The operation will be replaced with the results of this operation.
/// * a set of `Value`s (`replValues` should be populated)
///   - The operation will be replaced with these values.
///
/// Example:
///
/// ```mlir
/// // Replace root node with 2 values:
/// pdl.replace %root with (%val0, %val1 : !pdl.value, !pdl.value)
///
/// // Replace root node with a range of values:
/// pdl.replace %root with (%vals : !pdl.range<value>)
///
/// // Replace root with another operation:
/// pdl.replace %root with %otherOp
/// ```
#[mlir::op("pdl.replace", format = "$opValue `with` (`(` $replValues^ `:` type($replValues) `)`)? ($replOperation^)? attr-dict", traits(AttrSizedOperandSegments, HasParent = [RewriteOp]))]
pub struct ReplaceOp<'a> {
    #[slot(op_value_ty, name = "opValue")]
    pub op_value: ValueId,
    #[slot(repl_operation_ty, name = "replOperation")]
    pub repl_operation: Vec<ValueId>,
    #[slot(repl_values_ty, name = "replValues")]
    pub repl_values: Vec<ValueId>,
    #[dtype(is = "!pdl.operation")]
    pub op_value_ty: Type<'a>,
    #[dtype(is = "!pdl.operation")]
    pub repl_operation_ty: Type<'a>,
    pub repl_values_ty: Vec<Type<'a>>,
}
