//! ⭐ Dominator trees over any directed graph whose nodes are numbered `0..n`.
//!
//! A node `a` dominates `b` when every path from the entry to `b` passes through `a`. The graph is
//! the caller's: anything that can say how many nodes it has and list a node's successors
//! ([`Graph`]); a slice of successor lists already is one. What the nodes stand for (basic blocks,
//! states, …) is none of this module's business.
//!
//! [`DomTree::new`] computes the immediate dominators in one pass with Semi-NCA (Georgiadis), then numbers the tree once (preorder / postorder), so that afterwards:
//!
//! * [`DomTree::dominates`] is O(1): two comparisons of those numbers;
//! * [`DomTree::nearest_common`] walks up by depth, O(depth);
//! * [`DomTree::children`] is a slice (no allocation per query).
//!
//! Nodes not reachable from the entry have no dominator, dominate nothing and are dominated by
//! nothing ([`DomTree::reachable`] tells them apart).
//!
//! ```
//! use moremath::DomTree;
//!
//! // 0 → 1, 0 → 2, 1 → 3, 2 → 3; node 4 is unreachable
//! let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
//! let t = DomTree::new(&succs[..], 0);
//! assert_eq!(t.idom(3), Some(0));
//! assert!(t.dominates(0, 3) && !t.dominates(1, 3));
//! assert_eq!(t.nearest_common(1, 2), Some(0));
//! assert!(!t.reachable(4));
//! ```

use alloc::vec;
use alloc::vec::Vec;

/// A directed graph with nodes `0..len()`.
pub trait Graph {
    /// How many nodes.
    fn len(&self) -> usize;

    /// Whether there are no nodes.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The successors of `n`, in the graph's own order (repeats allowed).
    fn successors(&self, n: usize) -> impl Iterator<Item = usize> + '_;
}

/// A slice of successor lists: entry `n` lists the successors of node `n`.
impl<S: AsRef<[usize]>> Graph for [S] {
    fn len(&self) -> usize {
        <[S]>::len(self)
    }

    fn successors(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        self[n].as_ref().iter().copied()
    }
}

/// Marks a node with no dominator: the entry, or a node the entry cannot reach.
const NONE: usize = usize::MAX;

/// The dominator tree of a [`Graph`] from one entry node.
#[derive(Clone, Debug)]
pub struct DomTree {
    entry: usize,
    /// Immediate dominator of each node; the entry points to itself, an unreachable node is [`NONE`].
    idom: Vec<usize>,
    /// Reachable nodes in reverse postorder of the graph (the entry first).
    rpo: Vec<usize>,
    /// Preorder / postorder numbers in the tree ([`NONE`] when unreachable).
    pre: Vec<usize>,
    post: Vec<usize>,
    /// Depth in the tree (the entry is 0).
    depth: Vec<usize>,
    /// Children of node `n` are `kids[start[n]..start[n + 1]]`, in node order.
    start: Vec<usize>,
    kids: Vec<usize>,
    /// [`rebuild`](Self::rebuild) 用的工作区：留着容量，重算时不再分配
    work: Work,
}

/// 重算支配树的工作区（扁平的后继 / 前驱表、次序、栈）
#[derive(Clone, Debug, Default)]
struct Work {
    succ_off: Vec<usize>,
    succ_idx: Vec<usize>,
    pred_off: Vec<usize>,
    pred_idx: Vec<usize>,
    order: Vec<usize>,
    dfs: Dfs,
    semi: Semi,
    seen: Vec<bool>,
    stack: Vec<(usize, usize)>,
}

/// 图的深度优先生成树：先序编号 → 结点、父结点的先序编号（入口的父是它自己）
#[derive(Clone, Debug, Default)]
struct Dfs {
    node: Vec<usize>,
    parent: Vec<usize>,
}

