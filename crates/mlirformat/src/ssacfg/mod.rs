//! [`SsaCfg`]：唯一的 IR，读写皆基于它，带 use-def（借鉴旧 mliruno mlircontext 的 `SSA`）。
//!
//! 值记录定义处与全部使用；op 在 block 中有序，block 在 region 中，region 挂在 op 上。
//! op 以无类型的 [`Operation`] 存放；结构化 op 通过 `Op::from_op` 取得。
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
mod raw;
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
use core::sync::atomic::AtomicU32;
use core::sync::atomic::Ordering;

use smallvec::SmallVec;
use mlircontext::{IdMap, Attribute, BlockId, Context, IdSet, Ids, Interners, OpId, Operation, OperationState, Part, RegionId, Str, Ty, ValueId};

use self::block_data::BlockData;
use self::links::Links;
use self::op_node::OpNode;
use self::region_data::RegionData;
use self::slab::Slab;
use self::value_data::ValueData;

/// [`SsaCfg::lend_plan`] 的结果：要借出的 op 与它 region 里的全部 op（外层在前），以及要一起搬走的值（各 op 的结果、
/// 各块的参数）、块、region
#[derive(Debug)]
pub struct LendPlan {
    op: OpId,
    ops: Vec<OpId>,
    values: Vec<ValueId>,
    blocks: Vec<BlockId>,
    regions: Vec<RegionId>,
}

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
    /// 本 IR 是 [`lend`](Self::lend) 借出的时：借出的是哪个 op（顶块里的 op 可被换掉，归还时新 op 顶替它的位置）
    root: Option<OpId>,
    resources: Vec<Resource<'a>>,
    /// 驻留表：来自建它的 [`Context`]，fork / 借出的子 IR 共享同一份
    interners: Interners,
    /// 控制流版本：块表、块的末尾 op、后继可能变了时加一（见 [`Self::cfg_version`]）
    cfg_ver: u64,
}

impl fmt::Debug for SsaCfg<'_> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSA").field("seg", &self.seg).field("top", &self.top).finish_non_exhaustive()
    }
}

impl<'a> SsaCfg<'a> {
    /// An empty IR of `ctx`: a top block with no op
    #[inline]
    pub fn new(ctx: &Context) -> Self {
        Self::in_segment(Arc::new(AtomicU32::new(0)), ctx.interners().clone())
    }

    fn in_segment(segs: Arc<AtomicU32>, interners: Interners) -> Self {
        let seg = segs.fetch_add(1, Ordering::Relaxed);
        let mut s = SsaCfg { ops: Slab::default(), values: Slab::default(), blocks: Slab::default(), regions: Slab::default(), seg, segs, top: BlockId::at(seg, 0), lent: Vec::new(), root: None, resources: Vec::new(), interners, cfg_ver: 0 };
        s.top = s.new_block(None);
        s
    }

    /// 控制流版本：哪个 region 的块表或次序、哪个块的末尾 op、哪个 op 的后继可能变了，就比之前大（宁多不漏）。
    /// 支配关系等只由这些决定的分析记下它，下次版本相同就照用，不必逐块核对
    #[inline]
    pub fn cfg_version(&self) -> u64 {
        self.cfg_ver
    }

    #[inline]
    fn cfg_changed(&mut self) {
        self.cfg_ver += 1;
    }

    /// 驻留表（来自建它的 [`Context`]）
    #[inline]
    pub fn interners(&self) -> &Interners {
        &self.interners
    }

    /// The block of the ops at the top
    #[inline]
    pub fn top(&self) -> BlockId {
        self.top
    }

    /// 预留本段 `ops` 个 op、`values` 个值的容量（读入大段文本前按文本长度估计；多留的不占物理内存）
    pub fn reserve(&mut self, ops: usize, values: usize) {
        self.ops.reserve(self.seg, ops);
        self.values.reserve(self.seg, values);
    }

    /// An empty IR whose ids are apart from this one's: what it builds comes back by
    /// [`absorb`](Self::absorb)
    #[inline]
    pub fn fork(&self) -> Self {
        Self::in_segment(self.segs.clone(), self.interners.clone())
    }

    // ---- handles ----

