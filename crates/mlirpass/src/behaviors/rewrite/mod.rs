//! 行为"改写规则"：以某个 op 为根、匹配一片 IR 并改写（MLIR 的 `RewritePattern`）。
//!
//! - [`Rule`]：一条规则一个类型，绑定根 op 类型、带优先级；一个 op 可以有多条，外部 crate 也能给已有 op 加。
//! - [`RuleTable`]：按根 op 名分组、组内按优先级从大到小（同优先级按登记先后）排好，由用到它的 pass 保存。
//! - [`Rewriter`]：规则只能经它改 IR；它记下每一处改动（新建、修改、删除），规则返回后由驱动读取，决定哪些 op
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
mod test_scf;
#[cfg(test)]
mod test_tensor;

use alloc::boxed::Box;
use core::any::Any;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Table, Typed};
use mlircontext::{BlockId, Context, Op, OperationState, OpId, RegionId, Ty, Type, ValueId};
use mlirformat::{At, Dialects, Mapping, SsaCfg};

use crate::Behaviors;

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
    type Root: Op<'a>;
    /// 优先级：同一个根上大的先试（MLIR 的 benefit；DRR 规则是源模式里 op 的个数）
    const BENEFIT: u16 = 1;

    /// 匹配并改写以 `op`（结构体为 `root`）为根的 IR；匹配不上返回 `false`，此时不得改动任何东西
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;

    /// 便宜的预判，不转换出根结构体：为假时 [`Self::rewrite`] 一定匹配不上（规则自己最先查的条件，如被调者的名字）。
    /// 一个根上所有规则都答假时驱动不转换结构体（转换要复制 op 的全部属性：统筹采样 regex_lite release 里 CallOp 根
    /// 约 2.4%）。默认为真
    fn may_match(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> bool {
        true
    }
}

/// 一处改动：驱动据此决定哪些 op 要再看一遍
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    /// 新建（已插入）的 op
    Inserted(OpId),
    /// 原地改过的 op（操作数、属性等）
    Modified(OpId),
    /// 删掉的 op（连同 region 里的 op）；`revisit`：删之前，操作数剩余使用不超过两个的定义 op
    Erased { ops: Vec<OpId>, revisit: Vec<OpId> },
}

/// 规则改 IR 的唯一途径：包着 SSA，记下每一处改动

pub struct Rewriter<'s, 'a> {
    ssa: &'s mut SsaCfg<'a>,
    ctx: &'s Context,
    dialects: &'s Dialects,
    behaviors: &'s Behaviors,
    log: Vec<Change>,
    /// 本次 [`RuleTable::apply`] 里算过的 region 分支数据流（op 与结果）：同一个根上的几条通用规则共用；
    /// 规则匹配不上时不改 IR，所以在一次 `apply` 之内一直有效
    branch_map: Option<(OpId, Option<region_branch::BranchMap>)>,
    /// 转换开始前就有的 `builtin.unrealized_conversion_cast`（升序）：物化时不复用（同 MLIR：转换驱动只复用自己物化的）
    old_casts: &'s [OpId],
    /// 驱动给的支配关系缓存（见 [`DomMemo`]）；没有时规则自己现算
    dom_memo: Option<&'s DomMemo>,
    /// 规则导出（见 [`export`]）开着时：生效的规则的类型名、"旧值的使用全部改成新值"的记录；关着时不记
    trace: Option<Trace>,
}

/// 规则导出用的记录（见 [`export`]）
#[derive(Default)]
pub(crate) struct Trace {
    pub(crate) fired: Option<&'static str>,
    pub(crate) replaced: Vec<(ValueId, ValueId)>,
}

