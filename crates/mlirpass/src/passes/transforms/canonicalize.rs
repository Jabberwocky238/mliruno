//! `Canonicalize`：贪心地反复折叠、套用改写规则、删死代码，直到不再变化（对应 MLIR 的 `-canonicalize`，行为与其驱动一致）。
//!
//! 每一轮（最多 10 轮，没有改动就停）：
//! 1. 先序预扫描：已有的常量（`ConstantLike` 且折叠表能取到值）按（所在入口块、值、类型）去重；留下的挪到最近的
//!    隔离 op（`IsIsolatedFromAbove`，或 pass 所在的 op）入口块开头（前一个已是本轮登记的常量则不挪）。
//!    所有留下的 op 依先序进入工作表。
//! 2. 工作表是去重的栈：死的 op 删掉（查注册表的副作用 [`MemEffects`]）；非常量的 op 折叠（查 pass 保存的
//!    [`FoldTable`]），折出来的常量物化在被折叠的 op 原位置，下一轮的预扫描再把它挪上去；折不动就按优先级试
//!    以它为根的改写规则（查 pass 保存的 [`RuleTable`]）。
//! 3. 所有改动都经 [`Rewriter`] 做并记账，之后按记录的先后入表：新建的 op；被改的 op（含被替换的值的使用者）；
//!    删掉的 op 的操作数中剩余使用不超过两个的，其定义 op。
//!
//! 工作表开始前先删不可达块（不可达的代码里可以有 `%a = arith.addi %a, %a` 这类 IR，规则对它不安全）；工作表
//! 清空后做区域化简（见 [`RegionSimplify`]，默认同 mlir-opt 的 `Normal`）。改写前驱操作数用 pass 保存的
//! [`BranchTable`]。开了 `cse_between_iterations` 时，每轮最后再做一遍公共子表达式消除，它有改动也算本轮有改动
//! （同 mlir-opt 的 `cse-between-iterations`）。



use core::hash::{BuildHasher, BuildHasherDefault};

use functable::Executor;
use mlircontext::{Attr, BlockId, Context, IdHasher, IdMap, IdSet, OpId, Traits, Ty};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Dialects;

use super::cse::eliminate;
use super::simplify_regions::{Simplifier, erase_unreachable_blocks};
use crate::behaviors::MemEffects;
use crate::passes::manager::{isolated_children, run_each};
use crate::{Behaviors, Change, FoldOutcome, Folded, RegionSimplify, Pass, PassCx, PassError, Rewriter, RuleTable};

/// 缺省最多跑几轮
const MAX_ITERATIONS: usize = 10;

/// 一轮里处理 op 的次数上限：开始时入工作表的 op 数的这么多倍，再加 [`REWRITE_FLOOR`]（正常每个 op 只处理几次；
/// 远超时是规则互相改回去，报错退出而不是无限涨内存）
const REWRITE_BUDGET: usize = 256;
const REWRITE_FLOOR: usize = 1 << 20;

/// 规范化
pub struct Canonicalize {
    behaviors: Behaviors,
    rules: RuleTable,
    simplify: RegionSimplify,
    top_down: bool,
    max_iterations: usize,
    cse_between_iterations: bool,
    /// 折叠（同 `GreedyRewriteConfig::enableFolding`）
    fold: bool,
    /// 规则导出（诊断，缺省关）：生效的规则写到这个文件，见 `behaviors/rewrite/export.rs`
    export: Option<std::fs::File>,
}

impl Default for Canonicalize {
    fn default() -> Self {
        Self {
            behaviors: Behaviors::upstream(),
            rules: RuleTable::upstream(),
            simplify: RegionSimplify::default(),
            top_down: true,
            max_iterations: MAX_ITERATIONS,
            cse_between_iterations: false,
            fold: true,
            export: crate::behaviors::rule_export_sink(),
        }
    }
}

impl Canonicalize {
    /// 登记了上游方言副作用、折叠与改写规则的规范化
    pub fn new() -> Self {
        Self::default()
    }

    /// 只用 `rules` 里的改写规则，其余同 [`Canonicalize::new`]
    pub(crate) fn with_rules(rules: RuleTable) -> Self {
        Self { rules, ..Self::default() }
    }

