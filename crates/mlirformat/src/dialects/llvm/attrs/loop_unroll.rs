use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::LoopAnnotation;

/// 循环展开
#[mlir::attr(
    "llvm.loop_unroll",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnroll {
    pub disable: Option<bool>,
    pub count: Option<Attr>,
    pub runtimeDisable: Option<bool>,
    pub full: Option<bool>,
    #[param(of = LoopAnnotation)]
    pub followupUnrolled: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainder: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}
