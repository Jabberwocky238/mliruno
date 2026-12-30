//! 静态单赋值 [`StaticSingleAssignment`]：在控制流图上查每个值在哪里定义、在哪里使用，并经它改图。
//!
//! 它只引用着图，自己不存东西。定义与使用表是图里的一份缓存：第一次查时才建，之后经它改图就跟着改；绕过它直接改图则作废，
//! 下次查再建。查到的内容与缓存在不在无关。
//!
//! 句柄与 [`ControlFlowGraph`] 用同一套：只读的方法两边通用，可改的由这里另给一份。

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;

use functable::MultiThreadExecutor;

use crate::cfg::{Slab, gone};
use crate::{
    At, AttrData, BlockId, BlockRef, ControlFlowGraph, Fork, IdSet, Ids, Context, Lend, LendError, Loan, Mapping, Mismatch, Op, OpId, OpRef, Operation, Part,
    RegionId, RegionRef, Resource, Sym, Ty, Use, ValueId,
};

/// 值在哪里定义
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Def {
    /// op 的第几个结果
    Result(OpId, u32),
    /// 块的第几个参数
    Arg(BlockId, u32),
    /// 占位，带着类型：读入时先用后定义的（[`StaticSingleAssignment::forward`]），之后由 [`ValueRef::define`] 换成真的。
    /// 有人用而图里找不到定义的也算，类型为 [`Ty::NONE`]
    Forward(Ty),
}

#[derive(Debug, Default)]
struct ValueData {
    /// 图里没有定义的为 `None`
    def: Option<Def>,
    /// 按 [`Use`] 的次序
    uses: Ids<Use>,
}

/// 定义与使用表，内容全由图决定：有定义或有人用的值各一项。
#[derive(Debug)]
pub(crate) struct Table(Slab<ValueId, ValueData>);

impl Table {
    /// 走一遍图建成；借出去的 op 不看
    pub(crate) fn build(cfg: &ControlFlowGraph) -> Self {
        let mut defs: Vec<(ValueId, Def)> = Vec::new();
        for o in cfg.all_ops() {
            defs.extend((0..).zip(cfg.op(o).results()).map(|(i, &v)| (v, Def::Result(o, i))));
        }
        for b in cfg.all_blocks() {
            defs.extend((0..).zip(cfg.block(b).args()).map(|(i, &v)| (v, Def::Arg(b, i))));
        }
        let mut table = Self(Slab::gather(defs, |_, def| ValueData { def: Some(def), uses: Ids::new() }));
        for op in cfg.all_ops() {
            table.add_uses(cfg, op);
        }
        table
    }

    /// 并入另一张图的表。同一个值两边都有：一边定义，另一边在用
    pub(crate) fn absorb(&mut self, other: Self) {
        self.0.absorb_with(other.0, |a, b| {
            a.def = a.def.or(b.def);
            a.uses.extend(b.uses);
            a.uses.sort_unstable();
        });
    }

    fn entry(&mut self, v: ValueId) -> &mut ValueData {
        if self.0.get(v).is_none() {
            self.0.put(v, ValueData::default());
        }
        self.0.at_mut(v)
    }

    /// 记下 op 的各结果
    fn define_results(&mut self, cfg: &ControlFlowGraph, op: OpId) {
        for (i, &v) in (0..).zip(cfg.op(op).results()) {
            self.entry(v).def = Some(Def::Result(op, i));
        }
    }

    /// 记下块从第 `from` 个起的参数
    fn define_args(&mut self, cfg: &ControlFlowGraph, b: BlockId, from: usize) {
        for (i, &v) in (0..).zip(cfg.block(b).args()).skip(from) {
            self.entry(v).def = Some(Def::Arg(b, i));
        }
    }

    fn add_use(&mut self, v: ValueId, u: Use) {
        let uses = &mut self.entry(v).uses;
        // 多数是接在末尾
        let at = if uses.last().is_none_or(|x| *x < u) { uses.len() } else { uses.partition_point(|x| *x < u) };
        uses.insert(at, u);
    }

    fn drop_use(&mut self, v: ValueId, u: Use) {
        let uses = &mut self.0.at_mut(v).uses;
        let at = uses.binary_search(&u).expect("operand 与使用表对不上");
        uses.remove(at);
        self.tidy(v);
    }

    /// 给 op 的各 operand 记一处使用
    fn add_uses(&mut self, cfg: &ControlFlowGraph, op: OpId) {
        for (index, &v) in (0..).zip(cfg.op(op).operands()) {
            self.add_use(v, Use { op, index });
        }
    }

    fn drop_uses(&mut self, cfg: &ControlFlowGraph, op: OpId) {
        for (index, &v) in (0..).zip(cfg.op(op).operands()) {
            self.drop_use(v, Use { op, index });
        }
    }

    /// `v` 既没有定义也没人用了就去掉这一项
    fn tidy(&mut self, v: ValueId) {
        if self.0.get(v).is_some_and(|d| d.def.is_none() && d.uses.is_empty()) {
            self.0.take(v);
        }
    }
}

/// 静态单赋值：控制流图上的定义与使用。
///
/// ```
/// use mlircontext::{Context, ControlFlowGraph, DominatorTree, Operation, StaticSingleAssignment, Ty};
///
/// let mut cfg = ControlFlowGraph::new(&Context::new());
/// let r = cfg.create_region();
/// let mut ssa = StaticSingleAssignment::new(&mut cfg);
/// let a = ssa.create(Operation::default().with_result(Ty::I32));
/// let v = ssa.op(a).results()[0];
/// ssa.create(Operation::default().with_operand(v));
///
/// // 支配树引用同一张图；它活着时 `ssa` 只能读
/// let dt = DominatorTree::new(ssa.cfg(), r);
/// assert!(ssa.value(v).uses().len() == 1 && dt.region() == r);
/// ```
///
/// 引用着图时，图不能从别处改：
///
/// ```compile_fail,E0499
/// # use mlircontext::{Context, ControlFlowGraph, StaticSingleAssignment};
/// # let mut cfg = ControlFlowGraph::new(&Context::new());
/// let ssa = StaticSingleAssignment::new(&mut cfg);
/// cfg.create_block();
/// ssa.all_values();
/// ```
pub struct StaticSingleAssignment<'c> {
    cfg: &'c mut ControlFlowGraph,
}

impl fmt::Debug for StaticSingleAssignment<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StaticSingleAssignment").field("cfg", self.cfg).finish_non_exhaustive()
    }
}

impl AsRef<ControlFlowGraph> for StaticSingleAssignment<'_> {
    #[inline]
    fn as_ref(&self) -> &ControlFlowGraph {
        self.cfg
    }
}

impl<'c> StaticSingleAssignment<'c> {
    /// 引用着 `cfg`，不走图
    #[inline]
    pub fn new(cfg: &'c mut ControlFlowGraph) -> Self {
        Self { cfg }
    }

    /// 建图的 [`Context`]
    #[inline]
    pub fn ctx(&self) -> &Context {
        self.cfg.ctx()
    }

    /// 它引用的控制流图，只读
    #[inline]
    pub fn cfg(&self) -> &ControlFlowGraph {
        self.cfg
    }

    #[inline]
    fn table(&self) -> &Table {
        self.cfg.table.get(|| Table::build(self.cfg))
    }

    /// 改图，并由 `f` 把表（已建时才有）改得与图一致。`f` 中途 panic 时表就没了，下次查再建
    fn keep<R>(&mut self, f: impl FnOnce(&mut ControlFlowGraph, Option<&mut Table>) -> R) -> R {
        let mut table = self.cfg.table.take();
        let r = f(self.cfg, table.as_deref_mut());
        self.cfg.table.put(table);
        r
    }

    /// 改 op 里不进表的内容
    fn edit_op<R>(&mut self, op: OpId, f: impl FnOnce(&mut Operation, &Context) -> R) -> R {
        self.keep(|cfg, _| cfg.op_mut(op).edit(f))
    }

    /// 所有的值，按 id
    pub fn all_values(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values(|_| true)
    }

    /// 还没定义的占位值，按 id
    pub fn undefined(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values(|d| d.def.is_none())
    }

