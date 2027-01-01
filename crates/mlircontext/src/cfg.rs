//! 控制流图 [`ControlFlowGraph`]：op、块、region 的存放与次序，以及块之间的边。
//!
//! 这是 IR 的唯一来源：结果的类型在 op 里，参数的类型在块里，资源也在这里。使用处、支配关系都由它推出，
//! 见 [`StaticSingleAssignment`](crate::StaticSingleAssignment) 与 [`DominatorTree`](crate::DominatorTree)。
//!
//! 访问都经句柄：`cfg.op(o)`、`cfg.block(b)`、`cfg.region(r)` 只读，`op_mut` 等可改；用了已删除的 id 会 panic。
//!
//! id 按段分配（[`Id`]）：[`fork`](Fork::fork) 出来的在自己的段里建，[`absorb`](Fork::absorb) 合回时 id 不变，所以可以分在几个线程上建；
//! [`lend`](Lend::lend) 把一个 op 整个借出去改，[`unlend`](Lend::unlend) 归还，id 同样不变。

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use core::fmt;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicU32, Ordering};

use functable::Executor;
use smallvec::SmallVec;

use crate::dt::Trees;
use crate::ssa::{Table, ValueData};
use crate::{BlockId, Context, Fork, Id, IdMap, IdSet, Ids, Lend, LendError, Op, OpId, Operation, Part, RegionId, Sym, Ty, ValueId};

/// op 放进块里的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Start(BlockId),
    End(BlockId),
    Before(OpId),
    After(OpId),
}

/// 一处使用：`op` 的第 `index` 个（对块来说是第几个后继）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Use {
    pub op: OpId,
    pub index: u32,
}

/// op 在块里的位置：所在的块与前后邻居
#[derive(Debug, Clone, Copy, Default)]
struct Links {
    parent: Option<BlockId>,
    prev: Option<OpId>,
    next: Option<OpId>,
}

#[derive(Debug, Clone)]
struct OpNode {
    /// `None`：借出去了，只留着位置
    op: Option<Operation>,
    links: Links,
    /// 读入时在源文本里的起点（字节偏移），没有为 `u32::MAX`
    pos: u32,
}

impl OpNode {
    #[inline]
    #[track_caller]
    fn data(&self) -> &Operation {
        self.op.as_ref().expect("op 借出去了")
    }

    #[inline]
    #[track_caller]
    fn data_mut(&mut self) -> &mut Operation {
        self.op.as_mut().expect("op 借出去了")
    }

    /// 搬走内容，位置留下
    fn lend(&mut self) -> Self {
        Self { op: Some(self.op.take().expect("op 借出去了")), links: Links::default(), pos: self.pos }
    }
}

#[derive(Debug, Clone, Default)]
struct BlockData {
    args: Ids<ValueId>,
    /// 各参数的类型与位置，与 `args` 一一对应
    arg_info: SmallVec<[(Ty, Option<Sym>); 2]>,
    first: Option<OpId>,
    last: Option<OpId>,
    len: usize,
    parent: Option<RegionId>,
    /// 在 `parent` 的块表里的下标，块表一改就跟着重写
    pos: usize,
    /// 以它为后继的各处
    preds: Ids<Use>,
}

#[derive(Debug, Clone, Default)]
struct RegionData {
    blocks: Ids<BlockId>,
    parent: Option<OpId>,
}

/// 每个 id 一项，按段分行；行按段号有序
#[derive(Debug, Clone)]
pub(crate) struct Slab<K, T> {
    rows: Vec<Row<T>>,
    _k: PhantomData<K>,
}

/// 一段
#[derive(Debug, Clone)]
struct Row<T> {
    seg: u32,
    index: Index,
    /// 取走的留 `None`
    items: Vec<Option<T>>,
}

/// 段内下标在 `items` 里的位置。本段自己分配的 id 连续，用稠密；借出的 IR 里别段的项是大跨度里零散的几个，用稀疏，借出、归还才只按项数计
#[derive(Debug, Clone)]
enum Index {
    /// 从这个下标起依次存放
    Dense(u32),
    /// 各项的下标，升序
    Sparse(Vec<u32>, Pages),
}

impl Index {
    /// 下标 `i` 的位置；稠密的可能超出末尾
    #[inline]
    fn find(&self, i: u32) -> Option<usize> {
        match self {
            Index::Dense(base) => Some(i.checked_sub(*base)? as usize),
            Index::Sparse(_, pages) => pages.find(i),
        }
    }

    /// 第 `at` 项的下标
    #[inline]
    fn id(&self, at: usize) -> u32 {
        match self {
            Index::Dense(base) => base + at as u32,
            Index::Sparse(ids, _) => ids[at],
        }
    }
}

/// 稀疏行的页表：每 64 个下标一页，记页里第一项的位置与哪些下标有项。查一次是两次取数加一次数位数
#[derive(Debug, Clone, Default)]
struct Pages {
    base: u32,
    dir: Vec<(usize, u64)>,
}

impl Pages {
    fn build(ids: &[u32]) -> Self {
        let (Some(&lo), Some(&hi)) = (ids.first(), ids.last()) else { return Self::default() };
        let mut dir = vec![(0, 0u64); ((hi - lo) >> 6) as usize + 1];
        for (at, &i) in ids.iter().enumerate() {
            let page = &mut dir[((i - lo) >> 6) as usize];
            if page.1 == 0 {
                page.0 = at;
            }
            page.1 |= 1 << ((i - lo) & 63);
        }
        Self { base: lo, dir }
    }

    /// 接在末尾：`i` 比已有的都大，在第 `at` 个
    fn push(&mut self, i: u32, at: usize) {
        if self.dir.is_empty() {
            self.base = i;
        }
        let (page, bit) = (((i - self.base) >> 6) as usize, (i - self.base) & 63);
        if page >= self.dir.len() {
            self.dir.resize(page + 1, (at, 0));
        }
        if self.dir[page].1 == 0 {
            self.dir[page].0 = at;
        }
        self.dir[page].1 |= 1 << bit;
    }

    /// 下标 `i` 在 `items` 里的位置
    #[inline]
    fn find(&self, i: u32) -> Option<usize> {
        let off = i.checked_sub(self.base)?;
        let &(first, bits) = self.dir.get((off >> 6) as usize)?;
        let bit = 1u64 << (off & 63);
        (bits & bit != 0).then(|| first + (bits & (bit - 1)).count_ones() as usize)
    }
}

/// 跨度不超过两倍项数加这么多时用稠密行
const DENSE_SLACK: usize = 64;

impl<T> Row<T> {
    /// 由下标 `keys`（升序、不重复，至少一个）建一行，各项由 `take` 按次序给出
    fn collect(seg: u32, keys: impl ExactSizeIterator<Item = u32> + Clone, mut take: impl FnMut() -> T) -> Self {
        let (n, lo, hi) = (keys.len(), keys.clone().next().unwrap_or(0), keys.clone().last().unwrap_or(0));
        let span = (hi - lo) as usize + 1;
        if span > 2 * n + DENSE_SLACK {
            let ids: Vec<u32> = keys.collect();
            let items = ids.iter().map(|_| Some(take())).collect();
            let pages = Pages::build(&ids);
            return Self { seg, index: Index::Sparse(ids, pages), items };
        }
        let mut items = Vec::with_capacity(span);
        for i in keys {
            items.resize_with((i - lo) as usize, || None);
            items.push(Some(take()));
        }
        Self { seg, index: Index::Dense(lo), items }
    }

    #[inline]
    fn get(&self, i: u32) -> Option<&T> {
        self.items.get(self.index.find(i)?)?.as_ref()
    }

    /// 下标 `i` 的槽；没有这个槽为 `None`
    #[inline]
    fn slot(&mut self, i: u32) -> Option<&mut Option<T>> {
        self.items.get_mut(self.index.find(i)?)
    }

    /// 末尾之后的下标
    fn next(&self) -> u32 {
        match &self.index {
            Index::Dense(base) => base + self.items.len() as u32,
            Index::Sparse(ids, _) => ids.last().map_or(0, |i| i + 1),
        }
    }

    fn put(&mut self, i: u32, v: T) {
        if let Some(slot) = self.slot(i) {
            assert!(slot.is_none(), "两边有同一个 id");
            *slot = Some(v);
            return;
        }
        match &mut self.index {
            Index::Dense(base) => {
                if i < *base {
                    self.items.splice(0..0, (i..*base).map(|_| None));
                    *base = i;
                }
                let at = (i - *base) as usize;
                if at >= self.items.len() {
                    self.items.resize_with(at + 1, || None);
                }
                self.items[at] = Some(v);
            }
            Index::Sparse(ids, pages) if ids.last().is_none_or(|&x| x < i) => {
                pages.push(i, ids.len());
                ids.push(i);
                self.items.push(Some(v));
            }
            Index::Sparse(ids, pages) => {
                let at = ids.partition_point(|&x| x < i);
                ids.insert(at, i);
                self.items.insert(at, Some(v));
                *pages = Pages::build(ids);
            }
        }
    }

    fn entries(&self) -> impl Iterator<Item = (u32, &T)> {
        self.items.iter().enumerate().filter_map(|(at, x)| Some((self.index.id(at), x.as_ref()?)))
    }

    /// 同 [`entries`](Self::entries)，搬出来
    fn into_entries(self) -> impl Iterator<Item = (u32, T)> {
        self.items.into_iter().enumerate().filter_map(move |(at, x)| Some((self.index.id(at), x?)))
    }
}

/// 一张表拆成一格一格的，借还时几个线程同时各取各的、各放各的
struct Cells<'s, T> {
    rows: Vec<(u32, &'s Index, &'s [Cell<Option<T>>])>,
}

// SAFETY: 行表与下标只读。格子不同步，靠几个线程碰的格子互不相同：借出时每个线程只碰自己那个 op 里面的东西，[`Lend::lend`] 查过
// 几个 op 互不包含；归还时每个线程只碰自己那张子图里有的 id，而 id 在同一家的图里不重复。
unsafe impl<T: Send + Sync> Sync for Cells<'_, T> {}
// SAFETY: 同上；它只借着格子，不拥有
unsafe impl<T: Send + Sync> Send for Cells<'_, T> {}

impl<'s, T> Cells<'s, T> {
    /// `k` 的格子；没有为 `None`
    fn cell(&self, k: impl Id) -> Option<&'s Cell<Option<T>>> {
        let r = self.rows.binary_search_by_key(&k.seg(), |r| r.0).ok()?;
        let (_, index, items) = self.rows[r];
        items.get(index.find(k.index())?)
    }

    /// 看一眼 `k` 的内容，它须在
    #[track_caller]
    fn peek<K: Id + fmt::Debug>(&self, k: K) -> &T {
        // SAFETY: 只在搬动之前用，这时谁也不写这个格子（见 `Sync` 的说明）
        self.cell(k).and_then(|c| unsafe { &*c.as_ptr() }.as_ref()).unwrap_or_else(|| gone(k))
    }

    /// 搬走 `k` 的内容，它须在
    #[track_caller]
    fn take<K: Id + fmt::Debug>(&self, k: K) -> T {
        self.cell(k).and_then(Cell::take).unwrap_or_else(|| gone(k))
    }
}