    /// 各行为表（副作用、折叠、分支、region 分支）：外部扩展在这里登记自己的 op
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }

    /// 改写规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }

    /// 折不折叠（缺省折叠；同 `GreedyRewriteConfig::enableFolding`）：关掉时只跑规则、删死 op、合并常量
    pub fn fold(mut self, on: bool) -> Self {
        self.fold = on;
        self
    }

    /// 区域化简做到哪一步
    pub fn region_simplify(mut self, level: RegionSimplify) -> Self {
        self.simplify = level;
        self
    }

    /// 工作表初始顺序：`true`（缺省，同 mlir-opt 的 `canonicalize`）先序、从前往后处理；`false` 后序、从后往前处理
    /// （同 `applyPatternsGreedily` 的缺省，各转换 pass 里的贪心预处理用它）
    pub fn top_down(mut self, on: bool) -> Self {
        self.top_down = on;
        self
    }

    /// 最多跑几轮（缺省 10，同 mlir-opt 的 `max-iterations`）
    pub fn max_iterations(mut self, n: usize) -> Self {
        self.max_iterations = n;
        self
    }

    /// 每轮最后做一遍公共子表达式消除（同 mlir-opt 的 `cse-between-iterations`）
    pub fn cse_between_iterations(mut self, on: bool) -> Self {
        self.cse_between_iterations = on;
        self
    }
}

