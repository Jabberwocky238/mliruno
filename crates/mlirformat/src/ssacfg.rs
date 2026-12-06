//! [`SSACFG`]：唯一的 IR，读写皆基于它，带 use-def（借鉴旧 mliruno mlircontext 的 `SSA`）。
//!
//! 值记录定义处与全部使用；op 在 block 中有序，block 在 region 中，region 挂在 op 上。
//! op 以无类型的 [`Operation`] 存放；结构化 op 通过 `TryFrom<&Operation>` 取得。
//!
//! id 按段分配（[`Id`]）：每个 `SSACFG` 在自己的段里分配新 id，分开构建或修改的部分
//! （[`fork`](SSACFG::fork)、[`lend`](SSACFG::lend)）合回时（[`absorb`](SSACFG::absorb)、
//! [`unlend`](SSACFG::unlend)）id 不变：这是并行的基础。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;
use core::ops::Range;
use core::sync::atomic::{AtomicU32, Ordering};


use mlircontext::{BlockId, Id, Ids, NamedAttr, Op, OpId, Operation, Part, RegionId, Str, Type, ValueId};


// ---- storage by segment ----

#[derive(Debug, Clone)]
struct Row<T> {
    seg: u32,
    base: u32,
    items: Vec<Option<T>>,
}

/// A `T` for each id, rows by segment
#[derive(Debug, Clone)]
struct Slab<K, T> {
    /// Sorted by segment
    rows: Vec<Row<T>>,
    _k: PhantomData<K>,
}

impl<K, T> Default for Slab<K, T> {
    fn default() -> Self {
        Self { rows: Vec::new(), _k: PhantomData }
    }
}

impl<K: Id, T> Slab<K, T> {
    fn row(&self, seg: u32) -> Option<&Row<T>> {
        self.rows.binary_search_by_key(&seg, |r| r.seg).ok().map(|i| &self.rows[i])
    }

    fn row_mut(&mut self, seg: u32) -> &mut Row<T> {
        let i = match self.rows.binary_search_by_key(&seg, |r| r.seg) {
            Ok(i) => i,
            Err(i) => {
                self.rows.insert(i, Row { seg, base: 0, items: Vec::new() });
                i
            }
        };
        &mut self.rows[i]
    }

    #[inline]
    fn get(&self, k: K) -> Option<&T> {
        let r = self.row(k.seg())?;
        r.items.get(k.index().checked_sub(r.base)? as usize)?.as_ref()
    }

    #[inline]
    fn get_mut(&mut self, k: K) -> Option<&mut T> {
        let i = self.rows.binary_search_by_key(&k.seg(), |r| r.seg).ok()?;
        let r = &mut self.rows[i];
        r.items.get_mut(k.index().checked_sub(r.base)? as usize)?.as_mut()
    }

    /// The index the next item of `seg` takes
    fn next(&self, seg: u32) -> u32 {
        self.row(seg).map_or(0, |r| r.base + r.items.len() as u32)
    }

    fn put(&mut self, k: K, v: T) {
        let r = self.row_mut(k.seg());
        let i = k.index();
        if r.items.is_empty() {
            r.base = i;
        } else if i < r.base {
            let n = (r.base - i) as usize;
            r.items.splice(0..0, core::iter::repeat_with(|| None).take(n));
            r.base = i;
        }
        let at = (i - r.base) as usize;
        if r.items.len() <= at {
            r.items.resize_with(at + 1, || None);
        }
        r.items[at] = Some(v);
    }

    fn take(&mut self, k: K) -> Option<T> {
        let i = self.rows.binary_search_by_key(&k.seg(), |r| r.seg).ok()?;
        let r = &mut self.rows[i];
        r.items.get_mut(k.index().checked_sub(r.base)? as usize)?.take()
    }

    /// Every item, with the segment and index of its id
    fn entries(&self) -> impl Iterator<Item = ((u32, u32), &T)> {
        self.rows.iter().flat_map(|r| r.items.iter().enumerate().filter_map(move |(i, x)| Some(((r.seg, r.base + i as u32), x.as_ref()?))))
    }

    /// Takes every item of `other`, under the same ids
    fn absorb(&mut self, other: Slab<K, T>, id: impl Fn(u32, u32) -> K) {
        for r in other.rows {
            for (i, x) in r.items.into_iter().enumerate() {
                if let Some(x) = x {
                    self.put(id(r.seg, r.base + i as u32), x);
                }
            }
        }
    }
}

// ---- the IR's nodes ----

/// Where an op is: its block and its neighbours there
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Links {
    parent: Option<BlockId>,
    prev: Option<OpId>,
    next: Option<OpId>,
}

#[derive(Debug, Clone)]
struct OpNode<'a> {
    op: Operation<'a>,
    links: Links,
}

/// Where a value is defined: an op's result, a block's argument
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Def {
    Result(OpId, u32),
    Arg(BlockId, u32),
    /// Used before it is defined (a reader meeting `%x` before the op that makes it): a
    /// placeholder until [`SSACFG::define`] puts the real value in its place
    Forward,
}

/// A use of a value (operand `index` of `op`), or of a block (successor `index` of `op`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Use {
    pub op: OpId,
    pub index: u32,
}

#[derive(Debug, Clone)]
struct ValueData<'a> {
    ty: Type<'a>,
    def: Def,
    uses: Ids<Use>,
    loc: Option<Str<'a>>,
}

#[derive(Debug, Clone, Default)]
struct BlockData<'a> {
    args: Ids<ValueId>,
    first: Option<OpId>,
    last: Option<OpId>,
    len: u32,
    parent: Option<RegionId>,
    preds: Ids<Use>,
    _a: PhantomData<&'a ()>,
}

#[derive(Debug, Clone)]
struct RegionData {
    blocks: Ids<BlockId>,
    parent: Option<OpId>,
}

/// Where an op goes into a block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Start(BlockId),
    End(BlockId),
    Before(OpId),
    After(OpId),
}

/// What an op is made with besides its struct (MLIR's `OperationState`): a group of each of its
/// operands, result types, successors and regions (how many), its discardable attributes and its
/// location
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OperationState<'a> {
    pub operands: Vec<Vec<ValueId>>,
    pub results: Vec<Vec<Type<'a>>>,
    pub successors: Vec<Vec<BlockId>>,
    pub regions: Vec<u32>,
    /// properties（通用格式里的 `<{...}>`）
    pub props: Option<mlircontext::Attribute<'a>>,
    pub attrs: Vec<NamedAttr<'a>>,
    pub loc: Option<Str<'a>>,
}