/// Semi-NCA 的工作区，都按先序编号
#[derive(Clone, Debug, Default)]
struct Semi {
    /// 半支配点
    semi: Vec<usize>,
    /// 路径压缩后的祖先、到它为止的路上最小的半支配点
    anc: Vec<usize>,
    low: Vec<usize>,
    /// 直接支配点
    dom: Vec<usize>,
    path: Vec<usize>,
}

impl DomTree {
    /// The dominator tree of `g` from `entry`.
    ///
    /// # Panics
    /// `entry` is not a node of `g`, or a successor is out of range.
    pub fn new<G: Graph + ?Sized>(g: &G, entry: usize) -> Self {
        let mut t = Self { entry, idom: Vec::new(), rpo: Vec::new(), pre: Vec::new(), post: Vec::new(), depth: Vec::new(), start: Vec::new(), kids: Vec::new(), work: Work::default() };
        t.rebuild(g, entry);
        t
    }

    /// 在自己的缓冲区上重算 `g` 从 `entry` 出发的支配树（结果同 [`new`](Self::new)；各 `Vec` 清空保容量，
    /// 反复重算同一类图时不再分配）。
    ///
    /// # Panics
    /// `entry` is not a node of `g`, or a successor is out of range.
    pub fn rebuild<G: Graph + ?Sized>(&mut self, g: &G, entry: usize) {
        let n = g.len();
        assert!(entry < n, "entry {entry} is not a node (the graph has {n})");
        self.entry = entry;
        let Work { succ_off, succ_idx, pred_off, pred_idx, order, dfs, semi, seen, stack } = &mut self.work;
        flatten(g, succ_off, succ_idx);
        reverse_postorder(succ_off, succ_idx, entry, seen, stack, &mut self.rpo, dfs);
        predecessors(succ_off, succ_idx, pred_off, pred_idx, order);
        let idom = &mut self.idom;
        idom.clear();
        idom.resize(n, NONE);
        semi_nca(pred_off, pred_idx, dfs, order, semi, idom);
        let (start, kids) = (&mut self.start, &mut self.kids);
        start.clear();
        start.resize(n + 1, 0);
        for (v, &d) in idom.iter().enumerate() {
            if d != NONE && v != entry {
                start[d + 1] += 1;
            }
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        kids.clear();
        kids.resize(start[n], 0);
        // 各父结点的写入位置借 `order` 存（`semi_nca` 已用完它）
        order.clear();
        order.extend_from_slice(&start[..n]);
        for (v, &d) in idom.iter().enumerate() {
            if d != NONE && v != entry {
                kids[order[d]] = v;
                order[d] += 1;
            }
        }
        let (pre, post, depth) = (&mut self.pre, &mut self.post, &mut self.depth);
        pre.clear();
        pre.resize(n, NONE);
        post.clear();
        post.resize(n, NONE);
        depth.clear();
        depth.resize(n, 0);
        let (mut clock_pre, mut clock_post) = (0usize, 0usize);
        stack.clear();
        stack.push((entry, 0usize));
        pre[entry] = clock_pre;
        clock_pre += 1;
        while let Some(&mut (v, ref mut i)) = stack.last_mut() {
            if let Some(&c) = kids[start[v]..start[v + 1]].get(*i) {
                *i += 1;
                pre[c] = clock_pre;
                clock_pre += 1;
                depth[c] = depth[v] + 1;
                stack.push((c, 0));
            } else {
                post[v] = clock_post;
                clock_post += 1;
                stack.pop();
            }
        }
    }

    /// How many nodes the graph has (reachable or not).
    pub fn len(&self) -> usize {
        self.idom.len()
    }

    /// Whether the graph has no nodes (never true: there is always the entry).
    pub fn is_empty(&self) -> bool {
        self.idom.is_empty()
    }

    /// The entry node.
    pub fn entry(&self) -> usize {
        self.entry
    }

    /// The entry reaches `n`.
    pub fn reachable(&self, n: usize) -> bool {
        self.idom[n] != NONE
    }

    /// The immediate dominator of `n`; `None` for the entry and for unreachable nodes.
    pub fn idom(&self, n: usize) -> Option<usize> {
        let d = self.idom[n];
        (d != NONE && n != self.entry).then_some(d)
    }

    /// `a` dominates `b` (every node dominates itself; nothing involving an unreachable node).
    pub fn dominates(&self, a: usize, b: usize) -> bool {
        self.reachable(a)
            && self.reachable(b)
            && self.pre[a] <= self.pre[b]
            && self.post[b] <= self.post[a]
    }

    /// `a` dominates `b` and `a != b`.
    pub fn strictly_dominates(&self, a: usize, b: usize) -> bool {
        a != b && self.dominates(a, b)
    }

    /// The nearest node dominating both `a` and `b`; `None` when either is unreachable.
    pub fn nearest_common(&self, mut a: usize, mut b: usize) -> Option<usize> {
        if !self.reachable(a) || !self.reachable(b) {
            return None;
        }
        while self.depth[a] > self.depth[b] {
            a = self.idom[a];
        }
        while self.depth[b] > self.depth[a] {
            b = self.idom[b];
        }
        while a != b {
            a = self.idom[a];
            b = self.idom[b];
        }
        Some(a)
    }

    /// Depth of `n` in the tree (the entry is 0); `None` when unreachable.
    pub fn depth(&self, n: usize) -> Option<usize> {
        self.reachable(n).then(|| self.depth[n])
    }

    /// The preorder number of `n` in the tree (children visited in node order; the entry is 0):
    /// sorting by it puts every node after its dominators. `None` when unreachable.
    pub fn preorder(&self, n: usize) -> Option<usize> {
        self.reachable(n).then(|| self.pre[n])
    }

    /// How many nodes `n` dominates, itself included (0 when unreachable).
    pub fn subtree_len(&self, n: usize) -> usize {
        // Finished before `n` = entered before it but its open ancestors, plus its proper descendants.
        if self.reachable(n) { self.post[n] + self.depth[n] + 1 - self.pre[n] } else { 0 }
    }

    /// The nodes `n` immediately dominates, in node order.
    pub fn children(&self, n: usize) -> &[usize] {
        &self.kids[self.start[n]..self.start[n + 1]]
    }

    /// The reachable nodes in reverse postorder of the graph (the entry first; a node's
    /// dominators always come before it).
    pub fn reverse_postorder(&self) -> &[usize] {
        &self.rpo
    }

    /// The dominance frontier of every node (reachable predecessors only), each in the order the
    /// nodes are met: by node, then by predecessor in successor-list order.
    pub fn frontiers<G: Graph + ?Sized>(&self, g: &G) -> Vec<Vec<usize>> {
        let n = self.len();
        let (mut succ_off, mut succ_idx, mut pred_off, mut pred_idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        flatten(g, &mut succ_off, &mut succ_idx);
        predecessors(&succ_off, &succ_idx, &mut pred_off, &mut pred_idx, &mut Vec::new());
        let mut df: Vec<Vec<usize>> = vec![Vec::new(); n];
        for b in 0..n {
            if !self.reachable(b) {
                continue;
            }
            let ib = self.idom[b];
            let ps: Vec<usize> = pred_idx[pred_off[b]..pred_off[b + 1]].iter().copied().filter(|&p| self.reachable(p)).collect();
            if ps.len() < 2 {
                continue;
            }
            for p in ps {
                let mut r = p;
                while r != ib {
                    if !df[r].contains(&b) {
                        df[r].push(b);
                    }
                    if r == self.entry {
                        break;
                    }
                    r = self.idom[r];
                }
            }
        }
        df
    }
}

/// 把 `g` 的后继摊平：结点 `v` 的后继是 `idx[off[v]..off[v + 1]]`（图自己的次序，可重复）
fn flatten<G: Graph + ?Sized>(g: &G, off: &mut Vec<usize>, idx: &mut Vec<usize>) {
    off.clear();
    idx.clear();
    off.push(0);
    for v in 0..g.len() {
        idx.extend(g.successors(v));
        off.push(idx.len());
    }
}

/// Predecessor lists (flat, as [`flatten`]): for each node, the nodes listing it as a successor, in node order.
fn predecessors(succ_off: &[usize], succ_idx: &[usize], off: &mut Vec<usize>, idx: &mut Vec<usize>, at: &mut Vec<usize>) {
    let n = succ_off.len() - 1;
    off.clear();
    off.resize(n + 1, 0);
    for &s in succ_idx {
        off[s + 1] += 1;
    }
    for i in 0..n {
        off[i + 1] += off[i];
    }
    idx.clear();
    idx.resize(succ_idx.len(), 0);
    // 各结点的写入位置（`at` 是调用方的工作区）
    at.clear();
    at.extend_from_slice(&off[..n]);
    for v in 0..n {
        for &s in &succ_idx[succ_off[v]..succ_off[v + 1]] {
            idx[at[s]] = v;
            at[s] += 1;
        }
    }
}

/// 直接支配点（Semi-NCA）：按先序从大到小求半支配点（带路径压缩），再按先序从小到大沿已求出的支配树上爬到半支配点。
/// 只要一遍；很多块汇到同一个出口时，逐个前驱爬支配链的迭代法是平方级。`num` 是工作区（结点 → 先序编号）
fn semi_nca(pred_off: &[usize], pred_idx: &[usize], dfs: &Dfs, num: &mut Vec<usize>, work: &mut Semi, idom: &mut [usize]) {
    let m = dfs.node.len();
    num.clear();
    num.resize(idom.len(), NONE);
    for (i, &v) in dfs.node.iter().enumerate() {
        num[v] = i;
    }
    let Semi { semi, anc, low, dom, path } = work;
    for v in [&mut *semi, &mut *anc, &mut *low, &mut *dom] {
        v.clear();
        v.extend_from_slice(&dfs.parent);
    }
    for w in (1..m).rev() {
        let v = dfs.node[w];
        for &p in &pred_idx[pred_off[v]..pred_off[v + 1]] {
            let p = num[p];
            if p == NONE {
                continue;
            }
            // 编号大于 `w` 的已求过，取它到树根（编号不大于 `w` 处为止）路上最小的半支配点
            let s = if p <= w {
                p
            } else {
                let mut x = p;
                while anc[x] > w {
                    path.push(x);
                    x = anc[x];
                }
                while let Some(y) = path.pop() {
                    let a = anc[y];
                    low[y] = low[y].min(low[a]);
                    anc[y] = anc[a];
                }
                low[p]
            };
            semi[w] = semi[w].min(s);
        }
        low[w] = semi[w];
    }
    for w in 0..m {
        let mut d = dfs.parent[w];
        while d > semi[w] {
            d = dom[d];
        }
        dom[w] = d;
        idom[dfs.node[w]] = dfs.node[d];
    }
}

/// Reverse postorder of the nodes reachable from `entry` (depth first, successors in order), into `order`;
/// the spanning tree of that same walk into `dfs`.
fn reverse_postorder(succ_off: &[usize], succ_idx: &[usize], entry: usize, seen: &mut Vec<bool>, stack: &mut Vec<(usize, usize)>, order: &mut Vec<usize>, dfs: &mut Dfs) {
    let n = succ_off.len() - 1;
    seen.clear();
    seen.resize(n, false);
    order.clear();
    dfs.node.clear();
    dfs.parent.clear();
    dfs.node.push(entry);
    dfs.parent.push(0);
    // 栈里存先序编号
    stack.clear();
    stack.push((0, 0));
    seen[entry] = true;
    while let Some((k, i)) = stack.pop() {
        let v = dfs.node[k];
        if let Some(&s) = succ_idx[succ_off[v]..succ_off[v + 1]].get(i) {
            stack.push((k, i + 1));
            if !seen[s] {
                seen[s] = true;
                stack.push((dfs.node.len(), 0));
                dfs.node.push(s);
                dfs.parent.push(k);
            }
        } else {
            order.push(v);
        }
    }
    order.reverse();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Diamond with an unreachable node pointing into it
    #[test]
    fn diamond() {
        let g = [vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        let t = DomTree::new(&g[..], 0);
        assert_eq!(
            (0..5).map(|n| t.idom(n)).collect::<Vec<_>>(),
            vec![None, Some(0), Some(0), Some(0), None]
        );
        assert!(
            t.dominates(0, 3) && !t.dominates(1, 3) && !t.dominates(4, 3) && !t.dominates(0, 4)
        );
        assert_eq!(t.children(0), &[1, 2, 3]);
        assert_eq!(t.nearest_common(1, 2), Some(0));
        assert_eq!(t.nearest_common(1, 4), None);
        assert_eq!(
            t.frontiers(&g[..]),
            vec![vec![], vec![3], vec![3], vec![], vec![]]
        );
    }

    /// Loop 1 → 2 → 1 with exit 2 → 3
    #[test]
    fn looping() {
        let g = [vec![1], vec![2], vec![1, 3], vec![]];
        let t = DomTree::new(&g[..], 0);
        assert_eq!(
            (0..4).map(|n| t.idom(n)).collect::<Vec<_>>(),
            vec![None, Some(0), Some(1), Some(2)]
        );
        assert!(t.strictly_dominates(1, 3) && !t.strictly_dominates(3, 3) && t.dominates(3, 3));
        assert_eq!(t.depth(3), Some(3));
        assert_eq!(t.reverse_postorder(), &[0, 1, 2, 3]);
        assert_eq!(t.frontiers(&g[..])[2], vec![1]);
    }

    /// 与定义逐点核对：`a` 支配 `b` ⇔ 去掉 `a` 后入口到不了 `b`。图用固定种子的线性同余数造，含回边、自环、不可达结点
    #[test]
    fn matches_definition() {
        let mut x = 1u64;
        let mut rand = |k: usize| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) as usize % k
        };
        let reach = |g: &[Vec<usize>], cut: usize| {
            let mut seen = vec![false; g.len()];
            let mut todo = if cut == 0 { vec![] } else { vec![0] };
            while let Some(v) = todo.pop() {
                if !core::mem::replace(&mut seen[v], true) {
                    todo.extend(g[v].iter().copied().filter(|&s| s != cut));
                }
            }
            seen
        };
        let mut t = DomTree::new(&[Vec::new()][..], 0);
        for _ in 0..400 {
            let n = 1 + rand(14);
            let g: Vec<Vec<usize>> = (0..n).map(|_| (0..rand(4)).map(|_| rand(n)).collect()).collect();
            t.rebuild(&g[..], 0);
            let all = reach(&g, NONE);
            for a in 0..n {
                let without = reach(&g, a);
                assert_eq!(t.subtree_len(a), (0..n).filter(|&b| all[a] && all[b] && !without[b]).count(), "{a}：{g:?}");
                for b in 0..n {
                    assert_eq!(t.dominates(a, b), all[a] && all[b] && !without[b], "{a} dom {b} in {g:?}");
                }
            }
        }
    }

    /// 一条长链、每个结点都有边到同一个出口：出口由入口直接支配（逐前驱爬链的做法在这里是平方级）
    #[test]
    fn chain_with_shared_exit() {
        let n = 200_000;
        let g: Vec<Vec<usize>> = (0..=n).map(|v| if v == n { vec![] } else { vec![n, v + 1] }).collect();
        let t = DomTree::new(&g[..], 0);
        assert_eq!((t.idom(n), t.idom(n - 1)), (Some(0), Some(n - 2)));
    }

    /// An entry other than 0, and a self loop on it
    #[test]
    fn other_entry() {
        let g = [vec![], vec![1, 0, 2], vec![0]];
        let t = DomTree::new(&g[..], 1);
        assert_eq!(t.idom(1), None);
        assert_eq!(t.idom(0), Some(1));
        assert_eq!(t.idom(2), Some(1));
        assert_eq!(t.nearest_common(0, 2), Some(1));
    }
}
