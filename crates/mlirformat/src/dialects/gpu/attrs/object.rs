
use mlircontext::Attr;

use crate::mlir;
use crate::dialects::gpu::CompilationTarget;

/// 为某个目标编译出的对象：`#gpu.object<#nvvm.target, properties = {..}, "..">`
#[mlir::attr(
    "gpu.object",
    format = "`<` $target (`,` `properties` `=` $properties^)? (`,` `kernels` `=` $kernels^)? `,` ($format^ `=`)? string_attr($object) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Object {
    pub target: Attr,
    #[param(default = CompilationTarget::fatbin, word)]
    pub format: CompilationTarget,
    /// 内容，字符串
    pub object: Attr,
    pub properties: Option<Attr>,
    pub kernels: Option<Attr>,
}