impl<K: Id + Ord + fmt::Debug + Send + Sync, T: Send + Sync> Slab<K, T> {
    fn cells(&mut self) -> Cells<'_, T> {
        Cells { rows: self.rows.iter_mut().map(|r| (r.seg, &r.index, Cell::from_mut(&mut r.items[..]).as_slice_of_cells())).collect() }
    }

    pub(crate) fn new() -> Self {
        Self { rows: Vec::new(), _k: PhantomData }
    }

    #[inline]
    fn find(&self, seg: u32) -> Result<usize, usize> {
        // 新建的 id 都在最后一段
        match self.rows.last() {
            Some(r) if r.seg == seg => Ok(self.rows.len() - 1),
            _ => self.rows.binary_search_by_key(&seg, |r| r.seg),
        }
    }

    #[inline]
    pub(crate) fn get(&self, k: K) -> Option<&T> {
        self.rows[self.find(k.seg()).ok()?].get(k.index())
    }

    #[inline]
    fn slot(&mut self, k: K) -> Option<&mut Option<T>> {
        let r = self.find(k.seg()).ok()?;
        self.rows[r].slot(k.index())
    }

    #[inline]
    #[track_caller]
    pub(crate) fn at(&self, k: K) -> &T {
        self.get(k).unwrap_or_else(|| gone(k))
    }

    #[inline]
    #[track_caller]
    pub(crate) fn at_mut(&mut self, k: K) -> &mut T {
        self.slot(k).and_then(Option::as_mut).unwrap_or_else(|| gone(k))
    }

    #[track_caller]
    pub(crate) fn take(&mut self, k: K) -> T {
        self.slot(k).and_then(Option::take).unwrap_or_else(|| gone(k))
    }

    /// 段 `seg` 的行，没有就建
    fn row(&mut self, seg: u32) -> &mut Row<T> {
        let r = self.find(seg).unwrap_or_else(|r| {
            self.rows.insert(r, Row { seg, index: Index::Dense(0), items: Vec::new() });
            r
        });
        &mut self.rows[r]
    }

    /// 放进 `k`，它现在须没有内容
    pub(crate) fn put(&mut self, k: K, v: T) {
        self.row(k.seg()).put(k.index(), v);
    }

    /// 接在段 `seg` 末尾，返回段内序号
    fn push(&mut self, seg: u32, v: T) -> u32 {
        let row = self.row(seg);
        let i = row.next();
        row.put(i, v);
        i
    }

    /// 给段 `seg` 预留到 `n` 项
    fn reserve(&mut self, seg: u32, n: usize) {
        let row = self.row(seg);
        if let Index::Dense(_) = row.index {
            row.items.reserve_exact(n.saturating_sub(row.items.len()));
        }
    }

    /// 每一项，按 id
    pub(crate) fn entries(&self) -> impl Iterator<Item = (u32, u32, &T)> {
        self.rows.iter().flat_map(|r| r.entries().map(move |(i, x)| (r.seg, i, x)))
    }

    /// 并入 `others` 的各项，与本表都有的由 `merge` 合成一项；`others` 之间不能有同一个 id。原位有槽的（借出时留着）按 `exec` 并行放回，
    /// 其余的再依次并入
    pub(crate) fn absorb(&mut self, exec: &impl Executor, mut others: Vec<Self>, merge: impl Fn(&mut T, T) + Sync) {
        let batch = others.len().div_ceil(exec.threads() * 4).max(1);
        let mut rest: Vec<Vec<Row<T>>> = others.chunks(batch).map(|_| Vec::new()).collect();
        let home = self.cells();
        exec.scope(|s| {
            for (others, rest) in others.chunks_mut(batch).zip(&mut rest) {
                let (home, merge) = (&home, &merge);
                s.execute(move || {
                    for row in others.iter_mut().flat_map(|o| o.rows.drain(..)) {
                        let Ok(r) = home.rows.binary_search_by_key(&row.seg, |r| r.0) else {
                            // 搬空了的行不要，否则段越积越多
                            let any = row.entries().next().is_some();
                            rest.extend(any.then_some(row));
                            continue;
                        };
                        let (seg, index, cells) = home.rows[r];
                        let mut left = Vec::new();
                        for (i, x) in row.into_entries() {
                            let Some(cell) = index.find(i).and_then(|at| cells.get(at)) else {
                                left.push((i, x));
                                continue;
                            };
                            cell.set(Some(match cell.take() {
                                Some(mut old) => {
                                    merge(&mut old, x);
                                    old
                                }
                                None => x,
                            }));
                        }
                        if !left.is_empty() {
                            let ids: Vec<u32> = left.iter().map(|x| x.0).collect();
                            let mut left = left.into_iter().map(|x| x.1);
                            rest.push(Row::collect(seg, ids.into_iter(), || left.next().expect("与 id 一样多")));
                        }
                    }
                }, None);
            }
        });
        for row in rest.into_iter().flatten() {
            match self.find(row.seg) {
                Err(r) => self.rows.insert(r, row),
                Ok(r) => row.into_entries().for_each(|(i, x)| self.rows[r].put(i, x)),
            }
        }
    }

    /// 由 `items` 建一张表，各项由 `take` 给出；每项只搬一次
    pub(crate) fn gather<S>(mut items: Vec<(K, S)>, mut take: impl FnMut(K, S) -> T) -> Self {
        if !items.is_sorted_by_key(|x| x.0) {
            items.sort_unstable_by_key(|x| x.0);
        }
        let keys: Vec<K> = items.iter().map(|x| x.0).collect();
        let mut items = items.into_iter();
        let mut next = || items.next().map(|(k, s)| take(k, s)).expect("与 id 一样多");
        let rows = keys.chunk_by(|a, b| a.seg() == b.seg()).map(|g| Row::collect(g[0].seg(), g.iter().map(|k| k.index()), &mut next)).collect();
        Self { rows, _k: PhantomData }
    }
}

/// [`Slab::absorb`] 时两边不该有同一个 id 的
fn clash<T>(_: &mut T, _: T) {
    panic!("两边有同一个 id")
}

#[cold]
#[track_caller]
pub(crate) fn gone<K: fmt::Debug, R>(k: K) -> R {
    panic!("没有 {k:?}：已删除，或属于别的 ControlFlowGraph")
}

/// 方言资源（`{-# dialect_resources: { builtin: { key: "0x.." } } #-}`）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    pub dialect: Sym,
    pub key: Sym,
    pub value: Box<str>,
}

/// 原图的各张表，拆成格子给各份 [`Loan`] 共用
struct Home<'s> {
    ops: Cells<'s, OpNode>,
    blocks: Cells<'s, BlockData>,
    regions: Cells<'s, RegionData>,
    values: Cells<'s, ValueData>,
}

/// [`Lend::lend`] 给出的一份：东西还在原处，[`take`](Self::take) 才搬
#[must_use = "不 take 就没有借出"]
pub struct Loan<'s> {
    op: OpId,
    child: ControlFlowGraph,
    home: Arc<Home<'s>>,
}

impl Loan<'_> {
    /// 要借出的 op
    #[inline]
    pub fn op(&self) -> OpId {
        self.op
    }

    /// 查能不能借出，能就搬成单独的一张图；不能时原图不变
    pub fn take(self) -> Result<ControlFlowGraph, LendError> {
        let Self { op, mut child, home } = self;
        let refuse = |why| Err(LendError::NotLendable { op, why });
        let node = home.ops.peek(op);
        let Some(d) = &node.op else { return refuse("已经借出去了") };
        if node.links.parent.is_none() {
            return refuse("它不在块里");
        }
        if !(d.operands().is_empty() && d.results().is_empty() && d.successors().is_empty()) {
            return refuse("它有 operand、结果或后继");
        }
        // 先只看不动：里面有哪些东西
        let (mut ops, mut blocks, mut regions, mut values) = (vec![(op, ())], Vec::new(), Vec::new(), Vec::new());
        let mut at = 0;
        while let Some(&(o, ())) = ops.get(at) {
            at += 1;
            let Some(d) = &home.ops.peek(o).op else { return refuse("里面有借出去的") };
            values.extend(d.results().iter().map(|&v| (v, ())));
            for &r in d.regions() {
                regions.push((r, ()));
                for &b in &home.regions.peek(r).blocks {
                    blocks.push((b, ()));
                    let b = home.blocks.peek(b);
                    values.extend(b.args.iter().map(|&v| (v, ())));
                    let mut next = b.first;
                    while let Some(o) = next {
                        ops.push((o, ()));
                        next = home.ops.peek(o).links.next;
                    }
                }
            }
        }
        // 用没用到外面的
        let (inner, targets): (IdSet<ValueId>, IdSet<BlockId>) = (values.iter().map(|x| x.0).collect(), blocks.iter().map(|x| x.0).collect());
        let mut data = ops.iter().filter_map(|x| home.ops.peek(x.0).op.as_ref());
        if data.clone().any(|d| d.operands().iter().any(|v| !inner.contains(v))) {
            return refuse("里面用了外面的值");
        }
        if data.any(|d| d.successors().iter().any(|b| !targets.contains(b))) {
            return refuse("里面跳到了外面的块");
        }
        child.ops = Slab::gather(ops, |k, ()| {
            let mut node = home.ops.take(k);
            if k != op {
                return node;
            }
            // 它自己在原处留个位置
            let out = node.lend();
            home.ops.cell(k).expect("刚取过").set(Some(node));
            out
        });
        let top = child.blocks.take(child.top);
        child.blocks = Slab::gather(blocks, |k, ()| home.blocks.take(k));
        child.blocks.put(child.top, top);
        child.regions = Slab::gather(regions, |k, ()| home.regions.take(k));
        child.table = Some(Box::new(Table(Slab::gather(values, |k, ()| home.values.take(k)))));
        child.settle(op);
        Ok(child)
    }
}

/// 克隆时旧的值、块、op 到新的对应
#[derive(Debug, Clone, Default)]
pub struct Mapping {
    values: IdMap<ValueId, ValueId>,
    blocks: IdMap<BlockId, BlockId>,
    ops: IdMap<OpId, OpId>,
}

impl Mapping {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn map_value(&mut self, from: ValueId, to: ValueId) {
        self.values.insert(from, to);
    }

    pub fn map_block(&mut self, from: BlockId, to: BlockId) {
        self.blocks.insert(from, to);
    }

    /// `v` 对应的值；没有就是它自己
    #[inline]
    pub fn value(&self, v: ValueId) -> ValueId {
        self.values.get(&v).copied().unwrap_or(v)
    }

    /// `b` 对应的块；没有就是它自己
    #[inline]
    pub fn block(&self, b: BlockId) -> BlockId {
        self.blocks.get(&b).copied().unwrap_or(b)
    }

    /// `o` 的副本
    #[inline]
    pub fn op(&self, o: OpId) -> Option<OpId> {
        self.ops.get(&o).copied()
    }
}