impl<'a> OperationState<'a> {
    /// A group of one operand
    pub fn operand(mut self, v: ValueId) -> Self {
        self.operands.push(alloc::vec![v]);
        self
    }

    /// A group of operands (an optional or variadic one)
    pub fn operands(mut self, vs: impl IntoIterator<Item = ValueId>) -> Self {
        self.operands.push(vs.into_iter().collect());
        self
    }

    /// A group of one result
    pub fn result(mut self, t: Type<'a>) -> Self {
        self.results.push(alloc::vec![t]);
        self
    }

    pub fn results(mut self, ts: impl IntoIterator<Item = Type<'a>>) -> Self {
        self.results.push(ts.into_iter().collect());
        self
    }

    pub fn successor(mut self, b: BlockId) -> Self {
        self.successors.push(alloc::vec![b]);
        self
    }

    pub fn successors(mut self, bs: impl IntoIterator<Item = BlockId>) -> Self {
        self.successors.push(bs.into_iter().collect());
        self
    }

    /// A group of one region, empty
    pub fn region(mut self) -> Self {
        self.regions.push(1);
        self
    }

    /// A group of `n` regions, empty
    pub fn regions(mut self, n: u32) -> Self {
        self.regions.push(n);
        self
    }

    pub fn attr(mut self, a: NamedAttr<'a>) -> Self {
        self.attrs.push(a);
        self
    }

    pub fn loc(mut self, l: Str<'a>) -> Self {
        self.loc = Some(l);
        self
    }
}

/// Why an op cannot be made, or an op cannot be lent
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsaError {
    /// An op lent ([`SSACFG::lend`]) is in a block, has no operand, result or successor, and
    /// nothing in its regions uses a value from outside
    NotLendable { op: OpId, why: &'static str },
    /// The SSA given back to [`SSACFG::unlend`] holds no op lent from this one
    NotLent,
}

impl fmt::Display for SsaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SsaError::NotLendable { why, .. } => write!(f, "the op cannot be lent: {why}"),
            SsaError::NotLent => f.write_str("no op lent from this IR"),
        }
    }
}

/// A dialect resource (`{-# dialect_resources: { builtin: { key: "0x.." } } #-}`): the IR keeps
/// them, as MLIR's context does
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource<'a> {
    pub dialect: Str<'a>,
    pub key: Str<'a>,
    pub value: Str<'a>,
}

/// What a clone made of each value, block and op: [`SSACFG::clone_op`] maps the values it is given
/// here, and adds what it makes
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mapping {
    values: BTreeMap<ValueId, ValueId>,
    blocks: BTreeMap<BlockId, BlockId>,
    ops: BTreeMap<OpId, OpId>,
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

    /// What `v` maps to, `v` itself where nothing
    pub fn value(&self, v: ValueId) -> ValueId {
        self.values.get(&v).copied().unwrap_or(v)
    }

    pub fn block(&self, b: BlockId) -> BlockId {
        self.blocks.get(&b).copied().unwrap_or(b)
    }

    pub fn op(&self, o: OpId) -> Option<OpId> {
        self.ops.get(&o).copied()
    }
}

/// The IR: ops of the op set `O` in blocks and regions, with use-def. See the [module](self).
#[derive(Clone)]
pub struct SSACFG<'a> {
    ops: Slab<OpId, OpNode<'a>>,
    values: Slab<ValueId, ValueData<'a>>,
    blocks: Slab<BlockId, BlockData<'a>>,
    regions: Slab<RegionId, RegionData>,
    /// The segment its new ids go in
    seg: u32,
    /// The next segment free, shared by every SSA forked from the same one
    segs: Arc<AtomicU32>,
    /// The block of the ops at the top: in no region
    top: BlockId,
    /// The ops lent out ([`lend`](Self::lend)), and where they were
    lent: Vec<(OpId, Links)>,
    resources: Vec<Resource<'a>>,
    /// 文本里定义的别名（`#map = ...`、`!t = ...`），按出现顺序：名字（带 `#` / `!`）与原文
    aliases: Vec<(Str<'a>, Str<'a>)>,
}

impl fmt::Debug for SSACFG<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSA").field("seg", &self.seg).field("top", &self.top).finish_non_exhaustive()
    }
}

