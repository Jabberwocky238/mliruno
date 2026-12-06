//! 行为：按 op 不同而不同的做法（副作用、折叠……），在这里定义和实现。
//!
//! - 每个行为是一个 Rust trait，按具体 op 结构体实现（op 结构体来自 mlirformat，它不知道自己有哪些行为）。
//! - 每个行为一张注册表（op 名 → 该 op 的实现），由**用到它的 pass 结构体自己保存**；外部扩展往 pass 实例的表里登记更多 op。
//! - 上游方言的实现按方言分文件，各有一个登记函数；表的 `upstream()` 把它们都登记进去。
//! - trait 位（`traits(..)`）只回答"有没有"，例如 `NoMemoryEffect`：带这个位的 op 不必再写实现。

mod branch;
mod effects;
mod fold;
mod rewrite;

pub use branch::{Branch, BranchTable};
pub use effects::{Effect, EffectKind, Effects, EffectsTable};
pub use fold::{Fold, FoldOutcome, FoldTable, Folded, Materialize};
pub(crate) use rewrite::Change;
pub use rewrite::{Rewriter, Rule, RuleTable};