/// 控制流图：op、块、region 的存放与次序，以及块之间的边。IR 的内容都在这里；由它推出的使用处、支配关系经
/// [`StaticSingleAssignment`](crate::StaticSingleAssignment)、[`DominatorTree`](crate::DominatorTree) 查，它们借着它。
///
/// 顶层的 op 放在顶块 [`top`](Self::top) 里，它不属于任何 region。
#[derive(Clone)]
pub struct ControlFlowGraph {
    ops: Slab<OpId, OpNode>,
    blocks: Slab<BlockId, BlockData>,
    regions: Slab<RegionId, RegionData>,
    /// 本段已分配的值的个数
    values: u32,
    /// 新 id 分配在这一段
    seg: u32,
    /// 下一个空闲的段号，同一家（互相 fork 出来的）共用
    segs: Arc<AtomicU32>,
    top: BlockId,
    version: u64,
    /// 本图是借来的时：借的是哪个 op
    root: Option<OpId>,
    /// 来自建它的 [`Context`]，fork、借出的子图共享同一份
    ctx: Context,
    resources: Vec<Resource>,
    /// 占位值与它们的类型：有编号，还没有定义
    pub(crate) forwards: IdMap<ValueId, Ty>,
    /// 定义与使用表，由上面这些推出。[`StaticSingleAssignment`](crate::StaticSingleAssignment) 引用着图时一直有，改图时跟着改；
    /// 不经它而改 operand、结果、块参数的，清掉它
    pub(crate) table: Option<Box<Table>>,
    /// 各 region 的支配树，由 [`DominatorTree`](crate::DominatorTree) 建、记着控制流版本
    pub(crate) trees: Trees,
}

impl AsRef<ControlFlowGraph> for ControlFlowGraph {
    #[inline]
    fn as_ref(&self) -> &ControlFlowGraph {
        self
    }
}

impl fmt::Debug for ControlFlowGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ControlFlowGraph").field("seg", &self.seg).field("top", &self.top).field("version", &self.version).finish_non_exhaustive()
    }
}

impl ControlFlowGraph {
    /// 空的图：只有一个空的顶块
    pub fn new(ctx: &Context) -> Self {
        Self::in_family(Arc::new(AtomicU32::new(0)), ctx.clone())
    }

    fn in_family(segs: Arc<AtomicU32>, ctx: Context) -> Self {
        let seg = segs.fetch_add(1, Ordering::Relaxed);
        let mut blocks = Slab::new();
        let top = BlockId::at(seg, blocks.push(seg, BlockData::default()));
        Self {
            ops: Slab::new(),
            blocks,
            regions: Slab::new(),
            values: 0,
            seg,
            segs,
            top,
            version: 0,
            root: None,
            ctx,
            resources: Vec::new(),
            forwards: IdMap::default(),
            table: None,
            trees: Trees::default(),
        }
    }

    /// 建它的 [`Context`]
    #[inline]
    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// 放顶层 op 的块
    #[inline]
    pub fn top(&self) -> BlockId {
        self.top
    }

    /// 控制流版本：块表、块的末尾 op、后继可能变了就比之前大（宁多不漏）。支配关系一类只由这些决定的分析记下它，
    /// 版本相同就照用
    #[inline]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// 预留本段 `ops` 个 op 的容量（读入大段文本前按长度估计）
    pub fn reserve(&mut self, ops: usize) {
        self.ops.reserve(self.seg, ops);
    }

    /// 所有的 op，按 id；借出去的不算
    pub fn all_ops(&self) -> impl Iterator<Item = OpId> + '_ {
        self.ops.entries().filter(|x| x.2.op.is_some()).map(|(seg, i, _)| OpId::at(seg, i))
    }

    /// 所有的块（含顶块与还没放进 region 的），按 id
    pub fn all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.entries().map(|(seg, i, _)| BlockId::at(seg, i))
    }

    // ---- 资源 ----

    #[inline]
    pub fn resources(&self) -> &[Resource] {
        &self.resources
    }

    /// 方言 `dialect` 的资源 `key`
    pub fn resource(&self, dialect: Sym, key: Sym) -> Option<&Resource> {
        self.resources.iter().find(|r| (r.dialect, r.key) == (dialect, key))
    }

    /// 放进一项资源；同方言同名的顶替
    pub fn set_resource(&mut self, r: Resource) {
        match self.resources.iter_mut().find(|x| (x.dialect, x.key) == (r.dialect, r.key)) {
            Some(x) => *x = r,
            None => self.resources.push(r),
        }
    }

    // ---- 句柄 ----

    #[inline]
    pub fn op(&self, id: OpId) -> OpRef<&Self> {
        OpRef { ir: self, id }
    }

    #[inline]
    pub fn op_mut(&mut self, id: OpId) -> OpRef<&mut Self> {
        OpRef { ir: self, id }
    }

    #[inline]
    pub fn block(&self, id: BlockId) -> BlockRef<&Self> {
        BlockRef { ir: self, id }
    }

    #[inline]
    pub fn block_mut(&mut self, id: BlockId) -> BlockRef<&mut Self> {
        BlockRef { ir: self, id }
    }

    #[inline]
    pub fn region(&self, id: RegionId) -> RegionRef<&Self> {
        RegionRef { ir: self, id }
    }

    #[inline]
    pub fn region_mut(&mut self, id: RegionId) -> RegionRef<&mut Self> {
        RegionRef { ir: self, id }
    }

    // ---- 新建 ----

    /// 把 `op` 放进图里，还不在任何块中。按结果类型与 region 的个数分配新的 id，`op` 原来带的结果、region 的 id 不要，
    /// 所以 `cfg.create(cfg.op(o).data().clone())` 得到一份 region 为空的副本
    pub fn create(&mut self, mut op: Operation) -> OpId {
        self.table = None;
        let results = (0..op.result_types().len()).map(|_| self.new_value()).collect();
        *op.results_mut() = results;
        let regions = op.group_sizes(Part::Regions).iter().sum::<u32>();
        let regions: Ids<RegionId> = (0..regions).map(|_| self.create_region()).collect();
        // 没有 region 时不碰它，碰了就会分配
        if !(regions.is_empty() && op.regions().is_empty()) {
            op.regions_mut().clone_from(&regions);
        }
        let successors: Ids<BlockId> = op.successors().into();
        let id = OpId::at(self.seg, self.ops.push(self.seg, OpNode { op: Some(op), links: Links::default(), pos: u32::MAX }));
        for r in regions {
            self.regions.at_mut(r).parent = Some(id);
        }
        for (index, b) in (0u32..).zip(successors) {
            self.blocks.at_mut(b).preds.push(Use { op: id, index });
        }
        id
    }

    /// 分配一个值的编号
    #[inline]
    pub fn new_value(&mut self) -> ValueId {
        let v = ValueId::at(self.seg, self.values);
        self.values = self.values.checked_add(1).expect("一段里的 id 用完了");
        v
    }

    /// 新块，不在任何 region 中：读到后继而那个块还没读到时先建出来，之后用 [`BlockRef::move_to`] 放进去
    pub fn create_block(&mut self) -> BlockId {
        BlockId::at(self.seg, self.blocks.push(self.seg, BlockData::default()))
    }

    /// 新 region，不属于任何 op：先读 region 后建 op 时用，之后用 [`RegionRef::splice`] 把块搬走
    pub fn create_region(&mut self) -> RegionId {
        RegionId::at(self.seg, self.regions.push(self.seg, RegionData::default()))
    }

    // ---- 成批删除 ----

    /// 一起删掉 `ops` 和它们 region 里的一切；谁也不能在谁的 region 里
    ///
    /// # Panics
    ///
    /// 里面的块还是外面某个 op 的后继，或有 op 借出去了；这时什么都没删
    pub fn erase_ops(&mut self, ops: &[OpId]) {
        let all: Vec<OpId> = ops.iter().flat_map(|&o| self.op(o).preorder()).collect();
        self.assert_unreferenced(&all, &[]);
        self.erase_checked(ops, &all, &[]);
    }

    /// 一起删掉 `blocks` 和里面的一切；它们可以互为后继（走不到的环）
    ///
    /// # Panics
    ///
    /// 其中有顶块，或还是外面某个 op 的后继，或有 op 借出去了；这时什么都没删
    pub fn erase_blocks(&mut self, blocks: &[BlockId]) {
        let all: Vec<OpId> = blocks.iter().flat_map(|&b| self.block(b).ops()).flat_map(|o| self.op(o).preorder()).collect();
        self.assert_unreferenced(&all, blocks);
        self.erase_checked(&[], &all, blocks);
    }

    /// 查 `all`（每个 op 连同 region 里的 op 都已列出）与 `blocks` 能一起删：里面的块不是外面的后继
    pub(crate) fn assert_unreferenced(&self, all: &[OpId], blocks: &[BlockId]) {
        assert!(!blocks.contains(&self.top), "顶块不能删");
        let mut inner = all.iter().flat_map(|&o| self.op(o).regions()).flat_map(|&r| self.region(r).blocks()).chain(blocks).peekable();
        // 没有块的（多数）不必建集合
        if inner.peek().is_some() {
            let gone: IdSet<OpId> = all.iter().copied().collect();
            inner.for_each(|&b| assert!(self.block(b).preds().iter().all(|u| gone.contains(&u.op)), "要删的 {b:?} 还是别处的后继"));
        }
    }

    /// 删掉 [`assert_unreferenced`](Self::assert_unreferenced) 查过的；`roots` 是 `all` 里最外层、要从块里摘下的
    pub(crate) fn erase_checked(&mut self, roots: &[OpId], all: &[OpId], blocks: &[BlockId]) {
        self.table = None;
        // 块中间的普通 op 与控制流无关；末尾 op 由摘下时另外加版本
        let flows = |&o: &OpId| !self.op(o).successors().is_empty() || self.op(o).regions().iter().any(|&r| !self.region(r).blocks().is_empty());
        if !blocks.is_empty() || all.iter().any(flows) {
            self.version += 1;
        }
        for &o in roots {
            self.op_mut(o).detach();
        }
        for &op in all {
            for i in 0..self.op(op).successors().len() {
                let b = self.op(op).successors()[i];
                self.drop_pred(b, Use { op, index: i as u32 });
            }
        }
        for &o in all {
            for &r in self.ops.take(o).data().regions() {
                for b in self.regions.take(r).blocks {
                    self.blocks.take(b);
                }
            }
        }
        self.unlink_blocks(blocks);
        for &b in blocks {
            self.blocks.take(b);
        }
    }

    // ---- 借出与归还 ----

    /// `op` 自己就不能借出的原因，不看里面
    /// 刚搬进来的 `op` 放到顶块里，记下它是借来的
    fn settle(&mut self, op: OpId) {
        self.root = Some(op);
        let at = At::End(self.top);
        self.op_mut(op).insert(at);
    }

    // ---- 克隆 ----

    /// 复制 `op` 与 region 里的一切，副本不在任何块中。operand 与后继按 `map` 换，`map` 里没有的不变；复制出的值、块、op
    /// 的对应也记进 `map`
    pub fn clone_tree(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let old: Vec<OpId> = self.op(op).preorder().collect();
        for &o in &old {
            // 外层在前，所以走到这里时 `o` 所在的块已复制，它的后继也都已复制
            let mut data = self.op(o).data().clone();
            for i in 0..data.successors().len() {
                let b = &mut data.successors_mut()[i];
                *b = map.block(*b);
            }
            let new = self.create(data);
            map.ops.insert(o, new);
            for i in 0..self.op(o).results().len() {
                map.values.insert(self.op(o).results()[i], self.op(new).results()[i]);
            }
            for i in 0..self.op(o).regions().len() {
                let (from, to) = (self.op(o).regions()[i], self.op(new).regions()[i]);
                for b in self.region(from).blocks().to_vec() {
                    let copy = self.region_mut(to).add_block();
                    map.blocks.insert(b, copy);
                    for i in 0..self.block(b).args().len() {
                        let (v, ty, loc) = (self.block(b).args()[i], self.block(b).arg_type(i), self.block(b).arg_loc(i));
                        map.values.insert(v, self.block_mut(copy).add_arg(ty, loc));
                    }
                }
            }
            if o != op {
                let at = self.op(o).parent_block().map(|b| map.block(b)).expect("里面的 op 都在块里");
                self.op_mut(new).insert(At::End(at));
            }
        }
        // 块的次序里，定义可以排在使用之后：等值全有了再换 operand
        for o in &old {
            for v in self.ops.at_mut(map.ops[o]).data_mut().operands_mut() {
                *v = map.value(*v);
            }
        }
        map.ops[&op]
    }

    // ---- 内部 ----

    fn drop_pred(&mut self, b: BlockId, u: Use) {
        let preds = &mut self.blocks.at_mut(b).preds;
        let i = preds.iter().position(|x| *x == u).expect("后继与前驱表对不上");
        preds.remove(i);
    }

    /// 块 `b` 里让 `prev` 与 `next` 相邻；缺一边时改块的首或尾
    fn join(&mut self, b: BlockId, prev: Option<OpId>, next: Option<OpId>) {
        match prev {
            Some(p) => self.ops.at_mut(p).links.next = next,
            None => self.blocks.at_mut(b).first = next,
        }
        match next {
            Some(n) => self.ops.at_mut(n).links.prev = prev,
            None => {
                self.blocks.at_mut(b).last = prev;
                self.version += 1;
            }
        }
    }

    /// region `r` 的块表从 `from` 起变了：重写序号
    fn renumber(&mut self, r: RegionId, from: usize) {
        self.version += 1;
        for (i, &b) in self.regions.at(r).blocks.iter().enumerate().skip(from) {
            self.blocks.at_mut(b).pos = i;
        }
    }

    /// 把 `bs` 从各自的 region 里拿掉：每个 region 只扫一遍
    fn unlink_blocks(&mut self, bs: &[BlockId]) {
        let gone: IdSet<BlockId> = bs.iter().copied().collect();
        let mut from: IdMap<RegionId, usize> = IdMap::default();
        for &b in bs {
            let d = self.blocks.at_mut(b);
            if let Some(r) = d.parent.take() {
                from.entry(r).and_modify(|f| *f = d.pos.min(*f)).or_insert(d.pos);
            }
            d.pos = 0;
        }
        for (r, i) in from {
            self.regions.at_mut(r).blocks.retain(|b| !gone.contains(b));
            self.renumber(r, i);
        }
    }
}

