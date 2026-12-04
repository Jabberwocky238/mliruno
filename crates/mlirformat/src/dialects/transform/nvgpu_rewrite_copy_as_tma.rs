#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite a copy operation on memref to tma operations that transit through
/// shared memory.
#[mlir::op("transform.nvgpu.rewrite_copy_as_tma", format = "$target attr-dict `:` functional-type($target, )")]
pub struct RewriteCopyAsTmaOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