    /// 表里 `pick` 选中的，与各占位值
    fn values(&self, pick: impl Fn(&ValueData) -> bool) -> impl Iterator<Item = ValueId> + '_ {
        let mut all: Vec<ValueId> = self.table().0.entries().filter(|x| pick(x.2)).map(|(seg, i, _)| ValueId::at(seg, i)).collect();
        if !self.cfg.forwards.is_empty() {
            all.extend(self.cfg.forwards.keys());
            all.sort_unstable();
            all.dedup();
        }
        all.into_iter()
    }

    // ---- 句柄 ----

    #[inline]
    pub fn op(&self, id: OpId) -> OpRef<&Self> {
        OpRef { ir: self, id }
    }

    #[inline]
    pub fn value(&self, id: ValueId) -> ValueRef<&Self> {
        ValueRef { ir: self, id }
    }

    #[inline]
    pub fn block(&self, id: BlockId) -> BlockRef<&Self> {
        BlockRef { ir: self, id }
    }

    #[inline]
    pub fn region(&self, id: RegionId) -> RegionRef<&Self> {
        RegionRef { ir: self, id }
    }

    #[inline]
    pub fn op_mut(&mut self, id: OpId) -> OpRef<&mut Self> {
        OpRef { ir: self, id }
    }

    #[inline]
    pub fn value_mut(&mut self, id: ValueId) -> ValueRef<&mut Self> {
        ValueRef { ir: self, id }
    }

    #[inline]
    pub fn block_mut(&mut self, id: BlockId) -> BlockRef<&mut Self> {
        BlockRef { ir: self, id }
    }

    #[inline]
    pub fn region_mut(&mut self, id: RegionId) -> RegionRef<&mut Self> {
        RegionRef { ir: self, id }
    }

    // ---- 新建 ----

    /// 把 `op` 放进来，还不在任何块中，见 [`ControlFlowGraph::create`]
    pub fn create(&mut self, op: Operation) -> OpId {
        self.keep(|cfg, table| {
            let id = cfg.create(op);
            if let Some(t) = table {
                t.define_results(cfg, id);
                t.add_uses(cfg, id);
            }
            id
        })
    }

    /// 占位值：读到使用而定义还没读到时用
    pub fn forward(&mut self, ty: Ty) -> ValueId {
        let v = self.cfg.new_value();
        self.cfg.forwards.insert(v, ty);
        v
    }

    /// 见 [`ControlFlowGraph::create_block`]
    pub fn create_block(&mut self) -> BlockId {
        self.cfg.create_block()
    }

    /// 见 [`ControlFlowGraph::create_region`]
    pub fn create_region(&mut self) -> RegionId {
        self.cfg.create_region()
    }

    /// 见 [`ControlFlowGraph::set_resource`]
    pub fn set_resource(&mut self, r: Resource) {
        self.cfg.set_resource(r);
    }

    /// 见 [`ControlFlowGraph::reserve`]
    pub fn reserve(&mut self, ops: usize) {
        self.cfg.reserve(ops);
    }

    // ---- 删除 ----

    /// 一起删掉 `ops` 和它们 region 里的一切；谁也不能在谁的 region 里
    ///
    /// # Panics
    ///
    /// 里面定义的值外面还在用，或里面的块还是外面的后继，或有 op 借出去了；这时什么都没删
    pub fn erase_ops(&mut self, ops: &[OpId]) {
        let all: Vec<OpId> = ops.iter().flat_map(|&o| self.op(o).preorder()).collect();
        self.erase(ops, &all, &[]);
    }

    /// 一起删掉 `blocks` 和里面的一切；它们可以互用值、互为后继
    ///
    /// # Panics
    ///
    /// 同 [`erase_ops`](Self::erase_ops)，另外不能有顶块
    pub fn erase_blocks(&mut self, blocks: &[BlockId]) {
        let all: Vec<OpId> = blocks.iter().flat_map(|&b| self.block(b).ops()).flat_map(|o| self.op(o).preorder()).collect();
        self.erase(&[], &all, blocks);
    }

    fn erase(&mut self, roots: &[OpId], all: &[OpId], blocks: &[BlockId]) {
        self.cfg.assert_unreferenced(all, blocks);
        let mut values: Vec<ValueId> = all.iter().flat_map(|&o| self.op(o).results()).copied().collect();
        let inner = all.iter().flat_map(|&o| self.op(o).regions()).flat_map(|&r| self.region(r).blocks());
        values.extend(inner.chain(blocks).flat_map(|&b| self.block(b).args()));
        // 多数是单独一个 op，不必建集合
        let gone: IdSet<OpId> = if all.len() > 1 { all.iter().copied().collect() } else { IdSet::default() };
        let inside = |u: &Use| if all.len() > 1 { gone.contains(&u.op) } else { all == [u.op] };
        values.iter().for_each(|&v| assert!(self.value(v).uses().iter().all(inside), "要删的 {v:?} 还有人用"));
        self.keep(|cfg, table| {
            if let Some(t) = table {
                if let [op] = *all {
                    t.drop_uses(cfg, op);
                } else {
                    // 每个被用到的值只扫一遍使用表：许多 op 用同一个值时，逐处去掉是平方级
                    let used: IdSet<ValueId> = all.iter().flat_map(|&o| cfg.op(o).operands()).copied().collect();
                    for v in used {
                        t.0.at_mut(v).uses.retain(|u| !gone.contains(&u.op));
                        t.tidy(v);
                    }
                }
                for v in values {
                    t.0.take(v);
                }
            }
            cfg.erase_checked(roots, all, blocks);
        });
    }
}

impl Lend for StaticSingleAssignment<'_> {
    fn lend(&mut self, ops: &[OpId], exec: &MultiThreadExecutor) -> Vec<Loan<'_>> {
        self.cfg.lend(ops, exec)
    }

    fn unlend(&mut self, child: ControlFlowGraph) -> Result<(), LendError> {
        self.cfg.unlend(child)
    }
}

impl Fork for StaticSingleAssignment<'_> {
    fn fork(&self) -> ControlFlowGraph {
        self.cfg.fork()
    }

    fn absorb(&mut self, other: ControlFlowGraph, at: BlockId) {
        self.cfg.absorb(other, at);
    }
}

// ---- op ----

/// 从 `sizes` 的各组里去掉 `idxs`（平铺的位置，不重复）之后各组的大小
fn shrink(sizes: &[u32], idxs: &IdxSet) -> Vec<u32> {
    let mut at = 0;
    sizes
        .iter()
        .map(|&n| {
            let from = at;
            at += n as usize;
            n - idxs.range(from..at).count() as u32
        })
        .collect()
}

type IdxSet = alloc::collections::BTreeSet<usize>;

