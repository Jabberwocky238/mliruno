//! [`SsaCfg`]：唯一的 IR，读写皆基于它，带 use-def（借鉴旧 mliruno mlircontext 的 `SSA`）。
//!
//! 值记录定义处与全部使用；op 在 block 中有序，block 在 region 中，region 挂在 op 上。
//! op 以无类型的 [`Operation`] 存放；结构化 op 通过 `TryFrom<&Operation>` 取得。
//!
//! id 按段分配（[`Id`]）：每个 `SsaCfg` 在自己的段里分配新 id，分开构建或修改的部分
//! （[`fork`](SsaCfg::fork)、[`lend`](SsaCfg::lend)）合回时（[`absorb`](SsaCfg::absorb)、
//! [`unlend`](SsaCfg::unlend)）id 不变：这是并行的基础。

mod at;
mod block_ref;
mod block_data;
mod block_ops;
mod def;
mod links;
mod mapping;
mod op_node;
mod op_ref;
mod preorder;
mod region_data;
mod region_ref;
mod resource;
mod row;
mod slab;
mod ssa_error;
mod symbol_table;
mod symbol_tables;
mod value_data;
mod value_ref;
mod value_use;

pub use at::At;
pub use block_ref::BlockRef;
pub use block_ops::BlockOps;
pub use def::Def;
pub use mapping::Mapping;
pub use op_ref::OpRef;
pub use preorder::Preorder;
pub use region_ref::RegionRef;
pub use resource::Resource;
pub use ssa_error::SsaError;
pub use symbol_table::{SymbolOp, SymbolTable};
pub use symbol_tables::SymbolTables;
pub use value_ref::ValueRef;
pub use value_use::Use;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::ops::Range;
use core::sync::atomic::AtomicU32;
use core::sync::atomic::Ordering;

use mlircontext::{Attribute, BlockId, IdSet, Ids, NamedAttr, Op, OpId, Operation, OperationState, Part, RegionId, Str, Type, ValueId};

use self::block_data::BlockData;
use self::links::Links;
use self::op_node::OpNode;
use self::region_data::RegionData;
use self::slab::Slab;
use self::value_data::ValueData;

/// The IR: ops of the op set `O` in blocks and regions, with use-def. See the [module](self).
#[derive(Clone)]
pub struct SsaCfg<'a> {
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
}

impl fmt::Debug for SsaCfg<'_> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSA").field("seg", &self.seg).field("top", &self.top).finish_non_exhaustive()
    }
}

impl Default for SsaCfg<'_> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SsaCfg<'a> {
    /// An empty IR: a top block with no op
    #[inline]
    pub fn new() -> Self {
        Self::in_segment(Arc::new(AtomicU32::new(0)))
    }

