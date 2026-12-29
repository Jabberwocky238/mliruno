//! 模式的一个匹配。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

/// 一个匹配：循环与它匹配上的内层
pub(super) struct Match {
    pub(super) op: OpId,
    pub(super) children: Vec<Match>,
}

impl Match {
    /// 向量维分配：第 `d` 层的循环对应向量第 `d` 维（MLIR `analyzeProfitability` 的简单策略）
    pub(super) fn assign(&self, d: usize, out: &mut BTreeMap<OpId, usize>) {
        for c in &self.children {
            c.assign(d + 1, out);
        }
        out.insert(self.op, d);
    }

    /// 匹配按根相交分桶（MLIR `computeIntersectionBuckets`）
    pub(super) fn buckets(ssa: &StaticSingleAssignment<'_>, matches: Vec<Match>) -> Vec<Vec<Match>> {
        let mut roots: Vec<OpId> = Vec::new();
        let mut out: Vec<Vec<Match>> = Vec::new();
        let anc = |a: OpId, b: OpId| a == b || ssa.op(b).ancestors().any(|x| x == a);
        for m in matches {
            let hit = (0..out.len()).find(|&i| anc(roots[i], m.op) || anc(m.op, roots[i]));
            match hit {
                Some(i) => {
                    if anc(m.op, roots[i]) {
                        roots[i] = m.op;
                    }
                    out[i].push(m);
                }
                None => {
                    roots.push(m.op);
                    out.push(vec![m]);
                }
            }
        }
        out
    }
}