impl OpRef<&mut StaticSingleAssignment<'_>> {
    /// 放到 `at`，见 [`ControlFlowGraph`] 的同名方法
    pub fn insert(&mut self, at: At) {
        self.ir.cfg.op_mut(self.id).insert(at);
    }

    /// 从块里拿出来，op 还在
    pub fn detach(&mut self) {
        self.ir.cfg.op_mut(self.id).detach();
    }

    /// 挪到 `at`
    pub fn move_to(&mut self, at: At) {
        self.ir.cfg.op_mut(self.id).move_to(at);
    }

    /// 第 `i` 个后继改成 `b`
    pub fn set_successor(&mut self, i: usize, b: BlockId) {
        self.ir.cfg.op_mut(self.id).set_successor(i, b);
    }

    /// 后继整个换掉
    pub fn set_successors(&mut self, bs: &[BlockId], groups: &[u32]) {
        self.ir.cfg.op_mut(self.id).set_successors(bs, groups);
    }

    /// 从它这里把块拆开，返回后一半
    pub fn split_block(&mut self) -> BlockId {
        self.ir.cfg.op_mut(self.id).split_block()
    }

    /// 记下在源文本里的起点
    pub fn set_source_offset(&mut self, offset: usize) {
        self.ir.cfg.op_mut(self.id).set_source_offset(offset);
    }

    /// 删掉它和 region 里的一切，见 [`StaticSingleAssignment::erase_ops`]
    pub fn erase(&mut self) {
        self.ir.erase_ops(&[self.id]);
    }

    /// 改 properties、属性、位置、编号。operand、结果、后继、region 牵着别的表，各有自己的方法，不许在这里改；debug
    /// 构建会核对
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Operation, &Context) -> R) -> R {
        self.ir.edit_op(self.id, |op, ctx| {
            #[cfg(debug_assertions)]
            let before = (op.operands().to_vec(), op.results().to_vec(), op.result_types().to_vec());
            let out = f(op, ctx);
            #[cfg(debug_assertions)]
            assert!((op.operands(), op.results(), op.result_types()) == (&before.0[..], &before.1[..], &before.2[..]), "edit 不许改 operand 与结果");
            out
        })
    }

    // ---- operand ----

    /// 第 `i` 个 operand 改成 `v`
    pub fn set_operand(&mut self, i: usize, v: ValueId) {
        let old = self.ir.cfg.op(self.id).operands()[i];
        if old == v {
            return;
        }
        let u = Use { op: self.id, index: i as u32 };
        self.ir.keep(|cfg, table| {
            cfg.op_mut(u.op).edit(|op, _| op.operands_mut()[i] = v);
            if let Some(t) = table {
                t.add_use(v, u);
                t.drop_use(old, u);
            }
        });
    }

    /// 是 `old` 的 operand 都改成 `new`
    pub fn replace_operand(&mut self, old: ValueId, new: ValueId) {
        for i in 0..self.ir.cfg.op(self.id).operands().len() {
            if self.ir.cfg.op(self.id).operands()[i] == old {
                self.set_operand(i, new);
            }
        }
    }

    /// 第 `g` 组 operand 换成 `vs`，个数可以变
    pub fn set_operand_group(&mut self, g: usize, vs: &[ValueId]) {
        let d = self.ir.cfg.op(self.id).data();
        let (mut next, mut sizes) = (d.operands().to_vec(), d.group_sizes(Part::Operands).to_vec());
        next.splice(d.group_range(Part::Operands, g), vs.iter().copied());
        sizes[g] = u32::try_from(vs.len()).expect("一组太大");
        self.set_operands(&next, &sizes);
        self.sync_segments(Part::Operands);
    }

    /// 去掉这些位置的 operand，各组相应变小，其余次序不变
    pub fn erase_operands(&mut self, idxs: &[usize]) {
        let idxs: IdxSet = idxs.iter().copied().collect();
        let d = self.ir.cfg.op(self.id).data();
        let next: Vec<ValueId> = d.operands().iter().enumerate().filter(|(i, _)| !idxs.contains(i)).map(|(_, &v)| v).collect();
        let sizes = shrink(d.group_sizes(Part::Operands), &idxs);
        self.set_operands(&next, &sizes);
        self.sync_segments(Part::Operands);
    }

    /// operand 整个换掉，连同使用表
    fn set_operands(&mut self, vs: &[ValueId], groups: &[u32]) {
        let op = self.id;
        if self.ir.cfg.op(op).operands() != vs {
            self.ir.keep(|cfg, mut table| {
                if let Some(t) = &mut table {
                    t.drop_uses(cfg, op);
                }
                cfg.op_mut(op).edit(|d, _| *d.operands_mut() = vs.into());
                if let Some(t) = table {
                    t.add_uses(cfg, op);
                }
            });
        }
        self.ir.edit_op(op, |d, _| d.set_group_sizes(Part::Operands, groups.iter().copied()));
    }

    /// 分组变了之后，分段属性（有且项数对得上时）跟着改，通用格式据此写出
    fn sync_segments(&mut self, part: Part) {
        let name = if part == Part::Operands { "operandSegmentSizes" } else { "resultSegmentSizes" };
        self.ir.edit_op(self.id, |d, ctx| {
            let Some(k) = d.prop_index(ctx, name) else { return };
            let sizes: Box<[i64]> = d.group_sizes(part).iter().map(|&n| n.into()).collect();
            if let Some(AttrData::DenseArray { elem, values }) = d.prop_at(k).map(|a| ctx.attr_data(a))
                && values.len() == sizes.len()
            {
                let new = AttrData::DenseArray { elem: *elem, values: sizes };
                d.props_mut()[k] = Some(ctx.attr(new));
            }
        });
    }

    // ---- 结果 ----

    /// 去掉这些位置的结果，各组相应变小，其余的 id 与次序不变
    ///
    /// # Panics
    ///
    /// 其中有的还有人用；这时什么都没改
    pub fn erase_results(&mut self, idxs: &[usize]) {
        let op = self.id;
        let idxs: IdxSet = idxs.iter().copied().collect();
        let d = self.ir.cfg.op(op).data();
        let gone: Vec<ValueId> = idxs.iter().map(|&i| d.results()[i]).collect();
        let sizes = shrink(d.group_sizes(Part::Results), &idxs);
        gone.iter().for_each(|&v| assert!(!self.ir.value(v).has_uses(), "要删的 {v:?} 还有人用"));
        self.ir.keep(|cfg, table| {
            cfg.op_mut(op).edit(|d, _| {
                for &i in idxs.iter().rev() {
                    d.results_mut().remove(i);
                    d.result_types_mut().remove(i);
                }
                d.set_group_sizes(Part::Results, sizes);
            });
            if let Some(t) = table {
                for v in gone {
                    t.0.take(v);
                }
                t.define_results(cfg, op);
            }
        });
        self.sync_segments(Part::Results);
    }

    /// 各结果的使用改成 `with` 里对应的值，再删掉它
    pub fn replace(&mut self, with: &[ValueId]) {
        let results = self.ir.cfg.op(self.id).results().to_vec();
        assert_eq!(results.len(), with.len(), "结果的个数与换上的值对不上");
        for (r, &w) in results.into_iter().zip(with) {
            self.ir.value_mut(r).replace_all_uses(w);
        }
        self.erase();
    }

    // ---- 结构体写回、克隆 ----

    /// 把结构体 `new` 原地写回：operand、后继、properties、属性、结果类型都换成它的，位置给了才换。op、结果、region 的 id
    /// 与编号不变
    ///
    /// 只能写回同名的 op，结果与 region 的分组也要相同，否则不做任何改动；换成别的 op 用 [`rewrite`](Self::rewrite)
    pub fn update<T: Op>(&mut self, new: &T) -> Result<(), Mismatch> {
        let op = self.id;
        let new = new.to_op(self.ir.ctx());
        let old = self.ir.cfg.op(op).data();
        let same = |part| old.group_sizes(part) == new.group_sizes(part);
        let why = match () {
            () if old.name() != new.name() => "不是同一种 op",
            () if !same(Part::Results) => "结果的分组不同",
            () if !same(Part::Regions) => "region 的分组不同",
            () => "",
        };
        if !why.is_empty() {
            return Err(Mismatch { op, why });
        }
        self.set_operands(new.operands(), new.group_sizes(Part::Operands));
        self.set_successors(new.successors(), new.group_sizes(Part::Successors));
        for i in 0..new.result_types().len() {
            let v = self.ir.cfg.op(op).results()[i];
            self.ir.value_mut(v).set_ty(new.result_types()[i]);
        }
        self.ir.edit_op(op, |d, _| {
            *d.props_mut() = new.props().into();
            d.set_attrs(new.attrs().to_vec());
            if new.loc().is_some() {
                d.set_loc(new.loc());
            }
        });
        Ok(())
    }

    /// 换成结构体 `new` 说的另一个 op：新 op 占它的位置，region 里的块依次搬过去，结果的使用改指新结果，旧 op 删掉。返回新 op
    ///
    /// `kind` 是新 op 的登记编号，查 trait 要靠它；不给时同名沿用旧的。位置没给也沿用旧的。结果的个数、region 的分组要相同，
    /// 否则不做任何改动
    pub fn rewrite<T: Op>(&mut self, new: &T, kind: Option<u32>) -> Result<OpId, Mismatch> {
        let op = self.id;
        let mut new = new.to_op(self.ir.ctx());
        let old = self.ir.cfg.op(op).data();
        if old.result_types().len() != new.result_types().len() {
            return Err(Mismatch { op, why: "结果的个数不同" });
        }
        if old.group_sizes(Part::Regions) != new.group_sizes(Part::Regions) {
            return Err(Mismatch { op, why: "region 的分组不同" });
        }
        new.set_kind(kind.or(new.kind()).or(old.kind().filter(|_| old.name() == new.name())));
        new.set_loc(new.loc().or(old.loc()));
        let (regions, results) = (old.regions().to_vec(), old.results().to_vec());
        let made = self.ir.create(new);
        if self.ir.cfg.op(op).parent_block().is_some() {
            self.ir.op_mut(made).insert(At::Before(op));
        }
        for (i, r) in regions.into_iter().enumerate() {
            let to = self.ir.cfg.op(made).regions()[i];
            self.ir.region_mut(r).splice(to, 0);
        }
        for (i, v) in results.into_iter().enumerate() {
            let to = self.ir.cfg.op(made).results()[i];
            self.ir.value_mut(v).replace_all_uses(to);
        }
        self.erase();
        Ok(made)
    }

    /// 复制它与 region 里的一切，副本不在任何块中，见 [`ControlFlowGraph::clone_tree`]
    pub fn clone_op(&mut self, map: &mut Mapping) -> OpId {
        let op = self.id;
        self.ir.keep(|cfg, table| {
            let made = cfg.clone_tree(op, map);
            if let Some(t) = table {
                for o in cfg.op(made).preorder() {
                    t.define_results(cfg, o);
                    t.add_uses(cfg, o);
                    cfg.op(o).regions().iter().flat_map(|&r| cfg.region(r).blocks()).for_each(|&b| t.define_args(cfg, b, 0));
                }
            }
            made
        })
    }
}

