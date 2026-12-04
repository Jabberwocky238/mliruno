#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.replace`: Mark an operation as `replace`d
///
/// `pdl_interp.replaced` operations are used to specify that an operation
/// should be marked as replaced. The semantics of this operation correspond
/// with the `replaceOp` method on a `PatternRewriter`. The set of replacement
/// values must match the number of results specified by the operation.
///
/// Example:
///
/// ```mlir
/// // Replace root node with 2 values:
/// pdl_interp.replace %root with (%val0, %val1 : !pdl.type, !pdl.type)
/// ```
#[mlir::op("pdl_interp.replace", format = "$inputOp `with` ` ` `(` ($replValues^ `:` type($replValues))? `)` attr-dict")]
pub struct ReplaceOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[slot(repl_values_ty, name = "replValues")]
    pub repl_values: Vec<ValueId>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    pub repl_values_ty: Vec<Type<'a>>,
}
