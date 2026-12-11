//! 块的支配关系：直接支配者、支配树的子节点、支配边界。块用 region 里的序号表示，0 为入口。

use alloc::vec;
use alloc::vec::Vec;

/// 支配关系（Cooper–Harvey–Kennedy 迭代算法）
pub(in crate::passes) struct Dominators {
    /// 各节点的直接支配者（入口指向自己；不可达的为 `None`）
    pub(in crate::passes) idom: Vec<Option<usize>>,
}

impl Dominators {
    pub(in crate::passes) fn new(succs: &[Vec<usize>]) -> Self {
        let n = succs.len();
        // 逆后序
        let mut order = Vec::with_capacity(n);
        let mut seen = vec![false; n];
        let mut stack = vec![(0usize, 0usize)];
        seen[0] = true;
        while let Some((v, i)) = stack.pop() {
            if let Some(&s) = succs[v].get(i) {
                stack.push((v, i + 1));
                if !seen[s] {
                    seen[s] = true;
                    stack.push((s, 0));
                }
            } else {
                order.push(v);
            }
        }
        order.reverse();
        let mut rpo = vec![usize::MAX; n];
        for (i, &v) in order.iter().enumerate() {
            rpo[v] = i;
        }
        let mut preds = vec![Vec::new(); n];
        for (v, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(v);
            }
        }
        let mut idom: Vec<Option<usize>> = vec![None; n];
        idom[0] = Some(0);
        let intersect = |idom: &[Option<usize>], mut a: usize, mut b: usize| {
            while a != b {
                while rpo[a] > rpo[b] {
                    a = idom[a].expect("processed");
                }
                while rpo[b] > rpo[a] {
                    b = idom[b].expect("processed");
                }
            }
            a
        };
        let mut changed = true;
        while changed {
            changed = false;
            for &v in order.iter().skip(1) {
                let mut new = None;
                for &p in &preds[v] {
                    if idom[p].is_some() {
                        new = Some(new.map_or(p, |q| intersect(&idom, p, q)));
                    }
                }
                if new != idom[v] {
                    idom[v] = new;
                    changed = true;
                }
            }
        }
        Self { idom }
    }

    /// 支配树上各节点的子节点
    pub(in crate::passes) fn children(&self) -> Vec<Vec<usize>> {
        let mut c = vec![Vec::new(); self.idom.len()];
        for (i, d) in self.idom.iter().enumerate() {
            if let Some(d) = *d
                && i != 0
            {
                c[d].push(i);
            }
        }
        c
    }

    /// 各节点的支配边界（只含可达节点）
    pub(super) fn frontiers(&self, succs: &[Vec<usize>]) -> Vec<Vec<usize>> {
        let n = self.idom.len();
        let mut preds = vec![Vec::new(); n];
        for (v, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(v);
            }
        }
        let mut df = vec![Vec::new(); n];
        for b in 0..n {
            let Some(ib) = self.idom[b] else { continue };
            let ps: Vec<usize> = preds[b].iter().copied().filter(|&p| self.idom[p].is_some()).collect();
            if ps.len() < 2 {
                continue;
            }
            for p in ps {
                let mut r = p;
                while r != ib {
                    if !df[r].contains(&b) {
                        df[r].push(b);
                    }
                    let Some(up) = self.idom[r] else { break };
                    if up == r {
                        break;
                    }
                    r = up;
                }
            }
        }
        df
    }
}