/// 某个 region 的支配关系（块按 region 里的次序编号，只看从入口走得到的块）：先序区间 `[pre, post)`，a 支配 b ⇔
/// `pre[a] <= pre[b] < post[a]`；不可达的块 `pre` 为 `usize::MAX`。`reach` 是从入口走得到的块数。
/// `version` 记下算的时候 IR 的控制流版本，复用前比一下（见 [`DomMemo::get`]）
#[derive(Debug, Clone)]
pub(crate) struct DomFacts {
    pub(crate) region: RegionId,
    pub(crate) index: mlircontext::IdMap<BlockId, usize>,
    pub(crate) pre: Vec<usize>,
    pub(crate) post: Vec<usize>,
    pub(crate) reach: usize,
    blocks: Vec<BlockId>,
    /// 算的时候 IR 的控制流版本（[`SsaCfg::cfg_version`]）：版本没变就照样对
    version: u64,
    /// 按序号的后继 / 前驱，扁平存放：第 i 块的后继是 `succ_idx[succ_off[i]..succ_off[i + 1]]`（不在本 region 的后继不算；
    /// 可能有重复边），前驱同理（按前驱序号递增）。重算时原地清空再填，不为每块分配
    succ_off: Vec<usize>,
    succ_idx: Vec<usize>,
    pred_off: Vec<usize>,
    pred_idx: Vec<usize>,
    /// 求先序区间用的栈（重算时复用）
    stack: Vec<(usize, bool)>,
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
            pre: Vec::new(),
            post: Vec::new(),
            reach: 0,
            blocks: Vec::new(),
            version: u64::MAX,
            succ_off: Vec::new(),
            succ_idx: Vec::new(),
            pred_off: Vec::new(),
            pred_idx: Vec::new(),
            stack: Vec::new(),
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
    fn rebuild(&mut self, ssa: &SsaCfg<'_>, r: RegionId) -> bool {
        let Self { region, index, pre, post, reach, blocks, version, succ_off, succ_idx, pred_off, pred_idx, stack, dom, loop_heads, .. } = self;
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
        let dom: &moremath::DomTree = match dom {
            Some(d) => {
                d.rebuild(&g, 0);
                d
            }
            None => dom.insert(moremath::DomTree::new(&g, 0)),
        };
        pre.clear();
        pre.resize(n, usize::MAX);
        post.clear();
        post.resize(n, 0);
        let mut t = 0;
        stack.clear();
        stack.push((0usize, false));
        while let Some((v, done)) = stack.pop() {
            if done {
                post[v] = t;
                continue;
            }
            pre[v] = t;
            t += 1;
            stack.push((v, true));
            for &c in dom.children(v).iter().rev() {
                stack.push((c, false));
            }
        }
        *reach = t;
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
        stack.clear();
        // 借栈当各目标的写入位置
        stack.extend(pred_off[..n].iter().map(|&o| (o, false)));
        for v in 0..n {
            for &x in &succ_idx[succ_off[v]..succ_off[v + 1]] {
                pred_idx[stack[x].0] = v;
                stack[x].0 += 1;
            }
        }
        loop_heads.clear();
        loop_heads.resize_with(n, || core::cell::Cell::new(0));
        *version = ssa.cfg_version();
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
    fn compute_loop_header(&self, ssa: &SsaCfg<'_>, bi: usize) -> bool {
        let b = self.blocks[bi];
        let preds: Vec<BlockId> = ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect();
        if preds.contains(&b) {
            return true;
        }
        if bi == 0 {
            return !preds.is_empty();
        }
        // 不经过 b 从入口走得到的块 = 可达块去掉 b 的支配子树（b 不可达时就是全部可达块）
        let b_reach = self.pre[bi] != usize::MAX;
        let size = self.reach - if b_reach { self.post[bi] - self.pre[bi] } else { 0 };
        if size > Self::LOOP_WALK {
            return true;
        }
        let in_walk = |p: &BlockId| {
            let Some(&pi) = self.index.get(p) else { return false };
            self.pre[pi] != usize::MAX && !(b_reach && self.pre[bi] <= self.pre[pi] && self.pre[pi] < self.post[bi])
        };
        preds.iter().any(|p| !in_walk(p))
    }

    /// 判循环头时不经过它从入口走得到的块数上限，超过就当作是
    pub(crate) const LOOP_WALK: usize = 1024;

    /// `b` 是这个 region 的循环头（见 [`Self::compute_loop_header`]，第一次问到时算、记下）；不在这个 region 的块为 `None`
    pub(crate) fn loop_header(&self, ssa: &SsaCfg<'_>, b: BlockId) -> Option<bool> {
        let &i = self.index.get(&b)?;
        let c = &self.loop_heads[i];
        if c.get() == 0 {
            c.set(if self.compute_loop_header(ssa, i) { 2 } else { 1 });
        }
        Some(c.get() == 2)
    }

    /// debug 构建核对：控制流（块与次序、各块终结符的后继）与算的时候一样
    #[cfg(debug_assertions)]
    fn matches(&self, ssa: &SsaCfg<'_>) -> bool {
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
        self.pre[x] != usize::MAX && self.pre[y] != usize::MAX && self.pre[x] <= self.pre[y] && self.pre[y] < self.post[x]
    }
}

/// 重写驱动持有的支配关系缓存：记下算的时候 IR 的控制流版本（[`SsaCfg::cfg_version`]），版本没变就照用，变了才重算。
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
    pub(crate) fn get(&self, ssa: &SsaCfg<'_>, r: RegionId) -> Option<core::cell::Ref<'_, DomFacts>> {
        let hit = self.slot.borrow().as_ref().is_some_and(|f| f.region == r && f.version == ssa.cfg_version());
        #[cfg(debug_assertions)]
        {
            let [g, b, s] = self.stats.get();
            let switch = !hit && self.slot.borrow().as_ref().is_some_and(|f| f.region != r);
            self.stats.set([g + 1, b + u64::from(!hit), s + u64::from(switch)]);
        }
        // 版本没变而控制流变了：有改控制流的入口漏了加版本（见 SsaCfg::cfg_version）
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

impl<'s, 'a> Rewriter<'s, 'a> {
    pub(crate) fn new(ssa: &'s mut SsaCfg<'a>, ctx: &'s Context, dialects: &'s Dialects, behaviors: &'s Behaviors) -> Self {
        // `ty_of` 拿 IR 里的句柄到 `ctx` 的表里取
        assert!(ctx.interners().same(ssa.interners()), "IR 不是由这个 Context 建的");
        Self {
            ssa,
            ctx,
            dialects,
            behaviors,
            log: Vec::new(),
            branch_map: None,
            old_casts: &[],
            dom_memo: None,
            trace: None,
        }
    }

    /// 规则导出：记下生效的规则与值的顶替（见 [`export`]）
    pub(crate) fn with_trace(mut self) -> Self {
        self.trace = Some(Trace::default());
        self
    }

    /// 见 [`Self::with_trace`]
    pub(crate) fn trace(&self) -> Option<&Trace> {
        self.trace.as_ref()
    }

    /// 带上驱动的支配关系缓存（见 [`DomMemo`]）
    pub(crate) fn with_dom_memo(mut self, m: &'s DomMemo) -> Self {
        self.dom_memo = Some(m);
        self
    }

    /// 驱动给的支配关系缓存
    pub(crate) fn dom_memo(&self) -> Option<&'s DomMemo> {
        self.dom_memo
    }

    /// 转换用：`old`（升序）是转换开始前就有的转换，物化时不复用
    pub(crate) fn keep_old_casts(mut self, old: &'s [OpId]) -> Self {
        self.old_casts = old;
        self
    }

    /// 见 [`Self::keep_old_casts`]
    pub(crate) fn old_casts(&self) -> &[OpId] {
        self.old_casts
    }

    /// 读 IR
    pub fn ssa(&self) -> &SsaCfg<'a> {
        self.ssa
    }

    pub fn ctx(&self) -> &'s Context {
        self.ctx
    }

