#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.erase`: Mark an operation as `erased`
///
/// `pdl.erase` operations are used to specify that an operation should be
/// marked as erased. The semantics of this operation correspond with the
/// `eraseOp` method on a `PatternRewriter`.
///
/// Example:
///
/// ```mlir
/// pdl_interp.erase %root
/// ```
#[mlir::op("pdl_interp.erase", format = "$inputOp attr-dict")]
pub struct EraseOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}
