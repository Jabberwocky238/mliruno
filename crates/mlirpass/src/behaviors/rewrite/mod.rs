//! 行为"改写规则"：以某个 op 为根、匹配一片 IR 并改写（MLIR 的 `RewritePattern`）。
//!
//! - [`Rule`]：一条规则一个类型，绑定根 op 类型、带优先级；一个 op 可以有多条，外部 crate 也能给已有 op 加。
//! - [`RuleTable`]：按根 op 名分组、组内按优先级从大到小（同优先级按登记先后）排好，由用到它的 pass 保存。
//! - [`RuleRewriter`]：规则只能经它改 IR；它记下每一处改动（新建、修改、删除），规则返回后由驱动读取，决定哪些 op
//!   要再看一遍。没有回调。

mod affine;
mod amdgpu;
mod shard;
mod arith;
mod bounds;
mod bufferization;
mod cf;
pub(crate) use cf::uniform_block_args;
mod dealloc_simplify;
mod complex;
mod index;
mod linalg;
mod linalg_pack;
mod memref;
mod nvvm;
mod memref_alloca_scope;
mod memref_reshape;
mod memref_strided;
mod reshape_compose;
mod region_branch;
mod scf;
mod scf_forall;
mod scf_parallel;
mod tensor;
mod tensor_pad;
mod tensor_reshape;
mod tosa;
mod unit_dims;
mod vector;
pub(crate) use vector::register_mask_folds;
#[cfg(test)]
mod test_arith;
mod export;
pub(crate) use export::{after as rule_export_after, before as rule_export_before, sink as rule_export_sink};
#[cfg(test)]
mod test_cf;
#[cfg(test)]
mod test_complex;
#[cfg(test)]
mod test_dom;
#[cfg(test)]
mod test_scf;
#[cfg(test)]
mod test_tensor;

use alloc::boxed::Box;
use core::any::Any;
use core::marker::PhantomData;
use alloc::vec::Vec;

use super::{Table, Typed};
use mlircontext::{BlockId, Op, OpId, RegionId};
use mlircontext::StaticSingleAssignment;

use super::RuleRewriter;

pub(crate) use region_branch::BranchMap;
pub(crate) use dealloc_simplify::BufferOrigin;
pub(crate) use memref_strided::ExtractStridedMetadataConstants;
pub(crate) use tosa::{tosa_const_shape, tosa_equalize_ranks, tosa_storage};
pub(crate) use unit_dims::{concat_maps, inverse_permutation};
pub(crate) use tensor_reshape::groups_attr;
pub(crate) use vector::combine as vector_combine;
pub(crate) use cf::{Case as CfCase, case_bits as cf_case_bits, cases as cf_cases, make_switch as make_cf_switch};
pub(crate) use vector::masking as vector_masking;

/// 一条改写规则：根是 `Root` 类型的 op
pub trait Rule<'a>: Send + Sync {
    /// 根 op
    type Root: Op;
    /// 优先级：同一个根上大的先试（MLIR 的 benefit；DRR 规则是源模式里 op 的个数）
    const BENEFIT: u16 = 1;

    /// 匹配并改写以 `op`（结构体为 `root`）为根的 IR；匹配不上返回 `false`，此时不得改动任何东西
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;

    /// 便宜的预判，不转换出根结构体：为假时 [`Self::rewrite`] 一定匹配不上（规则自己最先查的条件，如被调者的名字）。
    /// 一个根上所有规则都答假时驱动不转换结构体（转换要复制 op 的全部属性：统筹采样 regex_lite release 里 CallOp 根
    /// 约 2.4%）。默认为真
    fn may_match(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> bool {
        true
    }
}

/// 改写由函数 `F` 给的规则，根是 `T`（见 [`op_rule`]）
pub(crate) struct OpRule<T, F, const B: u16 = 1> {
    f: F,
    _t: PhantomData<fn() -> T>,
}

/// 只是拿根的字段调一次共用函数的规则：登记时写成闭包，不各写一个类型
pub(crate) fn op_rule<T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync>(f: F) -> OpRule<T, F> {
    OpRule { f, _t: PhantomData }
}

/// 同 [`op_rule`]，优先级为 `B`
fn op_rule_of<const B: u16, T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync>(f: F) -> OpRule<T, F, B> {
    OpRule { f, _t: PhantomData }
}

impl<'a, T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync, const B: u16> Rule<'a> for OpRule<T, F, B> {
    type Root = T;
    const BENEFIT: u16 = B;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        (self.f)(r, op, rw)
    }
}

