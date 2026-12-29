use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::LoopAnnotation;

/// 循环向量化
#[mlir::attr(
    "llvm.loop_vectorize",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopVectorize {
    pub disable: Option<bool>,
    pub predicateEnable: Option<bool>,
    pub scalableEnable: Option<bool>,
    pub width: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupVectorized: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupEpilogue: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}
