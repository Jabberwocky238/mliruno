use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::LoopAnnotation;

/// 外层循环展开后合并内层
#[mlir::attr(
    "llvm.loop_unroll_and_jam",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnrollAndJam {
    pub disable: Option<bool>,
    pub count: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupOuter: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupInner: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainderOuter: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainderInner: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}