/// 某个 region 的支配关系（块按 region 里的次序编号，只看从入口走得到的块）。
/// `version` 记下算的时候 IR 的控制流版本，复用前比一下（见 [`DomMemo::get`]）
#[derive(Debug, Clone)]
pub(crate) struct DomFacts {
    pub(crate) region: RegionId,
    pub(crate) index: mlircontext::IdMap<BlockId, usize>,
    blocks: Vec<BlockId>,
    /// 算的时候 IR 的控制流版本（[`StaticSingleAssignment::cfg_version`]）：版本没变就照样对
    version: u64,
    /// 按序号的后继 / 前驱，扁平存放：第 i 块的后继是 `succ_idx[succ_off[i]..succ_off[i + 1]]`（不在本 region 的后继不算；
    /// 可能有重复边），前驱同理（按前驱序号递增）。重算时原地清空再填，不为每块分配
    succ_off: Vec<usize>,
    succ_idx: Vec<usize>,
    pred_off: Vec<usize>,
    pred_idx: Vec<usize>,
    /// 排前驱时各块的写入位置（重算时复用）
    fill: Vec<usize>,
    /// 支配树（重算时原地 `rebuild`，缓冲区复用）
    dom: Option<moremath::DomTree>,
    /// 按序号：是循环头（见 [`Self::loop_header`]）
    /// 各块是不是循环头，查到才算（0 未算、1 否、2 是）：建的时候全算一遍太贵，规则只问少数几个块
    loop_heads: Vec<core::cell::Cell<u8>>,
    /// debug 构建核对用：算的时候各块终结符的后继依次排开，第 i 块的是 `succ[succ_end[i - 1]..succ_end[i]]`
    #[cfg(debug_assertions)]
    succ: Vec<BlockId>,
    #[cfg(debug_assertions)]
    succ_end: Vec<usize>,
}

impl DomFacts {
    /// 空的一份（缓冲区由 [`Self::rebuild`] 填）
    fn empty(r: RegionId) -> Self {
        Self {
            region: r,
            index: mlircontext::IdMap::default(),
            blocks: Vec::new(),
            version: u64::MAX,
            succ_off: Vec::new(),
            succ_idx: Vec::new(),
            pred_off: Vec::new(),
            pred_idx: Vec::new(),
            fill: Vec::new(),
            dom: None,
            loop_heads: Vec::new(),
            #[cfg(debug_assertions)]
            succ: Vec::new(),
            #[cfg(debug_assertions)]
            succ_end: Vec::new(),
        }
    }

    /// 在自己的缓冲区上重算 region `r` 的支配关系（各 `Vec` 清空保容量，不整个丢掉重建）：块按 region 里的次序编号，
    /// 后继取各块终结符的后继。region 没有块时为假（此时内容作废，版本记成永不命中）
    fn rebuild(&mut self, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let Self { region, index, blocks, version, succ_off, succ_idx, pred_off, pred_idx, fill, dom, loop_heads, .. } = self;
        *region = r;
        *version = u64::MAX;
        blocks.clear();
        blocks.extend_from_slice(ssa.region(r).blocks());
        if blocks.is_empty() {
            return false;
        }
        let n = blocks.len();
        index.clear();
        for (i, &b) in blocks.iter().enumerate() {
            index.insert(b, i);
        }
        #[cfg(debug_assertions)]
        {
            self.succ.clear();
            self.succ_end.clear();
        }
        succ_off.clear();
        succ_idx.clear();
        succ_off.push(0);
        for &b in blocks.iter() {
            if let Some(t) = ssa.block(b).last_op() {
                for s in ssa.op(t).successors() {
                    #[cfg(debug_assertions)]
                    self.succ.push(*s);
                    if let Some(&j) = index.get(s) {
                        succ_idx.push(j);
                    }
                }
            }
            #[cfg(debug_assertions)]
            self.succ_end.push(self.succ.len());
            succ_off.push(succ_idx.len());
        }
        let g = Flat { off: succ_off, idx: succ_idx };
        match dom {
            Some(d) => d.rebuild(&g, 0),
            None => *dom = Some(moremath::DomTree::new(&g, 0)),
        }
        // 前驱：按目标计数再按前驱序号依次放（同原来逐个 push 的次序）
        pred_off.clear();
        pred_off.resize(n + 1, 0);
        for &x in succ_idx.iter() {
            pred_off[x + 1] += 1;
        }
        for i in 0..n {
            pred_off[i + 1] += pred_off[i];
        }
        pred_idx.clear();
        pred_idx.resize(succ_idx.len(), 0);
        fill.clear();
        fill.extend_from_slice(&pred_off[..n]);
        for v in 0..n {
            for &x in &succ_idx[succ_off[v]..succ_off[v + 1]] {
                pred_idx[fill[x]] = v;
                fill[x] += 1;
            }
        }
        loop_heads.clear();
        loop_heads.resize_with(n, || core::cell::Cell::new(0));
        *version = ssa.cfg().version();
        true
    }

