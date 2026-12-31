//! 支配关系里 [`DominatorTree`](mlircontext::DominatorTree)（`rw.dominators(region)`）没有的一层，自己不算支配：
//! - `block`：跨嵌套 region 的块 / op 支配，是 [`Rewriter`](crate::rewriter::Rewriter) 上的方法；
//! - `llvm`：LLVM 的约定——走不到的块受所有块支配（[`llvm_dominates`]）、子节点按 LLVM 的编号排（[`llvm_subtrees`]）。

mod block;
mod llvm;

pub(crate) use llvm::{llvm_dominates, llvm_subtrees};
