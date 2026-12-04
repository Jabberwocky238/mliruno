#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite a matmul operation on memref to an mma.sync operation on vectors.
///
/// Memory copies with the required access patterns are automatically inserted.
/// Operations that do not have a 1-1 mapping to mma.sync operations are left
/// unchanged.
#[mlir::op("transform.nvgpu.rewrite_matmul_as_mma_sync", format = "$target attr-dict `:` functional-type($target, )")]
pub struct RewriteMatmulAsMmaSyncOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