impl ControlFlowGraph {
    /// 取走本图与各子图的表，合成并图以后的；都没有时为 `None`。有的有、有的没有时补上，免得一批接一批地并时反复重建
    fn join_tables(&mut self, exec: &impl Executor, children: &mut [Self]) -> Option<Box<Table>> {
        let mine = self.table.take();
        if mine.is_none() && children.iter().all(|c| c.table.is_none()) {
            return None;
        }
        let mut table = mine.unwrap_or_else(|| Box::new(Table::build(self)));
        // 各子图的表，另拿出其中没有定义的值：几个子图可以都在用
        type Parts = (Option<Box<Table>>, Vec<(ValueId, ValueData)>);
        let mut parts: Vec<Parts> = children.iter().map(|_| Parts::default()).collect();
        let batch = children.len().div_ceil(exec.threads() * 4).max(1);
        exec.scope(|s| {
            for (children, parts) in children.chunks_mut(batch).zip(parts.chunks_mut(batch)) {
                s.execute(move || {
                    for (c, part) in children.iter_mut().zip(parts) {
                        let mut t = c.table.take().unwrap_or_else(|| Box::new(Table::build(c)));
                        let undefined: Vec<ValueId> = t.0.entries().filter(|x| x.2.def.is_none()).map(|(seg, i, _)| ValueId::at(seg, i)).collect();
                        part.1 = undefined.into_iter().map(|v| (v, t.0.take(v))).collect();
                        part.0 = Some(t);
                    }
                }, None);
            }
        });
        let (tables, undefined): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
        // 两边都有的：一边定义，另一边在用
        table.0.absorb(exec, tables.into_iter().flatten().map(|t| t.0).collect(), |a, b| {
            a.def = a.def.or(b.def);
            a.uses.extend(b.uses);
            a.uses.sort_unstable();
        });
        undefined.into_iter().flatten().for_each(|(v, d)| d.uses.into_iter().for_each(|u| table.add_use(v, u)));
        Some(table)
    }
}

impl Fork for ControlFlowGraph {
    fn fork(&self) -> Self {
        Self::in_family(self.segs.clone(), self.ctx.clone())
    }

    fn absorb(&mut self, exec: &impl Executor, mut other: ControlFlowGraph, at: BlockId) {
        assert!(Arc::ptr_eq(&self.segs, &other.segs), "不是同一家的 ControlFlowGraph，id 可能相撞");
        let table = self.join_tables(exec, core::slice::from_mut(&mut other));
        self.ops.absorb(exec, vec![other.ops], clash);
        self.blocks.absorb(exec, vec![other.blocks], clash);
        self.regions.absorb(exec, vec![other.regions], clash);
        self.block_mut(other.top).splice(At::End(at));
        assert!(self.blocks.take(other.top).preds.is_empty(), "顶块不能当后继");
        other.resources.into_iter().for_each(|r| self.set_resource(r));
        self.forwards.extend(other.forwards);
        self.table = table;
        self.version += 1;
    }
}

impl Lend for ControlFlowGraph {
    fn lend(&mut self, ops: &[OpId]) -> Vec<Loan<'_>> {
        let roots: IdSet<OpId> = ops.iter().copied().collect();
        let apart = roots.len() == ops.len() && !ops.iter().any(|&o| self.op(o).ancestors().any(|a| roots.contains(&a)));
        assert!(apart, "要借的几个 op 有重叠");
        let children: Vec<ControlFlowGraph> = ops.iter().map(|_| self.fork()).collect();
        self.version += 1;
        if self.table.is_none() {
            self.table = Some(Box::new(Table::build(self)));
        }
        let values = self.table.as_mut().expect("刚放进去").0.cells();
        let home = Arc::new(Home { ops: self.ops.cells(), blocks: self.blocks.cells(), regions: self.regions.cells(), values });
        ops.iter().zip(children).map(|(&op, child)| Loan { op, child, home: home.clone() }).collect()
    }

    fn unlend(&mut self, exec: &impl Executor, mut children: Vec<ControlFlowGraph>) -> Result<(), LendError> {
        // 都能归还才动手：（借的是哪个 op, 现在顶层的 op）
        let mut roots = Vec::with_capacity(children.len());
        for child in &children {
            let top = child.block(child.top);
            let (now, one) = (top.first_op(), top.len() <= 1);
            let op = child.root.filter(|_| Arc::ptr_eq(&self.segs, &child.segs)).ok_or(LendError::NotLent)?;
            if !self.op(op).is_lent() || !one || (now != Some(op) && child.ops.get(op).is_some()) {
                return Err(LendError::NotLent);
            }
            roots.push((op, now));
        }
        if roots.iter().map(|r| r.0).collect::<IdSet<OpId>>().len() < roots.len() {
            return Err(LendError::NotLent);
        }
        // 本图没有表就不为归还去建，否则分批借还时每批都要走一遍全图
        let table = if self.table.is_some() { self.join_tables(exec, &mut children) } else { None };
        let (mut ops, mut blocks, mut regions) = (Vec::new(), Vec::new(), Vec::new());
        for (mut child, &(op, now)) in children.into_iter().zip(&roots) {
            if let Some(o) = now {
                child.op_mut(o).detach();
            }
            child.blocks.take(child.top);
            if now == Some(op) {
                // 位置一直留在这里，只放回内容
                self.ops.at_mut(op).op = child.ops.take(op).op;
            }
            ops.push(child.ops);
            blocks.push(child.blocks);
            regions.push(child.regions);
            child.resources.into_iter().for_each(|r| self.set_resource(r));
            self.forwards.extend(child.forwards);
        }
        self.ops.absorb(exec, ops, clash);
        self.blocks.absorb(exec, blocks, clash);
        self.regions.absorb(exec, regions, clash);
        for (op, now) in roots {
            if now != Some(op) {
                if let (Some(o), Some(_)) = (now, self.op(op).parent_block()) {
                    self.op_mut(o).insert(At::Before(op));
                }
                self.op_mut(op).detach();
                self.ops.take(op);
            }
        }
        self.table = table;
        self.version += 1;
        Ok(())
    }
}

// ---- op ----

/// op 的句柄：`S` 为 `&ControlFlowGraph`（或带着 `ControlFlowGraph` 的 IR）时只读，为 `&mut ControlFlowGraph` 时可改
#[derive(Debug, Clone, Copy)]
pub struct OpRef<S> {
    pub(crate) ir: S,
    pub(crate) id: OpId,
}