impl<E: Executor + Sync> Pass<E> for Canonicalize {
    fn name(&self) -> &str {
        "canonicalize"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        // 多线程时，直接子 op 中隔离的（函数一类）先各自借出、并行规范化；它们互不影响（常量只在各自的隔离作用域里合并，
        // 改写只碰本函数里的 op），之后在这里跑的驱动不再进入它们
        // 单线程也同样逐个借出、各自一个驱动（各自的迭代预算），不看线程数：任何线程数产物逐字节相同
        let mut skip = IdSet::default();
        let children = isolated_children(cx.ctx(), ssa, op);
        if children.len() > 1 {
            run_each((exec, cx), self, ssa, children.clone())?;
            skip.extend(children);
        }
        let mut d = Driver {
            pass: self,
            ctx: cx.ctx(),
            dialects: cx.dialects(),
            root: op,
            work: Worklist::default(),
            known: Known::default(),
            skip,
            reachable: false,
            inert: Vec::new(),
            order: Vec::new(),
            dom: crate::behaviors::DomMemo::default(),
            touched: false,
            simplify_clean: false,
        };
        for _ in 0..self.max_iterations {
            let mut changed = d.iteration(ssa).map_err(|m| PassError::new(Pass::<E>::name(self), m).at(op))?;
            if self.cse_between_iterations && eliminate(cx.dialects(), cx.ctx(), ssa, op, &d.skip) {
                changed = true;
                d.simplify_clean = false;
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }
}

/// 去重的栈；删掉的 op 留空位
#[derive(Default)]
struct Worklist {
    list: Vec<Option<OpId>>,
    at: IdMap<OpId, usize>,
}

impl Worklist {
    fn push(&mut self, o: OpId) {
        if let std::collections::hash_map::Entry::Vacant(e) = self.at.entry(o) {
            e.insert(self.list.len());
            self.list.push(Some(o));
        }
    }

    fn pop(&mut self) -> Option<OpId> {
        while let Some(x) = self.list.pop() {
            if let Some(o) = x {
                self.at.remove(&o);
                return Some(o);
            }
        }
        None
    }

    fn remove(&mut self, o: OpId) {
        if let Some(i) = self.at.remove(&o) {
            self.list[i] = None;
        }
    }

    /// 倒过来，让栈按原来的顺序弹出
    fn reverse(&mut self) {
        self.list.reverse();
        let n = self.list.len();
        for i in self.at.values_mut() {
            *i = n - 1 - *i;
        }
    }

    fn clear(&mut self) {
        self.list.clear();
        self.at.clear();
    }

    /// 预留 `n` 项的容量
    fn reserve(&mut self, n: usize) {
        self.list.reserve(n);
        self.at.reserve(n);
    }
}

/// 本轮登记的常量：按所在入口块与值、类型的散列分桶（只按块分时，常量上万就是平方级地逐个比），另记全部已登记的常量 op
#[derive(Default)]
struct Known {
    by_value: IdMap<(BlockId, u64), Vec<(Attr, Ty, OpId)>>,
    ops: IdSet<OpId>,
}

impl Known {
    fn clear(&mut self) {
        self.by_value.clear();
        self.ops.clear();
    }
}

struct Driver<'p> {
    pass: &'p Canonicalize,
    ctx: &'p Context,
    dialects: &'p Dialects,
    root: OpId,
    work: Worklist,
    known: Known,
    /// 已经各自规范化过的隔离子 op：不进入它们
    skip: IdSet<OpId>,
    /// 不可达块已经删干净（上一轮的区域化简之后没改过 IR）
    reachable: bool,
    /// 按 op 编号：0 未查，1 处理它什么也不会做（见 [`Driver::inert`]），2 可能有事
    inert: Vec<u8>,
    /// 每轮开头要过一遍的 op 的缓冲，各轮共用
    order: Vec<OpId>,
    /// 规则共用的支配关系（见 [`crate::behaviors::DomMemo`]）：IR 的控制流版本变了才重算
    dom: crate::behaviors::DomMemo,
    /// 本轮开头的预扫描合并或挪动过常量（改了 IR，但不算规则的改动）
    touched: bool,
    /// 上一次区域化简什么也没改，之后 IR 也没变：这时再化简一次也不会改（同一份 IR 上的化简是确定的），可以不跑
    simplify_clean: bool,
}

impl Driver<'_> {
    /// 一轮；有改动返回 `true`。一轮里改动的次数超过 [`REWRITE_BUDGET`] 倍于开始时的 op 数（再加一个常数）时报错：
    /// 多半是两条规则互相改回去，任它跑会无限涨内存（变更日志、工作表）
    fn iteration(&mut self, ssa: &mut StaticSingleAssignment<'_>) -> Result<bool, alloc::string::String> {
        self.work.clear();
        self.known.clear();
        self.touched = false;
        // 各轮共用一块缓冲（编译速度：原来每轮从空表一步步长大）
        let mut ops: Vec<OpId> = core::mem::take(&mut self.order);
        ops.clear();
        let top_down = self.pass.top_down;
        // 都不含 root 自身；`skip` 里的 op 放进去，但不进入
        if top_down {
            let mut walk = ssa.op(self.root).preorder();
            walk.next();
            while let Some(o) = walk.next() {
                ops.push(o);
                if self.skip.contains(&o) {
                    walk.skip_regions();
                }
            }
        } else {
            // 外层在前、里面的倒着走，整个翻过来就是后序
            let mut work = alloc::vec![self.root];
            while let Some(o) = work.pop() {
                ops.push(o);
                if !self.skip.contains(&o) {
                    work.extend(ssa.op(o).regions().iter().flat_map(|&r| ssa.region(r).blocks()).flat_map(|&b| ssa.block(b).ops()));
                }
            }
            ops.reverse();
            ops.pop();
        }
        // 工作表一次给足容量：不必从空表一次次翻倍、重哈希
        self.work.reserve(ops.len());
        for &o in &ops {
            if ssa.op(o).exists() && self.insert_known(ssa, o) && !self.inert(ssa, o) {
                self.work.push(o);
            }
        }
        self.order = ops;
        if top_down {
            self.work.reverse();
        }
        let budget = self.work.list.len().saturating_mul(REWRITE_BUDGET).saturating_add(REWRITE_FLOOR);
        let mut steps = 0usize;
        let regions = ssa.op(self.root).regions().to_vec();
        // 上一轮最后的区域化简刚删过不可达块，之后没再改 IR（合并相同块会改 CFG，那时照删）
        let mut changed = self.pass.simplify != RegionSimplify::Disabled && !self.reachable && erase_unreachable_blocks(ssa, &regions, &self.skip);
        while let Some(o) = self.work.pop() {
            if !ssa.op(o).exists() {
                continue;
            }
            steps += 1;
            if steps > budget {
                return Err(alloc::format!("pattern rewriting did not converge: more than {budget} ops processed in one iteration (rules undoing each other?)"));
            }
            if self.dialects.trivially_dead(self.ctx, ssa, o) {
                self.erase(ssa, o);
                changed = true;
                continue;
            }
            // 常量不折叠（否则会无休止地折叠、物化），但照样试改写规则
            if self.pass.fold && !self.ctx.has_trait(ssa.op(o).data(), Traits::CONSTANT_LIKE) {
                match self.pass.behaviors.fold().fold(self.ctx, ssa, o) {
                    FoldOutcome::None => {}
                    FoldOutcome::InPlace => {
                        self.work.push(o);
                        changed = true;
                        continue;
                    }
                    FoldOutcome::Replace(rs) => {
                        let done = self.replace(ssa, o, rs);
                        if done {
                            changed = true;
                            continue;
                        }
                    }
                }
            }
            let pass = self.pass;
            // 规则导出（默认关）：改写前记下根的表达式
            let snap = if pass.export.is_some() { crate::behaviors::rule_export_before(ssa, o) } else { None };
            let mut rw = Rewriter::new(ssa, self.ctx, self.dialects, &pass.behaviors).with_dom_memo(&self.dom);
            if snap.is_some() {
                rw = rw.with_trace();
            }
            if pass.rules.apply(o, &mut rw) {
                if let (Some(b), Some(t), Some(file)) = (snap, rw.trace(), &pass.export) {
                    crate::behaviors::rule_export_after(file, rw.ssa(), b, t.fired.unwrap_or("?"), &t.replaced, rw.ssa().op(o).exists());
                }
                let log = rw.into_log();
                self.apply(ssa, log);
                changed = true;
            }
        }
        let s = Simplifier {
            ctx: self.ctx,
            dialects: self.dialects,
            behaviors: &self.pass.behaviors,
            skip: &self.skip,
        };
        let merge = self.pass.simplify == RegionSimplify::Aggressive;
        // 编译速度：收敛的最后一轮规则什么也没改；上一轮末的区域化简也什么都没改的话，IR 与那时相同，不必再化简一遍
        // （regex_lite parse_inner 这一趟 instcombine 里区域化简的活跃性不动点约占三成）
        let untouched = !changed && !self.touched;
        if self.pass.simplify != RegionSimplify::Disabled && !(untouched && self.simplify_clean) {
            let simplified = s.simplify(ssa, &regions, merge);
            self.simplify_clean = !simplified;
            changed |= simplified;
        }
        self.reachable = !merge;
        Ok(changed)
    }