impl Default for SSACFG<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SSACFG<'a> {
    /// An empty IR: a top block with no op
    pub fn new() -> Self {
        Self::in_segment(Arc::new(AtomicU32::new(0)))
    }

    fn in_segment(segs: Arc<AtomicU32>) -> Self {
        let seg = segs.fetch_add(1, Ordering::Relaxed);
        let mut s = SSACFG { ops: Slab::default(), values: Slab::default(), blocks: Slab::default(), regions: Slab::default(), seg, segs, top: BlockId::at(seg, 0), lent: Vec::new(), resources: Vec::new(), aliases: Vec::new() };
        s.top = s.new_block(None);
        s
    }

    /// The block of the ops at the top
    #[inline]
    pub fn top(&self) -> BlockId {
        self.top
    }

    /// An empty IR whose ids are apart from this one's: what it builds comes back by
    /// [`absorb`](Self::absorb)
    pub fn fork(&self) -> Self {
        Self::in_segment(self.segs.clone())
    }

    // ---- ops: making, placing, erasing ----

    /// 用 `new` 的各分组建一个名为 `name` 的 op（不在任何 block 中），其 region 均为空
    pub fn create(&mut self, name: impl Into<Str<'a>>, new: OperationState<'a>) -> OpId {
        let id = OpId::at(self.seg, self.ops.next(self.seg));
        let mut op = Operation::new(name);
        op.group_sizes_mut(Part::Operands).extend(new.operands.iter().map(|g| g.len() as u32));
        op.group_sizes_mut(Part::Results).extend(new.results.iter().map(|g| g.len() as u32));
        op.group_sizes_mut(Part::Successors).extend(new.successors.iter().map(|g| g.len() as u32));
        op.group_sizes_mut(Part::Regions).extend(new.regions.iter().copied());
        let results: Ids<ValueId> = new.results.into_iter().flatten().enumerate().map(|(i, ty)| self.new_value(ty, Def::Result(id, i as u32), None)).collect();
        let operands: Ids<ValueId> = new.operands.into_iter().flatten().collect();
        for (i, v) in operands.iter().enumerate() {
            self.value_mut(*v).uses.push(Use { op: id, index: i as u32 });
        }
        let successors: Ids<BlockId> = new.successors.into_iter().flatten().collect();
        for (i, b) in successors.iter().enumerate() {
            self.block_mut(*b).preds.push(Use { op: id, index: i as u32 });
        }
        let regions: Ids<RegionId> = (0..new.regions.iter().sum::<u32>())
            .map(|_| {
                let r = RegionId::at(self.seg, self.regions.next(self.seg));
                self.regions.put(r, RegionData { blocks: Ids::new(), parent: Some(id) });
                r
            })
            .collect();
        *op.operands_mut() = operands;
        *op.results_mut() = results;
        *op.successors_mut() = successors;
        *op.regions_mut() = regions;
        *op.props_mut() = new.props;
        *op.attrs_mut() = new.attrs;
        op.set_loc(new.loc);
        self.ops.put(id, OpNode { op, links: Links::default() });
        id
    }

    fn new_value(&mut self, ty: Type<'a>, def: Def, loc: Option<Str<'a>>) -> ValueId {
        let v = ValueId::at(self.seg, self.values.next(self.seg));
        self.values.put(v, ValueData { ty, def, uses: Ids::new(), loc });
        v
    }

    fn new_block(&mut self, parent: Option<RegionId>) -> BlockId {
        let b = BlockId::at(self.seg, self.blocks.next(self.seg));
        self.blocks.put(b, BlockData { parent, ..BlockData::default() });
        b
    }

    /// Puts `op`, in no block, at `at`
    ///
    /// # Panics
    ///
    /// If `op` is in a block
    pub fn insert(&mut self, op: OpId, at: At) {
        assert!(self.node(op).links.parent.is_none(), "the op is in a block already");
        let (block, prev, next) = match at {
            At::Start(b) => (b, None, self.block(b).first),
            At::End(b) => (b, self.block(b).last, None),
            At::Before(o) => {
                let l = self.links(o);
                (l.parent.expect("the op is in no block"), l.prev, Some(o))
            }
            At::After(o) => {
                let l = self.links(o);
                (l.parent.expect("the op is in no block"), Some(o), l.next)
            }
        };
        self.node_mut(op).links = Links { parent: Some(block), prev, next };
        match prev {
            Some(p) => self.set_links(p, |l| l.next = Some(op)),
            None => self.block_mut(block).first = Some(op),
        }
        match next {
            Some(n) => self.set_links(n, |l| l.prev = Some(op)),
            None => self.block_mut(block).last = Some(op),
        }
        self.block_mut(block).len += 1;
    }

    /// Takes `op` out of its block; it stays, to be put elsewhere or erased
    pub fn detach(&mut self, op: OpId) {
        let l = self.links(op);
        let Some(block) = l.parent else { return };
        match l.prev {
            Some(p) => self.set_links(p, |x| x.next = l.next),
            None => self.block_mut(block).first = l.next,
        }
        match l.next {
            Some(n) => self.set_links(n, |x| x.prev = l.prev),
            None => self.block_mut(block).last = l.prev,
        }
        self.block_mut(block).len -= 1;
        self.set_links(op, |x| *x = Links::default());
    }

    /// Moves `op` to `at`
    pub fn move_op(&mut self, op: OpId, at: At) {
        self.detach(op);
        self.insert(op, at);
    }

    /// Erases `op` and everything in its regions
    ///
    /// # Panics
    ///
    /// If a value it defines (its results, its blocks' arguments, those of the ops inside) is
    /// still used outside it, or a block of it is still a successor of an op outside it
    pub fn erase(&mut self, op: OpId) {
        self.detach(op);
        let ops = self.preorder(op).collect::<Vec<_>>();
        self.drop_uses(&ops);
        for &o in &ops {
            let n = self.ops.take(o).expect("an erased op");
            for v in n.op.results().iter().copied() {
                let d = self.values.take(v).expect("an erased value");
                assert!(d.uses.is_empty(), "erasing an op whose result {v:?} is still used");
            }
            for r in n.op.regions().iter().copied() {
                let rd = self.regions.take(r).expect("an erased region");
                for b in rd.blocks {
                    let bd = self.blocks.take(b).expect("an erased block");
                    assert!(bd.preds.is_empty(), "erasing a block still a successor");
                    for v in bd.args {
                        let d = self.values.take(v).expect("an erased value");
                        assert!(d.uses.is_empty(), "erasing a block argument {v:?} still used");
                    }
                }
            }
        }
    }

    /// Takes away the uses `ops` make (their operands, their successors)
    fn drop_uses(&mut self, ops: &[OpId]) {
        for &o in ops {
            let (operands, successors) = {
                let n = self.node(o);
                (n.op.operands().to_vec(), n.op.successors().to_vec())
            };
            for (i, v) in operands.into_iter().enumerate() {
                self.unuse(v, Use { op: o, index: i as u32 });
            }
            for (i, b) in successors.into_iter().enumerate() {
                let u = Use { op: o, index: i as u32 };
                let p = &mut self.block_mut(b).preds;
                if let Some(at) = p.iter().position(|x| *x == u) {
                    p.remove(at);
                }
            }
        }
    }

    fn unuse(&mut self, v: ValueId, u: Use) {
        let uses = &mut self.value_mut(v).uses;
        if let Some(at) = uses.iter().position(|x| *x == u) {
            uses.remove(at);
        }
    }

    // ---- ops: reading ----

    #[inline]
    fn node(&self, op: OpId) -> &OpNode<'a> {
        match self.ops.get(op) {
            Some(n) => n,
            None => panic!("no op {op:?} (erased, or lent)"),
        }
    }

    #[inline]
    fn node_mut(&mut self, op: OpId) -> &mut OpNode<'a> {
        match self.ops.get_mut(op) {
            Some(n) => n,
            None => panic!("no op {op:?} (erased, or lent)"),
        }
    }

    fn links(&self, op: OpId) -> Links {
        match self.ops.get(op) {
            Some(n) => n.links,
            None => self.lent.iter().find(|(o, _)| *o == op).map(|(_, l)| *l).unwrap_or_else(|| panic!("no op {op:?}")),
        }
    }

    fn set_links(&mut self, op: OpId, f: impl FnOnce(&mut Links)) {
        match self.ops.get_mut(op) {
            Some(n) => f(&mut n.links),
            None => f(self.lent.iter_mut().find(|(o, _)| *o == op).map(|(_, l)| l).unwrap_or_else(|| panic!("no op {op:?}"))),
        }
    }

    /// Whether `op` is here (not erased, not lent)
    #[inline]
    pub fn contains(&self, op: OpId) -> bool {
        self.ops.get(op).is_some()
    }

    /// `op` 的原始状态
    #[inline]
    pub fn op(&self, op: OpId) -> &Operation<'a> {
        &self.node(op).op
    }

    /// `op` 转成结构化 op `T`；不是 `T` 则为 `None`
    #[inline]
    pub fn get<T: Op<'a>>(&self, op: OpId) -> Option<T> {
        T::try_from(&self.node(op).op).ok()
    }

    /// `op` 是否为 `T`（按完整 op 名 `T::DIALECT.T::NAME` 比对）
    pub fn is<T: Op<'a>>(&self, op: OpId) -> bool {
        self.name(op).strip_prefix(T::DIALECT).and_then(|r| r.strip_prefix('.')) == Some(T::NAME)
    }

    /// 完整 op 名
    #[inline]
    pub fn name(&self, op: OpId) -> &str {
        self.node(op).op.name()
    }

    #[inline]
    pub fn operands(&self, op: OpId) -> &[ValueId] {
        self.node(op).op.operands()
    }

    #[inline]
    pub fn operand(&self, op: OpId, i: usize) -> ValueId {
        self.node(op).op.operands()[i]
    }

    #[inline]
    pub fn results(&self, op: OpId) -> &[ValueId] {
        self.node(op).op.results()
    }

    #[inline]
    pub fn result(&self, op: OpId, i: usize) -> ValueId {
        self.node(op).op.results()[i]
    }

    #[inline]
    pub fn successors(&self, op: OpId) -> &[BlockId] {
        self.node(op).op.successors()
    }

    #[inline]
    pub fn regions(&self, op: OpId) -> &[RegionId] {
        self.node(op).op.regions()
    }

    #[inline]
    pub fn region(&self, op: OpId, i: usize) -> RegionId {
        self.node(op).op.regions()[i]
    }

    /// `op` 的 `part` 第 `g` 组在该类平铺列表中的位置
    #[inline]
    pub fn group_range(&self, op: OpId, part: Part, g: usize) -> Range<usize> {
        self.node(op).op.group_range(part, g)
    }

    /// `op` 的 `part` 各分组的大小
    #[inline]
    pub fn group_sizes(&self, op: OpId, part: Part) -> &[u32] {
        self.node(op).op.group_sizes(part)
    }

    /// Operand group `g` of `op`
    #[inline]
    pub fn operand_group(&self, op: OpId, g: usize) -> &[ValueId] {
        &self.node(op).op.operands()[self.group_range(op, Part::Operands, g)]
    }

    #[inline]
    pub fn result_group(&self, op: OpId, g: usize) -> &[ValueId] {
        &self.node(op).op.results()[self.group_range(op, Part::Results, g)]
    }

    #[inline]
    pub fn successor_group(&self, op: OpId, g: usize) -> &[BlockId] {
        &self.node(op).op.successors()[self.group_range(op, Part::Successors, g)]
    }

    #[inline]
    pub fn region_group(&self, op: OpId, g: usize) -> &[RegionId] {
        &self.node(op).op.regions()[self.group_range(op, Part::Regions, g)]
    }

    /// The discardable attributes of `op`
    #[inline]
    pub fn attrs(&self, op: OpId) -> &[NamedAttr<'a>] {
        self.node(op).op.attrs()
    }

    #[inline]
    pub fn attrs_mut(&mut self, op: OpId) -> &mut Vec<NamedAttr<'a>> {
        self.node_mut(op).op.attrs_mut()
    }

    #[inline]
    pub fn loc(&self, op: OpId) -> Option<&Str<'a>> {
        self.node(op).op.loc()
    }

    #[inline]
    pub fn set_loc(&mut self, op: OpId, loc: Option<Str<'a>>) {
        self.node_mut(op).op.set_loc(loc);
    }

    /// The block `op` is in
    #[inline]
    pub fn parent_block(&self, op: OpId) -> Option<BlockId> {
        self.links(op).parent
    }

    /// The op whose region `op` is in
    pub fn parent_op(&self, op: OpId) -> Option<OpId> {
        self.block_parent_op(self.parent_block(op)?)
    }

    /// The op whose region block `b` is in
    pub fn block_parent_op(&self, b: BlockId) -> Option<OpId> {
        self.region_parent(self.block_parent(b)?)
    }

    #[inline]
    pub fn next_op(&self, op: OpId) -> Option<OpId> {
        self.links(op).next
    }

    #[inline]
    pub fn prev_op(&self, op: OpId) -> Option<OpId> {
        self.links(op).prev
    }

    /// The ops `op` is inside, nearest first
    pub fn ancestors(&self, op: OpId) -> impl Iterator<Item = OpId> + '_ {
        core::iter::successors(self.parent_op(op), move |o| self.parent_op(*o))
    }

    /// Whether `a` comes before `b`, both in the same block
    pub fn is_before(&self, a: OpId, b: OpId) -> bool {
        let mut at = self.next_op(a);
        while let Some(o) = at {
            if o == b {
                return true;
            }
            at = self.next_op(o);
        }
        false
    }

    /// `op` and every op in its regions, each before those inside it
    pub fn preorder(&self, op: OpId) -> Preorder<'_, 'a> {
        Preorder { ssa: self, stack: alloc::vec![op] }
    }

    /// `op` and every op in its regions, each after those inside it
    pub fn postorder(&self, op: OpId) -> Vec<OpId> {
        let mut out = Vec::new();
        self.post(op, &mut out);
        out
    }

    fn post(&self, op: OpId, out: &mut Vec<OpId>) {
        for &r in self.regions(op) {
            for &b in self.blocks(r) {
                for o in self.block_ops(b) {
                    self.post(o, out);
                }
            }
        }
        out.push(op);
    }

    // ---- values ----

    #[inline]
    fn value_data(&self, v: ValueId) -> &ValueData<'a> {
        match self.values.get(v) {
            Some(d) => d,
            None => panic!("no value {v:?}"),
        }
    }

    #[inline]
    fn value_mut(&mut self, v: ValueId) -> &mut ValueData<'a> {
        match self.values.get_mut(v) {
            Some(d) => d,
            None => panic!("no value {v:?}"),
        }
    }

    #[inline]
    pub fn has_value(&self, v: ValueId) -> bool {
        self.values.get(v).is_some()
    }

    #[inline]
    pub fn value_type(&self, v: ValueId) -> &Type<'a> {
        &self.value_data(v).ty
    }

    #[inline]
    pub fn set_value_type(&mut self, v: ValueId, ty: Type<'a>) {
        self.value_mut(v).ty = ty;
    }

    #[inline]
    pub fn value_loc(&self, v: ValueId) -> Option<&Str<'a>> {
        self.value_data(v).loc.as_ref()
    }

    #[inline]
    pub fn set_value_loc(&mut self, v: ValueId, loc: Option<Str<'a>>) {
        self.value_mut(v).loc = loc;
    }

    #[inline]
    pub fn def(&self, v: ValueId) -> Def {
        self.value_data(v).def
    }

    /// The op whose result `v` is
    #[inline]
    pub fn defining_op(&self, v: ValueId) -> Option<OpId> {
        match self.def(v) {
            Def::Result(o, _) => Some(o),
            Def::Arg(..) | Def::Forward => None,
        }
    }

    /// A placeholder value of type `ty`, to use before its definition is read
    pub fn forward(&mut self, ty: Type<'a>) -> ValueId {
        self.new_value(ty, Def::Forward, None)
    }

    /// Puts `value` in the place of placeholder `forward` ([`forward`](Self::forward)): each of its
    /// uses becomes a use of `value`, and the placeholder goes
    ///
    /// # Panics
    ///
    /// If `forward` is not a placeholder
    pub fn define(&mut self, forward: ValueId, value: ValueId) {
        assert_eq!(self.def(forward), Def::Forward, "defining a value that is not a placeholder");
        self.replace_all_uses(forward, value);
        self.values.take(forward);
    }

    /// The placeholders not yet defined
    pub fn undefined(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().filter(|(_, d)| d.def == Def::Forward).map(|((s, i), _)| ValueId::at(s, i))
    }

    /// The uses of `v`, in the order they were made
    #[inline]
    pub fn uses(&self, v: ValueId) -> &[Use] {
        &self.value_data(v).uses
    }

    #[inline]
    pub fn has_uses(&self, v: ValueId) -> bool {
        !self.uses(v).is_empty()
    }

    /// Sets operand `i` of `op` to `v`
    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        let old = self.node(op).op.operands()[i];
        if old == v {
            return;
        }
        let u = Use { op, index: i as u32 };
        self.unuse(old, u);
        self.value_mut(v).uses.push(u);
        self.node_mut(op).op.operands_mut()[i] = v;
    }

    /// Sets operand group `g` of `op` to `vs` (the group may change size)
    pub fn set_operand_group(&mut self, op: OpId, g: usize, vs: &[ValueId]) {
        let range = self.group_range(op, Part::Operands, g);
        let all: Vec<ValueId> = self.node(op).op.operands().to_vec();
        let mut next: Vec<ValueId> = Vec::with_capacity(all.len() - range.len() + vs.len());
        next.extend_from_slice(&all[..range.start]);
        next.extend_from_slice(vs);
        next.extend_from_slice(&all[range.end..]);
        self.drop_uses_of_operands(op);
        for (i, v) in next.iter().enumerate() {
            self.value_mut(*v).uses.push(Use { op, index: i as u32 });
        }
        let n = &mut self.node_mut(op).op;
        *n.operands_mut() = next.into_iter().collect();
        n.group_sizes_mut(Part::Operands)[g] = vs.len() as u32;
    }

    fn drop_uses_of_operands(&mut self, op: OpId) {
        let operands = self.node(op).op.operands().to_vec();
        for (i, v) in operands.into_iter().enumerate() {
            self.unuse(v, Use { op, index: i as u32 });
        }
    }

    /// Makes every use of `old` a use of `new`
    pub fn replace_all_uses(&mut self, old: ValueId, new: ValueId) {
        self.replace_uses_if(old, new, |_| true);
    }

    /// Makes the uses of `old` that `keep` picks uses of `new`
    pub fn replace_uses_if(&mut self, old: ValueId, new: ValueId, mut pick: impl FnMut(Use) -> bool) {
        if old == new {
            return;
        }
        let uses = core::mem::take(&mut self.value_mut(old).uses);
        let mut stay = Ids::new();
        for u in uses {
            if pick(u) {
                self.node_mut(u.op).op.operands_mut()[u.index as usize] = new;
                self.value_mut(new).uses.push(u);
            } else {
                stay.push(u);
            }
        }
        self.value_mut(old).uses = stay;
    }

    /// Makes each result of `op` used where the matching value of `with` was, then erases `op`
    pub fn replace_op(&mut self, op: OpId, with: &[ValueId]) {
        let results = self.node(op).op.results().to_vec();
        assert_eq!(results.len(), with.len(), "replacing an op of {} results with {} values", results.len(), with.len());
        for (r, w) in results.into_iter().zip(with) {
            self.replace_all_uses(r, *w);
        }
        self.erase(op);
    }

    // ---- blocks and regions ----

    #[inline]
    fn block(&self, b: BlockId) -> &BlockData<'a> {
        match self.blocks.get(b) {
            Some(d) => d,
            None => panic!("no block {b:?}"),
        }
    }

    #[inline]
    fn block_mut(&mut self, b: BlockId) -> &mut BlockData<'a> {
        match self.blocks.get_mut(b) {
            Some(d) => d,
            None => panic!("no block {b:?}"),
        }
    }

    #[inline]
    pub fn has_block(&self, b: BlockId) -> bool {
        self.blocks.get(b).is_some()
    }

    /// The region `b` is in (`None` for the top block)
    #[inline]
    pub fn block_parent(&self, b: BlockId) -> Option<RegionId> {
        self.block(b).parent
    }

    #[inline]
    pub fn region_parent(&self, r: RegionId) -> Option<OpId> {
        self.region_data(r).parent
    }

    #[inline]
    fn region_data(&self, r: RegionId) -> &RegionData {
        match self.regions.get(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
    }

    #[inline]
    fn region_mut(&mut self, r: RegionId) -> &mut RegionData {
        match self.regions.get_mut(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
    }

    /// The blocks of `r`, in order
    #[inline]
    pub fn blocks(&self, r: RegionId) -> &[BlockId] {
        &self.region_data(r).blocks
    }

    #[inline]
    pub fn args(&self, b: BlockId) -> &[ValueId] {
        &self.block(b).args
    }

    /// The uses of `b` as a successor
    #[inline]
    pub fn preds(&self, b: BlockId) -> &[Use] {
        &self.block(b).preds
    }

    #[inline]
    pub fn first_op(&self, b: BlockId) -> Option<OpId> {
        self.block(b).first
    }

    #[inline]
    pub fn last_op(&self, b: BlockId) -> Option<OpId> {
        self.block(b).last
    }

    /// How many ops `b` has
    #[inline]
    pub fn block_len(&self, b: BlockId) -> usize {
        self.block(b).len as usize
    }

    /// The ops of `b`, in order
    pub fn block_ops(&self, b: BlockId) -> BlockOps<'_, 'a> {
        BlockOps { ssa: self, at: self.block(b).first }
    }

    /// A new block in no region: a successor met before its block is read; it goes into a region
    /// by [`move_block`](Self::move_block)
    pub fn create_block(&mut self) -> BlockId {
        self.new_block(None)
    }

    /// A new region on no op: a reader reads an op's regions before it makes the op; their
    /// blocks go to the op's by [`splice_region`](Self::splice_region), and the region by
    /// [`drop_region`](Self::drop_region)
    pub fn create_region(&mut self) -> RegionId {
        let r = RegionId::at(self.seg, self.regions.next(self.seg));
        self.regions.put(r, RegionData { blocks: Ids::new(), parent: None });
        r
    }

    /// Takes away region `r`, on no op and with no block
    ///
    /// # Panics
    ///
    /// If `r` is on an op or has blocks
    pub fn drop_region(&mut self, r: RegionId) {
        let d = self.region_data(r);
        assert!(d.parent.is_none() && d.blocks.is_empty(), "dropping a region on an op, or with blocks");
        self.regions.take(r);
    }

    /// A new block at the end of `r`
    pub fn add_block(&mut self, r: RegionId) -> BlockId {
        let n = self.blocks(r).len();
        self.insert_block(r, n)
    }

    /// A new block, the `index`th of `r`
    pub fn insert_block(&mut self, r: RegionId, index: usize) -> BlockId {
        let b = self.new_block(Some(r));
        self.region_mut(r).blocks.insert(index, b);
        b
    }

    /// A new argument of `b`, its last
    pub fn add_arg(&mut self, b: BlockId, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        let i = self.args(b).len();
        self.insert_arg(b, i, ty, loc)
    }

    /// A new argument of `b`, its `i`th
    pub fn insert_arg(&mut self, b: BlockId, i: usize, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        let v = self.new_value(ty, Def::Arg(b, i as u32), loc);
        self.block_mut(b).args.insert(i, v);
        self.renumber_args(b, i + 1);
        v
    }

    /// Erases argument `i` of `b`
    ///
    /// # Panics
    ///
    /// If it is used
    pub fn erase_arg(&mut self, b: BlockId, i: usize) {
        let v = self.block_mut(b).args.remove(i);
        let d = self.values.take(v).expect("a block argument");
        assert!(d.uses.is_empty(), "erasing a block argument still used");
        self.renumber_args(b, i);
    }

    fn renumber_args(&mut self, b: BlockId, from: usize) {
        let args = self.block(b).args.clone();
        for (k, v) in args.into_iter().enumerate().skip(from) {
            self.value_mut(v).def = Def::Arg(b, k as u32);
        }
    }

    /// Sets successor `i` of `op` to `b`
    pub fn set_successor(&mut self, op: OpId, i: usize, b: BlockId) {
        let old = self.node(op).op.successors()[i];
        if old == b {
            return;
        }
        let u = Use { op, index: i as u32 };
        let p = &mut self.block_mut(old).preds;
        if let Some(at) = p.iter().position(|x| *x == u) {
            p.remove(at);
        }
        self.block_mut(b).preds.push(u);
        self.node_mut(op).op.successors_mut()[i] = b;
    }

    /// Makes every use of `old` as a successor a use of `new`
    pub fn replace_all_block_uses(&mut self, old: BlockId, new: BlockId) {
        let preds = self.block(old).preds.clone();
        for u in preds {
            self.set_successor(u.op, u.index as usize, new);
        }
    }

    /// Moves every op of `from` to `at`, in order
    pub fn splice(&mut self, from: BlockId, at: At) {
        let ops: Vec<OpId> = self.block_ops(from).collect();
        let mut at = at;
        for o in ops {
            self.detach(o);
            self.insert(o, at);
            at = At::After(o);
        }
    }

    /// Splits the block of `op` before it: `op` and the ops after it go to a new block, right
    /// after it in its region
    pub fn split_block(&mut self, op: OpId) -> BlockId {
        let b = self.parent_block(op).expect("the op is in no block");
        let r = self.block_parent(b).expect("the top block cannot be split");
        let index = self.blocks(r).iter().position(|x| *x == b).expect("a block of its region");
        let nb = self.insert_block(r, index + 1);
        let mut at = Some(op);
        while let Some(o) = at {
            at = self.next_op(o);
            self.detach(o);
            self.insert(o, At::End(nb));
        }
        nb
    }

    /// Moves block `b` (and its ops) to be the `index`th of region `r`
    pub fn move_block(&mut self, b: BlockId, r: RegionId, index: usize) {
        if let Some(old) = self.block_parent(b) {
            self.region_mut(old).blocks.retain(|x| *x != b);
        }
        let blocks = &mut self.region_mut(r).blocks;
        let index = index.min(blocks.len());
        blocks.insert(index, b);
        self.block_mut(b).parent = Some(r);
    }

    /// Moves every block of `from` into `to`, before its `index`th
    pub fn splice_region(&mut self, from: RegionId, to: RegionId, index: usize) {
        let blocks = core::mem::take(&mut self.region_mut(from).blocks);
        for (k, b) in blocks.into_iter().enumerate() {
            self.move_block(b, to, index + k);
        }
    }

    /// Erases block `b` and its ops
    ///
    /// # Panics
    ///
    /// As [`erase`](Self::erase), and if `b` is still a successor
    pub fn erase_block(&mut self, b: BlockId) {
        let ops: Vec<OpId> = self.block_ops(b).collect();
        let mut all = Vec::new();
        for &o in &ops {
            all.extend(self.preorder(o));
        }
        self.drop_uses(&all);
        for o in ops.into_iter().rev() {
            self.erase(o);
        }
        if let Some(r) = self.block_parent(b) {
            self.region_mut(r).blocks.retain(|x| *x != b);
        }
        let bd = self.blocks.take(b).expect("a block");
        assert!(bd.preds.is_empty(), "erasing a block still a successor");
        for v in bd.args {
            let d = self.values.take(v).expect("a block argument");
            assert!(d.uses.is_empty(), "erasing a block argument still used");
        }
    }

    // ---- cloning ----

    /// A copy of `op` and everything in its regions, in no block. Operands are mapped by `map`
    /// (those it does not map stay); what the copy makes is added to it.
    pub fn clone_op(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let made = self.clone_tree(op, map);
        // a value defined after its use in the region's block order (a block that dominates
        // another comes later in the list): map it now that it is made
        let ops: Vec<OpId> = self.preorder(made).collect();
        for o in ops {
            let operands = self.operands(o).to_vec();
            for (i, v) in operands.into_iter().enumerate() {
                let m = map.value(v);
                if m != v {
                    self.set_operand(o, i, m);
                }
            }
        }
        made
    }

    fn clone_tree(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let n = self.node(op);
        let o = &n.op;
        let mut new = OperationState { props: o.props().cloned(), attrs: o.attrs().to_vec(), loc: o.loc().cloned(), ..OperationState::default() };
        let mut at = 0;
        for &size in o.group_sizes(Part::Operands) {
            let size = size as usize;
            new.operands.push(o.operands()[at..at + size].iter().map(|v| map.value(*v)).collect());
            at += size;
        }
        at = 0;
        for &size in o.group_sizes(Part::Results) {
            let size = size as usize;
            new.results.push(o.results()[at..at + size].iter().map(|v| self.value_type(*v).clone()).collect());
            at += size;
        }
        at = 0;
        for &size in o.group_sizes(Part::Successors) {
            let size = size as usize;
            new.successors.push(o.successors()[at..at + size].iter().map(|b| map.block(*b)).collect());
            at += size;
        }
        new.regions = o.group_sizes(Part::Regions).to_vec();
        let (name, old_results, old_regions) = (o.name().clone(), o.results().to_vec(), o.regions().to_vec());
        let made = self.create(name, new);
        map.ops.insert(op, made);
        for (a, b) in old_results.into_iter().zip(self.results(made).to_vec()) {
            map.map_value(a, b);
        }
        for (r, nr) in old_regions.into_iter().zip(self.regions(made).to_vec()) {
            let blocks = self.blocks(r).to_vec();
            for &b in &blocks {
                let nb = self.add_block(nr);
                map.map_block(b, nb);
                for v in self.args(b).to_vec() {
                    let (ty, loc) = (self.value_type(v).clone(), self.value_loc(v).cloned());
                    let nv = self.add_arg(nb, ty, loc);
                    map.map_value(v, nv);
                }
            }
            for &b in &blocks {
                let nb = map.block(b);
                for o in self.block_ops(b).collect::<Vec<_>>() {
                    let c = self.clone_tree(o, map);
                    self.insert(c, At::End(nb));
                }
            }
        }
        made
    }

    // ---- apart and back together ----

    /// Takes the ops at the top of `other` (an IR [`fork`](Self::fork)ed from this one, or from
    /// one forked from it) to the end of block `at`, and its resources
    ///
    /// # Panics
    ///
    /// If `other` was not forked from this IR's family: their ids could meet
    pub fn absorb(&mut self, other: SSACFG<'a>, at: BlockId) {
        assert!(Arc::ptr_eq(&self.segs, &other.segs), "absorbing an IR not forked from this one");
        let SSACFG { ops, values, blocks, regions, top, resources, .. } = other;
        self.ops.absorb(ops, OpId::at);
        self.values.absorb(values, ValueId::at);
        self.blocks.absorb(blocks, BlockId::at);
        self.regions.absorb(regions, RegionId::at);
        self.splice(top, At::End(at));
        self.blocks.take(top);
        self.add_resources(resources);
    }

    /// Lends `op` and everything in its regions out, as an IR of its own (its top block holds
    /// `op`): it can be changed apart, on another thread, and comes back by
    /// [`unlend`](Self::unlend). Meanwhile `op` keeps its place here, and nothing of it can be
    /// read here.
    ///
    /// `op` is in a block, has no operand, result or successor, and nothing in its regions
    /// uses a value from outside them (it is isolated from above).
    pub fn lend(&mut self, op: OpId) -> Result<SSACFG<'a>, SsaError> {
        let n = self.node(op);
        let not = |why| Err(SsaError::NotLendable { op, why });
        if n.links.parent.is_none() {
            return not("it is in no block");
        }
        if !n.op.operands().is_empty() || !n.op.results().is_empty() || !n.op.successors().is_empty() {
            return not("it has operands, results or successors");
        }
        let ops: Vec<OpId> = self.preorder(op).collect();
        let mut inside = alloc::collections::BTreeSet::new();
        for &o in &ops {
            inside.insert(o);
        }
        for &o in &ops {
            for &v in self.operands(o) {
                let owner = match self.def(v) {
                    Def::Result(d, _) => Some(d),
                    Def::Arg(b, _) => self.block_parent_op(b),
                    Def::Forward => None,
                };
                if !owner.is_some_and(|d| inside.contains(&d)) {
                    return not("an op inside uses a value from outside");
                }
            }
        }
        let mut child = self.fork();
        for &o in &ops {
            let node = self.ops.take(o).expect("an op lent");
            for &v in node.op.results() {
                let d = self.values.take(v).expect("a value lent");
                child.values.put(v, d);
            }
            for &r in node.op.regions() {
                let rd = self.regions.take(r).expect("a region lent");
                for &b in &rd.blocks {
                    let bd = self.blocks.take(b).expect("a block lent");
                    for &v in &bd.args {
                        let d = self.values.take(v).expect("a value lent");
                        child.values.put(v, d);
                    }
                    child.blocks.put(b, bd);
                }
                child.regions.put(r, rd);
            }
            child.ops.put(o, node);
        }
        let links = child.node(op).links;
        child.node_mut(op).links = Links::default();
        self.lent.push((op, links));
        let top = child.top;
        child.insert(op, At::End(top));
        Ok(child)
    }

    /// Takes back an IR [`lend`](Self::lend) made: its op goes back to its place, with all that
    /// was done to it
    pub fn unlend(&mut self, child: SSACFG<'a>) -> Result<(), SsaError> {
        let op = child.first_op(child.top).ok_or(SsaError::NotLent)?;
        let at = self.lent.iter().position(|(o, _)| *o == op).ok_or(SsaError::NotLent)?;
        if child.block_len(child.top) != 1 {
            return Err(SsaError::NotLent);
        }
        let (_, links) = self.lent.remove(at);
        let SSACFG { ops, values, blocks, regions, top, resources, .. } = child;
        self.ops.absorb(ops, OpId::at);
        self.values.absorb(values, ValueId::at);
        self.blocks.absorb(blocks, BlockId::at);
        self.regions.absorb(regions, RegionId::at);
        self.blocks.take(top);
        self.node_mut(op).links = links;
        self.add_resources(resources);
        Ok(())
    }

    /// Whether `op` is lent out
    pub fn is_lent(&self, op: OpId) -> bool {
        self.lent.iter().any(|(o, _)| *o == op)
    }

    // ---- resources ----

    pub fn resources(&self) -> &[Resource<'a>] {
        &self.resources
    }

    /// The resource `key` of `dialect`
    pub fn resource(&self, dialect: &str, key: &str) -> Option<&Resource<'a>> {
        self.resources.iter().find(|r| r.dialect == dialect && r.key == key)
    }

    /// Sets a resource, in place of the one of its dialect and key if there is one
    pub fn set_resource(&mut self, r: Resource<'a>) {
        match self.resources.iter_mut().find(|x| x.dialect == r.dialect && x.key == r.key) {
            Some(x) => *x = r,
            None => self.resources.push(r),
        }
    }

    fn add_resources(&mut self, rs: Vec<Resource<'a>>) {
        for r in rs {
            self.set_resource(r);
        }
    }

    // ---- aliases ----

    /// 文本里定义的别名，按出现顺序：名字（带 `#` / `!`）与原文
    pub fn aliases(&self) -> &[(Str<'a>, Str<'a>)] {
        &self.aliases
    }

    pub fn add_alias(&mut self, name: Str<'a>, value: Str<'a>) {
        self.aliases.push((name, value));
    }

    // ---- the whole ----

    /// Every op here, by id
    pub fn all_ops(&self) -> impl Iterator<Item = OpId> + '_ {
        self.ops.entries().map(|((s, i), _)| OpId::at(s, i))
    }

    /// Every value here, by id
    pub fn all_values(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().map(|((s, i), _)| ValueId::at(s, i))
    }

    /// Every block here (the top block among them), by id
    pub fn all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.entries().map(|((s, i), _)| BlockId::at(s, i))
    }

    /// Every region here, by id
    pub fn all_regions(&self) -> impl Iterator<Item = RegionId> + '_ {
        self.regions.entries().map(|((s, i), _)| RegionId::at(s, i))
    }

    /// A short form of the IR, one op a line, for tests and debugging; not MLIR's text
    pub fn sketch(&self) -> String {
        let mut out = String::new();
        let mut names = BTreeMap::new();
        for o in self.block_ops(self.top) {
            self.sketch_op(o, 0, &mut names, &mut out);
        }
        out
    }

    fn sketch_op(&self, op: OpId, depth: usize, names: &mut BTreeMap<ValueId, usize>, out: &mut String) {
        use core::fmt::Write;
        let name = |v: ValueId, names: &mut BTreeMap<ValueId, usize>| {
            let n = names.len();
            *names.entry(v).or_insert(n)
        };
        let _ = write!(out, "{:1$}", "", depth * 2);
        for (i, &r) in self.results(op).iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(r, names));
        }
        if !self.results(op).is_empty() {
            out.push_str(" = ");
        }
        let _ = write!(out, "{}(", self.name(op));
        for (i, &v) in self.operands(op).iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(v, names));
        }
        out.push(')');
        let succ: Vec<usize> = self.successors(op).iter().map(|b| self.block_index(*b)).collect();
        if !succ.is_empty() {
            let _ = write!(out, " -> {succ:?}");
        }
        let _ = writeln!(out, " {:?}", self.op(op));
        for &r in self.regions(op) {
            let _ = writeln!(out, "{:1$}{{", "", depth * 2 + 1);
            for &b in self.blocks(r) {
                let _ = write!(out, "{:1$}^{2}(", "", depth * 2 + 1, self.block_index(b));
                for (i, &a) in self.args(b).iter().enumerate() {
                    let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(a, names));
                }
                out.push_str("):\n");
                for o in self.block_ops(b) {
                    self.sketch_op(o, depth + 1, names, out);
                }
            }
            let _ = writeln!(out, "{:1$}}}", "", depth * 2 + 1);
        }
    }

    fn block_index(&self, b: BlockId) -> usize {
        self.block_parent(b).and_then(|r| self.blocks(r).iter().position(|x| *x == b)).unwrap_or(0)
    }
}

/// The ops of a block, in order
pub struct BlockOps<'s, 'a> {
    ssa: &'s SSACFG<'a>,
    at: Option<OpId>,
}

impl Iterator for BlockOps<'_, '_> {
    type Item = OpId;

    #[inline]
    fn next(&mut self) -> Option<OpId> {
        let o = self.at?;
        self.at = self.ssa.next_op(o);
        Some(o)
    }
}

/// An op and the ops in its regions, each before those inside it
pub struct Preorder<'s, 'a> {
    ssa: &'s SSACFG<'a>,
    stack: Vec<OpId>,
}

impl Iterator for Preorder<'_, '_> {
    type Item = OpId;

    fn next(&mut self) -> Option<OpId> {
        let o = self.stack.pop()?;
        let at = self.stack.len();
        for &r in self.ssa.regions(o) {
            for &b in self.ssa.blocks(r) {
                self.stack.extend(self.ssa.block_ops(b));
            }
        }
        self.stack[at..].reverse();
        Some(o)
    }
}