impl<'s, G: AsRef<ControlFlowGraph>> OpRef<&'s G> {
    #[inline]
    fn cfg(self) -> &'s ControlFlowGraph {
        self.ir.as_ref()
    }

    #[inline]
    #[track_caller]
    fn links(self) -> Links {
        self.cfg().ops.at(self.id).links
    }

    #[inline]
    pub fn id(self) -> OpId {
        self.id
    }

    /// 还在图里，且没有借出去
    #[inline]
    pub fn exists(self) -> bool {
        self.cfg().ops.get(self.id).is_some_and(|n| n.op.is_some())
    }

    /// 借出去了（[`Lend::lend`]）：位置还在，内容读不到
    #[inline]
    pub fn is_lent(self) -> bool {
        self.cfg().ops.get(self.id).is_some_and(|n| n.op.is_none())
    }

    /// 读入时在源文本里的起点（字节偏移）；不是读入的为 `None`
    #[inline]
    pub fn source_offset(self) -> Option<usize> {
        let pos = self.cfg().ops.at(self.id).pos;
        (pos != u32::MAX).then_some(pos as usize)
    }

    /// 无类型的 op
    #[inline]
    #[track_caller]
    pub fn data(self) -> &'s Operation {
        self.cfg().ops.at(self.id).data()
    }

    /// 完整 op 名（`arith.addi`）
    #[inline]
    pub fn name(self) -> &'s str {
        self.cfg().ctx.sym_str(self.data().name())
    }

    /// 所属方言
    #[inline]
    pub fn dialect(self) -> &'s str {
        self.data().dialect(&self.cfg().ctx)
    }

    /// 是 op `T`
    #[inline]
    pub fn is<T: Op>(self) -> bool {
        self.name().strip_prefix(T::DIALECT).and_then(|n| n.strip_prefix('.')) == Some(T::NAME)
    }

    /// 取出结构体；不是 `T` 为 `None`
    #[inline]
    pub fn get<T: Op>(self) -> Option<T> {
        T::from_op(self.data(), &self.cfg().ctx)
    }

    #[inline]
    pub fn operands(self) -> &'s [ValueId] {
        self.data().operands()
    }

    #[inline]
    pub fn results(self) -> &'s [ValueId] {
        self.data().results()
    }

    #[inline]
    pub fn successors(self) -> &'s [BlockId] {
        self.data().successors()
    }

    #[inline]
    pub fn regions(self) -> &'s [RegionId] {
        self.data().regions()
    }

    /// 所在的块；不在块里为 `None`
    #[inline]
    pub fn parent_block(self) -> Option<BlockId> {
        self.links().parent
    }

    /// 包着它的 op；顶层的为 `None`
    #[inline]
    pub fn parent_op(self) -> Option<OpId> {
        self.cfg().block(self.parent_block()?).parent_op()
    }

    /// 块里的下一个 op
    #[inline]
    pub fn next(self) -> Option<OpId> {
        self.links().next
    }

    /// 块里的上一个 op
    #[inline]
    pub fn prev(self) -> Option<OpId> {
        self.links().prev
    }

    /// 包着它的各层 op，由内到外
    pub fn ancestors(self) -> impl Iterator<Item = OpId> + 's {
        core::iter::successors(self.parent_op(), move |&o| self.cfg().op(o).parent_op())
    }

    /// 与 `b` 同块，且在它之前
    pub fn is_before(self, b: OpId) -> bool {
        core::iter::successors(self.next(), |&o| self.cfg().op(o).next()).any(|o| o == b)
    }

    /// 它与 region 里的 op，外层在前
    #[inline]
    pub fn preorder(self) -> Preorder<'s> {
        Preorder { cfg: self.cfg(), stack: vec![self.id], inside: 1 }
    }

    /// 它与 region 里的 op，内层在前
    pub fn postorder(self) -> Vec<OpId> {
        // 外层在前、里面的倒着走，整个翻过来就是后序
        let (mut out, mut work) = (Vec::new(), vec![self.id]);
        while let Some(o) = work.pop() {
            out.push(o);
            work.extend(self.cfg().op(o).inner_ops());
        }
        out.reverse();
        out
    }

    /// region 里直接一层的 op，按次序
    fn inner_ops(self) -> impl Iterator<Item = OpId> + 's {
        self.regions().iter().flat_map(move |&r| self.cfg().region(r).blocks()).flat_map(move |&b| self.cfg().block(b).ops())
    }
}

impl OpRef<&mut ControlFlowGraph> {
    /// 改 op 的内容（operand、属性、位置等）。后继与 region 不许在这里改，它们牵着别的表：后继用
    /// [`set_successor`](Self::set_successor) / [`set_successors`](Self::set_successors)；debug 构建会核对
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Operation, &Context) -> R) -> R {
        self.ir.table = None;
        let op = self.ir.ops.at_mut(self.id).data_mut();
        #[cfg(debug_assertions)]
        let before: (Ids<BlockId>, Ids<RegionId>) = (op.successors().into(), op.regions().into());
        let out = f(op, &self.ir.ctx);
        #[cfg(debug_assertions)]
        assert!(op.successors() == &before.0[..] && op.regions() == &before.1[..], "edit 不许改后继与 region");
        out
    }

    /// 放到 `at`
    ///
    /// # Panics
    ///
    /// 它已在块里，或 `at` 指的 op 不在块里
    pub fn insert(&mut self, at: At) {
        let (op, cfg) = (self.id, &mut *self.ir);
        assert!(cfg.op(op).parent_block().is_none(), "{op:?} 已在块里");
        let beside = |o: OpId| {
            let l = cfg.op(o).links();
            (l.parent.expect("插入位置的 op 不在块里"), l)
        };
        let (block, prev, next) = match at {
            At::Start(b) => (b, None, cfg.block(b).first_op()),
            At::End(b) => (b, cfg.block(b).last_op(), None),
            At::Before(o) => {
                let (b, l) = beside(o);
                (b, l.prev, Some(o))
            }
            At::After(o) => {
                let (b, l) = beside(o);
                (b, Some(o), l.next)
            }
        };
        debug_assert!(cfg.block(block).parent_op().is_none_or(|p| p != op && !cfg.op(p).ancestors().any(|a| a == op)), "{op:?} 放进了自己的 region");
        cfg.blocks.at_mut(block).len += 1;
        cfg.ops.at_mut(op).links.parent = Some(block);
        cfg.join(block, prev, Some(op));
        cfg.join(block, Some(op), next);
    }

    /// 从块里拿出来，op 还在，可以再放到别处；本就不在块里则什么都不做
    pub fn detach(&mut self) {
        let links = core::mem::take(&mut self.ir.ops.at_mut(self.id).links);
        if let Some(b) = links.parent {
            self.ir.blocks.at_mut(b).len -= 1;
            self.ir.join(b, links.prev, links.next);
        }
    }

    /// 挪到 `at`（不能以它自己为准）
    pub fn move_to(&mut self, at: At) {
        assert!(at != At::Before(self.id) && at != At::After(self.id), "不能挪到自己旁边");
        self.detach();
        self.insert(at);
    }

    /// 删掉它和 region 里的一切，见 [`ControlFlowGraph::erase_ops`]
    pub fn erase(&mut self) {
        self.ir.erase_ops(&[self.id]);
    }

    /// 第 `i` 个后继改成 `b`
    pub fn set_successor(&mut self, i: usize, b: BlockId) {
        let old = self.ir.op(self.id).successors()[i];
        if old == b {
            return;
        }
        let u = Use { op: self.id, index: i as u32 };
        self.ir.blocks.at_mut(b).preds.push(u);
        self.ir.drop_pred(old, u);
        self.ir.ops.at_mut(self.id).data_mut().successors_mut()[i] = b;
        self.ir.version += 1;
    }

    /// 后继整个换成 `bs`，各组的个数为 `groups`
    ///
    /// # Panics
    ///
    /// `groups` 加起来不是 `bs` 的个数
    pub fn set_successors(&mut self, bs: &[BlockId], groups: &[u32]) {
        assert_eq!(groups.iter().sum::<u32>() as usize, bs.len(), "后继的个数与分组对不上");
        let op = self.id;
        let old: Ids<BlockId> = self.ir.op(op).successors().into();
        if old[..] != *bs {
            for (index, &b) in (0u32..).zip(&old) {
                self.ir.drop_pred(b, Use { op, index });
            }
            for (index, &b) in (0u32..).zip(bs) {
                self.ir.blocks.at_mut(b).preds.push(Use { op, index });
            }
            *self.ir.ops.at_mut(op).data_mut().successors_mut() = bs.into();
            self.ir.version += 1;
        }
        self.ir.ops.at_mut(op).data_mut().set_group_sizes(Part::Successors, groups.iter().copied());
    }

    /// 记下在源文本里的起点；放不下的不记
    pub fn set_source_offset(&mut self, offset: usize) {
        self.ir.ops.at_mut(self.id).pos = u32::try_from(offset).unwrap_or(u32::MAX);
    }

    /// 从它这里把块拆开：它与后面的 op 归新块，新块紧跟在原块之后
    ///
    /// # Panics
    ///
    /// 它不在块里，或在顶块里
    pub fn split_block(&mut self) -> BlockId {
        let b = self.ir.op(self.id).parent_block().expect("op 不在块里");
        let r = self.ir.block(b).parent().expect("顶块不能拆");
        let index = self.ir.block(b).index() + 1;
        let new = self.ir.region_mut(r).insert_block(index);
        let mut at = Some(self.id);
        while let Some(o) = at {
            at = self.ir.op(o).next();
            self.ir.op_mut(o).move_to(At::End(new));
        }
        new
    }
}

/// op 与它 region 里的 op，外层在前（[`OpRef::preorder`]）
#[derive(Debug, Clone)]
pub struct Preorder<'s> {
    cfg: &'s ControlFlowGraph,
    stack: Vec<OpId>,
    /// 刚给出的 op 里面的 op 从栈的这里开始放
    inside: usize,
}

impl Preorder<'_> {
    /// 不进刚给出的 op 的 region；要在下一次 `next` 之前调
    #[inline]
    pub fn skip_regions(&mut self) {
        self.stack.truncate(self.inside);
    }
}

impl Iterator for Preorder<'_> {
    type Item = OpId;

    fn next(&mut self) -> Option<OpId> {
        let o = self.stack.pop()?;
        self.inside = self.stack.len();
        self.stack.extend(self.cfg.op(o).inner_ops());
        self.stack[self.inside..].reverse();
        Some(o)
    }
}

// ---- 块 ----

/// 块的句柄，同 [`OpRef`]
#[derive(Debug, Clone, Copy)]
pub struct BlockRef<S> {
    pub(crate) ir: S,
    pub(crate) id: BlockId,
}

impl<'s, G: AsRef<ControlFlowGraph>> BlockRef<&'s G> {
    #[inline]
    fn cfg(self) -> &'s ControlFlowGraph {
        self.ir.as_ref()
    }

    #[inline]
    #[track_caller]
    fn data(self) -> &'s BlockData {
        self.cfg().blocks.at(self.id)
    }

    #[inline]
    pub fn id(self) -> BlockId {
        self.id
    }

    /// 还在图里
    #[inline]
    pub fn exists(self) -> bool {
        self.cfg().blocks.get(self.id).is_some()
    }

    /// 所在的 region；顶块与还没放进去的块为 `None`
    #[inline]
    pub fn parent(self) -> Option<RegionId> {
        self.data().parent
    }

    /// 包着它的 op
    #[inline]
    pub fn parent_op(self) -> Option<OpId> {
        self.cfg().region(self.parent()?).parent()
    }

    /// 在 region 里是第几个块（不在 region 里为 0）
    #[inline]
    pub fn index(self) -> usize {
        self.data().pos
    }

    #[inline]
    pub fn args(self) -> &'s [ValueId] {
        &self.data().args
    }

    /// 第 `i` 个参数的类型
    #[inline]
    pub fn arg_type(self, i: usize) -> Ty {
        self.data().arg_info[i].0
    }

    /// 第 `i` 个参数的位置
    #[inline]
    pub fn arg_loc(self, i: usize) -> Option<Sym> {
        self.data().arg_info[i].1
    }

    #[inline]
    pub fn first_op(self) -> Option<OpId> {
        self.data().first
    }

    #[inline]
    pub fn last_op(self) -> Option<OpId> {
        self.data().last
    }

    /// 有几个 op
    #[inline]
    pub fn len(self) -> usize {
        self.data().len
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// 里面的 op，按次序
    pub fn ops(self) -> impl Iterator<Item = OpId> + 's {
        core::iter::successors(self.first_op(), move |&o| self.cfg().op(o).next())
    }

    /// 以它为后继的各处；同一个 op 可以出现多次
    #[inline]
    pub fn preds(self) -> &'s [Use] {
        &self.data().preds
    }

    /// 末尾 op 的后继，即控制流离开这个块去的地方；可以有重复
    #[inline]
    pub fn successors(self) -> &'s [BlockId] {
        self.last_op().map_or(&[], |o| self.cfg().op(o).successors())
    }
}

impl BlockRef<&mut ControlFlowGraph> {
    /// 末尾添一个参数
    pub fn add_arg(&mut self, ty: Ty, loc: Option<Sym>) -> ValueId {
        self.insert_arg(self.ir.block(self.id).args().len(), ty, loc)
    }

