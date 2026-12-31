//! 支配树 [`DominatorTree`]：一个 region 里，从入口块走到 `b` 必经 `a`，就说 `a` 支配 `b`。
//!
//! 同 [`StaticSingleAssignment`]，它只引用着图，自己不存东西。树存在图里，记着建它时的控制流版本：
//! 引用上图时没有、或版本变了才重建；它在时没人改得了图，所以不会过期。
//!
//! 直接支配者用 Semi-NCA（Georgiadis）一遍算出，再给树编一次先序 / 后序号，之后问支配是两次比较。
//!
//! 从入口走不到的块没有支配者，不支配别的块，也不被支配；不在这个 region 的块同样。

use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::ops::Deref;

use crate::{BlockId, ControlFlowGraph, IdMap, OpId, RegionId, StaticSingleAssignment};

/// 没有：走不到的块，或还没编号
const NONE: usize = usize::MAX;

/// 一个 region 的支配树，引用着 IR：`S` 为 `&mut ControlFlowGraph`，或带着它的 `&mut StaticSingleAssignment`
/// （[`dominators`](crate::StaticSingleAssignment::dominators) 给出，经 [`ir`](Self::ir) 照常读值的定义与使用）。
///
/// 引用着图时，图不能从别处改：
///
/// ```compile_fail,E0499
/// # use mlircontext::{Context, ControlFlowGraph, DominatorTree};
/// # let mut cfg = ControlFlowGraph::new(&Context::new());
/// # let r = cfg.create_region();
/// let dt = DominatorTree::new(&mut cfg, r);
/// cfg.create_block();
/// dt.region();
/// ```
pub struct DominatorTree<S> {
    ir: S,
    region: RegionId,
    /// 树在 [`Trees::all`] 里的位置
    at: usize,
}

impl<S: AsRef<ControlFlowGraph>> fmt::Debug for DominatorTree<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DominatorTree").field("region", &self.region).field("tree", self.tree()).finish_non_exhaustive()
    }
}

/// 图里存着的各 region 的树，都是同一个控制流版本的
#[derive(Debug, Clone, Default)]
pub(crate) struct Trees {
    version: u64,
    of: IdMap<RegionId, usize>,
    all: Vec<Tree>,
}

/// 一棵树。块用在 region 里的序号表示，0 为入口
#[derive(Debug, Clone)]
struct Tree {
    /// 前驱：第 `i` 块的是 `preds.of(i)`，按前驱的序号；重复的边照留
    preds: Lists,
    /// 直接支配者；入口指向自己，走不到的为 [`NONE`]
    idom: Vec<usize>,
    /// 走得到的块，逆后序
    rpo: Vec<usize>,
    /// 树上的先序、后序号与深度
    pre: Vec<usize>,
    post: Vec<usize>,
    depth: Vec<usize>,
    /// 树上的子节点，按序号
    kids: Lists,
}

/// 几个列表首尾相接地存放
#[derive(Debug, Clone, Default)]
struct Lists {
    start: Vec<usize>,
    items: Vec<usize>,
}

impl Lists {
    /// `n` 个列表，把各对 `(哪个列表, 项)` 按给出的次序放进去
    fn new(n: usize, pairs: impl Iterator<Item = (usize, usize)> + Clone) -> Self {
        let mut start = vec![0; n + 1];
        pairs.clone().for_each(|(k, _)| start[k + 1] += 1);
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let (mut at, mut items) = (start.clone(), vec![0; start[n]]);
        for (k, x) in pairs {
            items[at[k]] = x;
            at[k] += 1;
        }
        Self { start, items }
    }

    #[inline]
    fn of(&self, i: usize) -> &[usize] {
        &self.items[self.start[i]..self.start[i + 1]]
    }
}