    /// 块数
    pub(crate) fn len(&self) -> usize {
        self.blocks.len()
    }

    /// 第 `i` 块的后继（序号）
    pub(crate) fn succs(&self, i: usize) -> &[usize] {
        &self.succ_idx[self.succ_off[i]..self.succ_off[i + 1]]
    }

    /// 第 `i` 块的前驱（序号，递增）
    pub(crate) fn preds(&self, i: usize) -> &[usize] {
        &self.pred_idx[self.pred_off[i]..self.pred_off[i + 1]]
    }

    /// 第 `i` 块是循环头：有回边进来，即某个前驱块被它支配（从入口出发、不经过它走不到）；自环、入口块有前驱也算。
    /// 不经过它从入口走得到的块超过 [`Self::LOOP_WALK`] 个时当作是（照原来遍历的截断，判断结果逐个相同）。
    /// 前驱按 op 的后继用处数（不只终结符），与原来的遍历一致
    fn compute_loop_header(&self, ssa: &StaticSingleAssignment<'_>, bi: usize) -> bool {
        let b = self.blocks[bi];
        let preds: Vec<BlockId> = ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect();
        if preds.contains(&b) {
            return true;
        }
        if bi == 0 {
            return !preds.is_empty();
        }
        // 不经过 b 从入口走得到的块 = 可达块去掉 b 的支配子树（b 不可达时就是全部可达块）
        let Some(dom) = &self.dom else { return false };
        if dom.reverse_postorder().len() - dom.subtree_len(bi) > Self::LOOP_WALK {
            return true;
        }
        let in_walk = |p: &BlockId| {
            let Some(&pi) = self.index.get(p) else { return false };
            dom.reachable(pi) && !dom.dominates(bi, pi)
        };
        preds.iter().any(|p| !in_walk(p))
    }

    /// 判循环头时不经过它从入口走得到的块数上限，超过就当作是
    pub(crate) const LOOP_WALK: usize = 1024;

    /// `b` 是这个 region 的循环头（见 [`Self::compute_loop_header`]，第一次问到时算、记下）；不在这个 region 的块为 `None`
    pub(crate) fn loop_header(&self, ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Option<bool> {
        let &i = self.index.get(&b)?;
        let c = &self.loop_heads[i];
        if c.get() == 0 {
            c.set(if self.compute_loop_header(ssa, i) { 2 } else { 1 });
        }
        Some(c.get() == 2)
    }

    /// debug 构建核对：控制流（块与次序、各块终结符的后继）与算的时候一样
    #[cfg(debug_assertions)]
    fn matches(&self, ssa: &StaticSingleAssignment<'_>) -> bool {
        let blocks = ssa.region(self.region).blocks();
        if blocks != self.blocks.as_slice() {
            return false;
        }
        let mut from = 0;
        for (i, &b) in blocks.iter().enumerate() {
            let now: &[BlockId] = match ssa.block(b).last_op() {
                Some(t) => ssa.op(t).successors(),
                None => &[],
            };
            if now != &self.succ[from..self.succ_end[i]] {
                return false;
            }
            from = self.succ_end[i];
        }
        true
    }

    /// 第 `i` 块
    pub(crate) fn block(&self, i: usize) -> BlockId {
        self.blocks[i]
    }

    /// `a` 支配 `b`（两块都从入口走得到）；不在这个 region 的块为假
    pub(crate) fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let (Some(&x), Some(&y)) = (self.index.get(&a), self.index.get(&b)) else { return false };
        self.dom.as_ref().is_some_and(|d| d.dominates(x, y))
    }
}

/// 重写驱动持有的支配关系缓存：记下算的时候 IR 的控制流版本（[`StaticSingleAssignment::cfg_version`]），版本没变就照用，变了才重算。
/// 编译速度：多数改写不动控制流，命中只比一个整数（原来每次改 IR 都作废、下次查询逐块核对后继，O(块数)，
/// regex_lite 的 canonicalize 里 DomMemo::get 累计 9.4%）
#[derive(Debug, Default)]
pub(crate) struct DomMemo {
    slot: core::cell::RefCell<Option<DomFacts>>,
    /// debug 构建的计数（查询次数、重建次数、其中因换 region 而重建的次数）；设了 `MLIRUNO_DEBUG_DOMSTATS` 时析构打印
    #[cfg(debug_assertions)]
    stats: core::cell::Cell<[u64; 3]>,
}