    fn in_segment(segs: Arc<AtomicU32>) -> Self {
        let seg = segs.fetch_add(1, Ordering::Relaxed);
        let mut s = SsaCfg { ops: Slab::default(), values: Slab::default(), blocks: Slab::default(), regions: Slab::default(), seg, segs, top: BlockId::at(seg, 0), lent: Vec::new(), resources: Vec::new() };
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
    #[inline]
    pub fn fork(&self) -> Self {
        Self::in_segment(self.segs.clone())
    }

    // ---- handles ----

    /// op 的只读句柄
    #[inline]
    pub fn op_ref(&self, op: OpId) -> OpRef<&Self> {
        OpRef::new(self, op)
    }

    /// op 的可变句柄
    #[inline]
    pub fn op_mut(&mut self, op: OpId) -> OpRef<&mut Self> {
        OpRef::new(self, op)
    }

    /// 值的只读句柄
    #[inline]
    pub fn value(&self, v: ValueId) -> ValueRef<&Self> {
        ValueRef::new(self, v)
    }

    /// 值的可变句柄
    #[inline]
    pub fn value_mut(&mut self, v: ValueId) -> ValueRef<&mut Self> {
        ValueRef::new(self, v)
    }

    /// 块的只读句柄
    #[inline]
    pub fn block(&self, b: BlockId) -> BlockRef<&Self> {
        BlockRef::new(self, b)
    }

    /// 块的可变句柄
    #[inline]
    pub fn block_mut(&mut self, b: BlockId) -> BlockRef<&mut Self> {
        BlockRef::new(self, b)
    }

    /// region 的只读句柄
    #[inline]
    pub fn region_ref(&self, r: RegionId) -> RegionRef<&Self> {
        RegionRef::new(self, r)
    }

    /// region 的可变句柄
    #[inline]
    pub fn region_mut(&mut self, r: RegionId) -> RegionRef<&mut Self> {
        RegionRef::new(self, r)
    }

    // ---- ops: making, placing, erasing ----

    /// 用 `new` 的各分组建一个名为 `name` 的 op（不在任何 block 中），其 region 均为空
    pub fn create(&mut self, name: impl Into<Str<'a>>, new: OperationState<'a>) -> OpId {
        let id = OpId::at(self.seg, self.ops.next(self.seg));
        let mut op = Operation::new(name);
        op.set_group_sizes(Part::Operands, new.operand_groups.iter().copied());
        op.set_group_sizes(Part::Results, new.result_groups.iter().copied());
        op.set_group_sizes(Part::Successors, new.successor_groups.iter().copied());
        op.set_group_sizes(Part::Regions, new.regions.iter().copied());
        let types = new.results;
        let results: Ids<ValueId> = types.iter().enumerate().map(|(i, ty)| self.new_value(ty.clone(), Def::Result(id, i as u32), None)).collect();
        *op.result_types_mut() = types;
        let operands = new.operands;
        for (i, v) in operands.iter().enumerate() {
            self.value_data_mut(*v).uses.push(Use { op: id, index: i as u32 });
        }
        let successors = new.successors;
        for (i, b) in successors.iter().enumerate() {
            self.block_data_mut(*b).preds.push(Use { op: id, index: i as u32 });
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
        // 没有后继 / region 时不碰它们（碰了就会分配）
        if !successors.is_empty() {
            *op.successors_mut() = successors;
        }
        if !regions.is_empty() {
            *op.regions_mut() = regions;
        }
        // 属性字典常是逐项 push 出来的（容量 4 起步）：收紧到实际大小，每个 op 省下几百字节
        let mut props = new.props;
        if let Some(Attribute::Dict(d)) = &mut props {
            d.shrink_to_fit();
        }
        let mut attrs = new.attrs;
        attrs.shrink_to_fit();
        *op.props_mut() = props;
        *op.attrs_mut() = attrs;
        op.set_loc(new.loc);
        op.set_kind(new.kind);
        self.ops.put(id, OpNode { op, links: Links::default() });
        id
    }

    #[inline]
    fn new_value(&mut self, ty: Type<'a>, def: Def, loc: Option<Str<'a>>) -> ValueId {
        let v = ValueId::at(self.seg, self.values.next(self.seg));
        self.values.put(v, ValueData { ty, def, uses: Ids::new(), loc });
        v
    }

    #[inline]
    fn new_block(&mut self, parent: Option<RegionId>) -> BlockId {
        let b = BlockId::at(self.seg, self.blocks.next(self.seg));
        self.blocks.put(b, BlockData { parent, ..BlockData::default() });
        b
    }

    /// 迁移中：同 [`OpRef::insert`]
    #[inline]
    pub fn insert(&mut self, op: OpId, at: At) {
        self.op_mut(op).insert(at)
    }

    /// 迁移中：同 [`OpRef::detach`]
    #[inline]
    pub fn detach(&mut self, op: OpId) {
        self.op_mut(op).detach()
    }

    /// 迁移中：同 [`OpRef::move_to`]
    #[inline]
    pub fn move_op(&mut self, op: OpId, at: At) {
        self.op_mut(op).move_to(at)
    }

    /// 迁移中：同 [`OpRef::erase`]
    #[inline]
    pub fn erase(&mut self, op: OpId) {
        self.op_mut(op).erase()
    }

    /// Takes away `ops` (an op and what is in its regions, detached, its uses dropped)
    fn take_ops(&mut self, ops: &[OpId]) {
        for &o in ops {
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
                let p = &mut self.block_data_mut(b).preds;
                if let Some(at) = p.iter().position(|x| *x == u) {
                    p.remove(at);
                }
            }
        }
    }

    fn unuse(&mut self, v: ValueId, u: Use) {
        let uses = &mut self.value_data_mut(v).uses;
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

    /// 迁移中：同 [`OpRef::exists`]
    #[inline]
    pub fn contains(&self, op: OpId) -> bool {
        self.op_ref(op).exists()
    }

    /// 迁移中：同 [`OpRef::data`]
    #[inline]
    pub fn op(&self, op: OpId) -> &Operation<'a> {
        self.op_ref(op).data()
    }

    /// 迁移中：同 [`OpRef::get`]
    #[inline]
    pub fn get<T: Op<'a>>(&self, op: OpId) -> Option<T> {
        self.op_ref(op).get::<T>()
    }