    /// 添一个参数，作第 `i` 个
    pub fn insert_arg(&mut self, i: usize, ty: Ty, loc: Option<Sym>) -> ValueId {
        self.ir.table = None;
        let v = self.ir.new_value();
        let d = self.ir.blocks.at_mut(self.id);
        d.args.insert(i, v);
        d.arg_info.insert(i, (ty, loc));
        v
    }

    /// 去掉第 `i` 个参数，返回它；这里不查还有没有人用
    pub fn remove_arg(&mut self, i: usize) -> ValueId {
        self.ir.table = None;
        let d = self.ir.blocks.at_mut(self.id);
        d.arg_info.remove(i);
        d.args.remove(i)
    }

    pub fn set_arg_type(&mut self, i: usize, ty: Ty) {
        self.ir.blocks.at_mut(self.id).arg_info[i].0 = ty;
    }

    pub fn set_arg_loc(&mut self, i: usize, loc: Option<Sym>) {
        self.ir.blocks.at_mut(self.id).arg_info[i].1 = loc;
    }

    /// 以它为后继的都改成 `new`
    pub fn replace_all_uses(&mut self, new: BlockId) {
        if new == self.id {
            return;
        }
        let preds = self.ir.block(self.id).preds().to_vec();
        self.ir.blocks.at_mut(new).preds.extend_from_slice(&preds);
        self.ir.blocks.at_mut(self.id).preds.clear();
        for u in preds {
            self.ir.ops.at_mut(u.op).data_mut().successors_mut()[u.index as usize] = new;
        }
        self.ir.version += 1;
    }

    /// 里面的 op 依次搬到 `at`（不能是本块里的位置），块留下、为空
    pub fn splice(&mut self, at: At) {
        let (mut at, mut next) = (at, self.ir.block(self.id).first_op());
        while let Some(o) = next {
            next = self.ir.op(o).next();
            self.ir.op_mut(o).move_to(at);
            at = At::After(o);
        }
    }

    /// 连同里面的 op 搬到 region `r`，作第 `index` 个（按搬走之后数，超出则放末尾）
    ///
    /// # Panics
    ///
    /// 它是顶块
    pub fn move_to(&mut self, r: RegionId, index: usize) {
        assert!(self.id != self.ir.top, "顶块不能放进 region");
        self.ir.unlink_blocks(&[self.id]);
        let blocks = &mut self.ir.regions.at_mut(r).blocks;
        let index = index.min(blocks.len());
        blocks.insert(index, self.id);
        self.ir.blocks.at_mut(self.id).parent = Some(r);
        self.ir.renumber(r, index);
    }

    /// 删掉它和里面的一切，见 [`ControlFlowGraph::erase_blocks`]
    pub fn erase(&mut self) {
        self.ir.erase_blocks(&[self.id]);
    }
}

// ---- region ----

/// region 的句柄，同 [`OpRef`]
#[derive(Debug, Clone, Copy)]
pub struct RegionRef<S> {
    pub(crate) ir: S,
    pub(crate) id: RegionId,
}

impl<'s, G: AsRef<ControlFlowGraph>> RegionRef<&'s G> {
    #[inline]
    fn cfg(self) -> &'s ControlFlowGraph {
        self.ir.as_ref()
    }

    #[inline]
    pub fn id(self) -> RegionId {
        self.id
    }

    /// 还在图里
    #[inline]
    pub fn exists(self) -> bool {
        self.cfg().regions.get(self.id).is_some()
    }

    /// 带着它的 op
    #[inline]
    #[track_caller]
    pub fn parent(self) -> Option<OpId> {
        self.cfg().regions.at(self.id).parent
    }

    /// 里面的块，按次序；第一个是入口
    #[inline]
    #[track_caller]
    pub fn blocks(self) -> &'s [BlockId] {
        &self.cfg().regions.at(self.id).blocks
    }
}

impl RegionRef<&mut ControlFlowGraph> {
    /// 末尾添一个新块
    pub fn add_block(&mut self) -> BlockId {
        self.insert_block(self.ir.region(self.id).blocks().len())
    }

    /// 添一个新块，作第 `index` 个
    pub fn insert_block(&mut self, index: usize) -> BlockId {
        let b = self.ir.create_block();
        self.ir.block_mut(b).move_to(self.id, index);
        b
    }

    /// 里面的块全部搬到另一个 region `to` 的第 `index` 个之前（超出则放末尾）
    pub fn splice(&mut self, to: RegionId, index: usize) {
        assert!(to != self.id, "不能搬到自己里面");
        let blocks = core::mem::take(&mut self.ir.regions.at_mut(self.id).blocks);
        for &b in &blocks {
            self.ir.blocks.at_mut(b).parent = Some(to);
        }
        let dest = &mut self.ir.regions.at_mut(to).blocks;
        let index = index.min(dest.len());
        dest.insert_many(index, blocks);
        self.ir.renumber(to, index);
    }

    /// 块按 `order` 重排
    ///
    /// # Panics
    ///
    /// `order` 不是现有各块的一个排列
    pub fn reorder(&mut self, order: &[BlockId]) {
        let blocks = &mut self.ir.regions.at_mut(self.id).blocks;
        let (old, new): (IdSet<BlockId>, IdSet<BlockId>) = (blocks.iter().copied().collect(), order.iter().copied().collect());
        assert!(order.len() == blocks.len() && old == new, "不是现有各块的排列");
        blocks.copy_from_slice(order);
        self.ir.renumber(self.id, 0);
    }

    /// 删掉不属于任何 op 的空 region（[`ControlFlowGraph::create_region`] 建的）
    ///
    /// # Panics
    ///
    /// 它属于某个 op，或还有块
    pub fn erase(&mut self) {
        let r = self.ir.region(self.id);
        assert!(r.parent().is_none() && r.blocks().is_empty(), "只能删不属于 op 的空 region");
        self.ir.regions.take(self.id);
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use super::*;

    /// 逐项核对各表互相一致
    fn check(cfg: &ControlFlowGraph) {
        let mut preds = 0;
        for o in cfg.all_ops() {
            for (i, &b) in cfg.op(o).successors().iter().enumerate() {
                assert!(cfg.block(b).preds().contains(&Use { op: o, index: i as u32 }), "{b:?} 的前驱表缺 {o:?}");
                preds += 1;
            }
            for &r in cfg.op(o).regions() {
                assert_eq!(cfg.region(r).parent(), Some(o));
            }
        }
        let blocks = || cfg.all_blocks();
        assert_eq!(blocks().map(|b| cfg.block(b).preds().len()).sum::<usize>(), preds, "前驱表有多余的项");
        for b in blocks() {
            let ops: Vec<OpId> = cfg.block(b).ops().collect();
            assert_eq!((cfg.block(b).len(), cfg.block(b).last_op()), (ops.len(), ops.last().copied()));
            for (i, &o) in ops.iter().enumerate() {
                assert_eq!((cfg.op(o).parent_block(), cfg.op(o).prev()), (Some(b), i.checked_sub(1).map(|p| ops[p])));
            }
            if let Some(r) = cfg.block(b).parent() {
                assert_eq!(cfg.region(r).blocks()[cfg.block(b).index()], b);
            }
        }
    }

    fn exec() -> functable::MultiThreadExecutor {
        functable::MultiThreadExecutor::default()
    }

    fn panics(cfg: &ControlFlowGraph, f: impl FnOnce(&mut ControlFlowGraph)) -> bool {
        let mut c = cfg.clone();
        catch_unwind(AssertUnwindSafe(|| f(&mut c))).is_err()
    }

    fn put(cfg: &mut ControlFlowGraph, op: Operation, b: BlockId) -> OpId {
        let o = cfg.create(op);
        cfg.op_mut(o).insert(At::End(b));
        o
    }

    /// 只借一个
    fn lend(cfg: &mut ControlFlowGraph, op: OpId) -> Result<ControlFlowGraph, LendError> {
        cfg.lend(&[op]).remove(0).take()
    }

    /// 顶层一个函数，里面是菱形：0 → 1、2 → 3；返回函数与四个块
    fn diamond() -> (ControlFlowGraph, OpId, [BlockId; 4]) {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let f = put(&mut cfg, Operation::default().with_region(), top);
        let r = cfg.op(f).regions()[0];
        let b = [(); 4].map(|()| cfg.region_mut(r).add_block());
        put(&mut cfg, Operation::default().with_successors([b[1], b[2]]), b[0]);
        put(&mut cfg, Operation::default().with_successor(b[3]), b[1]);
        put(&mut cfg, Operation::default().with_successor(b[3]), b[2]);
        put(&mut cfg, Operation::default(), b[3]);
        check(&cfg);
        (cfg, f, b)
    }

    /// 几个函数的 op 交错着建，id 你一个我一个，另有自成一截的：各拿各的，归还后与原来一样
    #[test]
    fn lend_interleaved() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let fs: Vec<OpId> = (0..6).map(|_| put(&mut cfg, Operation::default().with_region(), top)).collect();
        let bs: Vec<BlockId> = fs.iter().map(|&f| cfg.region_mut(cfg.op(f).regions()[0]).add_block()).collect();
        for i in 0..200 {
            put(&mut cfg, Operation::default(), bs[if i < 150 { i * 7 % 4 } else { 4 + i / 180 }]);
        }
        let body = |cfg: &ControlFlowGraph, b: BlockId| cfg.block(b).ops().collect::<Vec<_>>();
        let want: Vec<Vec<OpId>> = bs.iter().map(|&b| body(&cfg, b)).collect();
        for order in [vec![5, 3, 1, 4, 0, 2], vec![0, 2], vec![4, 5, 1]] {
            let ops: Vec<OpId> = order.iter().map(|&i| fs[i]).collect();
            let kids: Vec<_> = cfg.lend(&ops).into_iter().map(|l| l.take().unwrap()).collect();
            for (&i, kid) in order.iter().zip(&kids) {
                check(kid);
                assert!(cfg.op(fs[i]).is_lent() && body(kid, bs[i]) == want[i]);
            }
            cfg.unlend(&exec(), kids).unwrap();
            check(&cfg);
            assert!(bs.iter().zip(&want).all(|(&b, w)| body(&cfg, b) == *w));
        }
    }

