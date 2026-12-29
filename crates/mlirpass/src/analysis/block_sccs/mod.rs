//! 块图的强连通分量 [`BlockSccs`]：按 LLVM `scc_iterator` 的次序逐个给出；两次之间图可以变（后继现读）。

use alloc::vec::Vec;

use mlircontext::BlockId;
use mlircontext::StaticSingleAssignment;

/// LLVM `scc_iterator` 的状态
pub(crate) struct BlockSccs {
    count: u32,
    /// 已访问的块与编号（`u32::MAX`：所在分量已给出）
    numbers: Vec<(BlockId, u32)>,
    nodes: Vec<BlockId>,
    /// （块，下一个后继，能到的最小编号）
    visit: Vec<(BlockId, usize, u32)>,
}

impl BlockSccs {
    pub(crate) fn new(entry: BlockId) -> Self {
        let mut s = Self { count: 0, numbers: Vec::new(), nodes: Vec::new(), visit: Vec::new() };
        s.visit_one(entry);
        s
    }

    fn number(&self, b: BlockId) -> Option<u32> {
        self.numbers.iter().find(|(x, _)| *x == b).map(|(_, k)| *k)
    }

    fn visit_one(&mut self, b: BlockId) {
        self.count += 1;
        self.numbers.push((b, self.count));
        self.nodes.push(b);
        self.visit.push((b, 0, self.count));
    }

    fn done(&mut self, b: BlockId) {
        if let Some(e) = self.numbers.iter_mut().find(|(x, _)| *x == b) {
            e.1 = u32::MAX;
        }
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
                self.done(x);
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