#[cfg(debug_assertions)]
impl Drop for DomMemo {
    fn drop(&mut self) {
        let [gets, builds, switches] = self.stats.get();
        if gets > 0 && std::env::var_os("MLIRUNO_DEBUG_DOMSTATS").is_some() {
            std::eprintln!("DomMemo: get {gets}, build {builds}（换 region {switches}）");
        }
    }
}

impl DomMemo {
    /// region `r` 的支配关系：缓存的是这个 region 的、且 IR 的控制流版本没变就用，否则现算、存下
    pub(crate) fn get(&self, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Option<core::cell::Ref<'_, DomFacts>> {
        let hit = self.slot.borrow().as_ref().is_some_and(|f| f.region == r && f.version == ssa.cfg().version());
        #[cfg(debug_assertions)]
        {
            let [g, b, s] = self.stats.get();
            let switch = !hit && self.slot.borrow().as_ref().is_some_and(|f| f.region != r);
            self.stats.set([g + 1, b + u64::from(!hit), s + u64::from(switch)]);
        }
        // 版本没变而控制流变了：有改控制流的入口漏了加版本（见 StaticSingleAssignment::cfg_version）
        #[cfg(debug_assertions)]
        if hit {
            assert!(self.slot.borrow().as_ref().is_some_and(|f| f.matches(ssa)), "控制流变了而 cfg_version 没变");
        }
        if !hit {
            // 原地重算：上一份的缓冲区留着复用，不整个释放再分配
            let mut slot = self.slot.borrow_mut();
            if !slot.get_or_insert_with(|| DomFacts::empty(r)).rebuild(ssa, r) {
                return None;
            }
        }
        core::cell::Ref::filter_map(self.slot.borrow(), Option::as_ref).ok()
    }
}

/// 根类型为 `T` 的一条规则（去掉生命周期参数后的样子，好放进同一张列表）
trait RootRule<T>: Send + Sync {
    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool;
    /// 规则的类型名（规则导出用）
    fn name(&self) -> &'static str;
}

impl<T, R: for<'a> Rule<'a, Root = T>> RootRule<T> for R {
    fn name(&self) -> &'static str {
        core::any::type_name::<R>()
    }

    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        Rule::rewrite(self, root, op, rw)
    }

    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        Rule::may_match(self, ssa, op)
    }
}