impl Tree {
    /// `region` 的支配树；region 没有块时是空的
    fn build(cfg: &ControlFlowGraph, region: RegionId) -> Self {
        let blocks = cfg.region(region).blocks();
        let n = blocks.len();
        let within = |b: BlockId| cfg.block(b).parent() == Some(region);
        let succs: Vec<(usize, usize)> = (0..n).flat_map(|i| cfg.block(blocks[i]).successors().iter().filter(|&&s| within(s)).map(move |&s| (i, cfg.block(s).index()))).collect();
        let preds = Lists::new(n, succs.iter().map(|&(a, b)| (b, a)));
        let walk = Walk::new(n, &Lists::new(n, succs.iter().copied()));
        let idom = walk.idoms(n, &preds);
        let kids = Lists::new(n, idom.iter().enumerate().skip(1).filter(|x| *x.1 != NONE).map(|(v, &d)| (d, v)));
        let mut t = Self { preds, idom, rpo: walk.rpo, pre: vec![NONE; n], post: vec![NONE; n], depth: vec![0; n], kids };
        t.number();
        t
    }

    /// 给树编先序、后序号与深度
    fn number(&mut self) {
        if self.idom.is_empty() {
            return;
        }
        let (mut pre, mut post) = (0, 0);
        let mut stack = vec![(0, 0)];
        while let Some(&mut (v, ref mut next)) = stack.last_mut() {
            if *next == 0 {
                self.pre[v] = pre;
                pre += 1;
            }
            if let Some(&c) = self.kids.of(v).get(*next) {
                *next += 1;
                self.depth[c] = self.depth[v] + 1;
                stack.push((c, 0));
            } else {
                self.post[v] = post;
                post += 1;
                stack.pop();
            }
        }
    }

}

impl<'c> DominatorTree<&'c mut ControlFlowGraph> {
    /// 引用着 `cfg`；图里还没有 `region` 在当前控制流版本下的树时建好
    pub fn new(cfg: &'c mut ControlFlowGraph, region: RegionId) -> Self {
        let at = Trees::ready(cfg, region);
        Self { ir: cfg, region, at }
    }
}

impl Trees {
    /// 使 `cfg` 里有 `region` 在当前控制流版本下的树，给出它在 [`Trees::all`] 里的位置
    fn ready(cfg: &mut ControlFlowGraph, region: RegionId) -> usize {
        if cfg.trees.version != cfg.version() {
            cfg.trees = Trees { version: cfg.version(), ..Trees::default() };
        }
        cfg.trees.of.get(&region).copied().unwrap_or_else(|| {
            let tree = Tree::build(cfg, region);
            let at = cfg.trees.all.len();
            cfg.trees.all.push(tree);
            cfg.trees.of.insert(region, at);
            at
        })
    }
}

impl<'s, 'c> DominatorTree<&'s mut StaticSingleAssignment<'c>> {
    /// 见 [`StaticSingleAssignment::dominators`]
    pub(crate) fn over(ssa: &'s mut StaticSingleAssignment<'c>, region: RegionId) -> Self {
        let at = Trees::ready(ssa.graph(), region);
        Self { ir: ssa, region, at }
    }
}

impl<S: AsRef<ControlFlowGraph>> DominatorTree<S> {

    #[inline]
    fn tree(&self) -> &Tree {
        &self.ir.as_ref().trees.all[self.at]
    }

    /// 它引用的 IR，只读
    #[inline]
    pub fn ir(&self) -> &S::Target
    where
        S: Deref,
    {
        &self.ir
    }

    #[inline]
    pub fn region(&self) -> RegionId {
        self.region
    }

    /// region 里的块，下标即序号
    #[inline]
    fn blocks(&self) -> &[BlockId] {
        self.ir.as_ref().region(self.region).blocks()
    }

    /// `b` 的序号，要走得到
    #[inline]
    fn at(&self, b: BlockId) -> Option<usize> {
        let b = self.ir.as_ref().block(b);
        (b.exists() && b.parent() == Some(self.region)).then(|| b.index()).filter(|&i| self.tree().idom[i] != NONE)
    }

