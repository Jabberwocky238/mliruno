//! 块图的强连通分量 [`BlockSccs`]：按 LLVM `scc_iterator` 的次序逐个给出；两次之间图可以变（后继现读）。

use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet};
use mlircontext::StaticSingleAssignment;

/// LLVM `scc_iterator` 的状态
pub(crate) struct BlockSccs {
    count: u32,
    /// 已访问的块与编号（`u32::MAX`：所在分量已给出）
    numbers: IdMap<BlockId, u32>,
    nodes: Vec<BlockId>,
    /// （块，下一个后继，能到的最小编号）
    visit: Vec<(BlockId, usize, u32)>,
}

impl BlockSccs {
    pub(crate) fn new(entry: BlockId) -> Self {
        let mut s = Self { count: 0, numbers: IdMap::default(), nodes: Vec::new(), visit: Vec::new() };
        s.visit_one(entry);
        s
    }

    fn number(&self, b: BlockId) -> Option<u32> {
        self.numbers.get(&b).copied()
    }

    fn visit_one(&mut self, b: BlockId) {
        self.count += 1;
        self.numbers.insert(b, self.count);
        self.nodes.push(b);
        self.visit.push((b, 0, self.count));
    }

    /// 从 `entry` 走得到、在环上的块（所在分量不止一块，或自己跳回自己）
    pub(crate) fn looped(ssa: &StaticSingleAssignment<'_>, entry: BlockId) -> IdSet<BlockId> {
        let mut s = Self::new(entry);
        let mut out = IdSet::default();
        while let Some(scc) = s.next(ssa) {
            if scc.len() > 1 || ssa.block(scc[0]).last_op().is_some_and(|t| ssa.op(t).successors().contains(&scc[0])) {
                out.extend(scc);
            }
        }
        out
    }

    /// 从 `entry` 起的强连通分量，按 LLVM `scc_iterator` 的次序逐个给出；图在两次之间可以变（后继现读）
    pub(crate) fn next(&mut self, ssa: &StaticSingleAssignment<'_>) -> Option<Vec<BlockId>> {
        'outer: while let Some(top) = self.visit.len().checked_sub(1) {
            // 走完栈顶的后继
            loop {
                let (n, next) = (self.visit[top].0, self.visit[top].1);
                let succs = ssa.block(n).last_op().map(|t| ssa.op(t).successors()).unwrap_or_default();
                if next >= succs.len() {
                    break;
                }
                self.visit[top].1 += 1;
                let c = succs[next];
                match self.number(c) {
                    None => {
                        self.visit_one(c);
                        continue 'outer;
                    }
                    Some(k) => {
                        if self.visit[top].2 > k {
                            self.visit[top].2 = k;
                        }
                    }
                }
            }
            let (n, _, min) = self.visit.pop().expect("非空");
            if let Some(last) = self.visit.last_mut()
                && last.2 > min
            {
                last.2 = min;
            }
            if Some(min) != self.number(n) {
                continue;
            }
            let mut scc = Vec::new();
            loop {
                let x = self.nodes.pop().expect("栈里有");
                self.numbers.insert(x, u32::MAX);
                scc.push(x);
                if x == n {
                    break;
                }
            }
            return Some(scc);
        }
        None
    }
}