/// 一个根 op 上的全部规则：op 只转换成结构体一次，依次试（没匹配上的规则不改 IR，结构体一直有效）
trait RootRules: Send + Sync {
    fn apply<'a>(&self, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
    /// 登记时取回具体类型
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// 延后谓词（[`RuleTable::defer`]）
type Defer = dyn Fn(OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync;

/// 根类型为 `T` 的规则，按优先级从大到小；`defers` 有一条为真时这个 op 先不转换
struct Rules<T: 'static> {
    list: Vec<(u16, Box<dyn RootRule<T>>)>,
    defers: Vec<Box<Defer>>,
}

impl<T: Op + 'static> RootRules for Rules<T> {
    fn apply<'a>(&self, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        // 预判都答假的根不转换结构体；答假的规则不试（它的 rewrite 一定返回假、不改 IR，结果相同）
        if !self.list.iter().any(|(_, r)| r.may_match(rw.ssa(), op)) {
            return false;
        }
        if self.defers.iter().any(|d| d(op, rw)) {
            return false;
        }
        let Some(root) = rw.ssa().op(op).get::<T>() else { return false };
        self.list.iter().any(|(_, r)| {
            let hit = r.may_match(rw.ssa(), op) && r.rewrite(&root, op, rw);
            if hit {
                rw.fired(r.name());
            }
            hit
        })
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 改写规则表：完整根 op 名 → 规则（按优先级从大到小）。由用到它的 pass 保存
#[derive(Default)]
pub struct RuleTable {
    rules: Table<dyn RootRules>,
}

impl RuleTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言规范化规则的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        affine::register(&mut t);
        amdgpu::register(&mut t);
        shard::register(&mut t);
        arith::register(&mut t);
        bufferization::register(&mut t);
        cf::register(&mut t);
        complex::register(&mut t);
        index::register(&mut t);
        linalg::register(&mut t);
        linalg_pack::register(&mut t);
        tosa::register(&mut t);
        memref::register(&mut t);
        memref_reshape::register(&mut t);
        memref_alloca_scope::register(&mut t);
        memref_strided::register(&mut t);
        nvvm::register(&mut t);
        scf::register(&mut t);
        scf_forall::register(&mut t);
        scf_parallel::register(&mut t);
        tensor::register(&mut t);
        tensor_reshape::register(&mut t);
        tensor_pad::register(&mut t);
        vector::register(&mut t);
        t
    }

    /// 再登记 `bufferization.dealloc` 的规范化规则（MLIR `populateDeallocOpCanonicalizationPatterns`）
    pub(crate) fn dealloc_canonicalization(&mut self) -> &mut Self {
        bufferization::register_dealloc(self);
        self
    }

    /// tosa 各 op 的规范化规则（`-tosa-layerwise-constant-fold` 等 tosa pass 自带的那一份）
    pub(crate) fn tosa_canonicalization(&mut self) -> &mut Self {
        tosa::register(self);
        self
    }

    /// `linalg-fold-unit-extent-dims` 第一段：generic 去掉单次循环、pad 去掉单位维（MLIR `populateFoldUnitExtentDimsPatterns`）；
    /// `slices` 即用降秩切片代替重排
    pub(crate) fn fold_unit_extent_dims(&mut self, slices: bool) -> &mut Self {
        unit_dims::register_drop(self, slices);
        self
    }

    /// `linalg-fold-unit-extent-dims` 第二段：init 挪进输入、降秩切片，重排策略下加 collapse / expand 的规范化；
    /// `tensor.empty` 的规范化（MLIR `populateMoveInitOperandsToInputPattern` + `populateFoldUnitExtentDimsCanonicalizationPatterns`）
    pub(crate) fn fold_unit_extent_dims_canonicalization(&mut self, slices: bool) -> &mut Self {
        unit_dims::register_canonicalization(self, slices);
        if !slices {
            tensor_reshape::register(self);
        }
        linalg::register_fill(self);
        tensor::register_empty(self);
        self
    }

    /// 再登记 vector 方言的向量到向量规范化规则（MLIR `populateVectorToVectorCanonicalizationPatterns`）
    pub(crate) fn vector_to_vector(&mut self) -> &mut Self {
        vector::register_to_vector(self);
        self
    }

    /// 根类型为 `T` 的规则组（没有时建一个空的）
    fn group<T: Op + 'static>(&mut self) -> &mut Rules<T> {
        let groups = self.rules.list_mut(Typed::<T>::name());
        if groups.is_empty() {
            groups.push(Box::new(Rules::<T> { list: Vec::new(), defers: Vec::new() }));
        }
        let Some(rules) = groups[0].as_any_mut().downcast_mut::<Rules<T>>() else {
            panic!("同一个 op 名登记了不同的根类型：{}", Typed::<T>::name());
        };
        rules
    }

    /// 登记延后：`defer(op, rw)` 为真时根为 `T` 的 `op` 先不转换（哪条规则都不试），由吃掉它的规则（如 aarch64 掩码合并的
    /// 外层 `xor` 连同内层的 `and` / `xor` 一起选）删掉。没人删的，选指令收尾报"没能转换"
    pub(crate) fn defer<T: Op + 'static>(&mut self, defer: impl Fn(OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync + 'static) -> &mut Self {
        self.group::<T>().defers.push(Box::new(defer));
        self
    }

    /// 登记一条规则；同优先级的排在已登记的之后
    pub fn add<T: Op + 'static, R: for<'a> Rule<'a, Root = T> + 'static>(&mut self, rule: R) -> &mut Self {
        let rules = self.group::<T>();
        let b = <R as Rule<'static>>::BENEFIT;
        let at = rules.list.iter().position(|h| h.0 < b).unwrap_or(rules.list.len());
        rules.list.insert(at, (b, Box::new(rule)));
        self
    }

    /// 依次试以 `op` 为根的规则，第一条成功的生效；有改写返回 `true`
    /// 有以 `name` 为根的规则
    pub(crate) fn covers(&self, name: &str) -> bool {
        self.rules.contains(name)
    }

    pub(crate) fn apply(&self, op: OpId, rw: &mut RuleRewriter<'_, '_>) -> bool {
        let ctx = rw.ctx();
        *rw.branch_map() = None;
        let done = self.rules.get(ctx.sym_str(rw.ssa().op(op).data().name())).is_some_and(|h| h.apply(op, rw));
        *rw.branch_map() = None;
        done
    }
}

/// 扁平存放的后继表，给 [`moremath::DomTree`] 当图用
struct Flat<'g> {
    off: &'g [usize],
    idx: &'g [usize],
}

impl moremath::Graph for Flat<'_> {
    fn len(&self) -> usize {
        self.off.len() - 1
    }

    fn successors(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        self.idx[self.off[n]..self.off[n + 1]].iter().copied()
    }
}
