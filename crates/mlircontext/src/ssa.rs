//! 静态单赋值 [`StaticSingleAssignment`]：由控制流图推出每个值在哪里定义、在哪里使用。
//!
//! 它借着图，期间图只能经它改，改图的同时改好这张表，所以两边总对得上。类型、位置都在图里，这里不另存。
//!
//! 句柄与 [`ControlFlowGraph`] 用同一套：只读的方法两边通用，可改的由这里另给一份。

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;

use crate::cfg::Slab;
use crate::{At, AttrData, BlockId, BlockRef, ControlFlowGraph, IdSet, Ids, Interners, Mapping, Mismatch, Op, OpId, OpRef, Operation, Part, RegionId, RegionRef, Sym, Ty, Use, ValueId};

/// 值在哪里定义
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Def {
    /// op 的第几个结果
    Result(OpId, u32),
    /// 块的第几个参数
    Arg(BlockId, u32),
    /// 占位，带着类型：读入时先用后定义的，之后由 [`ValueRef::define`] 换成真的。建表时图里找不到定义的也算，类型为
    /// [`Ty::NONE`]
    Forward(Ty),
}

#[derive(Debug, Clone)]
struct ValueData {
    def: Def,
    uses: Ids<Use>,
}

impl ValueData {
    #[inline]
    fn new(def: Def) -> Self {
        Self { def, uses: Ids::new() }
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
    values: Slab<ValueId, ValueData>,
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
    /// 走一遍图，建起各值的定义与使用；使用按 op 的 id 排。借出去的 op 不看
    pub fn new(cfg: &'c mut ControlFlowGraph) -> Self {
        let values = Self::build(cfg);
        Self { cfg, values }
    }

    fn build(cfg: &ControlFlowGraph) -> Slab<ValueId, ValueData> {
        let mut defs: Vec<(ValueId, Def)> = Vec::new();
        for o in cfg.all_ops() {
            defs.extend((0..).zip(cfg.op(o).results()).map(|(i, &v)| (v, Def::Result(o, i))));
        }
        for b in cfg.all_blocks() {
            defs.extend((0..).zip(cfg.block(b).args()).map(|(i, &v)| (v, Def::Arg(b, i))));
        }
        let mut values = Slab::gather(defs, |_, def| ValueData::new(def));
        for op in cfg.all_ops() {
            for (index, &v) in (0..).zip(cfg.op(op).operands()) {
                if values.get(v).is_none() {
                    values.put(v, ValueData::new(Def::Forward(Ty::NONE)));
                }
                values.at_mut(v).uses.push(Use { op, index });
            }
        }
        values
    }

    /// 把图交给 `f` 随意改（如 [`lend_many`](ControlFlowGraph::lend_many) 再 [`unlend`](ControlFlowGraph::unlend)），
    /// 之后重新建表，结果同 [`new`](Self::new)：使用按 op 的 id 排，占位值不留类型，没人用的占位值不在了。
    /// 每次都走一遍整张图，零星的改动用 [`op_mut`](Self::op_mut) 等
    ///
    /// # Panics
    ///
    /// 只在 `f` panic 时。这时图停在 `f` 改到的地方，表是空的，查任何值都会 panic，不会给出过期的内容；
    /// 接住 panic 后要接着用，先 `with_cfg(|_| ())` 重建
    pub fn with_cfg<R>(&mut self, f: impl FnOnce(&mut ControlFlowGraph) -> R) -> R {
        self.values = Slab::new();
        let r = f(self.cfg);
        self.values = Self::build(self.cfg);
        r
    }

    /// 它引用的控制流图，只读
    #[inline]
    pub fn cfg(&self) -> &ControlFlowGraph {
        self.cfg
    }

    /// 所有的值，按 id
    pub fn all_values(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().map(|(seg, i, _)| ValueId::at(seg, i))
    }

    /// 还没定义的占位值
    pub fn undefined(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().filter(|x| matches!(x.2.def, Def::Forward(_))).map(|(seg, i, _)| ValueId::at(seg, i))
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
        let id = self.cfg.create(op);
        self.record_results(id);
        self.record_uses(id);
        id
    }

    /// 占位值：读到使用而定义还没读到时用
    pub fn forward(&mut self, ty: Ty) -> ValueId {
        let v = self.cfg.new_value();
        self.values.put(v, ValueData::new(Def::Forward(ty)));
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

    /// 给刚建的 op 的各结果建项
    fn record_results(&mut self, op: OpId) {
        for (i, &v) in (0..).zip(self.cfg.op(op).results()) {
            self.values.put(v, ValueData::new(Def::Result(op, i)));
        }
    }

    /// 给 op 的各 operand 记一处使用
    fn record_uses(&mut self, op: OpId) {
        for (index, &v) in (0..).zip(self.cfg.op(op).operands()) {
            self.values.at_mut(v).uses.push(Use { op, index });
        }
    }

    fn drop_use(&mut self, v: ValueId, u: Use) {
        let uses = &mut self.values.at_mut(v).uses;
        // 两头一起找：倒着删的在后面，顺着删的在前面
        let n = uses.len();
        let at = (0..n.div_ceil(2)).find_map(|i| [n - 1 - i, i].into_iter().find(|&k| uses[k] == u)).expect("operand 与使用表对不上");
        uses.remove(at);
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
        if let [op] = *all {
            // 多数是单独一个 op，不必建集合
            values.iter().for_each(|&v| assert!(self.value(v).uses().iter().all(|u| u.op == op), "要删的 {v:?} 还有人用"));
            for i in 0..self.op(op).operands().len() {
                self.drop_use(self.cfg.op(op).operands()[i], Use { op, index: i as u32 });
            }
        } else {
            let gone: IdSet<OpId> = all.iter().copied().collect();
            values.iter().for_each(|&v| assert!(self.value(v).uses().iter().all(|u| gone.contains(&u.op)), "要删的 {v:?} 还有人用"));
            // 每个被用到的值只扫一遍使用表：许多 op 用同一个值时，逐处去掉是平方级
            let used: IdSet<ValueId> = all.iter().flat_map(|&o| self.op(o).operands()).copied().collect();
            for v in used {
                self.values.at_mut(v).uses.retain(|u| !gone.contains(&u.op));
            }
        }
        for v in values {
            self.values.take(v);
        }
        self.cfg.erase_checked(roots, all, blocks);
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
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Operation, &Interners) -> R) -> R {
        self.ir.cfg.op_mut(self.id).edit(|op, itn| {
            #[cfg(debug_assertions)]
            let before = (op.operands().to_vec(), op.results().to_vec(), op.result_types().to_vec());
            let out = f(op, itn);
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
        self.ir.values.at_mut(v).uses.push(u);
        self.ir.drop_use(old, u);
        self.ir.cfg.op_mut(self.id).edit(|op, _| op.operands_mut()[i] = v);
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
            for i in 0..self.ir.cfg.op(op).operands().len() {
                self.ir.drop_use(self.ir.cfg.op(op).operands()[i], Use { op, index: i as u32 });
            }
            self.ir.cfg.op_mut(op).edit(|d, _| *d.operands_mut() = vs.into());
            self.ir.record_uses(op);
        }
        self.ir.cfg.op_mut(op).edit(|d, _| d.set_group_sizes(Part::Operands, groups.iter().copied()));
    }

    /// 分组变了之后，分段属性（有且项数对得上时）跟着改，通用格式据此写出
    fn sync_segments(&mut self, part: Part) {
        let name = if part == Part::Operands { "operandSegmentSizes" } else { "resultSegmentSizes" };
        self.ir.cfg.op_mut(self.id).edit(|d, itn| {
            let Some(k) = d.prop_index(itn, name) else { return };
            let sizes: Box<[i64]> = d.group_sizes(part).iter().map(|&n| n.into()).collect();
            if let Some(AttrData::DenseArray { elem, values }) = d.prop_at(k).map(|a| itn.attr_data(a))
                && values.len() == sizes.len()
            {
                let new = AttrData::DenseArray { elem: *elem, values: sizes };
                d.props_mut()[k] = Some(itn.attr(new));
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
        self.ir.cfg.op_mut(op).edit(|d, _| {
            for &i in idxs.iter().rev() {
                d.results_mut().remove(i);
                d.result_types_mut().remove(i);
            }
            d.set_group_sizes(Part::Results, sizes);
        });
        for v in gone {
            self.ir.values.take(v);
        }
        for (i, &v) in (0..).zip(self.ir.cfg.op(op).results()) {
            self.ir.values.at_mut(v).def = Def::Result(op, i);
        }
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
        let new = new.to_op(self.ir.cfg().interners());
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
        self.ir.cfg.op_mut(op).edit(|d, _| {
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
        let mut new = new.to_op(self.ir.cfg().interners());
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
        let made = self.ir.cfg.clone_tree(self.id, map);
        let old: Vec<OpId> = self.ir.op(self.id).preorder().collect();
        let copies: Vec<OpId> = old.iter().map(|&o| map.op(o).expect("刚复制的")).collect();
        // 值先都建好项，再记使用：使用可以排在定义前面
        for (&o, &copy) in old.iter().zip(&copies) {
            self.ir.record_results(copy);
            for &b in self.ir.cfg.op(o).regions().iter().flat_map(|&r| self.ir.cfg.region(r).blocks()) {
                let to = map.block(b);
                for (i, &v) in (0..).zip(self.ir.cfg.block(to).args()) {
                    self.ir.values.put(v, ValueData::new(Def::Arg(to, i)));
                }
            }
        }
        for copy in copies {
            self.ir.record_uses(copy);
        }
        made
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
        let v = self.ir.cfg.block_mut(self.id).insert_arg(i, ty, loc);
        self.ir.values.put(v, ValueData::new(Def::Arg(self.id, i as u32)));
        self.renumber_args(i + 1);
        v
    }

    /// 删掉第 `i` 个参数
    ///
    /// # Panics
    ///
    /// 它还有人用；这时什么都没改
    pub fn erase_arg(&mut self, i: usize) {
        let v = self.ir.cfg.block(self.id).args()[i];
        assert!(!self.ir.value(v).has_uses(), "要删的 {v:?} 还有人用");
        self.ir.cfg.block_mut(self.id).remove_arg(i);
        self.ir.values.take(v);
        self.renumber_args(i);
    }

    pub fn set_arg_loc(&mut self, i: usize, loc: Option<Sym>) {
        self.ir.cfg.block_mut(self.id).set_arg_loc(i, loc);
    }

    fn renumber_args(&mut self, from: usize) {
        for (i, &v) in self.ir.cfg.block(self.id).args().iter().enumerate().skip(from) {
            self.ir.values.at_mut(v).def = Def::Arg(self.id, i as u32);
        }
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
    #[track_caller]
    fn data(self) -> &'s ValueData {
        self.ir.values.at(self.id)
    }

    #[inline]
    pub fn id(self) -> ValueId {
        self.id
    }

    #[inline]
    pub fn exists(self) -> bool {
        self.ir.values.get(self.id).is_some()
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
    pub fn def(self) -> Def {
        self.data().def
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

    /// 各处使用，按先后；同一个 op 可以出现多次
    #[inline]
    pub fn uses(self) -> &'s [Use] {
        &self.data().uses
    }

    #[inline]
    pub fn has_uses(self) -> bool {
        !self.uses().is_empty()
    }
}

impl ValueRef<&mut StaticSingleAssignment<'_>> {
    pub fn set_ty(&mut self, ty: Ty) {
        match &mut self.ir.values.at_mut(self.id).def {
            Def::Result(o, i) => self.ir.cfg.op_mut(*o).edit(|d, _| d.result_types_mut()[*i as usize] = ty),
            Def::Arg(b, i) => self.ir.cfg.block_mut(*b).set_arg_type(*i as usize, ty),
            Def::Forward(t) => *t = ty,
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
        let (moved, stay): (Ids<Use>, Ids<Use>) = self.ir.value(self.id).uses().iter().copied().partition(pick);
        self.ir.values.at_mut(new).uses.extend_from_slice(&moved);
        self.ir.values.at_mut(self.id).uses = stay;
        for u in moved {
            self.ir.cfg.op_mut(u.op).edit(|op, _| op.operands_mut()[u.index as usize] = new);
        }
    }

    /// 占位值换成真的 `value`：使用都改过去，占位值去掉
    ///
    /// # Panics
    ///
    /// 它不是占位值，或 `value` 就是它
    pub fn define(&mut self, value: ValueId) {
        assert!(matches!(self.ir.value(self.id).def(), Def::Forward(_)) && value != self.id, "{:?} 不是占位值，或换成了自己", self.id);
        self.replace_all_uses(value);
        self.ir.values.take(self.id);
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use alloc::vec;

    use super::*;
    use crate::{Attr, Context, DominatorTree, LendPlan, Slot};

    type Ssa<'c> = StaticSingleAssignment<'c>;

    /// 边改边维护的表，与从图重新建的逐项相同；没有悬空的 operand
    fn check(ssa: &Ssa<'_>) {
        fn table(s: &Ssa<'_>) -> Vec<(ValueId, Def, Vec<Use>)> {
            let sorted = |v: ValueId| {
                let mut uses = s.value(v).uses().to_vec();
                uses.sort_unstable_by_key(|u| (u.op, u.index));
                uses
            };
            s.all_values().map(|v| (v, s.value(v).def(), sorted(v))).filter(|x| !matches!(x.1, Def::Forward(_))).collect()
        }
        let undefined = |s: &Ssa<'_>| s.undefined().filter(|&v| s.value(v).has_uses()).collect::<Vec<_>>();
        let mut copy = ssa.cfg().clone();
        let built = Ssa::new(&mut copy);
        assert_eq!(table(ssa), table(&built));
        assert_eq!(undefined(ssa), undefined(&built), "有悬空的 operand");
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

        fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
            let ok = itn.sym_str(op.name()).strip_prefix("t.") == Some(Self::NAME) && op.group_sizes(Part::Operands).len() == 2;
            ok.then(|| Self {
                a: op.operand_group(0).to_vec(),
                b: op.operand_group(1).to_vec(),
                tys: op.result_types().to_vec(),
                value: op.prop_at(0),
                succ: op.successors().to_vec(),
                regions: op.group_sizes(Part::Regions).iter().sum::<u32>() as usize,
            })
        }

        fn to_op(&self, itn: &Interners) -> Operation {
            let name = if ADD { "t.add" } else { "t.call" };
            let sizes = AttrData::DenseArray { elem: Ty::I32, values: Box::from([self.a.len() as i64, self.b.len() as i64]) };
            Operation::new(itn.sym(name))
                .with_operands(self.a.iter().copied())
                .with_operands(self.b.iter().copied())
                .with_results(self.tys.iter().copied())
                .with_successors(self.succ.iter().copied())
                .with_regions(self.regions)
                .with_prop(self.value)
                .with_prop(Some(itn.attr(sizes)))
        }
    }

    const KIND: u32 = 3;

    fn put(ssa: &mut Ssa<'_>, t: &impl Op, b: BlockId) -> OpId {
        let mut op = t.to_op(ssa.cfg().interners());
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
        ctx.interners().declare_slots(KIND, Add::SLOTS, Add::SEGMENTS);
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
        let segments = |ssa: &Ssa<'_>, o: OpId| match ssa.op(o).data().prop(ssa.cfg().interners(), "operandSegmentSizes").map(|a| ssa.cfg().interners().attr_data(a)) {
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
        let plans: Vec<LendPlan> = fs.iter().map(|f| cfg.lend_plan(f.0).unwrap()).collect();
        let loans = cfg.lend_many(&plans);
        let kids: Vec<ControlFlowGraph> = std::thread::scope(|s| {
            let hs: Vec<_> = loans
                .into_iter()
                .zip(&fs)
                .map(|(l, &(_, b, x, y))| {
                    s.spawn(move || {
                        let mut kid = l.take();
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
        assert_eq!(Ssa::new(&mut cfg).all_values().count(), 0, "都借出去了");
        kids.into_iter().for_each(|k| cfg.unlend(k).unwrap());
        let ssa = Ssa::new(&mut cfg);
        assert_eq!((ssa.undefined().count(), ssa.all_values().count()), (0, fs.len() * 4));
        assert!(ssa.block(ssa.cfg().top()).ops().eq(fs.iter().map(|f| f.0)));
        assert!(fs.iter().all(|f| ssa.block(f.1).len() == 2 && !ssa.op(f.3).exists()));
    }

    /// 直接改图而留下悬空的 operand：建表时查得出来
    #[test]
    fn with_cfg_rebuilds() {
        let (mut cfg, (func, b, s, _)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let v = ssa.op(s).results()[0];
        let before = ssa.value(v).uses().len();
        // 借出去改，多一处使用
        let user = ssa.with_cfg(|cfg| {
            let mut kid = cfg.lend(func).unwrap();
            let user = kid.create(Operation::default().with_operand(v));
            kid.op_mut(user).insert(At::Start(b));
            cfg.unlend(kid).unwrap();
            user
        });
        assert_eq!(ssa.value(v).uses().len(), before + 1);
        assert!(ssa.value(v).uses().contains(&Use { op: user, index: 0 }));
        check(&ssa);
        // 表接着能边改边维护
        ssa.op_mut(user).erase();
        assert_eq!(ssa.value(v).uses().len(), before);
        check(&ssa);
    }

    #[test]
    fn with_cfg_panicking() {
        let (mut cfg, (func, _, s, _)) = setup();
        let mut ssa = Ssa::new(&mut cfg);
        let v = ssa.op(s).results()[0];
        let r = catch_unwind(AssertUnwindSafe(|| {
            ssa.with_cfg(|cfg| {
                let _kid = cfg.lend(func).unwrap();
                panic!("借出后没归还");
            })
        }));
        assert!(r.is_err());
        // 不给过期的内容
        assert!(!ssa.value(v).exists() && ssa.all_values().next().is_none());
        assert!(catch_unwind(AssertUnwindSafe(|| ssa.value(v).uses().len())).is_err());
        // 重建后与图一致：func 借丢了，里面的值也不在
        ssa.with_cfg(|_| ());
        assert!(ssa.cfg().op(func).is_lent() && !ssa.value(v).exists());
        check(&ssa);
    }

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
        let (d, k) = (cfg.interners().sym("builtin"), cfg.interners().sym("blob"));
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