    /// 值的类型的结构：经 `Context` 的驻留表借出，不占着 IR，改过 IR 之后照样能用。比较类型用句柄（`ty_id`）
    pub fn ty_of(&self, v: ValueId) -> &'s Type<'static> {
        self.ctx.interners().legacy_type(self.ssa.value(v).ty_id())
    }

    /// 方言注册表（副作用等按 op 查的事实经它取）
    pub fn dialects(&self) -> &'s Dialects {
        self.dialects
    }

    /// 各行为表
    pub fn behaviors(&self) -> &'s Behaviors {
        self.behaviors
    }

    /// 在 `before` 之前新建单结果 op `t`，返回它的结果
    pub fn create_value<T: Op<'a>>(&mut self, t: &T, before: OpId) -> ValueId {
        let n = self.create(t, before);
        self.ssa.op(n).result(0)
    }

    /// 在 `root` 之前新建单结果 op `t`，用它的结果替换 `root`；总是返回 `true`（规则里可以直接 `return`）
    pub fn replace_with<T: Op<'a>>(&mut self, root: OpId, t: &T) -> bool {
        let v = self.create_value(t, root);
        self.replace(root, &[v]);
        true
    }

    /// 在 `before` 之前新建 op `t`，返回它
    pub fn create<T: Op<'a>>(&mut self, t: &T, before: OpId) -> OpId {
        self.create_at(t, At::Before(before))
    }

    /// 在 `at` 处新建 op `t`，返回它（op 的 region 是新建的空 region）
    pub fn create_at<T: Op<'a>>(&mut self, t: &T, at: At) -> OpId {
        // `concat` 的容量正好：名字转成定长的 `Str` 时不必再分配一次
        self.create_state([T::DIALECT, ".", T::NAME].concat(), t.state(self.ssa.interners()), at)
    }

    /// 在 `at` 处按完整 op 名与状态新建 op（登记的 op 编号由名字查出）
    pub(crate) fn create_state(&mut self, name: String, st: OperationState<'a>, at: At) -> OpId {
        let op = self.dialects.create_state(self.ssa, name, st, at);
        self.log.push(Change::Inserted(op));
        op
    }

    /// 在 region `r` 末尾新建一个没有参数的空块
    pub fn add_block(&mut self, r: RegionId) -> BlockId {
        self.ssa.region_mut(r).add_block()
    }

    /// 把 region `src` 的块全部挪到 `dst` 开头（MLIR 的 `inlineRegionBefore`：挪块不让里面的 op 再看）
    pub fn inline_region(&mut self, src: RegionId, dst: RegionId) {
        self.ssa.region_mut(src).splice(dst, 0);
    }

    /// 把 region `src` 的块依次挪到块 `before` 之前（同一 region 里）
    pub fn inline_region_before(&mut self, src: RegionId, before: BlockId) {
        let r = self.ssa.block(before).parent().expect("块在 region 里");
        for b in self.ssa.region(src).blocks().to_vec() {
            let index = self.ssa.block(before).index();
            self.ssa.block_mut(b).move_to(r, index);
        }
    }

    /// 从 `op` 起（含）把所在块的后半截切成新块，返回新块（MLIR 的 `splitBlock`：挪动的 op 不再看）
    pub fn split_block(&mut self, op: OpId) -> BlockId {
        self.ssa.op_mut(op).split_block()
    }

    /// 在 `at` 处克隆 `op`（连同 region），操作数按 `map` 换，克隆出的东西记进 `map`；克隆出的每个 op 都算新插入
    pub fn clone(&mut self, op: OpId, map: &mut Mapping, at: At) -> OpId {
        let c = self.ssa.op_mut(op).clone_op(map);
        self.ssa.op_mut(c).insert(at);
        let all: Vec<OpId> = self.ssa.op(c).preorder().collect();
        self.log.extend(all.into_iter().map(Change::Inserted));
        c
    }

    /// 把 region `src` 的块克隆到 `dst` 末尾（MLIR 的 `cloneRegionBefore`）：`map` 里已有映射的块参数不再新建
    pub fn clone_region(&mut self, src: RegionId, dst: RegionId, map: &mut Mapping) {
        let blocks = self.ssa.region(src).blocks().to_vec();
        let mut made = Vec::with_capacity(blocks.len());
        for &b in &blocks {
            let nb = self.ssa.region_mut(dst).add_block();
            map.map_block(b, nb);
            for a in self.ssa.block(b).args().to_vec() {
                if map.value(a) == a {
                    let ty = self.ssa.value(a).ty_id();
                    let na = self.ssa.block_mut(nb).add_arg(ty, None);
                    map.map_value(a, na);
                }
            }
            made.push(nb);
        }
        for (&b, &nb) in blocks.iter().zip(&made) {
            for o in self.ssa.block(b).ops().collect::<Vec<_>>() {
                self.clone(o, map, At::End(nb));
            }
        }
    }

    /// 给块 `b` 末尾加一个类型为 `ty` 的参数
    pub fn add_arg(&mut self, b: BlockId, ty: Ty) -> ValueId {
        self.ssa.block_mut(b).add_arg(ty, None)
    }

    /// 把 `op` 第 `g` 组操作数整组换成 `vs`
    pub fn set_operand_group(&mut self, op: OpId, g: usize, vs: &[ValueId]) {
        self.ssa.op_mut(op).set_operand_group(g, vs);
        self.log.push(Change::Modified(op));
    }

    /// 把 op `t`（与 `op` 同名、分组不变）原地写回 `op`
    pub fn update<T: Op<'a>>(&mut self, op: OpId, t: &T) -> bool {
        let ok = self.ssa.op_mut(op).update(t).is_ok();
        if ok {
            self.log.push(Change::Modified(op));
        }
        ok
    }

    /// 把 `op` 的结果 `v` 的类型原地改成 `ty`
    pub(crate) fn set_result_type(&mut self, op: OpId, v: ValueId, ty: Ty) {
        self.ssa.value_mut(v).set_ty(ty);
        self.log.push(Change::Modified(op));
    }

    /// 给 `op` 加（或换掉同名的）可丢弃属性 `name`
    pub(crate) fn set_attr(&mut self, op: OpId, name: &'static str, value: mlircontext::Attribute<'a>) {
        self.ssa.op_mut(op).edit_attrs(|o, itn| o.set_attr(itn, mlircontext::NamedAttr { name: name.into(), value: Some(value) }));
        self.log.push(Change::Modified(op));
    }

    /// 把块参数 `v` 的类型原地改成 `ty`
    pub(crate) fn set_arg_type(&mut self, v: ValueId, ty: Ty) {
        self.ssa.value_mut(v).set_ty(ty);
        if let Some(op) = self.ssa.value(v).block().and_then(|b| self.ssa.block(b).parent_op()) {
            self.log.push(Change::Modified(op));
        }
    }

    /// 把 `op` 挪到 `before` 之前（MLIR 的 `moveOpBefore`）
    pub fn move_before(&mut self, op: OpId, before: OpId) {
        self.ssa.op_mut(op).move_to(At::Before(before));
        self.log.push(Change::Modified(op));
    }

    /// 把分支 op `op` 传给第 `k` 个后继的操作数换成 `vs`（经分支表）；改不了返回 `false`
    pub(crate) fn set_branch_operands(&mut self, table: &crate::BranchTable, op: OpId, k: usize, vs: Vec<ValueId>) -> bool {
        let ok = table.set_operands(self.ssa, op, k, vs);
        self.log.push(Change::Modified(op));
        ok
    }

    /// 把 `op` 的第 `i` 个操作数原地改成 `v`
    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        self.ssa.op_mut(op).set_operand(i, v);
        self.log.push(Change::Modified(op));
    }

    /// 把块 `src` 并到 `dest` 末尾：`src` 的块参数改用 `args`，op 依次挪过去（各算新插入），再删掉 `src`。
    /// `src` 不得再是谁的后继
    pub fn merge_blocks(&mut self, src: BlockId, dest: BlockId, args: &[ValueId]) {
        for (a, &v) in self.ssa.block(src).args().to_vec().into_iter().zip(args) {
            self.replace_all_uses(a, v);
        }
        for o in self.ssa.block(src).ops().collect::<Vec<_>>() {
            self.ssa.op_mut(o).move_to(At::End(dest));
            self.log.push(Change::Inserted(o));
        }
        self.ssa.block_mut(src).erase();
    }

    /// 删掉没有前驱了的块 `b`（连同其中的 op，从后往前删）
    pub fn erase_block(&mut self, b: BlockId) {
        debug_assert!(self.ssa.block(b).preds().is_empty(), "只删没有前驱的块");
        let ops: Vec<OpId> = self.ssa.block(b).ops().collect();
        for &o in ops.iter().rev() {
            self.erase(o);
        }
        self.ssa.block_mut(b).erase();
    }

    /// 删掉 `op` 在 `idxs` 处的操作数（原地修改）
    pub fn erase_operands(&mut self, op: OpId, idxs: &[usize]) {
        self.ssa.op_mut(op).erase_operands(idxs);
        self.log.push(Change::Modified(op));
    }

    /// 删掉块 `b` 在 `idxs` 处的参数（须已没有使用；算作修改块所在的 op）
    pub fn erase_block_args(&mut self, b: BlockId, idxs: &[usize]) {
        let mut idxs = idxs.to_vec();
        idxs.sort_unstable();
        for &i in idxs.iter().rev() {
            self.ssa.block_mut(b).erase_arg(i);
        }
        if let Some(p) = self.ssa.block(b).parent_op() {
            self.log.push(Change::Modified(p));
        }
    }

    /// 删掉 `op` 在 `idxs` 处的结果（须已没有使用）。MLIR 的 `eraseOpResults` 是新建一个少了这些结果的 op、
    /// 搬过 region 再替换旧 op；这里原地删，记账照它：旧 op 删除、新 op 插入、留下的结果的使用者修改、
    /// 操作数的定义 op 再看
    pub fn erase_results(&mut self, op: OpId, idxs: &[usize]) {
        self.ssa.op_mut(op).erase_results(idxs);
        let revisit: Vec<OpId> = self
            .ssa
            .op(op)
            .operands()
            .iter()
            .filter(|&&v| self.ssa.value(v).uses().iter().all(|u| u.op == op))
            .filter_map(|&v| self.ssa.value(v).defining_op())
            .collect();
        self.log.push(Change::Erased { ops: alloc::vec![op], revisit: Vec::new() });
        self.log.push(Change::Inserted(op));
        let users: Vec<OpId> = self.ssa.op(op).results().iter().flat_map(|&v| self.ssa.value(v).uses().iter().map(|u| u.op)).collect();
        self.log.extend(users.into_iter().map(Change::Modified));
        self.log.push(Change::Erased { ops: Vec::new(), revisit });
    }

    /// 把块 `src` 的 op 依次挪到 `before` 之前（各算新插入）：`src` 的块参数改用 `args`，再删掉 `src`
    pub fn inline_block_before(&mut self, src: BlockId, before: OpId, args: &[ValueId]) {
        for (a, &v) in self.ssa.block(src).args().to_vec().into_iter().zip(args) {
            self.replace_all_uses(a, v);
        }
        for o in self.ssa.block(src).ops().collect::<Vec<_>>() {
            self.ssa.op_mut(o).move_to(At::Before(before));
            self.log.push(Change::Inserted(o));
        }
        self.ssa.block_mut(src).erase();
    }

    /// 把方言 `ns` 的一段汇编（可有标签与段内跳转）整段编成机器码：内联汇编对编译器是不透明的一段（同 LLVM 的集成汇编器），
    /// 段内的标签只在段内解析。返回（字节，段内先用后定义的寄存器的类型，段内写到的寄存器的类型），见 [`Dialects::parse_asm`]。
    /// 读不通、引用段外符号时报错；读进来的 op 编码后就删掉
    pub fn assemble_asm(&mut self, ns: &str, src: &str) -> Result<(Vec<u8>, Vec<mlircontext::Type<'a>>, Vec<mlircontext::Type<'a>>), String> {
        let r = self.ssa.create_region();
        let res = self.assemble_in(ns, src, r);
        let blocks = self.ssa.region(r).blocks().to_vec();
        self.ssa.erase_blocks(&blocks);
        self.ssa.region_mut(r).erase();
        res
    }

    fn assemble_in(&mut self, ns: &str, src: &str, r: RegionId) -> Result<(Vec<u8>, Vec<mlircontext::Type<'a>>, Vec<mlircontext::Type<'a>>), String> {
        self.dialects.parse_asm(ns, self.ctx, self.ssa, r, src).map_err(|e| String::from(e.message()))?;
        let (bytes, fixups) = self.dialects.print_mc(self.ctx, self.ssa, r, 0, 0).map_err(|e| String::from(e.message()))?.into_parts();
        if !fixups.is_empty() {
            return Err(String::from("汇编引用了段外的符号"));
        }
        let blocks = self.ssa.region(r).blocks().to_vec();
        let live_in = blocks.first().map_or(Vec::new(), |&b| self.ssa.block(b).args().iter().map(|&a| self.ssa.value(a).ty().clone()).collect());
        let mut written = Vec::new();
        for b in blocks {
            for o in self.ssa.block(b).ops().collect::<Vec<_>>() {
                written.extend(self.ssa.op(o).results().iter().map(|&v| self.ssa.value(v).ty().clone()));
            }
        }
        Ok((bytes, live_in, written))
    }

    /// 交换两个 region 的块
    pub fn swap_regions(&mut self, a: RegionId, b: RegionId) {
        let tmp = self.ssa.create_region();
        self.ssa.region_mut(a).splice(tmp, 0);
        self.ssa.region_mut(b).splice(a, 0);
        self.ssa.region_mut(tmp).splice(b, 0);
        self.ssa.region_mut(tmp).erase();
    }

    /// `old` 的使用全部改成 `new`；每个使用者算作修改
    pub fn replace_all_uses(&mut self, old: ValueId, new: ValueId) {
        // 先记下使用者（直接记进日志，不另外分配）
        self.log.extend(self.ssa.value(old).uses().iter().map(|u| Change::Modified(u.op)));
        if let Some(t) = &mut self.trace {
            t.replaced.push((old, new));
        }
        self.ssa.value_mut(old).replace_all_uses(new);
    }

    /// `op` 的各结果改用 `with`，再删掉 `op`
    pub fn replace(&mut self, op: OpId, with: &[ValueId]) {
        // 按位置逐个取，不复制结果列表
        for (i, &new) in with.iter().enumerate().take(self.ssa.op(op).results().len()) {
            let old = self.ssa.op(op).results()[i];
            self.replace_all_uses(old, new);
        }
        self.erase(op);
    }

    /// 删掉 `op`（连同 region 里的 op）
    pub fn erase(&mut self, op: OpId) {
        // 没有 region 的 op（多数）不必走前序；有 region 时按"在不在 op 之内"判断，不在列表里线性查找
        let leaf = self.ssa.op(op).regions().is_empty();
        let ops: Vec<OpId> = if leaf { alloc::vec![op] } else { self.ssa.op(op).preorder().collect() };
        let mut revisit = Vec::new();
        for &x in &ops {
            Self::revisit_after_erase(self.ssa, op, x, leaf, |d| revisit.push(d));
        }
        self.ssa.op_mut(op).erase();
        self.log.push(Change::Erased { ops, revisit });
    }

    /// 删 `op`（`leaf`：它没有 region）时，其中的 op `x` 的操作数的定义 op 里，删后值最多还剩一个使用者的
    /// （它可能可以删掉，或有新的化简机会），按操作数的先后交给 `f`；定义在 `op` 之内的不算
    pub(crate) fn revisit_after_erase(ssa: &SsaCfg<'_>, op: OpId, x: OpId, leaf: bool, mut f: impl FnMut(OpId)) {
        for &v in ssa.op(x).operands() {
            let Some(d) = ssa.value(v).defining_op() else { continue };
            if d == op || (!leaf && ssa.op(d).ancestors().any(|a| a == op)) {
                continue;
            }
            let mut others = ssa.value(v).uses().iter().map(|u| u.op).filter(|&u| u != x);
            let first = others.next();
            if others.any(|u| Some(u) != first) {
                continue;
            }
            f(d);
        }
    }

    pub(crate) fn into_log(self) -> Vec<Change> {
        self.log
    }
}