    /// 从入口走得到 `b`
    #[inline]
    pub fn reachable(&self, b: BlockId) -> bool {
        self.at(b).is_some()
    }

    /// `b` 的直接支配者；入口没有
    #[inline]
    pub fn idom(&self, b: BlockId) -> Option<BlockId> {
        let i = self.at(b)?;
        (i != 0).then(|| self.blocks()[self.tree().idom[i]])
    }

    /// `a` 支配 `b`；走得到的块支配自己
    #[inline]
    pub fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let (Some(a), Some(b)) = (self.at(a), self.at(b)) else { return false };
        self.tree().pre[a] <= self.tree().pre[b] && self.tree().post[b] <= self.tree().post[a]
    }

    /// `a` 支配 `b`，且不是同一块
    #[inline]
    pub fn properly_dominates(&self, a: BlockId, b: BlockId) -> bool {
        a != b && self.dominates(a, b)
    }

    /// 同时支配两块的最近的块
    pub fn nearest_common(&self, a: BlockId, b: BlockId) -> Option<BlockId> {
        let (mut a, mut b) = (self.at(a)?, self.at(b)?);
        while a != b {
            if self.tree().depth[a] < self.tree().depth[b] {
                core::mem::swap(&mut a, &mut b);
            }
            a = self.tree().idom[a];
        }
        Some(self.blocks()[a])
    }

    /// 在树上的深度，入口为 0
    #[inline]
    pub fn depth(&self, b: BlockId) -> Option<usize> {
        self.at(b).map(|i| self.tree().depth[i])
    }

    /// 在树上的先序号：按它排，支配者总在前
    #[inline]
    pub fn preorder(&self, b: BlockId) -> Option<usize> {
        self.at(b).map(|i| self.tree().pre[i])
    }

    /// `b` 支配几块，含自己；走不到的为 0
    pub fn subtree_len(&self, b: BlockId) -> usize {
        // 比它先出去的，是比它先进来的去掉还没出去的祖先，再加上它的后代
        self.at(b).map_or(0, |i| self.tree().post[i] + self.tree().depth[i] + 1 - self.tree().pre[i])
    }

    /// `b` 直接支配的块，按在 region 里的次序
    pub fn children(&self, b: BlockId) -> impl Iterator<Item = BlockId> + '_ {
        self.at(b).into_iter().flat_map(|i| self.tree().kids.of(i)).map(|&i| self.blocks()[i])
    }

    /// 走得到的块，逆后序：入口在前，块总在支配它的块之后
    pub fn reverse_postorder(&self) -> impl ExactSizeIterator<Item = BlockId> + '_ {
        self.tree().rpo.iter().map(|&i| self.blocks()[i])
    }

    /// 各块的支配边界：`x` 在 `b` 的边界里，是说 `b` 支配 `x` 的某个前驱，却不严格支配 `x`。放块参数时用。
    /// 只列边界不空的块
    pub fn frontiers(&self) -> IdMap<BlockId, Vec<BlockId>> {
        let mut out: IdMap<BlockId, Vec<BlockId>> = IdMap::default();
        for &x in &self.tree().rpo {
            for &p in self.tree().preds.of(x).iter().filter(|&&p| self.tree().idom[p] != NONE) {
                let mut r = p;
                // 入口没有直接支配者：爬到树根为止
                while x == 0 || r != self.tree().idom[x] {
                    let df = out.entry(self.blocks()[r]).or_default();
                    // 同一个 `x` 是连着放的，看末尾就知道放过没有；放过则再往上也都放过
                    if df.last() == Some(&self.blocks()[x]) {
                        break;
                    }
                    df.push(self.blocks()[x]);
                    if r == 0 {
                        break;
                    }
                    r = self.tree().idom[r];
                }
            }
        }
        out
    }

    /// op `a` 严格支配 op `b`：同块时 `a` 在前，不同块时块支配。`a` 须直接在这个 region 里；`b` 可以在更里层，
    /// 在 `a` 里面也算
    pub fn op_properly_dominates(&self, a: OpId, b: OpId) -> bool {
        let cfg = self.ir.as_ref();
        let block = |o: OpId| cfg.op(o).parent_block().filter(|&x| cfg.block(x).parent() == Some(self.region));
        let Some(home) = block(a) else { return false };
        // `b` 提到这一层来比
        let Some((up, at)) = core::iter::once(b).chain(cfg.op(b).ancestors()).find_map(|o| Some((o, block(o)?))) else { return false };
        if up == a {
            return a != b;
        }
        if at == home { cfg.op(a).is_before(up) } else { self.dominates(home, at) }
    }
}

