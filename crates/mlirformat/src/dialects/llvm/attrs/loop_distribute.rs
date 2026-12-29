use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::LoopAnnotation;

/// 循环拆分
#[mlir::attr(
    "llvm.loop_distribute",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopDistribute {
    pub disable: Option<bool>,
    #[param(of = LoopAnnotation)]
    pub followupCoincident: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupSequential: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupFallback: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}