    /// 迁移中：同 [`OpRef::is`]
    #[inline]
    pub fn is<T: Op<'a>>(&self, op: OpId) -> bool {
        self.op_ref(op).is::<T>()
    }

    /// 迁移中：同 [`OpRef::name`]
    #[inline]
    pub fn name(&self, op: OpId) -> &str {
        self.op_ref(op).name()
    }

    /// 迁移中：同 [`OpRef::operands`]
    #[inline]
    pub fn operands(&self, op: OpId) -> &[ValueId] {
        self.op_ref(op).operands()
    }

    /// 迁移中：同 [`OpRef::operand`]
    #[inline]
    pub fn operand(&self, op: OpId, i: usize) -> ValueId {
        self.op_ref(op).operand(i)
    }

    /// 迁移中：同 [`OpRef::results`]
    #[inline]
    pub fn results(&self, op: OpId) -> &[ValueId] {
        self.op_ref(op).results()
    }

    /// 迁移中：同 [`OpRef::result`]
    #[inline]
    pub fn result(&self, op: OpId, i: usize) -> ValueId {
        self.op_ref(op).result(i)
    }

    /// 迁移中：同 [`OpRef::successors`]
    #[inline]
    pub fn successors(&self, op: OpId) -> &[BlockId] {
        self.op_ref(op).successors()
    }

    /// 迁移中：同 [`OpRef::regions`]
    #[inline]
    pub fn regions(&self, op: OpId) -> &[RegionId] {
        self.op_ref(op).regions()
    }

    /// 迁移中：同 [`OpRef::region`]
    #[inline]
    pub fn region(&self, op: OpId, i: usize) -> RegionId {
        self.op_ref(op).region(i)
    }

    /// 迁移中：同 [`OpRef::group_range`]
    #[inline]
    pub fn group_range(&self, op: OpId, part: Part, g: usize) -> Range<usize> {
        self.op_ref(op).group_range(part, g)
    }

    /// 迁移中：同 [`OpRef::group_sizes`]
    #[inline]
    pub fn group_sizes(&self, op: OpId, part: Part) -> &[u32] {
        self.op_ref(op).group_sizes(part)
    }

    /// 迁移中：同 [`OpRef::operand_group`]
    #[inline]
    pub fn operand_group(&self, op: OpId, g: usize) -> &[ValueId] {
        self.op_ref(op).operand_group(g)
    }

    /// 迁移中：同 [`OpRef::result_group`]
    #[inline]
    pub fn result_group(&self, op: OpId, g: usize) -> &[ValueId] {
        self.op_ref(op).result_group(g)
    }

    /// 迁移中：同 [`OpRef::successor_group`]
    #[inline]
    pub fn successor_group(&self, op: OpId, g: usize) -> &[BlockId] {
        self.op_ref(op).successor_group(g)
    }

    /// 迁移中：同 [`OpRef::region_group`]
    #[inline]
    pub fn region_group(&self, op: OpId, g: usize) -> &[RegionId] {
        self.op_ref(op).region_group(g)
    }

    /// 迁移中：同 [`OpRef::attrs`]
    #[inline]
    pub fn attrs(&self, op: OpId) -> &[NamedAttr<'a>] {
        self.op_ref(op).attrs()
    }

    /// 迁移中：同 [`OpRef::attrs_mut`]
    #[inline]
    pub fn attrs_mut(&mut self, op: OpId) -> &mut Vec<NamedAttr<'a>> {
        self.op_mut(op).attrs_mut()
    }

    /// 迁移中：同 [`OpRef::loc`]
    #[inline]
    pub fn loc(&self, op: OpId) -> Option<&Str<'a>> {
        self.op_ref(op).loc()
    }

    /// 迁移中：同 [`OpRef::set_loc`]
    #[inline]
    pub fn set_loc(&mut self, op: OpId, loc: Option<Str<'a>>) {
        self.op_mut(op).set_loc(loc)
    }

    /// 迁移中：同 [`OpRef::parent_block`]
    #[inline]
    pub fn parent_block(&self, op: OpId) -> Option<BlockId> {
        self.op_ref(op).parent_block()
    }

    /// 迁移中：同 [`OpRef::parent_op`]
    #[inline]
    pub fn parent_op(&self, op: OpId) -> Option<OpId> {
        self.op_ref(op).parent_op()
    }

    /// 迁移中：同 [`BlockRef::parent_op`]
    #[inline]
    pub fn block_parent_op(&self, b: BlockId) -> Option<OpId> {
        self.block(b).parent_op()
    }

    /// 迁移中：同 [`OpRef::next`]
    #[inline]
    pub fn next_op(&self, op: OpId) -> Option<OpId> {
        self.op_ref(op).next()
    }

    /// 迁移中：同 [`OpRef::prev`]
    #[inline]
    pub fn prev_op(&self, op: OpId) -> Option<OpId> {
        self.op_ref(op).prev()
    }

    /// 迁移中：同 [`OpRef::ancestors`]
    #[inline]
    pub fn ancestors(&self, op: OpId) -> impl Iterator<Item = OpId> + '_ {
        self.op_ref(op).ancestors()
    }

    /// 迁移中：同 [`OpRef::is_before`]
    #[inline]
    pub fn is_before(&self, a: OpId, b: OpId) -> bool {
        self.op_ref(a).is_before(b)
    }

    /// 迁移中：同 [`OpRef::preorder`]
    #[inline]
    pub fn preorder(&self, op: OpId) -> Preorder<'_, 'a> {
        self.op_ref(op).preorder()
    }

    /// 迁移中：同 [`OpRef::postorder`]
    #[inline]
    pub fn postorder(&self, op: OpId) -> Vec<OpId> {
        self.op_ref(op).postorder()
    }

    fn post(&self, op: OpId, out: &mut Vec<OpId>) {
        for &r in self.op_ref(op).regions() {
            for &b in self.region_ref(r).blocks() {
                for o in self.block(b).ops() {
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
    fn value_data_mut(&mut self, v: ValueId) -> &mut ValueData<'a> {
        match self.values.get_mut(v) {
            Some(d) => d,
            None => panic!("no value {v:?}"),
        }
    }

    /// 迁移中：同 [`ValueRef::exists`]
    #[inline]
    pub fn has_value(&self, v: ValueId) -> bool {
        self.value(v).exists()
    }

    /// 迁移中：同 [`ValueRef::ty`]
    #[inline]
    pub fn value_type(&self, v: ValueId) -> &Type<'a> {
        self.value(v).ty()
    }

    /// 迁移中：同 [`ValueRef::set_ty`]
    #[inline]
    pub fn set_value_type(&mut self, v: ValueId, ty: Type<'a>) {
        self.value_mut(v).set_ty(ty)
    }

    /// 迁移中：同 [`ValueRef::loc`]
    #[inline]
    pub fn value_loc(&self, v: ValueId) -> Option<&Str<'a>> {
        self.value(v).loc()
    }

    /// 迁移中：同 [`ValueRef::set_loc`]
    #[inline]
    pub fn set_value_loc(&mut self, v: ValueId, loc: Option<Str<'a>>) {
        self.value_mut(v).set_loc(loc)
    }

    /// 迁移中：同 [`ValueRef::def`]
    #[inline]
    pub fn def(&self, v: ValueId) -> Def {
        self.value(v).def()
    }

    /// 迁移中：同 [`ValueRef::defining_op`]
    #[inline]
    pub fn defining_op(&self, v: ValueId) -> Option<OpId> {
        self.value(v).defining_op()
    }

    /// A placeholder value of type `ty`, to use before its definition is read
    #[inline]
    pub fn forward(&mut self, ty: Type<'a>) -> ValueId {
        self.new_value(ty, Def::Forward, None)
    }

    /// 迁移中：同 [`ValueRef::define`]
    #[inline]
    pub fn define(&mut self, forward: ValueId, value: ValueId) {
        self.value_mut(forward).define(value)
    }

    /// The placeholders not yet defined
    #[inline]
    pub fn undefined(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().filter(|(_, d)| d.def == Def::Forward).map(|((s, i), _)| ValueId::at(s, i))
    }

    /// 迁移中：同 [`ValueRef::uses`]
    #[inline]
    pub fn uses(&self, v: ValueId) -> &[Use] {
        self.value(v).uses()
    }

    /// 迁移中：同 [`ValueRef::has_uses`]
    #[inline]
    pub fn has_uses(&self, v: ValueId) -> bool {
        self.value(v).has_uses()
    }

    /// 迁移中：同 [`OpRef::set_operand`]
    #[inline]
    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        self.op_mut(op).set_operand(i, v)
    }

    /// 迁移中：同 [`OpRef::set_operand_group`]
    #[inline]
    pub fn set_operand_group(&mut self, op: OpId, g: usize, vs: &[ValueId]) {
        self.op_mut(op).set_operand_group(g, vs)
    }

    /// 分组大小变了之后，同步 properties 里的 `operandSegmentSizes`（有且项数等于分组数时；
    /// 如读汇编 / 机器码后才补进的 successor operand），通用格式据此写出
    fn sync_operand_segments(n: &mut Operation<'a>) {
        let sizes: Vec<u32> = n.group_sizes(Part::Operands).to_vec();
        if let Some(Attribute::Dict(d)) = n.props_mut()
            && let Some(a) = d.iter_mut().find(|a| &*a.name == "operandSegmentSizes")
            && matches!(&a.value, Some(Attribute::DenseArray { values, .. }) if values.len() == sizes.len())
        {
            a.value = Some(Attribute::dense_i32(&sizes));
        }
    }

    /// 迁移中：同 [`OpRef::erase_operands`]
    #[inline]
    pub fn erase_operands(&mut self, op: OpId, idxs: &[usize]) {
        self.op_mut(op).erase_operands(idxs)
    }

    /// 迁移中：同 [`OpRef::erase_results`]
    #[inline]
    pub fn erase_results(&mut self, op: OpId, idxs: &[usize]) {
        self.op_mut(op).erase_results(idxs)
    }

    fn drop_uses_of_operands(&mut self, op: OpId) {
        let operands = self.node(op).op.operands().to_vec();
        for (i, v) in operands.into_iter().enumerate() {
            self.unuse(v, Use { op, index: i as u32 });
        }
    }

    /// 迁移中：同 [`ValueRef::replace_all_uses`]
    #[inline]
    pub fn replace_all_uses(&mut self, old: ValueId, new: ValueId) {
        self.value_mut(old).replace_all_uses(new)
    }

    /// 迁移中：同 [`ValueRef::replace_uses_if`]
    #[inline]
    pub fn replace_uses_if(&mut self, old: ValueId, new: ValueId, pick: impl FnMut(Use) -> bool) {
        self.value_mut(old).replace_uses_if(new, pick)
    }

    /// 迁移中：同 [`OpRef::replace`]
    #[inline]
    pub fn replace_op(&mut self, op: OpId, with: &[ValueId]) {
        self.op_mut(op).replace(with)
    }

    /// 迁移中：同 [`OpRef::update`]
    #[inline]
    pub fn update<T: Op<'a>>(&mut self, op: OpId, new: &T) -> Result<(), SsaError> {
        self.op_mut(op).update::<T>(new)
    }

    /// 迁移中：同 [`OpRef::rewrite`]
    #[inline]
    pub fn rewrite<T: Op<'a>>(&mut self, op: OpId, new: &T, kind: Option<u32>) -> Result<OpId, SsaError> {
        self.op_mut(op).rewrite::<T>(new, kind)
    }

    // ---- blocks and regions ----

    #[inline]
    fn block_data(&self, b: BlockId) -> &BlockData<'a> {
        match self.blocks.get(b) {
            Some(d) => d,
            None => panic!("no block {b:?}"),
        }
    }

    #[inline]
    fn block_data_mut(&mut self, b: BlockId) -> &mut BlockData<'a> {
        match self.blocks.get_mut(b) {
            Some(d) => d,
            None => panic!("no block {b:?}"),
        }
    }

    /// 迁移中：同 [`BlockRef::exists`]
    #[inline]
    pub fn has_block(&self, b: BlockId) -> bool {
        self.block(b).exists()
    }

    /// 迁移中：同 [`BlockRef::parent`]
    #[inline]
    pub fn block_parent(&self, b: BlockId) -> Option<RegionId> {
        self.block(b).parent()
    }

    /// 迁移中：同 [`RegionRef::parent`]
    #[inline]
    pub fn region_parent(&self, r: RegionId) -> Option<OpId> {
        self.region_ref(r).parent()
    }

    #[inline]
    fn region_data(&self, r: RegionId) -> &RegionData {
        match self.regions.get(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
    }

    #[inline]
    fn region_data_mut(&mut self, r: RegionId) -> &mut RegionData {
        match self.regions.get_mut(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
    }

    /// 迁移中：同 [`RegionRef::blocks`]
    #[inline]
    pub fn blocks(&self, r: RegionId) -> &[BlockId] {
        self.region_ref(r).blocks()
    }

    /// 迁移中：同 [`BlockRef::args`]
    #[inline]
    pub fn args(&self, b: BlockId) -> &[ValueId] {
        self.block(b).args()
    }

    /// 迁移中：同 [`BlockRef::preds`]
    #[inline]
    pub fn preds(&self, b: BlockId) -> &[Use] {
        self.block(b).preds()
    }

    /// 迁移中：同 [`BlockRef::first_op`]
    #[inline]
    pub fn first_op(&self, b: BlockId) -> Option<OpId> {
        self.block(b).first_op()
    }

    /// 迁移中：同 [`BlockRef::last_op`]
    #[inline]
    pub fn last_op(&self, b: BlockId) -> Option<OpId> {
        self.block(b).last_op()
    }

    /// 迁移中：同 [`BlockRef::len`]
    #[inline]
    pub fn block_len(&self, b: BlockId) -> usize {
        self.block(b).len()
    }

    /// 迁移中：同 [`BlockRef::ops`]
    #[inline]
    pub fn block_ops(&self, b: BlockId) -> BlockOps<'_, 'a> {
        self.block(b).ops()
    }

    /// A new block in no region: a successor met before its block is read; it goes into a region
    /// by [`move_block`](Self::move_block)
    #[inline]
    pub fn create_block(&mut self) -> BlockId {
        self.new_block(None)
    }

    /// A new region on no op: a reader reads an op's regions before it makes the op; their
    /// blocks go to the op's by [`splice_region`](Self::splice_region), and the region by
    /// [`drop_region`](Self::drop_region)
    #[inline]
    pub fn create_region(&mut self) -> RegionId {
        let r = RegionId::at(self.seg, self.regions.next(self.seg));
        self.regions.put(r, RegionData { blocks: Ids::new(), parent: None });
        r
    }

    /// 迁移中：同 [`RegionRef::erase`]
    #[inline]
    pub fn drop_region(&mut self, r: RegionId) {
        self.region_mut(r).erase()
    }

    /// 迁移中：同 [`RegionRef::add_block`]
    #[inline]
    pub fn add_block(&mut self, r: RegionId) -> BlockId {
        self.region_mut(r).add_block()
    }

    /// 迁移中：同 [`RegionRef::insert_block`]
    #[inline]
    pub fn insert_block(&mut self, r: RegionId, index: usize) -> BlockId {
        self.region_mut(r).insert_block(index)
    }

    /// 迁移中：同 [`BlockRef::add_arg`]
    #[inline]
    pub fn add_arg(&mut self, b: BlockId, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        self.block_mut(b).add_arg(ty, loc)
    }

    /// 迁移中：同 [`BlockRef::insert_arg`]
    #[inline]
    pub fn insert_arg(&mut self, b: BlockId, i: usize, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        self.block_mut(b).insert_arg(i, ty, loc)
    }

    /// 迁移中：同 [`BlockRef::erase_arg`]
    #[inline]
    pub fn erase_arg(&mut self, b: BlockId, i: usize) {
        self.block_mut(b).erase_arg(i)
    }

    fn renumber_args(&mut self, b: BlockId, from: usize) {
        let args = self.block_data(b).args.clone();
        for (k, v) in args.into_iter().enumerate().skip(from) {
            self.value_data_mut(v).def = Def::Arg(b, k as u32);
        }
    }

    /// 迁移中：同 [`OpRef::set_successor`]
    #[inline]
    pub fn set_successor(&mut self, op: OpId, i: usize, b: BlockId) {
        self.op_mut(op).set_successor(i, b)
    }

    /// 迁移中：同 [`BlockRef::replace_all_uses`]
    #[inline]
    pub fn replace_all_block_uses(&mut self, old: BlockId, new: BlockId) {
        self.block_mut(old).replace_all_uses(new)
    }

    /// 迁移中：同 [`BlockRef::splice`]
    #[inline]
    pub fn splice(&mut self, from: BlockId, at: At) {
        self.block_mut(from).splice(at)
    }

    /// 迁移中：同 [`OpRef::split_block`]
    #[inline]
    pub fn split_block(&mut self, op: OpId) -> BlockId {
        self.op_mut(op).split_block()
    }

    /// 迁移中：同 [`BlockRef::move_to`]
    #[inline]
    pub fn move_block(&mut self, b: BlockId, r: RegionId, index: usize) {
        self.block_mut(b).move_to(r, index)
    }

    /// 迁移中：同 [`RegionRef::splice`]
    #[inline]
    pub fn splice_region(&mut self, from: RegionId, to: RegionId, index: usize) {
        self.region_mut(from).splice(to, index)
    }

    /// 迁移中：同 [`BlockRef::erase`]
    #[inline]
    pub fn erase_block(&mut self, b: BlockId) {
        self.block_mut(b).erase()
    }

    /// Erases the blocks `bs` and their ops together: they may use each other's values and be
    /// each other's successors (as unreachable blocks may), but nothing else may
    ///
    /// # Panics
    ///
    /// If a value they define is used, or one of them is a successor, outside them
    pub fn erase_blocks(&mut self, bs: &[BlockId]) {
        let mut all = Vec::new();
        for &b in bs {
            for o in self.block(b).ops().collect::<Vec<_>>() {
                all.extend(self.op_ref(o).preorder());
            }
        }
        self.drop_uses(&all);
        for &b in bs {
            for o in self.block(b).ops().collect::<Vec<_>>() {
                self.op_mut(o).detach();
                let ops = self.op_ref(o).preorder().collect::<Vec<_>>();
                self.take_ops(&ops);
            }
            if let Some(r) = self.block(b).parent() {
                self.region_data_mut(r).blocks.retain(|x| *x != b);
            }
            let bd = self.blocks.take(b).expect("a block");
            assert!(bd.preds.is_empty(), "erasing a block still a successor");
            for v in bd.args {
                let d = self.values.take(v).expect("a block argument");
                assert!(d.uses.is_empty(), "erasing a block argument still used");
            }
        }
    }

    /// Erases the ops `ops` (and what is in their regions) together: they may use each other's
    /// results, but nothing else may
    ///
    /// # Panics
    ///
    /// As [`erase`](Self::erase), for uses outside them
    pub fn erase_ops(&mut self, ops: &[OpId]) {
        let mut all = Vec::new();
        for &o in ops {
            all.extend(self.op_ref(o).preorder());
        }
        self.drop_uses(&all);
        for &o in ops {
            self.op_mut(o).detach();
            let inner = self.op_ref(o).preorder().collect::<Vec<_>>();
            self.take_ops(&inner);
        }
    }

    // ---- cloning ----

    /// 迁移中：同 [`OpRef::clone_op`]
    #[inline]
    pub fn clone_op(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        self.op_mut(op).clone_op(map)
    }

    fn clone_tree(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let n = self.node(op);
        let o = &n.op;
        let mut new = OperationState { props: o.props().cloned(), attrs: o.attrs().to_vec(), loc: o.loc().cloned(), kind: o.kind(), ..OperationState::default() };
        new.operands = o.operands().iter().map(|v| map.value(*v)).collect();
        new.operand_groups = o.group_sizes(Part::Operands).iter().copied().collect();
        new.results = o.results().iter().map(|v| self.value(*v).ty().clone()).collect();
        new.result_groups = o.group_sizes(Part::Results).iter().copied().collect();
        new.successors = o.successors().iter().map(|b| map.block(*b)).collect();
        new.successor_groups = o.group_sizes(Part::Successors).iter().copied().collect();
        new.regions = o.group_sizes(Part::Regions).to_vec();
        let (name, old_results, old_regions) = (o.name().clone(), o.results().to_vec(), o.regions().to_vec());
        let made = self.create(name, new);
        map.ops.insert(op, made);
        for (a, b) in old_results.into_iter().zip(self.op_ref(made).results().to_vec()) {
            map.map_value(a, b);
        }
        for (r, nr) in old_regions.into_iter().zip(self.op_ref(made).regions().to_vec()) {
            let blocks = self.region_ref(r).blocks().to_vec();
            for &b in &blocks {
                let nb = self.region_mut(nr).add_block();
                map.map_block(b, nb);
                for v in self.block(b).args().to_vec() {
                    let (ty, loc) = (self.value(v).ty().clone(), self.value(v).loc().cloned());
                    let nv = self.block_mut(nb).add_arg(ty, loc);
                    map.map_value(v, nv);
                }
            }
            for &b in &blocks {
                let nb = map.block(b);
                for o in self.block(b).ops().collect::<Vec<_>>() {
                    let c = self.clone_tree(o, map);
                    self.op_mut(c).insert(At::End(nb));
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
    pub fn absorb(&mut self, other: SsaCfg<'a>, at: BlockId) {
        assert!(Arc::ptr_eq(&self.segs, &other.segs), "absorbing an IR not forked from this one");
        let SsaCfg { ops, values, blocks, regions, top, resources, .. } = other;
        self.ops.absorb(ops, OpId::at);
        self.values.absorb(values, ValueId::at);
        self.blocks.absorb(blocks, BlockId::at);
        self.regions.absorb(regions, RegionId::at);
        self.block_mut(top).splice(At::End(at));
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
    pub fn lend(&mut self, op: OpId) -> Result<SsaCfg<'a>, SsaError> {
        let n = self.node(op);
        let not = |why| Err(SsaError::NotLendable { op, why });
        if n.links.parent.is_none() {
            return not("it is in no block");
        }
        if !n.op.operands().is_empty() || !n.op.results().is_empty() || !n.op.successors().is_empty() {
            return not("it has operands, results or successors");
        }
        let ops: Vec<OpId> = self.op_ref(op).preorder().collect();
        let inside: IdSet<OpId> = ops.iter().copied().collect();
        for &o in &ops {
            for &v in self.op_ref(o).operands() {
                let owner = match self.value(v).def() {
                    Def::Result(d, _) => Some(d),
                    Def::Arg(b, _) => self.block(b).parent_op(),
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
        child.op_mut(op).insert(At::End(top));
        Ok(child)
    }

    /// Takes back an IR [`lend`](Self::lend) made: its op goes back to its place, with all that
    /// was done to it
    pub fn unlend(&mut self, child: SsaCfg<'a>) -> Result<(), SsaError> {
        let op = child.block(child.top).first_op().ok_or(SsaError::NotLent)?;
        let at = self.lent.iter().position(|(o, _)| *o == op).ok_or(SsaError::NotLent)?;
        if child.block(child.top).len() != 1 {
            return Err(SsaError::NotLent);
        }
        let (_, links) = self.lent.remove(at);
        let SsaCfg { ops, values, blocks, regions, top, resources, .. } = child;
        self.ops.absorb(ops, OpId::at);
        self.values.absorb(values, ValueId::at);
        self.blocks.absorb(blocks, BlockId::at);
        self.regions.absorb(regions, RegionId::at);
        self.blocks.take(top);
        self.node_mut(op).links = links;
        self.add_resources(resources);
        Ok(())
    }

    /// 迁移中：同 [`OpRef::is_lent`]
    #[inline]
    pub fn is_lent(&self, op: OpId) -> bool {
        self.op_ref(op).is_lent()
    }

    // ---- resources ----

    #[inline]
    pub fn resources(&self) -> &[Resource<'a>] {
        &self.resources
    }

    /// The resource `key` of `dialect`
    #[inline]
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

    #[inline]
    fn add_resources(&mut self, rs: Vec<Resource<'a>>) {
        for r in rs {
            self.set_resource(r);
        }
    }

    // ---- the whole ----

    /// Every op here, by id
    #[inline]
    pub fn all_ops(&self) -> impl Iterator<Item = OpId> + '_ {
        self.ops.entries().map(|((s, i), _)| OpId::at(s, i))
    }

    /// Every value here, by id
    #[inline]
    pub fn all_values(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().map(|((s, i), _)| ValueId::at(s, i))
    }

    /// Every block here (the top block among them), by id
    #[inline]
    pub fn all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.entries().map(|((s, i), _)| BlockId::at(s, i))
    }

    /// Every region here, by id
    #[inline]
    pub fn all_regions(&self) -> impl Iterator<Item = RegionId> + '_ {
        self.regions.entries().map(|((s, i), _)| RegionId::at(s, i))
    }

    /// A short form of the IR, one op a line, for tests and debugging; not MLIR's text
    pub fn sketch(&self) -> String {
        let mut out = String::new();
        let mut names = BTreeMap::new();
        for o in self.block(self.top).ops() {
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
        for (i, &r) in self.op_ref(op).results().iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(r, names));
        }
        if !self.op_ref(op).results().is_empty() {
            out.push_str(" = ");
        }
        let _ = write!(out, "{}(", self.op_ref(op).name());
        for (i, &v) in self.op_ref(op).operands().iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(v, names));
        }
        out.push(')');
        let succ: Vec<usize> = self.op_ref(op).successors().iter().map(|b| self.block_index(*b)).collect();
        if !succ.is_empty() {
            let _ = write!(out, " -> {succ:?}");
        }
        let _ = writeln!(out, " {:?}", self.op_ref(op).data());
        for &r in self.op_ref(op).regions() {
            let _ = writeln!(out, "{:1$}{{", "", depth * 2 + 1);
            for &b in self.region_ref(r).blocks() {
                let _ = write!(out, "{:1$}^{2}(", "", depth * 2 + 1, self.block_index(b));
                for (i, &a) in self.block(b).args().iter().enumerate() {
                    let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(a, names));
                }
                out.push_str("):\n");
                for o in self.block(b).ops() {
                    self.sketch_op(o, depth + 1, names, out);
                }
            }
            let _ = writeln!(out, "{:1$}}}", "", depth * 2 + 1);
        }
    }

    #[inline]
    fn block_index(&self, b: BlockId) -> usize {
        self.block(b).parent().and_then(|r| self.region_ref(r).blocks().iter().position(|x| *x == b)).unwrap_or(0)
    }
}


#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use super::*;
    use crate::dialects::{arith, func};
    use crate::{Dialect, Dialects};

    fn dialects() -> Dialects {
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::SubI>();
        a.register_op::<arith::ExtSI>();
        let mut d = Dialects::new();
        d.add(f);
        d.add(a);
        d
    }

    const SRC: &str = "func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %0 = arith.addi %arg0, %arg1 : i32
  %1 = arith.addi %0, %0 : i32
  return %1 : i32
}
";

    /// 第一条 addi
    #[inline]
    fn first_add(ssa: &SsaCfg<'_>) -> OpId {
        let f = ssa.block(ssa.top()).first_op().unwrap();
        ssa.op_ref(f).preorder().find(|&o| ssa.op_ref(o).is::<arith::AddI>()).unwrap()
    }

    #[test]
    fn update_swaps_operands_in_place() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let add = first_add(&ssa);
        let result = ssa.op_ref(add).result(0);
        let mut t = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        let (a, b) = (t.lhs, t.rhs);
        (t.lhs, t.rhs) = (b, a);
        ssa.op_mut(add).update(&t).unwrap();
        // 同一个 op、同一个结果值；use 链跟着换
        assert_eq!(ssa.op_ref(add).operands(), &[b, a]);
        assert_eq!(ssa.op_ref(add).result(0), result);
        assert_eq!(ssa.value(a).uses(), &[Use { op: add, index: 1 }]);
        assert_eq!(ssa.value(b).uses(), &[Use { op: add, index: 0 }]);
        assert_eq!(ssa.value(result).uses().len(), 2);
        assert!(ds.print(&ctx, &ssa, false, &moremath::ThreadSingle).contains("%0 = arith.addi %arg1, %arg0 : i32"));
    }

    #[test]
    fn update_changes_result_type() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let add = first_add(&ssa);
        let mut t = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        t.result = Type::Integer { width: 64, signedness: mlircontext::Signedness::Signless };
        ssa.op_mut(add).update(&t).unwrap();
        assert_eq!(ssa.value(ssa.op_ref(add).result(0)).ty(), &t.result);
        assert_eq!(ssa.op_ref(add).data().result_types(), core::slice::from_ref(&t.result));
        let now = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        assert_eq!((now.lhs, now.rhs, &now.result), (t.lhs, t.rhs, &t.result));
    }

    #[test]
    fn update_refuses_another_op() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let add = first_add(&ssa);
        let t = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        let sub = arith::SubI { lhs: t.lhs, rhs: t.rhs, result: t.result.clone(), ..Default::default() };
        assert!(matches!(ssa.op_mut(add).update(&sub), Err(SsaError::Mismatch { .. })));
        // 没有改动
        let now = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        assert_eq!((now.lhs, now.rhs, &now.result), (t.lhs, t.rhs, &t.result));
    }

    #[test]
    fn rewrite_into_another_op() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let add = first_add(&ssa);
        let t = ssa.op_ref(add).get::<arith::AddI>().unwrap();
        let sub = arith::SubI { lhs: t.lhs, rhs: t.rhs, result: t.result.clone(), ..Default::default() };
        let made = ssa.op_mut(add).rewrite(&sub, ds.kind_of("arith.subi")).unwrap();
        // 新 op 带上登记的编号，trait 位可查
        assert_eq!(ssa.op_ref(made).data().kind(), ds.kind_of("arith.subi"));
        assert!(!ssa.op_ref(add).exists());
        assert!(ssa.op_ref(made).is::<arith::SubI>());
        // 原结果的两处使用都改到新结果上
        assert_eq!(ssa.value(ssa.op_ref(made).result(0)).uses().len(), 2);
        assert_eq!(
            ds.print(&ctx, &ssa, false, &moremath::ThreadSingle),
            "func.func @f(%arg0: i32, %arg1: i32) -> i32 {\n  %0 = arith.subi %arg0, %arg1 : i32\n  %1 = arith.addi %0, %0 : i32\n  return %1 : i32\n}\n"
        );
    }

    #[test]
    fn rewrite_moves_regions() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let inside: Vec<OpId> = ssa.op_ref(f).preorder().skip(1).collect();
        let mut t = ssa.op_ref(f).get::<func::FuncOp>().unwrap();
        t.sym_name = "g".into();
        let made = ssa.op_mut(f).rewrite(&t, None).unwrap();
        // 同名且没给编号时沿用旧的
        assert_eq!(ssa.op_ref(made).data().kind(), ds.kind_of("func.func"));
        // 函数体的块整体搬到新 op，里面的 op 不变
        assert_eq!(ssa.op_ref(made).preorder().skip(1).collect::<Vec<_>>(), inside);
        assert_eq!(ds.print(&ctx, &ssa, false, &moremath::ThreadSingle), SRC.replace("@f", "@g"));
    }

    #[test]
    fn rewrite_refuses_other_result_count() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let ret = ssa.op_ref(f).preorder().last().unwrap();
        let t = ssa.op_ref(first_add(&ssa)).get::<arith::AddI>().unwrap();
        assert!(matches!(ssa.op_mut(ret).rewrite(&t, None), Err(SsaError::Mismatch { .. })));
    }
}