/// 从入口深度优先走一遍的结果
struct Walk {
    /// 走到的第几个是哪块，与它在生成树上的父亲是第几个（入口的是自己）
    node: Vec<usize>,
    parent: Vec<usize>,
    /// 逆后序
    rpo: Vec<usize>,
}

impl Walk {
    fn new(n: usize, succs: &Lists) -> Self {
        let mut w = Self { node: Vec::new(), parent: Vec::new(), rpo: Vec::new() };
        if n == 0 {
            return w;
        }
        let mut seen = vec![false; n];
        seen[0] = true;
        w.node.push(0);
        w.parent.push(0);
        // （第几个走到的，下一个要看的后继）
        let mut stack = vec![(0, 0)];
        while let Some(&mut (k, ref mut next)) = stack.last_mut() {
            let v = w.node[k];
            let Some(&s) = succs.of(v).get(*next) else {
                w.rpo.push(v);
                stack.pop();
                continue;
            };
            *next += 1;
            if !core::mem::replace(&mut seen[s], true) {
                stack.push((w.node.len(), 0));
                w.node.push(s);
                w.parent.push(k);
            }
        }
        w.rpo.reverse();
        w
    }

    /// 各块的直接支配者（Semi-NCA）：从后往前求半支配点，带路径压缩；再从前往后沿已求出的树爬到半支配点。
    /// 很多块汇到同一出口时，逐个前驱爬支配链的迭代法是平方级，这个不是
    fn idoms(&self, n: usize, preds: &Lists) -> Vec<usize> {
        let m = self.node.len();
        let mut num = vec![NONE; n];
        for (i, &v) in self.node.iter().enumerate() {
            num[v] = i;
        }
        // 以下都按走到的次序编号：半支配点；压缩后的祖先；到它为止的路上最小的半支配点
        let [mut semi, mut up, mut low, mut dom] = [(); 4].map(|()| self.parent.clone());
        let mut path = Vec::new();
        for w in (1..m).rev() {
            for &p in preds.of(self.node[w]) {
                let p = num[p];
                if p == NONE {
                    continue;
                }
                let s = if p <= w {
                    p
                } else {
                    let mut x = p;
                    while up[x] > w {
                        path.push(x);
                        x = up[x];
                    }
                    while let Some(y) = path.pop() {
                        let a = up[y];
                        low[y] = low[y].min(low[a]);
                        up[y] = up[a];
                    }
                    low[p]
                };
                semi[w] = semi[w].min(s);
            }
            low[w] = semi[w];
        }
        let mut idom = vec![NONE; n];
        for w in 0..m {
            let mut d = self.parent[w];
            while d > semi[w] {
                d = dom[d];
            }
            dom[w] = d;
            idom[self.node[w]] = self.node[d];
        }
        idom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{At, Context, IdSet, Operation};

    /// 一个函数，第 `i` 块的后继是 `succs[i]`
    fn graph(succs: &[&[usize]]) -> (ControlFlowGraph, RegionId, Vec<BlockId>) {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let f = cfg.create(Operation::default().with_region());
        let at = At::End(cfg.top());
        cfg.op_mut(f).insert(at);
        let r = cfg.op(f).regions()[0];
        let b: Vec<BlockId> = succs.iter().map(|_| cfg.region_mut(r).add_block()).collect();
        for (i, ss) in succs.iter().enumerate() {
            let t = cfg.create(Operation::default().with_successors(ss.iter().map(|&s| b[s])));
            cfg.op_mut(t).insert(At::End(b[i]));
        }
        (cfg, r, b)
    }

    /// 从入口不经过 `without` 走得到的块
    fn reach(cfg: &ControlFlowGraph, entry: BlockId, without: Option<BlockId>) -> IdSet<BlockId> {
        let mut seen = IdSet::default();
        let mut work = vec![entry];
        while let Some(b) = work.pop() {
            if Some(b) != without && seen.insert(b) {
                work.extend(cfg.block(b).successors());
            }
        }
        seen
    }

    /// 逐项按定义核对
    fn check(cfg: &mut ControlFlowGraph, r: RegionId) {
        let t = DominatorTree::new(cfg, r);
        let cfg = t.ir();
        let blocks = cfg.region(r).blocks();
        let all = reach(cfg, blocks[0], None);
        let doms = |a: BlockId, b: BlockId| all.contains(&a) && all.contains(&b) && (a == b || !reach(cfg, blocks[0], Some(a)).contains(&b));
        let table: IdSet<(BlockId, BlockId)> = blocks.iter().flat_map(|&a| blocks.iter().map(move |&b| (a, b))).filter(|&(a, b)| doms(a, b)).collect();
        let df = t.frontiers();
        for &b in blocks {
            assert_eq!(t.reachable(b), all.contains(&b));
            assert_eq!(t.subtree_len(b), blocks.iter().filter(|&&x| table.contains(&(b, x))).count());
            // 直接支配者被别的严格支配者支配
            let up: Vec<BlockId> = blocks.iter().copied().filter(|&a| a != b && table.contains(&(a, b))).collect();
            assert_eq!(t.idom(b), up.iter().copied().find(|&d| up.iter().all(|&a| table.contains(&(a, d)))));
            assert_eq!(t.depth(b), all.contains(&b).then_some(up.len()));
            assert!(t.children(b).all(|c| t.idom(c) == Some(b)));
            let want: IdSet<BlockId> = blocks
                .iter()
                .copied()
                .filter(|&x| !(b != x && table.contains(&(b, x))) && blocks.iter().any(|&p| table.contains(&(b, p)) && cfg.block(p).successors().contains(&x)))
                .collect();
            let got = df.get(&b).cloned().unwrap_or_default();
            assert_eq!(got.len(), want.len(), "边界里没有重复的");
            assert_eq!(got.into_iter().collect::<IdSet<_>>(), want);
            for &c in blocks {
                assert_eq!(t.dominates(b, c), table.contains(&(b, c)));
                let both = blocks.iter().copied().filter(|&a| table.contains(&(a, b)) && table.contains(&(a, c))).max_by_key(|&a| t.depth(a));
                assert_eq!(t.nearest_common(b, c), both);
            }
        }
        let rpo: Vec<BlockId> = t.reverse_postorder().collect();
        assert_eq!(rpo.len(), all.len());
        assert!(rpo.iter().enumerate().all(|(i, &b)| t.idom(b).is_none_or(|d| rpo[..i].contains(&d))));
    }

    /// 菱形、循环、不可约、自环、回到入口、走不到的块、重复边
    #[test]
    fn by_definition() {
        let cases: [&[&[usize]]; 7] = [
            &[&[1, 2], &[3], &[3], &[], &[3]],
            &[&[1], &[2], &[1, 3], &[]],
            &[&[1, 2], &[2], &[1]],
            &[&[1, 1], &[1, 2], &[]],
            &[&[1], &[0, 2], &[]],
            &[&[0]],
            &[&[]],
        ];
        for succs in cases {
            let (mut cfg, r, _) = graph(succs);
            check(&mut cfg, r);
        }
    }

    #[test]
    fn random_graphs() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        for _ in 0..300 {
            let n = 1 + next(9);
            let succs: Vec<Vec<usize>> = (0..n).map(|_| (0..next(4)).map(|_| next(n)).collect()).collect();
            let (mut cfg, r, _) = graph(&succs.iter().map(|s| &s[..]).collect::<Vec<_>>());
            check(&mut cfg, r);
        }
    }