// ---- 块与 region ----

impl BlockRef<&mut StaticSingleAssignment<'_>> {
    /// 末尾添一个参数
    pub fn add_arg(&mut self, ty: Ty, loc: Option<Sym>) -> ValueId {
        self.insert_arg(self.ir.cfg.block(self.id).args().len(), ty, loc)
    }

    /// 添一个参数，作第 `i` 个
    pub fn insert_arg(&mut self, i: usize, ty: Ty, loc: Option<Sym>) -> ValueId {
        let b = self.id;
        self.ir.keep(|cfg, table| {
            let v = cfg.block_mut(b).insert_arg(i, ty, loc);
            if let Some(t) = table {
                t.define_args(cfg, b, i);
            }
            v
        })
    }

    /// 删掉第 `i` 个参数
    ///
    /// # Panics
    ///
    /// 它还有人用；这时什么都没改
    pub fn erase_arg(&mut self, i: usize) {
        let b = self.id;
        let v = self.ir.cfg.block(b).args()[i];
        assert!(!self.ir.value(v).has_uses(), "要删的 {v:?} 还有人用");
        self.ir.keep(|cfg, table| {
            cfg.block_mut(b).remove_arg(i);
            if let Some(t) = table {
                t.0.take(v);
                t.define_args(cfg, b, i);
            }
        });
    }

    pub fn set_arg_loc(&mut self, i: usize, loc: Option<Sym>) {
        self.ir.cfg.block_mut(self.id).set_arg_loc(i, loc);
    }

    /// 以它为后继的都改成 `new`
    pub fn replace_all_uses(&mut self, new: BlockId) {
        self.ir.cfg.block_mut(self.id).replace_all_uses(new);
    }

    /// 里面的 op 依次搬到 `at`，块留下、为空
    pub fn splice(&mut self, at: At) {
        self.ir.cfg.block_mut(self.id).splice(at);
    }

    /// 连同里面的 op 搬到 region `r`，作第 `index` 个
    pub fn move_to(&mut self, r: RegionId, index: usize) {
        self.ir.cfg.block_mut(self.id).move_to(r, index);
    }

    /// 删掉它和里面的一切，见 [`StaticSingleAssignment::erase_blocks`]
    pub fn erase(&mut self) {
        self.ir.erase_blocks(&[self.id]);
    }
}

impl RegionRef<&mut StaticSingleAssignment<'_>> {
    /// 末尾添一个新块
    pub fn add_block(&mut self) -> BlockId {
        self.ir.cfg.region_mut(self.id).add_block()
    }

    /// 添一个新块，作第 `index` 个
    pub fn insert_block(&mut self, index: usize) -> BlockId {
        self.ir.cfg.region_mut(self.id).insert_block(index)
    }

    /// 里面的块全部搬到 region `to` 的第 `index` 个之前
    pub fn splice(&mut self, to: RegionId, index: usize) {
        self.ir.cfg.region_mut(self.id).splice(to, index);
    }

    /// 块按 `order` 重排
    pub fn reorder(&mut self, order: &[BlockId]) {
        self.ir.cfg.region_mut(self.id).reorder(order);
    }

    /// 删掉不属于任何 op 的空 region
    pub fn erase(&mut self) {
        self.ir.cfg.region_mut(self.id).erase();
    }
}

// ---- 值 ----

/// 值的句柄，同 [`OpRef`]
#[derive(Debug, Clone, Copy)]
pub struct ValueRef<S> {
    ir: S,
    id: ValueId,
}

impl<'s> ValueRef<&'s StaticSingleAssignment<'_>> {
    #[inline]
    fn data(self) -> Option<&'s ValueData> {
        self.ir.table().0.get(self.id)
    }

    /// 占位值的类型
    fn forward(self) -> Option<Ty> {
        self.ir.cfg.forwards.get(&self.id).copied()
    }

    #[inline]
    pub fn id(self) -> ValueId {
        self.id
    }

    #[inline]
    pub fn exists(self) -> bool {
        self.data().is_some() || self.forward().is_some()
    }

    /// 类型，存在定义它的地方
    #[inline]
    pub fn ty(self) -> Ty {
        match self.def() {
            Def::Result(o, i) => self.ir.op(o).data().result_types()[i as usize],
            Def::Arg(b, i) => self.ir.block(b).arg_type(i as usize),
            Def::Forward(ty) => ty,
        }
    }

    /// 在哪里定义
    #[inline]
    #[track_caller]
    pub fn def(self) -> Def {
        match self.data() {
            Some(ValueData { def: Some(def), .. }) => *def,
            data => Def::Forward(self.forward().unwrap_or_else(|| if data.is_some() { Ty::NONE } else { gone(self.id) })),
        }
    }

    /// 定义它的 op；块参数、占位值没有
    #[inline]
    pub fn defining_op(self) -> Option<OpId> {
        match self.def() {
            Def::Result(o, _) => Some(o),
            Def::Arg(..) | Def::Forward(_) => None,
        }
    }

    /// 由 op `T` 定义时取出它
    #[inline]
    pub fn defining<T: Op>(self) -> Option<T> {
        self.ir.op(self.defining_op()?).get()
    }

    /// 所在的块：定义它的 op 的块，或它是哪个块的参数
    #[inline]
    pub fn block(self) -> Option<BlockId> {
        match self.def() {
            Def::Result(o, _) => self.ir.op(o).parent_block(),
            Def::Arg(b, _) => Some(b),
            Def::Forward(_) => None,
        }
    }

    /// 各处使用，按 op 的 id、再按第几个 operand；同一个 op 可以出现多次
    #[inline]
    #[track_caller]
    pub fn uses(self) -> &'s [Use] {
        match self.data() {
            Some(d) => &d.uses,
            None if self.forward().is_some() => &[],
            None => gone(self.id),
        }
    }

    #[inline]
    pub fn has_uses(self) -> bool {
        !self.uses().is_empty()
    }
}