    /// 预扫描时登记常量 `o`：与已登记的同值常量重复就并过去、删掉，返回 `false`；否则必要时挪到入口块开头
    fn insert_known(&mut self, ssa: &mut StaticSingleAssignment<'_>, o: OpId) -> bool {
        if !self.ctx.has_trait(ssa.op(o).data(), Traits::CONSTANT_LIKE) {
            return true;
        }
        let Some(block) = self.insertion_block(ssa, o) else {
            return true;
        };
        // 先借用常量值与已登记的比；重复的直接合并，只有新常量才复制一份登记（之后要改 IR，不能再借）
        let (key, found) = {
            let Some(a) = self.pass.behaviors.fold().constant_ref(self.ctx, ssa, o) else {
                return true;
            };
            let ty = ssa.value(ssa.op(o).results()[0]).ty();
            let key = (block, BuildHasherDefault::<IdHasher>::default().hash_one((&a, ty)));
            let found = self.known.by_value.get(&key).and_then(|cs| cs.iter().find(|c| c.0 == a && c.1 == ty)).map(|c| c.2);
            (key, found.ok_or((a, ty)))
        };
        let (a, ty) = match found {
            Ok(keep) => {
                // 位置不同的常量合并后位置为 unknown（同 MLIR `OperationFolder` 的 `erasedFoldedLocation`）；没写 `loc(..)` 的读入 op
                // 位置是各自的行列，不同
                let (k, d) = (ssa.op(keep), ssa.op(o));
                let same = match (k.data().loc(), d.data().loc()) {
                    (Some(a), Some(b)) => a == b,
                    (None, None) => k.source_offset() == d.source_offset(),
                    _ => false,
                };
                if !same {
                    ssa.op_mut(keep).edit(|o, _| o.set_loc(Some(self.ctx.sym("unknown"))));
                }
                self.replace_uses(ssa, o, &[ssa.op(keep).results()[0]]);
                self.erase(ssa, o);
                self.touched = true;
                return false;
            }
            Err(fresh) => fresh,
        };
        let owned = |x: OpId| self.known.ops.contains(&x);
        if ssa.op(o).parent_block() != Some(block) || (ssa.block(block).first_op() != Some(o) && !ssa.op(o).prev().is_some_and(owned)) {
            ssa.op_mut(o).move_to(At::Start(block));
            self.touched = true;
        }
        self.known.ops.insert(o);
        self.known.by_value.entry(key).or_default().push((a, ty, o));
        true
    }

