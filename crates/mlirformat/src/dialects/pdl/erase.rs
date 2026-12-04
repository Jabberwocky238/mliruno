#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.erase`: Mark an input operation as `erased`
///
/// `pdl.erase` operations are used within `pdl.rewrite` regions to specify that
/// an input operation should be marked as erased. The semantics of this
/// operation correspond with the `eraseOp` method on a `PatternRewriter`.
///
/// Example:
///
/// ```mlir
/// pdl.erase %root
/// ```
#[mlir::op("pdl.erase", format = "$opValue attr-dict", traits(HasParent = [RewriteOp]))]
pub struct EraseOp<'a> {
    #[slot(op_value_ty, name = "opValue")]
    pub op_value: ValueId,
    #[dtype(is = "!pdl.operation")]
    pub op_value_ty: Type<'a>,
}
