//! `For(filter, For(..))` 嵌套模式（MLIR `NestedPattern` 中用到的部分）。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::affine;

use super::{AffineLoops, Match};

/// `For(filter, For(filter, ..))`
pub(super) struct Pattern<'p, 'r, 's, 'a> {
    pub(super) an: &'p AffineLoops<'r, 's, 'a>,
    pub(super) parallel: &'p BTreeSet<OpId>,
    pub(super) fastest: &'p dyn Fn(usize) -> i64,
    pub(super) depth: usize,
}

impl Pattern<'_, '_, '_, '_> {
    pub(super) fn filter(&self, l: OpId, level: usize) -> bool {
        let ctx = self.an.ssa().ctx();
        if !self.parallel.contains(&l) {
            return false;
        }
        let mut dim = -1;
        if !self.an.vectorizable(ctx, l, Some(&mut dim)) {
            return false;
        }
        let f = (self.fastest)(level);
        dim == -1 || f == -1 || dim == f
    }

    /// 在 `scope` 里（后序，跳过 `skip` 自身）匹配第 `level` 层起的模式
    pub(super) fn matches(&self, scope: OpId, level: usize, skip: Option<OpId>) -> Vec<Match> {
        let ssa = self.an.ssa();
        let mut out = Vec::new();
        for o in ssa.op(scope).postorder() {
            if Some(o) == skip || !ssa.op(o).is::<affine::ForOp>() || !self.filter(o, level) {
                continue;
            }
            if level + 1 == self.depth {
                out.push(Match { op: o, children: Vec::new() });
                continue;
            }
            let children = self.matches(o, level + 1, Some(o));
            if !children.is_empty() {
                out.push(Match { op: o, children });
            }
        }
        out
    }
}