    /// 按记录的先后把改动的 op 入表
    fn apply(&mut self, ssa: &StaticSingleAssignment<'_>, log: Vec<Change>) {
        for c in log {
            match c {
                Change::Inserted(o) | Change::Modified(o) => self.push(ssa, o),
                Change::Erased { ops, revisit } => {
                    for d in revisit {
                        self.push(ssa, d);
                    }
                    for x in ops {
                        self.work.remove(x);
                    }
                }
            }
        }
    }

    /// `o` 连同它在 pass 所在 op 之内的各层外层 op 依次入表（同 MLIR 驱动的 `addToWorklist`）；处理了也不会做什么的 op
    /// 不入表（见 [`Self::inert`]）
    fn push(&mut self, ssa: &StaticSingleAssignment<'_>, o: OpId) {
        if !ssa.op(o).exists() {
            self.work.push(o);
            return;
        }
        // 外层链只走一遍（多数只有几层，放在栈上）：走到 pass 所在的 op 才入表，走不到就不入表
        const DEPTH: usize = 8;
        let (mut chain, mut deeper) = ([o; DEPTH], Vec::new());
        let (mut n, mut cur) = (0, o);
        loop {
            if n < DEPTH {
                chain[n] = cur;
            } else {
                deeper.push(cur);
            }
            n += 1;
            match ssa.op(cur).parent_op() {
                Some(p) if p == self.root => break,
                Some(p) => cur = p,
                None => return,
            }
        }
        for c in chain.into_iter().take(n).chain(deeper) {
            if !self.inert(ssa, c) {
                self.work.push(c);
            }
        }
    }

    /// 处理 `o` 什么也不会做：不是常量，没有折叠（含 `IsIdempotent`、`IsCommutative`）与改写规则，副作用也无从知道
    /// （所以不会因为没人用而删掉）。这样的 op 不入表，弹出它本来也不改任何东西，其余 op 的处理顺序不变。按 op 编号记下
    fn inert(&mut self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        let ctx = ssa.ctx();
        let data = ssa.op(o).data();
        let Some(k) = data.kind() else { return false };
        let k = k as usize;
        if self.inert.len() <= k {
            self.inert.resize(k + 1, 0);
        }
        if self.inert[k] == 0 {
            let (b, name) = (&self.pass.behaviors, data.name());
            let traits = [
                Traits::CONSTANT_LIKE,
                Traits::IS_IDEMPOTENT,
                Traits::IS_COMMUTATIVE,
                Traits::NO_MEMORY_EFFECT,
                Traits::HAS_RECURSIVE_MEMORY_EFFECTS,
            ];
            let idle = !traits.iter().any(|t| self.ctx.has_trait(data, t))
                && !b.fold().covers(ctx.sym_str(name))
                && !self.pass.rules.covers(ctx.sym_str(name))
                && self.dialects.mem_access(self.ctx, ssa, o).is_none();
            self.inert[k] = if idle { 1 } else { 2 };
        }
        self.inert[k] == 1
    }

    /// 删掉 `o`
    fn erase(&mut self, ssa: &mut StaticSingleAssignment<'_>, o: OpId) {
        // 没有 region 的 op（多数）：不经 Rewriter、不分配日志，效果同 `Rewriter::erase` 再 `apply`
        if ssa.op(o).regions().is_empty() {
            let mut revisit: [Option<OpId>; 4] = [None; 4];
            let mut more = Vec::new();
            let mut n = 0;
            Rewriter::revisit_after_erase(ssa, o, o, true, |d| {
                if n < revisit.len() {
                    revisit[n] = Some(d);
                } else {
                    more.push(d);
                }
                n += 1;
            });
            ssa.op_mut(o).erase();
            for d in revisit.into_iter().flatten().chain(more) {
                self.push(ssa, d);
            }
            self.work.remove(o);
            return;
        }
        let pass = self.pass;
        let mut rw = Rewriter::new(ssa, self.ctx, self.dialects, &pass.behaviors);
        rw.erase(o);
        let log = rw.into_log();
        self.apply(ssa, log);
    }