    /// 空 region、别的 region 的块：都答"不支配"
    #[test]
    fn nothing_to_dominate() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let r = cfg.create_region();
        let (_, _, b) = graph(&[&[]]);
        let t = DominatorTree::new(&mut cfg, r);
        assert!(!t.reachable(b[0]) && !t.dominates(b[0], b[0]) && t.idom(b[0]).is_none() && t.reverse_postorder().len() == 0);
        assert_eq!((t.subtree_len(b[0]), t.children(b[0]).count(), t.frontiers().len()), (0, 0, 0));
    }

    #[test]
    fn rebuilt_after_an_edit() {
        let (mut cfg, r, b) = graph(&[&[1, 2], &[3], &[3], &[]]);
        assert!(!DominatorTree::new(&mut cfg, r).dominates(b[1], b[3]));
        // 入口只剩去块 1 的边
        let o = cfg.block(b[0]).last_op().unwrap();
        cfg.op_mut(o).set_successors(&[b[1]], &[1]);
        let t = DominatorTree::new(&mut cfg, r);
        assert!(t.dominates(b[1], b[3]) && !t.reachable(b[2]) && t.region() == r);
    }

    #[test]
    fn ops_across_regions() {
        let (mut cfg, r, b) = graph(&[&[1, 2], &[], &[]]);
        let mut put = |op: Operation, at: At| {
            let o = cfg.create(op);
            cfg.op_mut(o).insert(at);
            o
        };
        let first = put(Operation::default(), At::Start(b[0]));
        let outer = put(Operation::default().with_region(), At::Start(b[1]));
        let side = put(Operation::default(), At::Start(b[2]));
        let inner_region = cfg.op(outer).regions()[0];
        let x = cfg.region_mut(inner_region).add_block();
        let inner = cfg.create(Operation::default());
        cfg.op_mut(inner).insert(At::End(x));
        let t = DominatorTree::new(&mut cfg, r);
        let dom = |a, b| t.op_properly_dominates(a, b);
        assert!(dom(first, inner) && dom(outer, inner) && dom(first, side));
        assert!(!dom(inner, first), "a 不直接在这个 region 里");
        assert!(!dom(side, inner) && !dom(outer, first) && !dom(first, first));
        let last = t.ir().block(b[0]).last_op().unwrap();
        assert!(dom(first, last) && !dom(last, first));
    }

    /// 树留在图里：只改内容时接着用，控制流变了才重建；各 region 各一棵，从 SSA 上取的是同一棵
    #[test]
    fn kept_in_the_graph() {
        let (mut cfg, r, b) = graph(&[&[1, 2], &[3], &[3], &[]]);
        let other = cfg.create_region();
        let kept = |cfg: &ControlFlowGraph| cfg.trees.of.len();
        assert_eq!(kept(&cfg), 0);
        DominatorTree::new(&mut cfg, r);
        DominatorTree::new(&mut cfg, other);
        assert_eq!(kept(&cfg), 2);
        let t = cfg.block(b[0]).last_op().unwrap();
        cfg.op_mut(t).edit(|o, ctx| o.set_attr(ctx.sym("x"), ctx.attr(crate::AttrData::Unit)));
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let dt = ssa.dominators(r);
        assert!(dt.dominates(b[0], b[3]) && dt.ir().undefined().next().is_none(), "树在时照常读 SSA");
        assert_eq!(kept(&cfg), 2, "控制流没变，两棵都还作数");
        cfg.region_mut(r).add_block();
        assert!(DominatorTree::new(&mut cfg, r).dominates(b[0], b[3]));
        assert_eq!(kept(&cfg), 1, "控制流变了，旧的都不作数");
    }
}