    /// op 的只读句柄
    #[inline]
    pub fn op(&self, op: OpId) -> OpRef<&Self> {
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
    pub fn region(&self, r: RegionId) -> RegionRef<&Self> {
        RegionRef::new(self, r)
    }

    /// region 的可变句柄
    #[inline]
    pub fn region_mut(&mut self, r: RegionId) -> RegionRef<&mut Self> {
        RegionRef::new(self, r)
    }

    // ---- ops: making, placing, erasing ----

    /// 把 `op` 的各类分组换成 `st` 的（平铺的 operand、结果、后继、region 不变）：通用格式读入时只知道每类一组，
    /// 要整理成 op 结构体的分组，否则之后按结构体 [`update`](OpRef::update) 会因分组不同被拒
    pub(crate) fn regroup(&mut self, op: OpId, st: &OperationState<'_>) {
        let n = &mut self.node_mut(op).op;
        debug_assert_eq!(n.operands(), &st.operands[..], "regroup 不改 operand");
        debug_assert_eq!(n.successors(), &st.successors[..], "regroup 不改后继");
        debug_assert_eq!(n.results().len(), st.results.len(), "regroup 不改结果");
        n.set_group_sizes(Part::Operands, st.operand_groups.iter().copied());
        n.set_group_sizes(Part::Results, st.result_groups.iter().copied());
        n.set_group_sizes(Part::Successors, st.successor_groups.iter().copied());
        n.set_group_sizes(Part::Regions, st.regions.iter().copied());
    }

    /// 用 `new` 的各分组建一个名为 `name` 的 op（不在任何 block 中），其 region 均为空
    pub fn create(&mut self, name: impl Into<Str<'a>>, new: OperationState<'a>) -> OpId {
        let id = OpId::at(self.seg, self.ops.next(self.seg));
        let mut op = Operation::new(name);
        op.set_group_sizes(Part::Operands, new.operand_groups.iter().copied());
        op.set_group_sizes(Part::Results, new.result_groups.iter().copied());
        op.set_group_sizes(Part::Successors, new.successor_groups.iter().copied());
        op.set_group_sizes(Part::Regions, new.regions.iter().copied());
        // 结果类型各驻留一次，值表与 op 共用同一个句柄
        let types: SmallVec<[Ty; 1]> = new.results;
        let results: Ids<ValueId> = types.iter().enumerate().map(|(i, &ty)| self.new_value(ty, Def::Result(id, i as u32), None)).collect();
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
        // properties 只存值：名字按编号从驻留表登记的槽位表取，建 op 时登记（已登记过只是一次查表命中）
        if let (Some(k), Some((slots, segs))) = (new.kind, new.slots) {
            self.interners.declare_slots(k, slots, segs);
        }
        let mut props = new.props;
        props.shrink_to_fit();
        let mut attrs = new.attrs;
        attrs.shrink_to_fit();
        *op.props_mut() = props;
        op.set_attrs(attrs);
        op.set_loc(new.loc);
        op.set_kind(new.kind);
        self.ops.put(id, OpNode { op, links: Links::default(), pos: op_node::NO_POS });
        id
    }

    #[inline]
    fn new_value(&mut self, ty: Ty, def: Def, loc: Option<Str<'a>>) -> ValueId {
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

    /// Takes away `ops` (an op and what is in its regions, detached, its uses dropped)
    fn take_ops(&mut self, ops: &[OpId]) {
        self.cfg_changed();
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
        // 一批里许多 op 用同一个值时，逐个找、逐个前移是平方级的：使用多的值整表筛一遍，次序不变
        let mut swept: IdSet<ValueId> = IdSet::default();
        if ops.len() > 1 {
            let gone: IdSet<OpId> = ops.iter().copied().collect();
            for &o in ops {
                for i in 0..self.node(o).op.operands().len() {
                    let v = self.node(o).op.operands()[i];
                    if self.value_data(v).uses.len() > 16 && swept.insert(v) {
                        self.value_data_mut(v).uses.retain(|u| !gone.contains(&u.op));
                    }
                }
            }
        }
        for &o in ops {
            // 按位置逐个取，不复制操作数 / 后继列表
            for i in 0..self.node(o).op.operands().len() {
                let v = self.node(o).op.operands()[i];
                if !swept.contains(&v) {
                    self.unuse(v, Use { op: o, index: i as u32 });
                }
            }
            for i in 0..self.node(o).op.successors().len() {
                let b = self.node(o).op.successors()[i];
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
        // 两头一起找：倒着删的在后面，顺着删的（选指令边走边换）在前面
        let n = uses.len();
        if let Some(at) = (0..n.div_ceil(2)).find_map(|i| [n - 1 - i, i].into_iter().find(|&k| uses[k] == u)) {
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
    /// 同 [`Self::node_mut`]，另借出驻留表（两者不相交）
    fn node_mut_itn(&mut self, op: OpId) -> (&mut OpNode<'a>, &Interners) {
        match self.ops.get_mut(op) {
            Some(n) => (n, &self.interners),
            None => panic!("no op {op:?} (erased, or lent)"),
        }
    }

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

    fn post(&self, op: OpId, out: &mut Vec<OpId>) {
        for &r in self.op(op).regions() {
            for &b in self.region(r).blocks() {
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

    /// A placeholder value of type `ty`, to use before its definition is read
    #[inline]
    pub fn forward(&mut self, ty: Ty) -> ValueId {
        self.new_value(ty, Def::Forward, None)
    }

    /// The placeholders not yet defined
    #[inline]
    pub fn undefined(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.values.entries().filter(|(_, d)| d.def == Def::Forward).map(|((s, i), _)| ValueId::at(s, i))
    }

    /// 分组大小变了之后，同步 properties 里的 `operandSegmentSizes`（有且项数等于分组数时；
    /// 如读汇编 / 机器码后才补进的 successor operand），通用格式据此写出
    fn sync_operand_segments(n: &mut Operation<'a>, itn: &Interners) {
        let Some(k) = n.prop_index(itn, "operandSegmentSizes") else { return };
        let sizes: Vec<u32> = n.group_sizes(Part::Operands).to_vec();
        if let Some(a) = n.prop_at(k)
            && matches!(itn.legacy_attr(a), Attribute::DenseArray { values, .. } if values.len() == sizes.len())
        {
            n.props_mut()[k] = Some(itn.legacy_attr_id(&Attribute::dense_i32(&sizes)));
        }
    }

    fn drop_uses_of_operands(&mut self, op: OpId) {
        let operands = self.node(op).op.operands().to_vec();
        for (i, v) in operands.into_iter().enumerate() {
            self.unuse(v, Use { op, index: i as u32 });
        }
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

    #[inline]
    fn region_data(&self, r: RegionId) -> &RegionData {
        match self.regions.get(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
    }

    /// region `r` 的块表从下标 `from` 起重写各块的序号（块表插入 / 删除 / 搬移 / 重排之后调，与 Vec 的插删同阶）
    fn renumber(&mut self, r: RegionId, from: usize) {
        let n = self.region_data(r).blocks.len();
        for i in from..n {
            let b = self.region_data(r).blocks[i];
            self.block_data_mut(b).pos = i as u32;
        }
    }

    /// 把块 `b` 从它所在 region 的块表里拿掉（按序号直接删，再重写后面的序号）
    fn unlink_block(&mut self, b: BlockId) {
        if let Some(r) = self.block_data(b).parent {
            let i = self.block_data(b).pos as usize;
            debug_assert_eq!(self.region_data(r).blocks.get(i), Some(&b), "block position out of date");
            self.region_data_mut(r).blocks.remove(i);
            self.renumber(r, i);
        }
    }

    /// 把 `bs` 从各自 region 的块表里一起拿掉：每个 region 只扫一遍、只重写一次序号（逐个 [`unlink_block`](Self::unlink_block)
    /// 是删的块数 × 块表长）
    fn unlink_blocks(&mut self, bs: &[BlockId]) {
        let mut from: IdMap<RegionId, usize> = IdMap::default();
        for &b in bs {
            let d = self.block_data_mut(b);
            let i = d.pos as usize;
            if let Some(r) = d.parent.take() {
                from.entry(r).and_modify(|f| *f = i.min(*f)).or_insert(i);
            }
        }
        for (r, i) in from {
            let mut blocks = core::mem::take(&mut self.region_data_mut(r).blocks);
            // 摘掉的块已没有所属 region
            blocks.retain(|b| self.block_data(*b).parent.is_some());
            self.region_data_mut(r).blocks = blocks;
            self.renumber(r, i);
        }
    }

    /// 只用来改块表：版本跟着变
    #[inline]
    fn region_data_mut(&mut self, r: RegionId) -> &mut RegionData {
        self.cfg_changed();
        match self.regions.get_mut(r) {
            Some(d) => d,
            None => panic!("no region {r:?}"),
        }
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

    fn renumber_args(&mut self, b: BlockId, from: usize) {
        let args = self.block_data(b).args.clone();
        for (k, v) in args.into_iter().enumerate().skip(from) {
            self.value_data_mut(v).def = Def::Arg(b, k as u32);
        }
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
                all.extend(self.op(o).preorder());
            }
        }
        self.drop_uses(&all);
        for &b in bs {
            for o in self.block(b).ops().collect::<Vec<_>>() {
                self.op_mut(o).detach();
                let ops = self.op(o).preorder().collect::<Vec<_>>();
                self.take_ops(&ops);
            }
        }
        self.unlink_blocks(bs);
        for &b in bs {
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
        // 没有 region 的 op（多数）就是它自己，不必走前序
        let mut all = Vec::with_capacity(ops.len());
        for &o in ops {
            if self.node(o).op.regions().is_empty() {
                all.push(o);
            } else {
                all.extend(self.op(o).preorder());
            }
        }
        self.drop_uses(&all);
        for &o in ops {
            self.op_mut(o).detach();
        }
        self.take_ops(&all);
    }

    // ---- cloning ----

    fn clone_tree(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let n = self.node(op);
        let o = &n.op;
        let mut new = OperationState { props: o.props().iter().copied().collect(), attrs: o.attrs().to_vec(), loc: o.loc().cloned(), kind: o.kind(), ..OperationState::default() };
        new.operands = o.operands().iter().map(|v| map.value(*v)).collect();
        new.operand_groups = o.group_sizes(Part::Operands).iter().copied().collect();
        new.results = o.result_types().iter().copied().collect();
        new.result_groups = o.group_sizes(Part::Results).iter().copied().collect();
        new.successors = o.successors().iter().map(|b| map.block(*b)).collect();
        new.successor_groups = o.group_sizes(Part::Successors).iter().copied().collect();
        new.regions = o.group_sizes(Part::Regions).to_vec();
        let (name, old_results, old_regions) = (o.name().clone(), o.results().to_vec(), o.regions().to_vec());
        let made = self.create(name, new);
        map.ops.insert(op, made);
        for (a, b) in old_results.into_iter().zip(self.op(made).results().to_vec()) {
            map.map_value(a, b);
        }
        for (r, nr) in old_regions.into_iter().zip(self.op(made).regions().to_vec()) {
            let blocks = self.region(r).blocks().to_vec();
            for &b in &blocks {
                let nb = self.region_mut(nr).add_block();
                map.map_block(b, nb);
                for v in self.block(b).args().to_vec() {
                    let (ty, loc) = (self.value(v).ty().clone(), self.value(v).loc().cloned());
                    let h_ty = self.interners().legacy_ty(&ty);
                    let nv = self.block_mut(nb).add_arg(h_ty, loc);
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
        self.ops.absorb(ops);
        self.values.absorb(values);
        self.blocks.absorb(blocks);
        self.regions.absorb(regions);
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
        let plan = self.lend_plan(op)?;
        Ok(self.lend_planned(plan))
    }

    /// [`lend`](Self::lend) 的前一半，只读：查 `op` 能不能借出，记下它连同 region 里的全部 op。
    /// 只读本 IR，所以多个 op 的准备可以在不同线程上同时做；独占本 IR 的只剩 [`lend_planned`](Self::lend_planned)
    pub fn lend_plan(&self, op: OpId) -> Result<LendPlan, SsaError> {
        let n = self.node(op);
        let not = |why| Err(SsaError::NotLendable { op, why });
        if n.links.parent.is_none() {
            return not("it is in no block");
        }
        if !n.op.operands().is_empty() || !n.op.results().is_empty() || !n.op.successors().is_empty() {
            return not("it has operands, results or successors");
        }
        let ops: Vec<OpId> = self.op(op).preorder().collect();
        let inside: IdSet<OpId> = ops.iter().copied().collect();
        for &o in &ops {
            for &v in self.op(o).operands() {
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
        // 要搬的值、块、region 也在这里只读地记下（次序同逐项取时）：搬的时候不必再读节点
        let (mut values, mut blocks, mut regions): (Vec<ValueId>, Vec<BlockId>, Vec<RegionId>) = (Vec::new(), Vec::new(), Vec::new());
        for &o in &ops {
            let node = self.node(o);
            values.extend_from_slice(node.op.results());
            for &r in node.op.regions() {
                for &b in &self.region_data(r).blocks {
                    values.extend(self.block_data(b).args.iter().copied());
                    blocks.push(b);
                }
                regions.push(r);
            }
        }
        Ok(LendPlan { op, ops, values, blocks, regions })
    }

    /// [`lend`](Self::lend) 的后一半：按 [`lend_plan`](Self::lend_plan) 的结果把 op 搬进新的子 IR。
    ///
    /// # Panics
    ///
    /// 准备之后 `plan` 里的 op 被改过或删了（期间只许借出、归还别的 op）
    pub fn lend_planned(&mut self, plan: LendPlan) -> SsaCfg<'a> {
        let LendPlan { op, ops, values, blocks, regions } = plan;
        let mut child = self.fork();
        // 四张表各自成批直接搬进子 IR：每项只搬一次
        self.ops.move_many(&ops, &mut child.ops);
        self.values.move_many(&values, &mut child.values);
        self.blocks.move_many(&blocks, &mut child.blocks);
        self.regions.move_many(&regions, &mut child.regions);
        let links = child.node(op).links;
        self.cfg_changed();
        child.node_mut(op).links = Links::default();
        child.root = Some(op);
        self.lent.push((op, links));
        let top = child.top;
        child.op_mut(op).insert(At::End(top));
        child
    }

    /// 借出一批 op（各自 [`lend_plan`](Self::lend_plan) 过）：结果同依次 [`lend_planned`](Self::lend_planned)，子 IR 的段号、
    /// 内容、本 IR 的记录都一样，只是把各 op 的东西搬进子 IR 这一步由 `exec` 的各线程同时做。
    ///
    /// 能同时做的条件：这些 op 互不相同、谁也不在谁的 region 里（各自占的槽因此不重叠）；不满足、只有一个、或 `exec`
    /// 单线程时依次借出。
    ///
    /// # Panics
    ///
    /// 同 [`lend_planned`](Self::lend_planned)
    pub fn lend_many(&mut self, plans: Vec<LendPlan>, exec: &dyn crate::Exec) -> Vec<SsaCfg<'a>> {
        if plans.len() <= 1 || exec.threads() <= 1 || !self.apart(&plans) {
            return plans.into_iter().map(|p| self.lend_planned(p)).collect();
        }
        // 子 IR 先按次序建好：段号按次序分配，与依次借出时相同
        let mut work: Vec<(LendPlan, SsaCfg<'a>, Links)> = plans.into_iter().map(|p| (p, self.fork(), Links::default())).collect();
        {
            let (ops, values, blocks, regions) = (raw::RawSlab::new(&mut self.ops), raw::RawSlab::new(&mut self.values), raw::RawSlab::new(&mut self.blocks), raw::RawSlab::new(&mut self.regions));
            let (ops, values, blocks, regions) = (&ops, &values, &blocks, &regions);
            let group = work.len().div_ceil(exec.threads() * 4).max(1);
            exec.split(|s| {
                for part in work.chunks_mut(group) {
                    s.spawn(move || {
                        for (plan, child, links) in part {
                            // `apart` 查过这批 op 互不相同、互不包含，所以各 `plan` 的项互不重叠；万一重叠，后取的取不到（panic），
                            // 不会两个线程碰同一项（见 `RawSlab`）
                            *links = Self::fill(child, plan, ops, values, blocks, regions);
                        }
                    });
                }
            });
        }
        work.into_iter()
            .map(|(plan, child, links)| {
                self.cfg_changed();
                self.lent.push((plan.op, links));
                child
            })
            .collect()
    }

    /// 这批要借出的 op 互不相同，且谁也不在谁的 region 里
    fn apart(&self, plans: &[LendPlan]) -> bool {
        let roots: IdSet<OpId> = plans.iter().map(|p| p.op).collect();
        roots.len() == plans.len()
            && plans.iter().all(|p| {
                let mut at = self.ops.get(p.op).and_then(|n| n.links.parent);
                while let Some(b) = at {
                    let Some(o) = self.blocks.get(b).and_then(|d| d.parent).and_then(|r| self.regions.get(r)).and_then(|d| d.parent) else { break };
                    if roots.contains(&o) {
                        return false;
                    }
                    at = self.ops.get(o).and_then(|n| n.links.parent);
                }
                true
            })
    }

    /// 把 `plan` 的 op 连同 region 里的东西从父 IR 的四张表搬进 `child`（同 [`lend_planned`](Self::lend_planned) 的搬法），
    /// 返回借出的 op 原来在块里的位置
    fn fill(child: &mut SsaCfg<'a>, plan: &LendPlan, ops: &raw::RawSlab<'_, OpId, OpNode<'a>>, values: &raw::RawSlab<'_, ValueId, ValueData<'a>>, blocks: &raw::RawSlab<'_, BlockId, BlockData<'a>>, regions: &raw::RawSlab<'_, RegionId, RegionData>) -> Links {
        ops.move_many(&plan.ops, &mut child.ops);
        values.move_many(&plan.values, &mut child.values);
        blocks.move_many(&plan.blocks, &mut child.blocks);
        regions.move_many(&plan.regions, &mut child.regions);
        let op = plan.op;
        let links = child.node(op).links;
        child.node_mut(op).links = Links::default();
        child.root = Some(op);
        let top = child.top;
        child.op_mut(op).insert(At::End(top));
        links
    }

    /// Takes back an IR [`lend`](Self::lend) made: its op goes back to its place, with all that
    /// was done to it
    ///
    /// 子 IR 顶块里的 op 可以换成别的 op（如选指令把 `llvm.func` 换成 `func.func`）：新 op 顶替借出的 op 的位置
    /// （块里的前后）；也可以删掉（顶块空了，如删掉函数声明）：从原位摘掉。换或删时借出的 op 须已在子 IR 里删掉
    pub fn unlend(&mut self, child: SsaCfg<'a>) -> Result<(), SsaError> {
        let first = child.block(child.top).first_op();
        let op = child.root.or(first).ok_or(SsaError::NotLent)?;
        let now = first;
        let at = self.lent.iter().position(|(o, _)| *o == op).ok_or(SsaError::NotLent)?;
        if child.block(child.top).len() > 1 || (now != Some(op) && child.ops.get(op).is_some()) {
            return Err(SsaError::NotLent);
        }
        let (_, links) = self.lent.remove(at);
        self.cfg_changed();
        let SsaCfg { ops, values, mut blocks, regions, top, resources, .. } = child;
        // 顶块先取走：它的段里常就只有它，取走后整行为空，不再并进来
        blocks.take(top);
        self.ops.absorb(ops);
        self.values.absorb(values);
        self.blocks.absorb(blocks);
        self.regions.absorb(regions);
        if now != Some(op) {
            // 新 op 顶替（或删掉时前后直接相连）：前后邻居、所在块的首尾改指新 op；删掉时块里少一个
            if let Some(p) = links.prev {
                self.set_links(p, |l| l.next = now.or(links.next));
            } else if let Some(b) = links.parent {
                self.block_data_mut(b).first = now.or(links.next);
            }
            if let Some(n) = links.next {
                self.set_links(n, |l| l.prev = now.or(links.prev));
            } else if let Some(b) = links.parent {
                self.block_data_mut(b).last = now.or(links.prev);
            }
            if now.is_none()
                && let Some(b) = links.parent
            {
                self.block_data_mut(b).len -= 1;
            }
        }
        if let Some(now) = now {
            self.node_mut(now).links = links;
        }
        self.add_resources(resources);
        Ok(())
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
        for (i, &r) in self.op(op).results().iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(r, names));
        }
        if !self.op(op).results().is_empty() {
            out.push_str(" = ");
        }
        let _ = write!(out, "{}(", self.op(op).name());
        for (i, &v) in self.op(op).operands().iter().enumerate() {
            let _ = write!(out, "{}%{}", if i == 0 { "" } else { ", " }, name(v, names));
        }
        out.push(')');
        let succ: Vec<usize> = self.op(op).successors().iter().map(|b| self.block_index(*b)).collect();
        if !succ.is_empty() {
            let _ = write!(out, " -> {succ:?}");
        }
        let _ = writeln!(out, " {:?}", self.op(op).data());
        for &r in self.op(op).regions() {
            let _ = writeln!(out, "{:1$}{{", "", depth * 2 + 1);
            for &b in self.region(r).blocks() {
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
        self.block_data(b).pos as usize
    }
}


#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use super::*;
    use mlircontext::Type;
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
        ssa.op(f).preorder().find(|&o| ssa.op(o).is::<arith::AddI>()).unwrap()
    }

    /// 成批删与逐个删，留下的使用一样、次序也一样
    #[test]
    fn erase_ops_keeps_the_order_of_uses() {
        let body: String = (0..60).map(|i| alloc::format!("  %{i} = arith.addi %arg0, %arg1 : i32\n")).collect();
        let src = alloc::format!("func.func @f(%arg0: i32, %arg1: i32) -> i32 {{\n{body}  return %arg0 : i32\n}}\n");
        let left = |batch: bool| {
            let (ctx, ds) = (Context::new(), dialects());
            let mut ssa = ds.parse(&ctx, &src, &crate::test_exec()).unwrap();
            let f = ssa.block(ssa.top()).first_op().unwrap();
            let adds: Vec<OpId> = ssa.op(f).preorder().filter(|&o| ssa.op(o).is::<arith::AddI>()).collect();
            let a = ssa.op(adds[0]).operands()[0];
            let gone: Vec<OpId> = adds.iter().copied().enumerate().filter(|(i, _)| i % 3 != 1).map(|(_, o)| o).collect();
            if batch {
                ssa.erase_ops(&gone);
            } else {
                gone.iter().for_each(|&o| ssa.op_mut(o).erase());
            }
            let users: Vec<Option<usize>> = ssa.value(a).uses().iter().map(|u| adds.iter().position(|&o| o == u.op)).collect();
            (users, ds.print(&ctx, &ssa, false, &crate::test_exec()))
        };
        let (users, out) = left(true);
        assert_eq!((users.len(), out.matches("arith.addi").count()), (21, 20));
        assert_eq!((users, out), left(false));
    }

    #[test]
    fn update_swaps_operands_in_place() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let add = first_add(&ssa);
        let result = ssa.op(add).result(0);
        let mut t = ssa.op(add).get::<arith::AddI>().unwrap();
        let (a, b) = (t.lhs, t.rhs);
        (t.lhs, t.rhs) = (b, a);
        ssa.op_mut(add).update(&t).unwrap();
        // 同一个 op、同一个结果值；use 链跟着换
        assert_eq!(ssa.op(add).operands(), &[b, a]);
        assert_eq!(ssa.op(add).result(0), result);
        assert_eq!(ssa.value(a).uses(), &[Use { op: add, index: 1 }]);
        assert_eq!(ssa.value(b).uses(), &[Use { op: add, index: 0 }]);
        assert_eq!(ssa.value(result).uses().len(), 2);
        assert!(ds.print(&ctx, &ssa, false, &crate::test_exec()).contains("%0 = arith.addi %arg1, %arg0 : i32"));
    }

    #[test]
    fn update_changes_result_type() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let add = first_add(&ssa);
        let mut t = ssa.op(add).get::<arith::AddI>().unwrap();
        t.result = mlircontext::Ty::I64;
        ssa.op_mut(add).update(&t).unwrap();
        assert_eq!(ssa.value(ssa.op(add).result(0)).ty(), &Type::int(64));
        assert_eq!(ssa.op(add).data().result_types(), &[t.result]);
        let now = ssa.op(add).get::<arith::AddI>().unwrap();
        assert_eq!((now.lhs, now.rhs, &now.result), (t.lhs, t.rhs, &t.result));
    }

    #[test]
    fn update_refuses_another_op() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let add = first_add(&ssa);
        let t = ssa.op(add).get::<arith::AddI>().unwrap();
        let sub = arith::SubI { lhs: t.lhs, rhs: t.rhs, result: t.result.clone(), ..Default::default() };
        assert!(matches!(ssa.op_mut(add).update(&sub), Err(SsaError::Mismatch { .. })));
        // 没有改动
        let now = ssa.op(add).get::<arith::AddI>().unwrap();
        assert_eq!((now.lhs, now.rhs, &now.result), (t.lhs, t.rhs, &t.result));
    }

    #[test]
    fn rewrite_into_another_op() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let add = first_add(&ssa);
        let t = ssa.op(add).get::<arith::AddI>().unwrap();
        let sub = arith::SubI { lhs: t.lhs, rhs: t.rhs, result: t.result.clone(), ..Default::default() };
        let made = ssa.op_mut(add).rewrite(&sub, ds.kind_of("arith.subi")).unwrap();
        // 新 op 带上登记的编号，trait 位可查
        assert_eq!(ssa.op(made).data().kind(), ds.kind_of("arith.subi"));
        assert!(!ssa.op(add).exists());
        assert!(ssa.op(made).is::<arith::SubI>());
        // 原结果的两处使用都改到新结果上
        assert_eq!(ssa.value(ssa.op(made).result(0)).uses().len(), 2);
        assert_eq!(
            ds.print(&ctx, &ssa, false, &crate::test_exec()),
            "func.func @f(%arg0: i32, %arg1: i32) -> i32 {\n  %0 = arith.subi %arg0, %arg1 : i32\n  %1 = arith.addi %0, %0 : i32\n  return %1 : i32\n}\n"
        );
    }

    #[test]
    fn rewrite_moves_regions() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let inside: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
        let mut t = ssa.op(f).get::<func::FuncOp>().unwrap();
        t.sym_name = "g".into();
        let made = ssa.op_mut(f).rewrite(&t, None).unwrap();
        // 同名且没给编号时沿用旧的
        assert_eq!(ssa.op(made).data().kind(), ds.kind_of("func.func"));
        // 函数体的块整体搬到新 op，里面的 op 不变
        assert_eq!(ssa.op(made).preorder().skip(1).collect::<Vec<_>>(), inside);
        assert_eq!(ds.print(&ctx, &ssa, false, &crate::test_exec()), SRC.replace("@f", "@g"));
    }

    #[test]
    fn rewrite_refuses_other_result_count() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let ret = ssa.op(f).preorder().last().unwrap();
        let t = ssa.op(first_add(&ssa)).get::<arith::AddI>().unwrap();
        assert!(matches!(ssa.op_mut(ret).rewrite(&t, None), Err(SsaError::Mismatch { .. })));
    }

    /// 借出的 op 在子 IR 里被换掉（同选指令把 `llvm.func` 换成 `func.func`）：归还后新 op 顶替原位，前后邻居与块首尾跟着改
    #[test]
    fn unlend_replaced_root() {
        let (ctx, ds) = (Context::new(), dialects());
        let src = "func.func @a() {\n  return\n}\nfunc.func @b() {\n  return\n}\nfunc.func @c() {\n  return\n}\n";
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let ops: Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let (a, b, c) = (ops[0], ops[1], ops[2]);
        let mut child = ssa.lend(b).unwrap();
        let top = child.top();
        let copy = child.clone_tree(b, &mut Mapping::new());
        child.op_mut(copy).insert(At::End(top));
        child.op_mut(b).erase();
        ssa.unlend(child).unwrap();
        let now: Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        assert_eq!(now, alloc::vec![a, copy, c]);
        assert_eq!(ssa.op(copy).parent_block(), Some(ssa.top()));
        // 借出的是最后一个时，块尾指向新 op
        let mut child = ssa.lend(c).unwrap();
        let top = child.top();
        let copy2 = child.clone_tree(c, &mut Mapping::new());
        child.op_mut(copy2).insert(At::End(top));
        child.op_mut(c).erase();
        ssa.unlend(child).unwrap();
        assert_eq!(ssa.block(ssa.top()).last_op(), Some(copy2));
        assert_eq!(ssa.block(ssa.top()).ops().collect::<Vec<_>>(), alloc::vec![a, copy, copy2]);
        // 在子 IR 里删掉：从原位摘掉
        let mut child = ssa.lend(copy).unwrap();
        child.op_mut(copy).erase();
        ssa.unlend(child).unwrap();
        assert_eq!(ssa.block(ssa.top()).ops().collect::<Vec<_>>(), alloc::vec![a, copy2]);
        assert_eq!(ssa.block(ssa.top()).len(), 2);
    }
    /// 一批一起借出（各线程同时搬）与逐个借出：子 IR 的内容、归还后的 IR 都相同；子 IR 里换掉、删掉借出的 op 也照常归还
    #[test]
    fn lend_many_matches_one_by_one() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut src = String::new();
        for k in 0..40 {
            src.push_str(&alloc::format!("func.func @f{k}(%arg0: i32, %arg1: i32) -> i32 {{\n  %0 = arith.addi %arg0, %arg1 : i32\n  %1 = arith.subi %0, %arg0 : i32\n  return %1 : i32\n}}\n"));
        }
        let exec = crate::test_exec();
        let run = |many: bool| {
            let mut ssa = ds.parse(&ctx, &src, &exec).unwrap();
            let ops: Vec<OpId> = ssa.block(ssa.top()).ops().collect();
            let mut kids: Vec<SsaCfg<'_>> = if many {
                let plans: Vec<LendPlan> = ops.iter().map(|&o| ssa.lend_plan(o).unwrap()).collect();
                ssa.lend_many(plans, &exec as &dyn crate::Exec)
            } else {
                ops.iter().map(|&o| ssa.lend(o).unwrap()).collect()
            };
            let shown: Vec<String> = kids.iter().map(|c| ds.print(&ctx, c, false, &exec)).collect();
            // 第 3 个换成自己的拷贝，第 5 个删掉，第 7 个删掉里面的一条 subi 之前先改用 addi 的结果
            let (t, o) = (kids[3].top(), ops[3]);
            let copy = kids[3].clone_tree(o, &mut Mapping::new());
            kids[3].op_mut(copy).insert(At::End(t));
            kids[3].op_mut(o).erase();
            kids[5].op_mut(ops[5]).erase();
            for c in kids {
                ssa.unlend(c).unwrap();
            }
            (shown, ds.print(&ctx, &ssa, false, &exec), ssa.block(ssa.top()).len())
        };
        let (one, many) = (run(false), run(true));
        assert_eq!(one.2, 39);
        assert_eq!(one, many);
    }
    /// [`dialects`] 加上 builtin 方言（`module`）
    fn dialects_with_module() -> Dialects {
        let mut d = dialects();
        d.add(crate::dialects::builtin::BuiltinDialect::all());
        d
    }

    /// 嵌套的模块：顶层两个 `module`，各含两个函数
    fn nested_modules() -> String {
        let mut src = String::new();
        for m in 0..2 {
            src.push_str("module {\n");
            for k in 0..2 {
                src.push_str(&alloc::format!("  func.func @m{m}f{k}(%arg0: i32) -> i32 {{\n    return %arg0 : i32\n  }}\n"));
            }
            src.push_str("}\n");
        }
        src
    }

    /// `apart`（能不能各线程同时搬）：并列的 op 可以；同一个 op 出现两次、一个在另一个的 region 里（不论先后）不可以
    #[test]
    fn apart_rejects_duplicates_and_nesting() {
        let (ctx, ds) = (Context::new(), dialects_with_module());
        let exec = crate::test_exec();
        let src = nested_modules();
        let ssa = ds.parse(&ctx, &src, &exec).unwrap();
        let mods: Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        assert_eq!(mods.len(), 2);
        let inner = |m: OpId| -> Vec<OpId> { ssa.region(ssa.op(m).regions()[0]).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect() };
        let (f0, f1) = (inner(mods[0]), inner(mods[1]));
        assert_eq!((f0.len(), f1.len()), (2, 2));
        let plans = |ops: &[OpId]| -> Vec<LendPlan> { ops.iter().map(|&o| ssa.lend_plan(o).unwrap()).collect() };
        // 并列：两个模块；同一模块里的两个函数；不同模块里的函数
        assert!(ssa.apart(&plans(&mods)));
        assert!(ssa.apart(&plans(&f0)));
        assert!(ssa.apart(&plans(&[f0[0], f1[1]])));
        // 重复
        assert!(!ssa.apart(&plans(&[mods[0], mods[0]])));
        // 包含：外层在前、外层在后都算；与别的模块里的函数不相干
        assert!(!ssa.apart(&plans(&[mods[0], f0[1]])));
        assert!(!ssa.apart(&plans(&[f0[0], mods[0]])));
        assert!(!ssa.apart(&plans(&[mods[1], f0[0], f1[0]])));
        assert!(ssa.apart(&plans(&[mods[1], f0[0]])));
    }

    /// 一批里有互相包含的 op 时 `lend_many` 不并行搬，退回依次借出，结果与逐个 `lend_planned` 相同：
    /// 外层借走后里面的函数已不在父 IR，第二步取不到而 panic（调用方的差错），不是两个线程碰同一项
    #[test]
    fn lend_many_nested_falls_back_to_one_by_one() {
        let (ctx, ds) = (Context::new(), dialects_with_module());
        let (exec, src) = (crate::test_exec(), nested_modules());
        let run = |many: bool| -> bool {
            let mut ssa = ds.parse(&ctx, &src, &exec).unwrap();
            let m = ssa.block(ssa.top()).ops().next().unwrap();
            let f = ssa.block(ssa.region(ssa.op(m).regions()[0]).blocks()[0]).ops().next().unwrap();
            let plans = alloc::vec![ssa.lend_plan(m).unwrap(), ssa.lend_plan(f).unwrap()];
            let exec = &exec;
            std::panic::catch_unwind(core::panic::AssertUnwindSafe(move || {
                if many {
                    let _ = ssa.lend_many(plans, exec as &dyn crate::Exec);
                } else {
                    for p in plans {
                        let _ = ssa.lend_planned(p);
                    }
                }
            }))
            .is_err()
        };
        assert!(run(false), "逐个借出：里面的函数已随外层借走");
        assert!(run(true), "成批借出：同样的结果");
    }

    /// 并列的一批（不同模块里的函数）照常各线程同时搬，归还后 IR 不变
    #[test]
    fn lend_many_across_modules_round_trips() {
        let (ctx, ds) = (Context::new(), dialects_with_module());
        let (exec, src) = (crate::test_exec(), nested_modules());
        let mut ssa = ds.parse(&ctx, &src, &exec).unwrap();
        let before = ds.print(&ctx, &ssa, false, &exec);
        let mods: Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let fns: Vec<OpId> = mods.iter().flat_map(|&m| ssa.region(ssa.op(m).regions()[0]).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
        assert_eq!(fns.len(), 4);
        let plans: Vec<LendPlan> = fns.iter().map(|&o| ssa.lend_plan(o).unwrap()).collect();
        let kids = ssa.lend_many(plans, &exec as &dyn crate::Exec);
        assert_eq!(kids.len(), 4);
        for c in kids {
            ssa.unlend(c).unwrap();
        }
        assert_eq!(ds.print(&ctx, &ssa, false, &exec), before);
    }
}