    /// 借来的图里，别段的 id 零零散散：从中再借交错的几个
    #[test]
    fn lend_from_sparse() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let m = put(&mut cfg, Operation::default().with_region(), top);
        let mb = cfg.region_mut(cfg.op(m).regions()[0]).add_block();
        let fs: Vec<OpId> = (0..3).map(|_| put(&mut cfg, Operation::default().with_region(), mb)).collect();
        let bs: Vec<BlockId> = fs.iter().map(|&f| cfg.region_mut(cfg.op(f).regions()[0]).add_block()).collect();
        for i in 0..300 {
            // 里面的隔十几个才有一个：前两个函数交错，第三个自成一截
            put(&mut cfg, Operation::default(), if i % 13 == 0 { bs[if i < 200 { i % 2 } else { 2 }] } else { top });
        }
        let want: Vec<Vec<OpId>> = bs.iter().map(|&b| cfg.block(b).ops().collect()).collect();
        let mut kid = lend(&mut cfg, m).unwrap();
        assert!(matches!(kid.ops.rows[0].index, Index::Sparse(..)));
        let inner: Vec<_> = kid.lend(&fs).into_iter().map(|l| l.take().unwrap()).collect();
        for (k, (&b, want)) in inner.iter().zip(bs.iter().zip(&want)) {
            check(k);
            assert!(k.block(b).ops().eq(want.iter().copied()));
        }
        kid.unlend(&exec(), inner).unwrap();
        check(&kid);
        cfg.unlend(&exec(), vec![kid]).unwrap();
        check(&cfg);
        assert!(bs.iter().zip(&want).all(|(&b, w)| cfg.block(b).ops().eq(w.iter().copied())));
    }

    #[test]
    fn edges() {
        let (mut cfg, _, b) = diamond();
        assert_eq!(cfg.block(b[0]).successors(), &[b[1], b[2]]);
        assert_eq!(cfg.block(b[3]).preds().len(), 2);
        let t = cfg.block(b[0]).last_op().unwrap();
        cfg.op_mut(t).set_successor(1, b[3]);
        assert!(cfg.block(b[2]).preds().is_empty());
        check(&cfg);
        cfg.block_mut(b[3]).replace_all_uses(b[2]);
        assert_eq!((cfg.block(b[0]).successors(), cfg.block(b[1]).successors()), (&[b[1], b[2]][..], &[b[2]][..]));
        // 块 2 的后继原来是块 3，现在成了自环
        assert_eq!(cfg.block(b[2]).successors(), &[b[2]]);
        check(&cfg);
        #[cfg(debug_assertions)]
        assert!(panics(&cfg, |c| c.op_mut(t).edit(|o, _| o.successors_mut().clear())), "edit 不许改后继");
    }

    #[test]
    fn placing_ops() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let [a, b, c] = [(); 3].map(|()| cfg.create(Operation::default()));
        cfg.op_mut(b).insert(At::End(top));
        cfg.op_mut(a).insert(At::Before(b));
        cfg.op_mut(c).insert(At::After(b));
        check(&cfg);
        assert!(cfg.block(top).ops().eq([a, b, c]));
        assert!(cfg.op(a).is_before(c) && !cfg.op(c).is_before(a) && !cfg.op(a).is_before(a));
        cfg.op_mut(c).move_to(At::Start(top));
        cfg.op_mut(b).detach();
        check(&cfg);
        assert!(cfg.block(top).ops().eq([c, a]));
        assert_eq!(cfg.op(b).parent_block(), None);
        assert!(panics(&cfg, |g| g.op_mut(a).insert(At::End(top))), "已在块里");
        assert!(panics(&cfg, |g| g.op_mut(a).move_to(At::After(b))), "b 不在块里");
        assert!(panics(&cfg, |g| g.op_mut(a).move_to(At::After(a))));
    }

    #[test]
    fn create_allocates_ids() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let o = cfg.create(Operation::default().with_results([Ty::I32, Ty::I8]).with_region().with_regions(2));
        assert_eq!((cfg.op(o).data().results().len(), cfg.op(o).regions().len()), (2, 3));
        // 由已有的 op 复制：结果、region 都是新的
        let p = cfg.create(cfg.op(o).data().clone());
        assert!(cfg.op(p).data().results().iter().all(|v| !cfg.op(o).data().results().contains(v)));
        assert!(cfg.op(p).regions().iter().all(|r| !cfg.op(o).regions().contains(r)));
        check(&cfg);
        let b = cfg.create_block();
        let (x, y) = (cfg.block_mut(b).add_arg(Ty::I32, None), cfg.block_mut(b).insert_arg(0, Ty::I8, None));
        assert_eq!((cfg.block(b).args(), cfg.block(b).arg_type(0), cfg.block(b).arg_type(1)), (&[y, x][..], Ty::I8, Ty::I32));
        assert_eq!(cfg.block_mut(b).remove_arg(0), y);
        assert_eq!(cfg.block(b).args(), &[x]);
    }

    #[test]
    fn block_order() {
        let (mut cfg, f, b) = diamond();
        let r = cfg.op(f).regions()[0];
        let first = cfg.block(b[1]).first_op().unwrap();
        let lead = cfg.create(Operation::default());
        cfg.op_mut(lead).insert(At::Before(first));
        let n = cfg.op_mut(first).split_block();
        check(&cfg);
        assert_eq!(cfg.region(r).blocks(), &[b[0], b[1], n, b[2], b[3]]);
        assert!(cfg.block(b[1]).ops().eq([lead]) && cfg.block(n).successors() == [b[3]]);
        cfg.block_mut(b[3]).move_to(r, 1);
        check(&cfg);
        assert_eq!(cfg.region(r).blocks(), &[b[0], b[3], b[1], n, b[2]]);
        cfg.region_mut(r).reorder(&[b[0], b[1], b[2], b[3], n]);
        check(&cfg);
        assert!(panics(&cfg, |c| c.region_mut(r).reorder(&[b[0], b[0], b[1], b[2], b[3]])), "有重复，不是排列");
        let tmp = cfg.create_region();
        cfg.region_mut(r).splice(tmp, 0);
        check(&cfg);
        assert!(cfg.region(r).blocks().is_empty() && cfg.block(b[0]).parent_op().is_none());
        assert!(panics(&cfg, |c| c.region_mut(tmp).erase()), "还有块");
        cfg.region_mut(tmp).splice(r, 0);
        cfg.region_mut(tmp).erase();
        assert!(!cfg.region(tmp).exists());
        check(&cfg);
        let top = cfg.top();
        assert!(panics(&cfg, |c| c.block_mut(top).move_to(r, 0)));
    }

    #[test]
    fn erasing() {
        let (cfg, f, b) = diamond();
        assert!(panics(&cfg, |c| c.block_mut(b[3]).erase()), "还是块 1、2 的后继");
        assert!(panics(&cfg, |c| c.erase_blocks(&[c.top()])));
        let mut c = cfg.clone();
        c.erase_blocks(&[b[1], b[0]]);
        check(&c);
        assert_eq!((c.region(c.op(f).regions()[0]).blocks(), c.block(b[3]).preds().len()), (&[b[2], b[3]][..], 1));
        assert!(panics(&c, |c| c.erase_blocks(&[b[3]])), "还是块 2 的后继");
        // 整个函数：里面的块互为后继也删得掉
        let mut c = cfg.clone();
        c.op_mut(f).erase();
        check(&c);
        assert_eq!((c.all_ops().count(), c.op(f).exists(), c.block(b[0]).exists()), (0, false, false));
        assert!(panics(&c, |c| c.op_mut(f).detach()), "已删除");
    }

    #[test]
    fn walks() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let outer = put(&mut cfg, Operation::default().with_regions(2), top);
        let rs = cfg.op(outer).regions().to_vec();
        let (x, y) = (cfg.region_mut(rs[0]).add_block(), cfg.region_mut(rs[1]).add_block());
        let mid = put(&mut cfg, Operation::default().with_region(), x);
        let last = put(&mut cfg, Operation::default(), y);
        let r = cfg.op(mid).regions()[0];
        let z = cfg.region_mut(r).add_block();
        let leaf = put(&mut cfg, Operation::default(), z);
        assert!(cfg.op(outer).preorder().eq([outer, mid, leaf, last]));
        assert_eq!(cfg.op(outer).postorder(), [leaf, mid, last, outer]);
        assert!(cfg.op(leaf).ancestors().eq([mid, outer]));
        let mut walk = cfg.op(outer).preorder();
        assert_eq!((walk.next(), walk.next()), (Some(outer), Some(mid)));
        walk.skip_regions();
        assert!(walk.eq([last]));
        #[cfg(debug_assertions)]
        assert!(panics(&cfg, |c| c.op_mut(outer).move_to(At::End(z))), "放进了自己的 region");
    }

    /// 几个线程各建一份，合回后 id 不变、次序照合并的次序；不是一家的不许合
    #[test]
    fn fork_and_absorb() {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let mut parts: Vec<ControlFlowGraph> = (0..4).map(|_| cfg.fork()).collect();
        let made: Vec<OpId> = std::thread::scope(|s| {
            let hs: Vec<_> = parts.iter_mut().map(|c| s.spawn(|| put(c, Operation::default().with_result(Ty::I32), c.top()))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let top = cfg.top();
        for p in parts.into_iter().rev() {
            cfg.absorb(&exec(), p, top);
        }
        check(&cfg);
        assert!(cfg.block(top).ops().eq(made.iter().rev().copied()));
        let values: IdSet<ValueId> = made.iter().map(|&o| cfg.op(o).data().results()[0]).collect();
        assert_eq!(values.len(), 4);
        assert!(panics(&cfg, |c| c.absorb(&exec(), ControlFlowGraph::new(&Context::new()), top)));
    }

    /// 改控制流的都让版本变大，不改的（加在中间的 op、改内容）不变
    #[test]
    fn version_follows_control_flow() {
        let (mut cfg, f, b) = diamond();
        let r = cfg.op(f).regions()[0];
        let t = cfg.block(b[0]).last_op().unwrap();
        let v = cfg.version();
        let o = cfg.create(Operation::default());
        cfg.op_mut(o).insert(At::Before(t));
        cfg.op_mut(o).edit(|op, _| op.set_kind(Some(1)));
        cfg.op_mut(t).set_successor(0, b[1]);
        assert_eq!(cfg.version(), v);
        cfg.op_mut(o).erase();
        assert_eq!(cfg.version(), v, "删块中间的普通 op，控制流没变");
        let mut bumps = |what: &str, f: &dyn Fn(&mut ControlFlowGraph)| {
            let v = cfg.version();
            f(&mut cfg);
            assert!(cfg.version() > v, "{what}");
        };
        bumps("后继", &|c| c.op_mut(t).set_successor(0, b[3]));
        bumps("块的用处", &|c| c.block_mut(b[3]).replace_all_uses(b[1]));
        bumps("末尾 op", &|c| c.op_mut(t).detach());
        bumps("加块", &|c| {
            c.region_mut(r).add_block();
        });
        bumps("重排", &|c| {
            let mut order = c.region(r).blocks().to_vec();
            order.reverse();
            c.region_mut(r).reorder(&order);
        });
        bumps("删 op", &|c| c.op_mut(t).erase());
        let last = cfg.create(Operation::default());
        cfg.op_mut(last).insert(At::End(b[0]));
        let holder = cfg.create(Operation::default().with_region());
        cfg.op_mut(holder).insert(At::Start(b[0]));
        let inner = cfg.op(holder).regions()[0];
        cfg.region_mut(inner).add_block();
        let mut bumps = |what: &str, o: OpId| {
            let v = cfg.version();
            cfg.op_mut(o).erase();
            assert!(cfg.version() > v, "{what}");
        };
        bumps("删带块的 op", holder);
        bumps("删末尾的普通 op", last);
    }

    #[test]
    fn whole_successor_list() {
        let (mut cfg, _, b) = diamond();
        let v = cfg.version();
        let t = cfg.block(b[0]).last_op().unwrap();
        cfg.op_mut(t).set_successors(&[b[3], b[1], b[3]], &[1, 2]);
        check(&cfg);
        assert_eq!((cfg.op(t).successors(), cfg.op(t).data().successor_group(1)), (&[b[3], b[1], b[3]][..], &[b[1], b[3]][..]));
        assert!(cfg.block(b[2]).preds().is_empty() && cfg.version() > v);
        cfg.op_mut(t).set_successors(&[], &[0]);
        check(&cfg);
        assert!(panics(&cfg, |c| c.op_mut(t).set_successors(&[b[1]], &[2])), "个数与分组对不上");
    }

    /// 副本自成一体：里面的边、值都指自己的，外面的按 `map` 换；定义排在使用之后的也换到
    #[test]
    fn cloning() {
        let (mut cfg, f, b) = diamond();
        let outside = [cfg.new_value(), cfg.new_value()];
        let arg = cfg.block_mut(b[3]).add_arg(Ty::I32, None);
        // 块 1 用块 2 里才定义的值，还用外面的值与块参数
        let def = cfg.create(Operation::default().with_result(Ty::I32));
        cfg.op_mut(def).insert(At::Start(b[2]));
        let v = cfg.op(def).results()[0];
        let user = cfg.create(Operation::default().with_operands([v, outside[0], arg]));
        cfg.op_mut(user).insert(At::Start(b[1]));
        let mut map = Mapping::new();
        map.map_value(outside[0], outside[1]);
        let g = cfg.clone_tree(f, &mut map);
        check(&cfg);
        assert_eq!((cfg.op(g).parent_block(), map.op(f)), (None, Some(g)));
        let nb = b.map(|x| map.block(x));
        assert_eq!(cfg.region(cfg.op(g).regions()[0]).blocks(), &nb);
        assert_eq!(cfg.block(nb[0]).successors(), &[nb[1], nb[2]]);
        let copy = map.op(user).unwrap();
        assert_eq!(cfg.op(copy).operands(), &[map.value(v), outside[1], map.value(arg)]);
        assert!(map.value(v) != v && cfg.block(nb[3]).args() == [map.value(arg)]);
        // 原来的没动
        assert_eq!(cfg.op(user).operands(), &[v, outside[0], arg]);
    }

    /// 顶层 `n` 个函数，各有一个块、`k` 个 op；op 交错着建，所以各函数的 id 零散
    fn functions(n: usize, k: usize) -> (ControlFlowGraph, Vec<OpId>) {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let top = cfg.top();
        let fs: Vec<OpId> = (0..n).map(|_| put(&mut cfg, Operation::default().with_region(), top)).collect();
        let bs: Vec<BlockId> = fs.iter().map(|&f| cfg.region_mut(cfg.op(f).regions()[0]).add_block()).collect();
        for _ in 0..k {
            for &b in &bs {
                put(&mut cfg, Operation::default().with_result(Ty::I32), b);
            }
        }
        (cfg, fs)
    }

    /// 借出后原处读不到、位置还在；改过、换掉、删掉三种都归还得回来
    #[test]
    fn lend_and_return() {
        let (mut cfg, fs) = functions(200, 3);
        let top = cfg.top();
        let mut kids: Vec<ControlFlowGraph> = fs[..3].iter().map(|&f| lend(&mut cfg, f).unwrap()).collect();
        assert!(cfg.op(fs[1]).is_lent() && !cfg.op(fs[1]).exists());
        assert!(cfg.block(top).ops().eq(fs.iter().copied()), "位置还在");
        assert!(panics(&cfg, |c| c.op_mut(fs[1]).erase()), "借出的不能删");
        assert_eq!(lend(&mut cfg, fs[1]).unwrap_err(), LendError::NotLendable { op: fs[1], why: "已经借出去了" });
        // 0：里面添一个 op；1：换成另一个 op，region 搬过去；2：删掉
        let b = kids[0].region(kids[0].op(fs[0]).regions()[0]).blocks()[0];
        let added = put(&mut kids[0], Operation::default(), b);
        let k = &mut kids[1];
        let new = k.create(Operation::default().with_region());
        let (from, to) = (k.op(fs[1]).regions()[0], k.op(new).regions()[0]);
        k.region_mut(from).splice(to, 0);
        k.op_mut(fs[1]).erase();
        let at = At::End(k.top());
        k.op_mut(new).insert(at);
        kids[2].op_mut(fs[2]).erase();
        kids.iter().for_each(check);
        kids.reverse();
        cfg.unlend(&exec(), kids).unwrap();
        check(&cfg);
        assert!(cfg.block(top).ops().eq([fs[0], new].into_iter().chain(fs[3..].iter().copied())));
        assert_eq!((cfg.block(b).last_op(), cfg.block(b).len()), (Some(added), 4));
        assert_eq!(cfg.op(new).preorder().count(), 4);
        assert!(!cfg.op(fs[2]).exists());
    }

    #[test]
    fn lend_refusals() {
        let (mut cfg, fs) = functions(2, 1);
        let b = |c: &ControlFlowGraph, f: usize| c.region(c.op(fs[f]).regions()[0]).blocks()[0];
        // 借不出时原图不变
        let why = |c: &mut ControlFlowGraph, op: OpId| {
            let n = c.all_ops().count();
            let Err(LendError::NotLendable { op: o, why }) = lend(c, op) else { panic!("应当借不出") };
            assert_eq!((o, c.all_ops().count()), (op, n));
            check(c);
            why
        };
        let inner = cfg.block(b(&cfg, 0)).first_op().unwrap();
        assert_eq!(why(&mut cfg, inner), "它有 operand、结果或后继");
        let loose = cfg.create(Operation::default());
        assert_eq!(why(&mut cfg, loose), "它不在块里");
        let v = cfg.op(inner).results()[0];
        let at = b(&cfg, 1);
        let user = put(&mut cfg, Operation::default().with_operand(v), at);
        assert_eq!(why(&mut cfg, fs[1]), "里面用了外面的值");
        cfg.op_mut(user).erase();
        let to = b(&cfg, 0);
        let jump = put(&mut cfg, Operation::default().with_successor(to), at);
        assert_eq!(why(&mut cfg, fs[1]), "里面跳到了外面的块");
        cfg.op_mut(jump).erase();
        // 不是借出的、顶层多了一个的、别家的，都归还不了
        assert_eq!(cfg.unlend(&exec(), vec![cfg.fork()]), Err(LendError::NotLent));
        let mut kid = lend(&mut cfg, fs[1]).unwrap();
        let top = kid.top();
        put(&mut kid, Operation::default(), top);
        assert_eq!(cfg.clone().unlend(&exec(), vec![kid.clone()]), Err(LendError::NotLent));
        let (mut other, _) = functions(2, 1);
        assert_eq!(other.unlend(&exec(), vec![kid]), Err(LendError::NotLent));
        // 同一个归还两次
        let (mut twice, fs) = functions(2, 1);
        let kid = lend(&mut twice, fs[0]).unwrap();
        assert_eq!(twice.unlend(&exec(), vec![kid.clone(), kid]), Err(LendError::NotLent));
    }

    /// 一次借一批、各线程同时查同时搬：与逐个借出的结果相同；借不出的不碍着别的；重叠的不许
    #[test]
    fn lend_batch_matches_one_by_one() {
        let (cfg, fs) = functions(120, 4);
        let run = |many: bool| {
            let mut c = cfg.clone();
            // 各用各的段号
            c.segs = Arc::new(AtomicU32::new(1));
            let mut kids: Vec<ControlFlowGraph> = if many {
                let mut loans = c.lend(&fs);
                std::thread::scope(|s| {
                    let mut hs = Vec::new();
                    while !loans.is_empty() {
                        let part = loans.split_off(loans.len().saturating_sub(40));
                        hs.push(s.spawn(move || part.into_iter().map(|l| l.take().unwrap()).collect::<Vec<_>>()));
                    }
                    hs.into_iter().rev().flat_map(|h| h.join().unwrap()).collect()
                })
            } else {
                fs.iter().map(|&f| lend(&mut c, f).unwrap()).collect()
            };
            for (k, &f) in kids.iter_mut().zip(&fs) {
                check(k);
                let b = k.region(k.op(f).regions()[0]).blocks()[0];
                put(k, Operation::default().with_result(Ty::I8), b);
            }
            if many {
                c.unlend(&exec(), kids).unwrap();
            } else {
                kids.into_iter().for_each(|k| c.unlend(&exec(), vec![k]).unwrap());
            }
            check(&c);
            c.block(c.top()).ops().flat_map(|o| c.op(o).preorder().collect::<Vec<_>>()).collect::<Vec<_>>()
        };
        let (one, many) = (run(false), run(true));
        assert_eq!(one.len(), 120 * 6);
        assert_eq!(one, many);
        assert!(panics(&cfg, |c| drop(c.lend(&[fs[0], fs[0]]))), "同一个 op 要了两次");
        let mut c = cfg.clone();
        let inner = c.op(fs[1]).preorder().last().unwrap();
        let taken: Vec<_> = c.lend(&[fs[0], inner, fs[2]]).into_iter().map(|l| (l.op(), l.take())).collect();
        assert!(taken.iter().map(|x| (x.0, x.1.is_ok())).eq([(fs[0], true), (inner, false), (fs[2], true)]));
        // 没 take 的没借出
        drop(c.lend(&[fs[3]]));
        assert_eq!([0, 1, 2, 3].map(|i| c.op(fs[i]).is_lent()), [true, false, true, false]);
        let (cfg, f, b) = diamond();
        let inner = cfg.block(b[3]).last_op().unwrap();
        assert!(panics(&cfg, |c| drop(c.lend(&[f, inner]))), "一个在另一个里面");
    }

    /// 稀疏行：零散的下标逐个查得到，夹在中间的、两端之外的查不到；补进新下标、并回原表都对
    #[test]
    fn sparse_rows() {
        let ids: Vec<OpId> = (0..50).chain(100_000..100_040).chain([5_000_000]).map(|i| OpId::at(3, i)).collect();
        let mut s = Slab::gather(ids.iter().rev().map(|&k| (k, ())).collect(), |k, ()| k.index());
        assert!(matches!(s.rows[0].index, Index::Sparse(..)));
        assert!(ids.iter().all(|&k| s.get(k) == Some(&k.index())));
        assert!([50, 99_999, 100_040, 5_000_001, u32::MAX].iter().all(|&i| s.get(OpId::at(3, i)).is_none()));
        assert_eq!(s.take(ids[60]), ids[60].index());
        s.put(OpId::at(3, 777), 777);
        assert_eq!((s.get(ids[60]), s.get(OpId::at(3, 777)), s.get(ids[61])), (None, Some(&777), Some(&ids[61].index())));
        s.put(OpId::at(3, 9_000_000), 9);
        s.put(OpId::at(3, 9_000_001), 10);
        assert_eq!((s.get(OpId::at(3, 9_000_000)), s.get(OpId::at(3, 9_000_001)), s.get(OpId::at(3, 8_999_999))), (Some(&9), Some(&10), None));
        let mut home = Slab::gather(vec![(OpId::at(3, 40_000), ()), (OpId::at(3, 40_001), ())], |k, ()| k.index());
        assert!(matches!(home.rows[0].index, Index::Dense(40_000)));
        home.absorb(&exec(), vec![s], |_, _| unreachable!());
        assert_eq!((home.get(ids[0]), home.get(OpId::at(3, 40_001)), home.entries().count()), (Some(&0), Some(&40_001), 95));
    }
}