/// 根类型为 `T` 的一条规则（去掉生命周期参数后的样子，好放进同一张列表）
trait RootRule<T>: Send + Sync {
    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;
    fn may_match(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool;
    /// 规则的类型名（规则导出用）
    fn name(&self) -> &'static str;
}

impl<T, R: for<'a> Rule<'a, Root = T>> RootRule<T> for R {
    fn name(&self) -> &'static str {
        core::any::type_name::<R>()
    }

    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        Rule::rewrite(self, root, op, rw)
    }

    fn may_match(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        Rule::may_match(self, ssa, op)
    }
}

/// 一个根 op 上的全部规则：op 只转换成结构体一次，依次试（没匹配上的规则不改 IR，结构体一直有效）
trait RootRules: Send + Sync {
    fn apply<'a>(&self, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;
    /// 登记时取回具体类型
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// 延后谓词（[`RuleTable::defer`]）
type Defer = dyn Fn(OpId, &mut Rewriter<'_, '_>) -> bool + Send + Sync;

/// 根类型为 `T` 的规则，按优先级从大到小；`defers` 有一条为真时这个 op 先不转换
struct Rules<T: 'static> {
    list: Vec<(u16, Box<dyn RootRule<T>>)>,
    defers: Vec<Box<Defer>>,
}

impl<T: for<'a> Op<'a> + 'static> RootRules for Rules<T> {
    fn apply<'a>(&self, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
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
            if hit && let Some(t) = &mut rw.trace {
                t.fired = Some(r.name());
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
    fn group<T: for<'a> Op<'a> + 'static>(&mut self) -> &mut Rules<T> {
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
    pub(crate) fn defer<T: for<'a> Op<'a> + 'static>(&mut self, defer: impl Fn(OpId, &mut Rewriter<'_, '_>) -> bool + Send + Sync + 'static) -> &mut Self {
        self.group::<T>().defers.push(Box::new(defer));
        self
    }

    /// 登记一条规则；同优先级的排在已登记的之后
    pub fn add<T: for<'a> Op<'a> + 'static, R: for<'a> Rule<'a, Root = T> + 'static>(&mut self, rule: R) -> &mut Self {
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

    pub(crate) fn apply(&self, op: OpId, rw: &mut Rewriter<'_, '_>) -> bool {
        rw.branch_map = None;
        let done = self.rules.get(rw.ssa().op(op).data().name()).is_some_and(|h| h.apply(op, rw));
        rw.branch_map = None;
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