impl ValueRef<&mut StaticSingleAssignment<'_>> {
    pub fn set_ty(&mut self, ty: Ty) {
        match self.ir.value(self.id).def() {
            Def::Result(o, i) => self.ir.edit_op(o, |d, _| d.result_types_mut()[i as usize] = ty),
            Def::Arg(b, i) => self.ir.cfg.block_mut(b).set_arg_type(i as usize, ty),
            Def::Forward(_) => {
                self.ir.cfg.forwards.insert(self.id, ty);
            }
        }
    }

    /// 使用都改成 `new`
    pub fn replace_all_uses(&mut self, new: ValueId) {
        self.replace_uses_if(new, |_| true);
    }

    /// `pick` 选中的使用改成 `new`
    pub fn replace_uses_if(&mut self, new: ValueId, pick: impl FnMut(&Use) -> bool) {
        if new == self.id {
            return;
        }
        let old = self.id;
        let (moved, stay): (Ids<Use>, Ids<Use>) = self.ir.value(old).uses().iter().copied().partition(pick);
        if moved.is_empty() {
            return;
        }
        self.ir.keep(|cfg, table| {
            for u in &moved {
                cfg.op_mut(u.op).edit(|op, _| op.operands_mut()[u.index as usize] = new);
            }
            if let Some(t) = table {
                t.0.at_mut(old).uses = stay;
                t.tidy(old);
                moved.into_iter().for_each(|u| t.add_use(new, u));
            }
        });
    }

    /// 占位值换成真的 `value`：使用都改过去，占位值去掉
    ///
    /// # Panics
    ///
    /// 它不是占位值，或 `value` 就是它
    pub fn define(&mut self, value: ValueId) {
        assert!(matches!(self.ir.value(self.id).def(), Def::Forward(_)) && value != self.id, "{:?} 不是占位值，或换成了自己", self.id);
        self.replace_all_uses(value);
        self.ir.cfg.forwards.remove(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use alloc::vec;

    use super::*;
    use crate::{Attr, Context, DominatorTree, Slot};

    type Ssa<'c> = StaticSingleAssignment<'c>;

    /// 查得到的一切：每个值的定义与使用
    fn table(s: &Ssa<'_>) -> Vec<(ValueId, Def, Vec<Use>)> {
        s.all_values().map(|v| (v, s.value(v).def(), s.value(v).uses().to_vec())).collect()
    }

    /// 边改边维护的表，与从图重新建的逐项相同
    fn check(ssa: &Ssa<'_>) {
        // 副本不带缓存
        let mut copy = ssa.cfg().clone();
        let built = Ssa::new(&mut copy);
        assert_eq!(table(ssa), table(&built));
        assert!(ssa.undefined().eq(built.undefined()));
    }

    fn exec() -> MultiThreadExecutor {
        MultiThreadExecutor::default()
    }

    /// 只借一个
    fn lend(ssa: &mut Ssa<'_>, op: OpId) -> ControlFlowGraph {
        ssa.lend(&[op], &exec()).remove(0).take().unwrap()
    }

    /// 在块 `b` 里随机改 `steps` 步，由 `seed` 决定；`forget` 时每步之前丢掉缓存
    fn scramble(ssa: &mut Ssa<'_>, b: BlockId, seed: u64, steps: usize, forget: bool) {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut below = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 20) as usize % n
        };
        for _ in 0..steps {
            if forget {
                ssa.cfg.table.take();
            }
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let mut values = ssa.block(b).args().to_vec();
            values.extend(ops.iter().flat_map(|&o| ssa.op(o).results()));
            if ops.is_empty() || values.is_empty() {
                let v = ssa.block_mut(b).add_arg(Ty::I32, None);
                add(ssa, b, v, v);
                continue;
            }
            let (o, v, w) = (ops[below(ops.len())], values[below(values.len())], values[below(values.len())]);
            let (n, args) = (ssa.op(o).operands().len(), ssa.block(b).args().len());
            match below(11) {
                0 | 1 => {
                    add(ssa, b, v, w);
                }
                2 if n > 0 => ssa.op_mut(o).set_operand(below(n), v),
                3 => ssa.value_mut(v).replace_all_uses(w),
                4 => ssa.value_mut(v).replace_uses_if(w, |u| u.index == 0),
                5 if ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses()) => ssa.op_mut(o).erase(),
                6 => {
                    ssa.block_mut(b).insert_arg(below(args + 1), Ty::I32, None);
                }
                7 if args > 0 => {
                    let i = below(args);
                    if !ssa.value(ssa.block(b).args()[i]).has_uses() {
                        ssa.block_mut(b).erase_arg(i);
                    }
                }
                8 => {
                    let copy = ssa.op_mut(o).clone_op(&mut Mapping::new());
                    ssa.op_mut(copy).insert(At::Start(b));
                }
                9 => ssa.op_mut(o).set_operand_group(below(2), &[v, w, v]),
                10 if n > 0 => ssa.op_mut(o).erase_operands(&[below(n)]),
                _ => {}
            }
        }
    }

    fn panics(ssa: &Ssa<'_>, f: impl FnOnce(&mut Ssa<'_>)) -> bool {
        let mut copy = ssa.cfg().clone();
        let mut c = Ssa::new(&mut copy);
        let failed = catch_unwind(AssertUnwindSafe(|| f(&mut c))).is_err();
        // 查出问题时什么都没改
        check(&c);
        assert_eq!(c.cfg().all_ops().count(), ssa.cfg().all_ops().count());
        failed
    }

    /// `t.<NAME>`：任意个 operand 分两组，任意个结果一组，一个可缺的 property，几个 region
    #[derive(Debug, Default, Clone, PartialEq)]
    struct Node<const ADD: bool> {
        a: Vec<ValueId>,
        b: Vec<ValueId>,
        tys: Vec<Ty>,
        value: Option<Attr>,
        succ: Vec<BlockId>,
        regions: usize,
    }

    type Add = Node<true>;
    type Call = Node<false>;

    impl<const ADD: bool> Op for Node<ADD> {
        const NAME: &str = if ADD { "add" } else { "call" };
        const DIALECT: &str = "t";
        const SLOTS: &[Slot] = &[Slot::prop("value")];
        const SEGMENTS: [bool; 2] = [true, false];

        fn from_op(op: &Operation, ctx: &Context) -> Option<Self> {
            let ok = ctx.sym_str(op.name()).strip_prefix("t.") == Some(Self::NAME) && op.group_sizes(Part::Operands).len() == 2;
            ok.then(|| Self {
                a: op.operand_group(0).to_vec(),
                b: op.operand_group(1).to_vec(),
                tys: op.result_types().to_vec(),
                value: op.prop_at(0),
                succ: op.successors().to_vec(),
                regions: op.group_sizes(Part::Regions).iter().sum::<u32>() as usize,
            })
        }

        fn to_op(&self, ctx: &Context) -> Operation {
            let name = if ADD { "t.add" } else { "t.call" };
            let sizes = AttrData::DenseArray { elem: Ty::I32, values: Box::from([self.a.len() as i64, self.b.len() as i64]) };
            Operation::new(ctx.sym(name))
                .with_operands(self.a.iter().copied())
                .with_operands(self.b.iter().copied())
                .with_results(self.tys.iter().copied())
                .with_successors(self.succ.iter().copied())
                .with_regions(self.regions)
                .with_prop(self.value)
                .with_prop(Some(ctx.attr(sizes)))
        }
    }

    const KIND: u32 = 3;

    fn put(ssa: &mut Ssa<'_>, t: &impl Op, b: BlockId) -> OpId {
        let mut op = t.to_op(ssa.ctx());
        op.set_kind(Some(KIND));
        let o = ssa.create(op);
        ssa.op_mut(o).insert(At::End(b));
        o
    }

    fn add(ssa: &mut Ssa<'_>, b: BlockId, x: ValueId, y: ValueId) -> OpId {
        put(ssa, &Add { a: vec![x], b: vec![y], tys: vec![Ty::I32], ..Default::default() }, b)
    }

    /// 顶层一个函数，一个块，两个参数：`s = x + y; t = s + s`。返回（函数，块，s，t）
    fn function(ssa: &mut Ssa<'_>) -> (OpId, BlockId, OpId, OpId) {
        let top = ssa.cfg().top();
        let f = put(ssa, &Call { regions: 1, ..Default::default() }, top);
        let r = ssa.op(f).regions()[0];
        let b = ssa.region_mut(r).add_block();
        let (x, y) = (ssa.block_mut(b).add_arg(Ty::I32, None), ssa.block_mut(b).add_arg(Ty::I32, None));
        let s = add(ssa, b, x, y);
        let v = ssa.op(s).results()[0];
        let t = add(ssa, b, v, v);
        (f, b, s, t)
    }

    fn setup() -> (ControlFlowGraph, (OpId, BlockId, OpId, OpId)) {
        let ctx = Context::new();
        ctx.declare_slots(KIND, Add::SLOTS, Add::SEGMENTS);
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = Ssa::new(&mut cfg);
        let f = function(&mut ssa);
        check(&ssa);
        (cfg, f)
    }

    #[test]
    fn defs_and_uses() {
        let (mut cfg, (f, b, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let [x, y] = *ssa.block(b).args() else { panic!() };
        let v = ssa.op(s).results()[0];
        assert_eq!(ssa.value(v).uses(), &[Use { op: t, index: 0 }, Use { op: t, index: 1 }]);
        assert_eq!((ssa.value(v).defining_op(), ssa.value(x).defining_op(), ssa.value(x).block()), (Some(s), None, Some(b)));
        assert_eq!((ssa.op(s).name(), ssa.op(s).dialect(), ssa.op(s).is::<Add>(), ssa.op(s).is::<Call>()), ("t.add", "t", true, false));
        assert!(ssa.value(v).defining::<Add>().is_some_and(|a| a.a == [x]) && ssa.value(v).defining::<Call>().is_none());
        ssa.op_mut(t).set_operand(1, x);
        ssa.op_mut(s).replace_operand(y, x);
        check(&ssa);
        assert_eq!((ssa.value(v).uses().len(), ssa.value(x).uses().len(), ssa.value(y).has_uses()), (1, 3, false));
        ssa.value_mut(x).replace_uses_if(y, |u| u.op == s);
        check(&ssa);
        assert_eq!((ssa.op(s).operands(), ssa.op(t).operands()), (&[y, y][..], &[v, x][..]));
        ssa.value_mut(v).set_ty(Ty::I64);
        ssa.value_mut(x).set_ty(Ty::I8);
        assert_eq!((ssa.value(v).ty(), ssa.value(x).ty(), ssa.value(y).ty()), (Ty::I64, Ty::I8, Ty::I32));
        assert_eq!((ssa.cfg().op(s).data().result_types(), ssa.cfg().block(b).arg_type(0)), (&[Ty::I64][..], Ty::I8), "类型存在图里");
        assert_eq!(ssa.op(f).preorder().count(), 3);
    }

    /// 还有人用的删不掉，而且什么都不改；一起删则可以
    #[test]
    fn erasing() {
        let (mut cfg, (f, b, s, t)) = setup();
        let ssa = Ssa::new(&mut cfg);
        assert!(panics(&ssa, |c| c.op_mut(s).erase()), "结果还有人用");
        assert!(panics(&ssa, |c| c.block_mut(b).erase_arg(0)), "参数还有人用");
        assert!(panics(&ssa, |c| c.op_mut(s).erase_results(&[0])));
        for ops in [vec![s, t], vec![t], vec![f]] {
            let mut copy = ssa.cfg().clone();
            let mut c = Ssa::new(&mut copy);
            c.erase_ops(&ops);
            check(&c);
            assert!(!c.op(ops[0]).exists());
        }
        let mut copy = ssa.cfg().clone();
        let mut c = Ssa::new(&mut copy);
        c.block_mut(b).erase();
        check(&c);
        assert_eq!((c.cfg().all_ops().count(), c.all_values().count()), (1, 0));
        // 换掉再删
        let mut copy = ssa.cfg().clone();
        let mut c = Ssa::new(&mut copy);
        let x = c.block(b).args()[0];
        c.op_mut(s).replace(&[x]);
        check(&c);
        assert_eq!(c.op(t).operands(), &[x, x]);
    }

    #[test]
    fn arguments() {
        let (mut cfg, (_, b, s, _)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let y = ssa.block(b).args()[1];
        let v = ssa.block_mut(b).insert_arg(0, Ty::F32, None);
        check(&ssa);
        assert_eq!((ssa.value(v).def(), ssa.value(y).def()), (Def::Arg(b, 0), Def::Arg(b, 2)));
        ssa.block_mut(b).erase_arg(0);
        check(&ssa);
        assert_eq!((ssa.value(v).exists(), ssa.value(y).def()), (false, Def::Arg(b, 1)));
        assert_eq!(ssa.op(s).operands()[1], y);
    }

    /// 改个数的：分组与分段属性跟着变
    #[test]
    fn groups_and_segments() {
        let (mut cfg, (_, b, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let [x, y] = *ssa.block(b).args() else { panic!() };
        let segments = |ssa: &Ssa<'_>, o: OpId| match ssa.op(o).data().prop(ssa.ctx(), "operandSegmentSizes").map(|a| ssa.ctx().attr_data(a)) {
            Some(AttrData::DenseArray { values, .. }) => values.to_vec(),
            other => panic!("{other:?}"),
        };
        ssa.op_mut(t).set_operand_group(0, &[x, y, x]);
        check(&ssa);
        assert_eq!((segments(&ssa, t), ssa.op(t).data().operand_group(0)), (vec![3, 1], &[x, y, x][..]));
        ssa.op_mut(t).erase_operands(&[3, 0, 3]);
        check(&ssa);
        assert_eq!((segments(&ssa, t), ssa.op(t).operands()), (vec![2, 0], &[y, x][..]));
        let m = put(&mut ssa, &Call { tys: vec![Ty::I8, Ty::I16, Ty::I32], ..Default::default() }, b);
        let r = ssa.op(m).results().to_vec();
        ssa.op_mut(m).erase_results(&[1]);
        check(&ssa);
        assert_eq!((ssa.op(m).results(), ssa.op(m).data().result_types()), (&[r[0], r[2]][..], &[Ty::I8, Ty::I32][..]));
        assert_eq!(ssa.value(r[2]).def(), Def::Result(m, 1));
        assert!(ssa.op(s).exists());
        #[cfg(debug_assertions)]
        assert!(catch_unwind(AssertUnwindSafe(|| ssa.op_mut(t).edit(|o, _| o.operands_mut().clear()))).is_err(), "edit 不许改 operand");
    }

    #[test]
    fn update_in_place() {
        let (mut cfg, (_, b, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let y = ssa.block(b).args()[1];
        let v = ssa.op(t).results()[0];
        let mut new: Add = ssa.op(t).get().unwrap();
        (new.a, new.tys, new.value) = (vec![y, y], vec![Ty::I64], Some(Attr::UNIT));
        ssa.op_mut(t).update(&new).unwrap();
        check(&ssa);
        assert_eq!((ssa.op(t).get::<Add>(), ssa.op(t).results(), ssa.op(t).data().kind()), (Some(new.clone()), &[v][..], Some(KIND)));
        assert_eq!(ssa.value(v).ty(), Ty::I64);
        // 合不上的不做任何改动
        let before = ssa.op(t).data().clone();
        new.tys.push(Ty::I8);
        assert_eq!(ssa.op_mut(t).update(&new).unwrap_err().why, "结果的分组不同");
        assert_eq!(ssa.op_mut(t).update(&Call::default()).unwrap_err().why, "不是同一种 op");
        assert_eq!(ssa.op_mut(t).update(&Add { tys: vec![Ty::I8], regions: 1, ..Default::default() }).unwrap_err().why, "region 的分组不同");
        assert_eq!(ssa.op(t).data(), &before);
        // 后继也换，个数可变
        let r = ssa.block(b).parent().unwrap();
        let (p, q) = (ssa.region_mut(r).add_block(), ssa.region_mut(r).add_block());
        ssa.op_mut(t).update(&Add { a: vec![y], tys: vec![Ty::I32], succ: vec![p, q], ..Default::default() }).unwrap();
        check(&ssa);
        assert_eq!((ssa.block(b).successors(), ssa.block(q).preds()), (&[p, q][..], &[Use { op: t, index: 1 }][..]));
        assert!(DominatorTree::new(ssa.cfg(), r).dominates(b, q) && ssa.op(s).exists());
    }

    #[test]
    fn rewrite_into_another() {
        let (mut cfg, (f, b, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let [x, y] = *ssa.block(b).args() else { panic!() };
        let new = ssa.op_mut(s).rewrite(&Call { a: vec![y], b: vec![x], tys: vec![Ty::I32], ..Default::default() }, Some(9)).unwrap();
        check(&ssa);
        assert!(ssa.block(b).ops().eq([new, t]) && ssa.op(new).is::<Call>() && !ssa.op(s).exists());
        assert_eq!((ssa.op(t).operands()[0], ssa.op(new).data().kind()), (ssa.op(new).results()[0], Some(9)));
        // region 搬过去；换了名字又没给编号的，不沿用旧编号
        let g = ssa.op_mut(f).rewrite(&Add { regions: 1, ..Default::default() }, None).unwrap();
        check(&ssa);
        assert_eq!((ssa.block(b).parent_op(), ssa.op(g).data().kind()), (Some(g), None));
        assert_eq!(ssa.op_mut(t).rewrite(&Call::default(), None).unwrap_err().why, "结果的个数不同");
        assert_eq!(ssa.op_mut(g).rewrite(&Call::default(), None).unwrap_err().why, "region 的分组不同");
        check(&ssa);
    }

    #[test]
    fn cloning() {
        let (mut cfg, (f, b, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let mut map = Mapping::new();
        let g = ssa.op_mut(f).clone_op(&mut map);
        check(&ssa);
        let nb = map.block(b);
        assert_eq!((ssa.block(nb).parent_op(), ssa.block(nb).args().len()), (Some(g), 2));
        let v = ssa.op(map.op(s).unwrap()).results()[0];
        assert_eq!(ssa.op(map.op(t).unwrap()).operands(), &[v, v]);
        // 单个 op：外面的值照 map 换
        let (x, y) = (ssa.block(b).args()[0], ssa.block(b).args()[1]);
        let mut map = Mapping::new();
        map.map_value(x, y);
        let c = ssa.op_mut(s).clone_op(&mut map);
        check(&ssa);
        assert_eq!((ssa.op(c).operands(), ssa.op(c).parent_block()), (&[y, y][..], None));
    }

    #[test]
    fn placeholders() {
        let (mut cfg, (_, b, s, _)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let p = ssa.forward(Ty::I32);
        let u = add(&mut ssa, b, p, p);
        check(&ssa);
        assert!(ssa.undefined().eq([p]) && ssa.value(p).ty() == Ty::I32);
        let v = ssa.op(s).results()[0];
        ssa.value_mut(p).define(v);
        check(&ssa);
        assert_eq!((ssa.op(u).operands(), ssa.undefined().count()), (&[v, v][..], 0));
        let w = ssa.op(u).results()[0];
        assert!(panics(&ssa, |c| c.value_mut(v).define(w)), "不是占位值");
    }

    /// 图借出去，各线程各建各的表、各改各的：归还后从图建的表仍完整，id 不变
    #[test]
    fn lend_across_threads() {
        let (mut cfg, first) = setup();
        let mut fs = vec![first];
        let mut ssa = Ssa::new(&mut cfg);
        fs.extend((0..60).map(|_| function(&mut ssa)));
        let heads: Vec<OpId> = fs.iter().map(|f| f.0).collect();
        let loans = ssa.lend(&heads, &exec());
        let kids: Vec<ControlFlowGraph> = std::thread::scope(|s| {
            let hs: Vec<_> = loans
                .into_iter()
                .zip(&fs)
                .map(|(l, &(_, b, x, y))| {
                    s.spawn(move || {
                        let mut kid = l.take().unwrap();
                        let mut k = Ssa::new(&mut kid);
                        let v = k.op(x).results()[0];
                        add(&mut k, b, v, v);
                        k.op_mut(y).erase();
                        check(&k);
                        kid
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(ssa.all_values().count(), 0, "都借出去了");
        kids.into_iter().for_each(|k| ssa.unlend(k).unwrap());
        check(&ssa);
        assert_eq!((ssa.undefined().count(), ssa.all_values().count()), (0, fs.len() * 4));
        assert!(ssa.block(ssa.cfg().top()).ops().eq(fs.iter().map(|f| f.0)));
        assert!(fs.iter().all(|f| ssa.block(f.1).len() == 2 && !ssa.op(f.3).exists()));
    }

    /// 并进来的图带着表时直接并表；归还时本图没有表就不建，否则分批借还时每批都要走一遍全图
    #[test]
    fn tables_follow_merges() {
        let (mut cfg, _) = setup();
        let forks: Vec<ControlFlowGraph> = (0..4)
            .map(|i| {
                let mut fork = cfg.fork();
                let mut f = Ssa::new(&mut fork);
                function(&mut f);
                // 有的查过、有的没查过
                if i % 2 == 0 {
                    f.all_values().for_each(drop);
                }
                fork
            })
            .collect();
        let top = cfg.top();
        for fork in forks {
            cfg.absorb(fork, top);
            assert!(cfg.table.is_some());
            check(&Ssa::new(&mut cfg));
        }
        let mut ssa = Ssa::new(&mut cfg);
        let op = ssa.block(top).first_op().unwrap();
        let mut kid = lend(&mut ssa, op);
        check(&Ssa::new(&mut kid));
        ssa.unlend(kid).unwrap();
        assert!(!ssa.cfg.table.is_some(), "没有为归还重建");
        check(&ssa);
        // 借出期间本图查过，归还的就并进来
        let kid = lend(&mut ssa, op);
        check(&ssa);
        ssa.unlend(kid).unwrap();
        assert!(ssa.cfg.table.is_some());
        check(&ssa);
    }

    /// 能在线程间传、能同时读
    #[test]
    fn crosses_threads() {
        fn both<T: Send + Sync>() {}
        both::<ControlFlowGraph>();
        both::<Ssa<'_>>();
        both::<Loan<'_>>();
        both::<ValueRef<&Ssa<'_>>>();
    }

    /// 查到的内容、改出的图，与缓存在不在无关
    #[test]
    fn same_without_cache() {
        for seed in 1..60 {
            let run = |forget: bool| {
                let (mut cfg, (f, b, ..)) = setup();
                let mut ssa = Ssa::new(&mut cfg);
                scramble(&mut ssa, b, seed, 150, forget);
                check(&ssa);
                let ops: Vec<_> = ssa.op(f).preorder().map(|o| (o, ssa.op(o).operands().to_vec(), ssa.op(o).results().to_vec())).collect();
                (ops, table(&ssa))
            };
            assert_eq!(run(false), run(true), "seed {seed}");
        }
    }

    /// 几个线程同时第一次查：撞上建表时看到的都对，而且是同一份
    #[test]
    fn first_query_races() {
        let (mut cfg, (_, b, ..)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        for round in 1..80 {
            scramble(&mut ssa, b, round, 20, false);
            let want = table(&ssa);
            ssa.cfg.table.take();
            let start = std::sync::Barrier::new(8);
            let seen: Vec<(usize, _)> = std::thread::scope(|s| {
                let run = || {
                    start.wait();
                    (core::ptr::from_ref(ssa.table()).addr(), table(&ssa))
                };
                let hs: Vec<_> = (0..8).map(|_| s.spawn(run)).collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            assert!(seen.iter().all(|x| x.0 == seen[0].0 && x.1 == want), "第 {round} 轮");
        }
    }

    /// 几轮“借出、各线程随机改、乱序归还”，与单线程依次做的结果逐项相同
    #[test]
    fn parallel_edits_match_serial() {
        const N: usize = 48;
        let run = |threads: usize| {
            let (mut cfg, first) = setup();
            let mut ssa = Ssa::new(&mut cfg);
            let mut fs = vec![first];
            fs.extend((1..N).map(|_| function(&mut ssa)));
            for round in 0..5 {
                let heads: Vec<OpId> = fs.iter().map(|f| f.0).collect();
                let mut jobs: Vec<Vec<_>> = (0..threads).map(|_| Vec::new()).collect();
                for (i, l) in ssa.lend(&heads, &exec()).into_iter().enumerate() {
                    jobs[i % threads].push((i, l));
                }
                let kids: Vec<ControlFlowGraph> = std::thread::scope(|s| {
                    let fs = &fs;
                    let work = |job: Vec<(usize, Loan<'_>)>| {
                        let edit = |(i, l): (usize, Loan<'_>)| {
                            let mut kid = l.take().unwrap();
                            let mut k = Ssa::new(&mut kid);
                            scramble(&mut k, fs[i].1, (round * N + i) as u64 + 1, 60, false);
                            check(&k);
                            kid
                        };
                        job.into_iter().map(edit).collect::<Vec<_>>()
                    };
                    let hs: Vec<_> = jobs.into_iter().map(|job| s.spawn(move || work(job))).collect();
                    hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
                });
                // 归还的次序随线程数而变
                kids.into_iter().for_each(|k| ssa.unlend(k).unwrap());
                check(&ssa);
            }
            table(&ssa)
        };
        let serial = run(1);
        assert!(serial.len() > N * 4);
        assert!([2, 7, 16].iter().all(|&n| run(n) == serial));
    }

    /// 借来的图里再借：里层在别的线程上改，逐层归还
    #[test]
    fn nested_lending() {
        let (mut cfg, _) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let top = ssa.cfg().top();
        let module = put(&mut ssa, &Call { regions: 1, ..Default::default() }, top);
        let r = ssa.op(module).regions()[0];
        let body = ssa.region_mut(r).add_block();
        let fs: Vec<_> = (0..12).map(|_| function(&mut ssa)).collect();
        fs.iter().for_each(|f| ssa.op_mut(f.0).move_to(At::End(body)));
        let mut outer = lend(&mut ssa, module);
        let inner = outer.op(fs[0].2).results()[0];
        assert!(!ssa.value(inner).exists(), "借出去的查不到");
        std::thread::scope(|s| {
            let outer = &mut outer;
            s.spawn(move || {
                let mut o = Ssa::new(outer);
                let heads: Vec<OpId> = fs.iter().map(|f| f.0).collect();
                let loans = o.lend(&heads, &exec());
                let kids: Vec<ControlFlowGraph> = std::thread::scope(|s| {
                    let edit = |(l, b): (Loan<'_>, BlockId)| {
                        let mut kid = l.take().unwrap();
                        scramble(&mut Ssa::new(&mut kid), b, crate::Id::index(b).into(), 40, false);
                        kid
                    };
                    let hs: Vec<_> = loans.into_iter().zip(&fs).map(|(l, f)| s.spawn(move || edit((l, f.1)))).collect();
                    hs.into_iter().map(|h| h.join().unwrap()).collect()
                });
                kids.into_iter().for_each(|k| o.unlend(k).unwrap());
                check(&o);
            });
        });
        ssa.unlend(outer).unwrap();
        check(&ssa);
        assert_eq!((ssa.block(body).len(), ssa.undefined().count()), (12, 0));
    }

    /// 各线程在自己的段里建，占位值也带过来，合并后都查得到
    #[test]
    fn fork_on_threads() {
        let (mut cfg, _) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        check(&ssa);
        let parts: Vec<_> = std::thread::scope(|s| {
            let ssa = &ssa;
            let build = || {
                let mut part = ssa.fork();
                let mut p = Ssa::new(&mut part);
                for _ in 0..20 {
                    function(&mut p);
                }
                let hole = p.forward(Ty::I8);
                let top = p.cfg().top();
                let user = add(&mut p, top, hole, hole);
                check(&p);
                (part, hole, user)
            };
            let hs: Vec<_> = (0..8).map(|_| s.spawn(build)).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let top = ssa.cfg().top();
        for (part, hole, user) in parts {
            ssa.absorb(part, top);
            assert_eq!((ssa.value(hole).ty(), ssa.value(hole).uses().len()), (Ty::I8, 2));
            let v = ssa.op(user).results()[0];
            assert!(ssa.value(v).defining_op() == Some(user));
            check(&ssa);
        }
        assert_eq!((ssa.undefined().count(), ssa.block(top).len()), (8, 1 + 8 * 21));
    }

    /// 绕过它直接改图，缓存就作废：每种改法单独查
    #[test]
    fn direct_edits_show() {
        type Edit = fn(&mut ControlFlowGraph, (OpId, BlockId, OpId, OpId));
        let edits: [Edit; 6] = [
            |c, (_, _, _, t)| c.op_mut(t).edit(|op, _| op.operands_mut().truncate(1)),
            |c, (_, b, ..)| {
                c.block_mut(b).insert_arg(0, Ty::I8, None);
            },
            |c, (_, b, ..)| {
                c.block_mut(b).remove_arg(1);
            },
            |c, (_, _, _, t)| c.op_mut(t).erase(),
            |c, _| {
                c.create(Operation::default().with_result(Ty::I8));
            },
            |c, (f, ..)| {
                c.clone_tree(f, &mut Mapping::new());
            },
        ];
        for (i, edit) in edits.into_iter().enumerate() {
            let (mut cfg, f) = setup();
            let before = table(&Ssa::new(&mut cfg));
            edit(&mut cfg, f);
            let ssa = Ssa::new(&mut cfg);
            check(&ssa);
            assert_ne!(table(&ssa), before, "第 {i} 种");
        }
    }

    /// 占位值在图里，换一个 `StaticSingleAssignment`、缓存作废都不丢；没人用也在
    #[test]
    fn placeholders_stay() {
        let (mut cfg, (func, _, _, t)) = setup();
        let hole = Ssa::new(&mut cfg).forward(Ty::I8);
        let mut ssa = Ssa::new(&mut cfg);
        assert!(ssa.undefined().eq([hole]) && ssa.value(hole).uses().is_empty());
        let kid = lend(&mut ssa, func);
        ssa.unlend(kid).unwrap();
        ssa.op_mut(t).set_operand(0, hole);
        cfg.op_mut(t).edit(|_, _| ());
        let mut ssa = Ssa::new(&mut cfg);
        assert_eq!((ssa.value(hole).ty(), ssa.value(hole).uses()), (Ty::I8, &[Use { op: t, index: 0 }][..]));
        // 占位值算外面的值，用着它的借不出
        assert!(ssa.lend(&[func], &exec()).remove(0).take().is_err());
        ssa.op_mut(t).erase();
        assert!(ssa.value(hole).exists() && ssa.undefined().eq([hole]));
        check(&ssa);
    }

    /// 改到一半 panic：不留过期的内容
    #[test]
    fn panic_midway() {
        let (mut cfg, (_, _, s, t)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        check(&ssa);
        let r = catch_unwind(AssertUnwindSafe(|| {
            ssa.op_mut(t).edit(|op, _| {
                op.operands_mut().clear();
                panic!("中途");
            })
        }));
        assert!(r.is_err());
        assert!(!ssa.value(ssa.op(s).results()[0]).has_uses());
        check(&ssa);
    }

    /// 直接改图而留下悬空的 operand：查得出来
    #[test]
    fn dangling_operands_show() {
        let (mut cfg, (_, _, s, t)) = setup();
        let v = cfg.op(s).results()[0];
        cfg.op_mut(s).erase();
        let ssa = Ssa::new(&mut cfg);
        assert!(ssa.undefined().eq([v]));
        assert_eq!((ssa.value(v).ty(), ssa.value(v).uses().len(), ssa.op(t).exists()), (Ty::NONE, 2, true));
    }

    /// 合并：资源也并过来，同名的由后来的顶替
    #[test]
    fn fork_and_absorb() {
        let (mut cfg, _) = setup();
        let (d, k) = (cfg.ctx().sym("builtin"), cfg.ctx().sym("blob"));
        let blob = |v: &str| crate::Resource { dialect: d, key: k, value: Box::from(v) };
        cfg.set_resource(blob("old"));
        let mut part = cfg.fork();
        let g = function(&mut Ssa::new(&mut part));
        part.set_resource(blob("new"));
        let top = cfg.top();
        cfg.absorb(part, top);
        assert_eq!((cfg.block(top).last_op(), cfg.block(top).len()), (Some(g.0), 2));
        assert_eq!((cfg.resources(), cfg.resource(d, d)), (&[blob("new")][..], None));
        assert_eq!(Ssa::new(&mut cfg).undefined().count(), 0);
    }
}