    /// `o` 的各结果改用 `with`
    fn replace_uses(&mut self, ssa: &mut StaticSingleAssignment<'_>, o: OpId, with: &[mlircontext::ValueId]) {
        // 不经 Rewriter、不分配：使用者按原先的顺序入表（效果同 `Rewriter::replace_all_uses` 再 `apply`）
        for (i, &new) in with.iter().enumerate().take(ssa.op(o).results().len()) {
            let old = ssa.op(o).results()[i];
            for k in 0..ssa.value(old).uses().len() {
                let u = ssa.value(old).uses()[k].op;
                self.push(ssa, u);
            }
            ssa.value_mut(old).replace_all_uses(new);
        }
    }

    /// 用 `rs` 替换 `o` 的各个结果（常量物化在 `o` 之前），再删掉 `o`；物化不了时撤销、保留 `o`
    fn replace(&mut self, ssa: &mut StaticSingleAssignment<'_>, o: OpId, rs: Vec<Folded>) -> bool {
        // 折成一个已有的值（最常见）：不用物化，不经 Rewriter、不分配
        if let [Folded::Value(v)] = *rs.as_slice() {
            self.replace_uses(ssa, o, &[v]);
            self.erase(ssa, o);
            return true;
        }
        let pass = self.pass;
        let mut rw = Rewriter::new(ssa, self.ctx, self.dialects, &pass.behaviors);
        let mut with = Vec::with_capacity(rs.len());
        let mut made = Vec::new();
        for (i, r) in rs.into_iter().enumerate() {
            match r {
                Folded::Value(v) => with.push(v),
                Folded::Attr(a) => {
                    // 只有要物化常量时才取方言名
                    let dialect = rw.ssa().op(o).name().split('.').next().unwrap_or("").to_owned();
                    let ty = rw.ssa().op(o).data().result_types()[i];
                    let materialized = pass.behaviors.fold().materialize(rw.ssa(), &dialect, a, ty).map(|st| rw.create_state(st, mlircontext::At::Before(o)));
                    // 物化出的必须是认得出的常量，否则它会被再次折叠、再次物化，永不停止
                    let Some(c) = materialized.filter(|&c| self.ctx.has_trait(rw.ssa().op(c).data(), Traits::CONSTANT_LIKE)) else {
                        if let Some(c) = materialized {
                            made.push(c);
                        }
                        for m in made {
                            rw.erase(m);
                        }
                        let log = rw.into_log();
                        self.apply(ssa, log);
                        return false;
                    };
                    made.push(c);
                    with.push(rw.ssa().op(c).results()[0]);
                }
            }
        }
        // 物化出的常量先入表，再由驱动直接改用户、删 `o`（效果同 `Rewriter::replace` 再 `apply`，不分配日志）
        let log = rw.into_log();
        self.apply(ssa, log);
        self.replace_uses(ssa, o, &with);
        self.erase(ssa, o);
        true
    }

    /// `o` 外面最近的隔离 op（或 pass 所在的 op）第一个 region 的入口块
    fn insertion_block(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<BlockId> {
        let scope = ssa.op(o).ancestors().find(|&p| p == self.root || self.ctx.has_trait(ssa.op(p).data(), Traits::IS_ISOLATED_FROM_ABOVE))?;
        let r = *ssa.op(scope).regions().first()?;
        ssa.region(r).blocks().first().copied()
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func};
    use mlirformat::{Dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn setup() -> (Context, Dialects) {
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::SubI>();
        a.register_op::<arith::MulI>();
        a.register_op::<arith::AndI>();
        let mut d = Dialects::new();
        d.add(f);
        d.add(a);
        let mut ctx = Context::new();
        d.declare(&mut ctx);
        (ctx, d)
    }

    fn run(src: &str) -> String {
        let (ctx, ds) = setup();
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::on("func.func").add(Canonicalize::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 期望输出都取自 mlir-opt --canonicalize（LLVM 23.1.5）
    fn check(src: &str, want: &str) {
        assert_eq!(run(src), want);
    }

    /// 常量算出来；x + 0、x * 1 化简；x - x 为 0；死掉的常量删掉；已有的 0 被复用
    #[test]
    fn folds_arith() {
        check(
            "func.func @f(%arg0: i32) -> (i32, i32, i32) {
  %c2_i32 = arith.constant 2 : i32
  %c3_i32 = arith.constant 3 : i32
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  %0 = arith.muli %c2_i32, %c3_i32 : i32
  %1 = arith.addi %arg0, %c0_i32 : i32
  %2 = arith.muli %1, %c1_i32 : i32
  %3 = arith.subi %2, %2 : i32
  return %0, %2, %3 : i32, i32, i32
}
",
            "func.func @f(%arg0: i32) -> (i32, i32, i32) {
  %c6_i32 = arith.constant 6 : i32
  %c0_i32 = arith.constant 0 : i32
  return %c6_i32, %arg0, %c0_i32 : i32, i32, i32
}
",
        );
    }

    /// 交换律：常量挪到右边再化简；溢出按位宽回绕；重复的常量合并；幂等 andi x, x → x
    #[test]
    fn commutative_wrap_dedup() {
        check(
            "func.func @g(%arg0: i8, %arg1: i32) -> (i8, i8, i32, i32, i32) {
  %c0_i8 = arith.constant 0 : i8
  %c127_i8 = arith.constant 127 : i8
  %0 = arith.addi %c0_i8, %arg0 : i8
  %1 = arith.addi %c127_i8, %c127_i8 : i8
  %c5_i32 = arith.constant 5 : i32
  %2 = arith.andi %arg1, %c5_i32 : i32
  %c5_i32_0 = arith.constant 5 : i32
  %3 = arith.andi %c5_i32_0, %arg1 : i32
  %4 = arith.andi %arg1, %arg1 : i32
  return %0, %1, %2, %3, %4 : i8, i8, i32, i32, i32
}
",
            "func.func @g(%arg0: i8, %arg1: i32) -> (i8, i8, i32, i32, i32) {
  %c5_i32 = arith.constant 5 : i32
  %c-2_i8 = arith.constant -2 : i8
  %0 = arith.andi %arg1, %c5_i32 : i32
  %1 = arith.andi %arg1, %c5_i32 : i32
  return %arg0, %c-2_i8, %0, %1, %arg1 : i8, i8, i32, i32, i32
}
",
        );
    }

    /// 常量的位置：已有常量先挪到开头，折出来的新常量下一轮才挪上去，所以顺序取决于原来的先后
    #[test]
    fn constant_order() {
        check(
            "func.func @a(%arg0: i32) -> (i8, i32) {
  %c127_i8 = arith.constant 127 : i8
  %0 = arith.addi %c127_i8, %c127_i8 : i8
  %c5_i32 = arith.constant 5 : i32
  %1 = arith.andi %arg0, %c5_i32 : i32
  return %0, %1 : i8, i32
}
func.func @b(%arg0: i32) -> (i8, i32) {
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.andi %arg0, %c5_i32 : i32
  %c127_i8 = arith.constant 127 : i8
  %1 = arith.addi %c127_i8, %c127_i8 : i8
  return %1, %0 : i8, i32
}
func.func @c() -> (i8, i8) {
  %c1_i8 = arith.constant 1 : i8
  %c2_i8 = arith.constant 2 : i8
  %0 = arith.addi %c1_i8, %c1_i8 : i8
  %1 = arith.addi %c2_i8, %c2_i8 : i8
  return %0, %1 : i8, i8
}
",
            "func.func @a(%arg0: i32) -> (i8, i32) {
  %c5_i32 = arith.constant 5 : i32
  %c-2_i8 = arith.constant -2 : i8
  %0 = arith.andi %arg0, %c5_i32 : i32
  return %c-2_i8, %0 : i8, i32
}
func.func @b(%arg0: i32) -> (i8, i32) {
  %c-2_i8 = arith.constant -2 : i8
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.andi %arg0, %c5_i32 : i32
  return %c-2_i8, %0 : i8, i32
}
func.func @c() -> (i8, i8) {
  %c2_i8 = arith.constant 2 : i8
  %c4_i8 = arith.constant 4 : i8
  return %c2_i8, %c4_i8 : i8, i8
}
",
        );
    }
}
