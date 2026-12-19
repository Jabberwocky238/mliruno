//! 行为"整数范围"：整数（及整数的向量 / 张量，按元素）值的取值范围（MLIR 的 `ConstantIntRanges`、
//! `InferIntRangeInterface` 与 `IntegerRangeAnalysis`）。
//!
//! - [`ConstantIntRanges`]：同时记无符号与有符号的上下界（闭区间），`index` 按 64 位存；
//! - [`InferIntRange`]：按具体 op 实现，由操作数的范围推出结果的范围（arith、index 方言，`memref.dim` / `tensor.dim`，
//!   nvvm 读特殊寄存器）；
//! - [`IntRanges`]：稀疏前向数据流求解，给出各值的范围。块按控制流从根的入口块走到才算活（可以再用外部给的活块
//!   集合收窄，比如 sccp 的可达性）；区域分支（`scf.for` / `scf.if` 等）照登记的“区域分支”行为在入口、出口间传值，
//!   `scf.for` 的归纳变量按上下界与步长推；没登记推导的 op 结果取整个类型的范围。一个值的范围变了 128 次以后
//!   直接取整个类型的范围（同上游的加宽）。

mod arith;
mod index;
mod llvm;
mod nvvm;
mod infer;

pub use infer::CmpPred;
mod shaped;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::cmp::Ordering;

use mlircontext::{ApInt, IdMap, IdSet, Op, OpId, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::scf;

use super::{Behaviors, BranchCx, Entry, Point, Successor, Table, Typed};


/// `index` 的存储位宽
const INDEX_MAX_WIDTH: u32 = 64;
/// `index` 可能的最窄位宽（推导 index op 时 32 位、64 位两种都要成立）
const INDEX_MIN_WIDTH: u32 = 32;
/// 一个值的范围最多变这么多次，再变就取整个类型的范围
const WIDENING_BUDGET: u32 = 128;

/// 整数的取值范围：无符号与有符号的上下界（都是闭区间）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ConstantIntRanges {
    pub(crate) umin: ApInt,
    pub(crate) umax: ApInt,
    pub(crate) smin: ApInt,
    pub(crate) smax: ApInt,
}

// ApInt 的比较与补充运算

fn ult(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) == Ordering::Less
}
fn ule(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) != Ordering::Greater
}
fn ugt(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) == Ordering::Greater
}
fn uge(a: ApInt, b: ApInt) -> bool {
    a.ucmp(b) != Ordering::Less
}
fn slt(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) == Ordering::Less
}
fn sle(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) != Ordering::Greater
}
fn sgt(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) == Ordering::Greater
}
fn sge(a: ApInt, b: ApInt) -> bool {
    a.scmp(b) != Ordering::Less
}

/// 低 `n` 位为 1
fn low_bits(width: u32, n: u32) -> ApInt {
    if n == 0 { ApInt::zero(width) } else { ApInt::all_ones(width).lshr(width - n.min(width)) }
}

impl ConstantIntRanges {
    /// 无符号下界
    pub fn umin(&self) -> ApInt {
        self.umin
    }

    /// 无符号上界
    pub fn umax(&self) -> ApInt {
        self.umax
    }

    /// 有符号下界
    pub fn smin(&self) -> ApInt {
        self.smin
    }

    /// 有符号上界
    pub fn smax(&self) -> ApInt {
        self.smax
    }

    /// 类型的存储位宽：整数的位宽，`index` 64 位，向量 / 张量看元素；别的类型 0（不推导）
    pub fn storage_width(ty: &Type<'_>) -> u32 {
        match ty.element_type() {
            Type::Index => INDEX_MAX_WIDTH,
            Type::Integer { width, .. } => *width,
            _ => 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.umin.width
    }

    /// 由有符号上下界给出（无符号界在跨越符号时取整个范围）
    pub fn from_signed(smin: ApInt, smax: ApInt) -> Self {
        let w = smin.width;
        let (umin, umax) = if smin.is_negative() == smax.is_negative() {
            (if ult(smin, smax) { smin } else { smax }, if ugt(smin, smax) { smin } else { smax })
        } else {
            (ApInt::zero(w), ApInt::all_ones(w))
        };
        Self { umin, umax, smin, smax }
    }

    /// 由无符号上下界给出
    pub fn from_unsigned(umin: ApInt, umax: ApInt) -> Self {
        let w = umin.width;
        let (smin, smax) = if umin.is_negative() == umax.is_negative() {
            (if slt(umin, umax) { umin } else { umax }, if sgt(umin, umax) { umin } else { umax })
        } else {
            (ApInt::signed_min(w), ApInt::signed_max(w))
        };
        Self { umin, umax, smin, smax }
    }

    pub fn range(min: ApInt, max: ApInt, signed: bool) -> Self {
        if signed { Self::from_signed(min, max) } else { Self::from_unsigned(min, max) }
    }

    pub fn constant(v: ApInt) -> Self {
        Self { umin: v, umax: v, smin: v, smax: v }
    }

    /// 整个 `width` 位的范围
    pub fn max_range(width: u32) -> Self {
        Self::from_unsigned(ApInt::zero(width), ApInt::all_ones(width))
    }

    /// 并（上游 `rangeUnion`）
    pub fn union(&self, o: &Self) -> Self {
        Self {
            umin: if ult(self.umin, o.umin) { self.umin } else { o.umin },
            umax: if ugt(self.umax, o.umax) { self.umax } else { o.umax },
            smin: if slt(self.smin, o.smin) { self.smin } else { o.smin },
            smax: if sgt(self.smax, o.smax) { self.smax } else { o.smax },
        }
    }

    /// 交
    pub fn intersection(&self, o: &Self) -> Self {
        Self {
            umin: if ugt(self.umin, o.umin) { self.umin } else { o.umin },
            umax: if ult(self.umax, o.umax) { self.umax } else { o.umax },
            smin: if sgt(self.smin, o.smin) { self.smin } else { o.smin },
            smax: if slt(self.smax, o.smax) { self.smax } else { o.smax },
        }
    }

    /// 只有一个值时给出它
    pub fn constant_value(&self) -> Option<ApInt> {
        if self.umin == self.umax {
            return Some(self.umin);
        }
        (self.smin == self.smax).then_some(self.smin)
    }

    /// 有符号下界不为负
    pub fn is_known_nonneg(&self) -> bool {
        !self.smin.is_negative()
    }

    /// 无符号界零扩展、有符号界符号扩展（上游 `extRange`）
    pub fn ext(&self, w: u32) -> Self {
        Self { umin: self.umin.zext(w), umax: self.umax.zext(w), smin: self.smin.sext(w), smax: self.smax.sext(w) }
    }

    pub fn ext_ui(&self, w: u32) -> Self {
        Self::from_unsigned(self.umin.zext(w), self.umax.zext(w))
    }

    pub fn ext_si(&self, w: u32) -> Self {
        Self::from_signed(self.smin.sext(w), self.smax.sext(w))
    }

    /// 截断（上游 `truncRange`）
    pub fn trunc(&self, w: u32) -> Self {
        let roll = self.umin.lshr(w) != self.umax.lshr(w);
        let (umin, umax) = if roll { (ApInt::zero(w), ApInt::all_ones(w)) } else { (self.umin.trunc(w), self.umax.trunc(w)) };
        let lo = self.smin.ashr(w - 1);
        let hi = self.smax.ashr(w - 1);
        let overflow = lo != hi && !(lo.is_all_ones() && (hi.is_all_ones() || hi.is_zero())) && !(lo.is_zero() && hi.is_zero());
        let (smin, smax) = if overflow { (ApInt::signed_min(w), ApInt::signed_max(w)) } else { (self.smin.trunc(w), self.smax.trunc(w)) };
        Self { umin, umax, smin, smax }
    }
}

/// 行为"整数范围"：按具体 op 实现（上游 `InferIntRangeInterface::inferResultRangesFromOptional`）
pub trait InferIntRange<'a>: Op<'a> {
    /// 由操作数的范围（`None` 为还不知道，或不是整数）推出各结果的范围（`None` 为不给）
    fn infer(&self, ssa: &SsaCfg<'a>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>>;

    /// 比较 op：结果（i1）为 `truth` 时各操作数不会超出的范围（约束，用时与原范围取交；`None` 为收不紧）。
    /// 条件跳转的边上照它收紧传过去的值（[`ConstantIntRanges::narrow`] 是现成的算法）。缺省不收紧
    fn narrow(&self, _ssa: &SsaCfg<'a>, _op: OpId, _args: &[Option<ConstantIntRanges>], _truth: bool) -> Vec<Option<ConstantIntRanges>> {
        Vec::new()
    }
}

/// 两操作数比较在条件为 `truth` 时对两边的约束（[`InferIntRange::narrow`] 的通用实现）
fn narrow_cmp(pred: CmpPred, args: &[Option<ConstantIntRanges>], truth: bool) -> Vec<Option<ConstantIntRanges>> {
    let (Some(Some(l)), Some(Some(r))) = (args.first(), args.get(1)) else { return Vec::new() };
    let (a, b) = ConstantIntRanges::narrow(if truth { pred } else { pred.invert() }, l, r);
    vec![a, b]
}

/// 操作数都知道时给出它们（上游 `defaultInferResultRanges` 的前提）
fn all(args: &[Option<ConstantIntRanges>]) -> Option<Vec<ConstantIntRanges>> {
    args.iter().copied().collect()
}

/// 表里的一项
pub(crate) trait Handler: Send + Sync {
    fn infer(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>>;
    fn narrow(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>>;
}

impl<T: for<'a> InferIntRange<'a>> Handler for Typed<T> {
    fn infer(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>> {
        let t = ssa.op(op).get::<T>()?;
        Some(t.infer(ssa, op, args))
    }

    fn narrow(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>> {
        let t = ssa.op(op).get::<T>()?;
        Some(t.narrow(ssa, op, args, truth))
    }
}

impl<T: for<'a> InferIntRange<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "整数范围"的注册表
#[derive(Default)]
pub struct IntRangeTable {
    table: Table<dyn Handler>,
    /// 方言登记的、按整数推导的类型（类型名 → 位宽），如 `calvx.ptr` 按 32 位
    widths: Vec<(&'static str, u32)>,
    /// 条件跳转的边上按比较收紧（[`Self::narrow_edges`]）；上游没有这一步，缺省关，上游 pass 的结果同 mlir-opt
    edges: bool,
}

impl IntRangeTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        arith::register(&mut t.table);
        index::register(&mut t.table);
        nvvm::register(&mut t.table);
        llvm::register(&mut t.table);
        shaped::register(&mut t.table);
        t
    }

    /// 登记 op `T` 的推导（同名的旧登记被替换）
    pub fn add<T: for<'a> InferIntRange<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    /// 打开条件跳转边上的收紧：走 `cond_br` 的某条边时，按条件的比较收紧传过去的值（类似 LLVM 的 LVI），
    /// 加宽只在块参数与带 region 的 op 的结果上做、先加宽到收紧的界。摊平成 CFG 的循环（不再有 `scf.for`）靠它收住归纳变量
    pub fn narrow_edges(&mut self) -> &mut Self {
        self.edges = true;
        self
    }

    /// 方言类型 `name`（如 `calvx.ptr`）按 `width` 位整数推导范围（指针按地址算）
    pub fn add_width(&mut self, name: &'static str, width: u32) -> &mut Self {
        self.widths.retain(|(n, _)| *n != name);
        self.widths.push((name, width));
        self
    }

    /// 推导用的位宽：内建的（[`ConstantIntRanges::storage_width`]），或方言登记的；不推导为 0
    pub fn width(&self, ty: &Type<'_>) -> u32 {
        match ty {
            Type::Extended(e) => self.widths.iter().find(|(n, _)| *n == &*e.name).map_or(0, |&(_, w)| w),
            t => ConstantIntRanges::storage_width(t),
        }
    }

    fn infer(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>]) -> Option<Vec<Option<ConstantIntRanges>>> {
        self.table.handler(ssa, op)?.infer(ssa, op, args)
    }

    fn narrow(&self, ssa: &SsaCfg<'_>, op: OpId, args: &[Option<ConstantIntRanges>], truth: bool) -> Option<Vec<Option<ConstantIntRanges>>> {
        self.table.handler(ssa, op)?.narrow(ssa, op, args, truth)
    }
}

/// 各值的范围（上游 `IntegerRangeAnalysis` 的结果）
#[derive(Default)]
pub struct IntRanges {
    map: IdMap<ValueId, ConstantIntRanges>,
}

impl IntRanges {
    /// 求 `root` 之下各值的范围（块按控制流走到即算活；给中端的 constraint-elim、indvars 用）
    #[allow(dead_code)]
    pub(crate) fn analyze(ssa: &SsaCfg<'_>, root: OpId) -> Self {
        Self::solve(&Behaviors::upstream(), &IntRangeTable::upstream(), ssa, root, None)
    }

    /// 同 [`analyze`](Self::analyze)，块只在 `live` 里（可达性另算好时）才算活
    pub fn solve(b: &Behaviors, t: &IntRangeTable, ssa: &SsaCfg<'_>, root: OpId, live: Option<&IdSet<mlircontext::BlockId>>) -> Self {
        let mut s = Solver { b, t, ssa, filter: live, lat: IdMap::default(), live: IdSet::default(), work: VecDeque::new(), queued: IdSet::default() };
        s.run(root);
        Self { map: s.lat.into_iter().map(|(v, l)| (v, l.r)).collect() }
    }

    /// 值的范围；还不知道（没走到、不是整数）时 `None`
    pub fn get(&self, v: ValueId) -> Option<&ConstantIntRanges> {
        self.map.get(&v)
    }

    /// 新值沿用旧值的范围（上游 `copyIntegerRange`）
    pub(crate) fn copy(&mut self, from: ValueId, to: ValueId) {
        if let Some(&r) = self.map.get(&from) {
            let n = match self.map.get(&to) {
                Some(o) => o.union(&r),
                None => r,
            };
            self.map.insert(to, n);
        }
    }

    /// 值没了（上游的 `eraseState`）
    pub(crate) fn remove(&mut self, v: ValueId) {
        self.map.remove(&v);
    }
}

/// 带阈值的加宽：从 `old` 变成 `new` 时变动了的界，加宽到阈值 `cap` 的同一界（阈值不比它宽时取类型的极值）
fn widen_to(old: &ConstantIntRanges, new: &ConstantIntRanges, cap: &ConstantIntRanges) -> ConstantIntRanges {
    let w = new.width();
    let (zero, ones, smin, smax) = (ApInt::zero(w), ApInt::all_ones(w), ApInt::signed_min(w), ApInt::signed_max(w));
    ConstantIntRanges {
        umin: if new.umin == old.umin { new.umin } else if ult(cap.umin, new.umin) { cap.umin } else { zero },
        umax: if new.umax == old.umax { new.umax } else if ugt(cap.umax, new.umax) { cap.umax } else { ones },
        smin: if new.smin == old.smin { new.smin } else if slt(cap.smin, new.smin) { cap.smin } else { smin },
        smax: if new.smax == old.smax { new.smax } else if sgt(cap.smax, new.smax) { cap.smax } else { smax },
    }
}

struct Lat {
    r: ConstantIntRanges,
    changes: u32,
    /// 条件跳转边上收紧过它的约束之并：加宽时变动的界先加宽到这里（带阈值的加宽），再变才取整个类型
    cap: Option<ConstantIntRanges>,
    /// 已经按 `cap` 加宽过一次
    capped: bool,
}

struct Solver<'s, 'a> {
    b: &'s Behaviors,
    t: &'s IntRangeTable,
    ssa: &'s SsaCfg<'a>,
    filter: Option<&'s IdSet<mlircontext::BlockId>>,
    lat: IdMap<ValueId, Lat>,
    live: IdSet<mlircontext::BlockId>,
    work: VecDeque<OpId>,
    queued: IdSet<OpId>,
}

impl Solver<'_, '_> {
    fn run(&mut self, root: OpId) {
        let ssa = self.ssa;
        for &r in ssa.op(root).regions() {
            if let Some(&entry) = ssa.region(r).blocks().first() {
                self.max_all(ssa.block(entry).args());
                self.mark_live(entry);
            }
        }
        while let Some(o) = self.work.pop_front() {
            self.queued.remove(&o);
            if ssa.op(o).exists() {
                self.visit(o);
            }
        }
    }

    fn push(&mut self, o: OpId) {
        if self.queued.insert(o) {
            self.work.push_back(o);
        }
    }

    fn mark_live(&mut self, blk: mlircontext::BlockId) {
        if self.filter.is_some_and(|f| !f.contains(&blk)) {
            return;
        }
        if self.live.insert(blk) {
            let ops: Vec<OpId> = self.ssa.block(blk).ops().collect();
            for o in ops {
                self.push(o);
            }
        }
    }

    fn get(&self, v: ValueId) -> Option<ConstantIntRanges> {
        self.lat.get(&v).map(|l| l.r)
    }

    /// `v` 的范围并上 `r`；变了就把活块里用到它的 op 放回工作表
    fn join(&mut self, v: ValueId, r: ConstantIntRanges) {
        let ssa = self.ssa;
        let w = self.t.width(ssa.value(v).ty());
        if w == 0 || r.width() != w {
            return;
        }
        let changed = match self.lat.get_mut(&v) {
            None => {
                self.lat.insert(v, Lat { r, changes: 1, cap: None, capped: false });
                true
            }
            Some(l) => {
                let n = l.r.union(&r);
                if n == l.r {
                    false
                } else {
                    l.changes += 1;
                    // 收紧开着时只在环的汇合处加宽（块参数、带 region 的 op 的结果）：每个环都经过它们，op 结果跟着输入变，照样收敛
                    let joint = !self.t.edges
                        || match ssa.value(v).def() {
                            mlirformat::Def::Result(d, _) => !ssa.op(d).regions().is_empty(),
                            _ => true,
                        };
                    l.r = if l.changes < WIDENING_BUDGET || !joint {
                        n
                    } else if let (Some(cap), false) = (l.cap, l.capped) {
                        // 先加宽到阈值；以后再变才取整个类型（加宽只往外，收敛与可靠都不变）
                        l.capped = true;
                        l.changes = 0;
                        widen_to(&l.r, &n, &cap)
                    } else {
                        n.union(&ConstantIntRanges::max_range(w))
                    };
                    true
                }
            }
        };
        if changed {
            for u in ssa.value(v).uses() {
                if ssa.op(u.op).parent_block().is_some_and(|b| self.live.contains(&b)) {
                    self.push(u.op);
                }
            }
        }
    }

    /// 取整个类型的范围（上游的 entry state）
    fn max(&mut self, v: ValueId) {
        let w = self.t.width(self.ssa.value(v).ty());
        if w > 0 {
            self.join(v, ConstantIntRanges::max_range(w));
        }
    }

    fn max_all(&mut self, vs: &[ValueId]) {
        for &v in vs {
            self.max(v);
        }
    }

    fn copy(&mut self, to: ValueId, from: ValueId) {
        if let Some(r) = self.get(from) {
            self.join(to, r);
        }
    }

    fn visit(&mut self, o: OpId) {
        let ssa = self.ssa;
        if !ssa.op(o).successors().is_empty() {
            // 带结果的终结符（`llvm.invoke`：调用的返回值）：结果取全范围。原来直接走分支、结果一直没有值域，
            // 环变量经回边 `x + invoke 结果` 传回时那条边什么也不并进来，块参数只剩进环的初值——constraint-elim 据此把
            // 环头的退出比较折成常量（MLIRUNO_UNWIND=1 时 base64 incremental_writes 死循环）
            self.max_all(&ssa.op(o).results().to_vec());
            return self.visit_branch(o);
        }
        if !ssa.op(o).regions().is_empty() {
            return self.visit_region_op(o);
        }
        if let Some(parent) = ssa.op(o).parent_op()
            && self.b.region().is_terminator(ssa, o)
            && self.b.region().covers(ssa, parent)
        {
            return self.visit_terminator(parent, o);
        }
        let results = ssa.op(o).results().to_vec();
        if results.is_empty() {
            return;
        }
        let args: Vec<Option<ConstantIntRanges>> = ssa.op(o).operands().iter().map(|&v| self.get(v)).collect();
        match self.t.infer(ssa, o, &args) {
            Some(outs) => {
                for (r, x) in results.into_iter().zip(outs) {
                    if let Some(x) = x {
                        self.join(r, x);
                    }
                }
            }
            None => self.max_all(&results),
        }
    }

    fn visit_branch(&mut self, o: OpId) {
        let ssa = self.ssa;
        let succs = ssa.op(o).successors().to_vec();
        let registered = self.b.branch().is_branch(ssa, o);
        for (i, dest) in succs.into_iter().enumerate() {
            if self.filter.is_some_and(|f| !f.contains(&dest)) {
                continue;
            }
            let args = ssa.block(dest).args().to_vec();
            match registered.then(|| self.b.branch().operands(ssa, o, i)).flatten() {
                Some(vs) => {
                    let narrowed = if i < 2 && self.t.edges { self.edge(o, i == 0) } else { Vec::new() };
                    for (k, &a) in args.iter().enumerate() {
                        match vs.get(k) {
                            Some(&v) => match narrowed.iter().find(|(x, _)| *x == v) {
                                Some(&(_, c)) => self.copy_narrowed(a, v, c),
                                None => self.copy(a, v),
                            },
                            None => self.max(a),
                        }
                    }
                }
                None => self.max_all(&args),
            }
            self.mark_live(dest);
        }
    }

    /// 条件跳转 `o` 走条件为 `truth` 的那条边时，比较的各操作数收紧成的约束（条件由登记了收紧的比较 op 算出）
    fn edge(&self, o: OpId, truth: bool) -> Vec<(ValueId, ConstantIntRanges)> {
        let ssa = self.ssa;
        let Some(c) = self.b.branch().condition(ssa, o) else { return Vec::new() };
        let mlirformat::Def::Result(cmp, _) = ssa.value(c).def() else { return Vec::new() };
        let operands = ssa.op(cmp).operands().to_vec();
        let args: Vec<Option<ConstantIntRanges>> = operands.iter().map(|&v| self.get(v)).collect();
        let Some(cs) = self.t.narrow(ssa, cmp, &args, truth) else { return Vec::new() };
        operands.into_iter().zip(cs).filter_map(|(v, c)| Some((v, c?))).collect()
    }

    /// 块参数 `to` 并上 `from` 在这条边上的范围：`from` 的范围与约束 `c` 的交；`c` 记作 `to` 加宽的阈值
    fn copy_narrowed(&mut self, to: ValueId, from: ValueId, c: ConstantIntRanges) {
        let Some(r) = self.get(from) else { return };
        if r.width() != c.width() {
            return self.copy(to, from);
        }
        let n = r.intersection(&c);
        // 交为空：以目前的范围看这条边走不到，先不并（范围变了会再来）
        let empty = ult(n.umax, n.umin) || slt(n.smax, n.smin);
        if !empty {
            self.join(to, n);
        }
        if let Some(l) = self.lat.get_mut(&to) {
            l.cap = Some(l.cap.map_or(c, |x| x.union(&c)));
        }
    }

    fn visit_region_op(&mut self, o: OpId) {
        let ssa = self.ssa;
        let none = |_: ValueId| -> Option<Cow<'_, mlircontext::Attribute<'_>>> { None };
        match self.b.region().successors(&BranchCx::new(ssa, &none, true), o, Point::Parent) {
            Some(succs) => {
                for to in succs {
                    self.flow(o, Point::Parent, to);
                }
            }
            None => {
                for &r in ssa.op(o).regions() {
                    if let Some(&entry) = ssa.region(r).blocks().first() {
                        self.max_all(ssa.block(entry).args());
                        self.mark_live(entry);
                    }
                }
                self.max_all(ssa.op(o).results());
            }
        }
    }

    fn visit_terminator(&mut self, parent: OpId, t: OpId) {
        let ssa = self.ssa;
        let none = |_: ValueId| -> Option<Cow<'_, mlircontext::Attribute<'_>>> { None };
        let Some(succs) = self.b.region().successors(&BranchCx::new(ssa, &none, true), parent, Point::Terminator(t)) else { return };
        for to in succs {
            self.flow(parent, Point::Terminator(t), to);
        }
    }

    /// 从 `from` 去 `to`：去到的入口块变活；后继输入并上传过去的值，别的块参数 / 结果按非控制流参数处理
    fn flow(&mut self, op: OpId, from: Point, to: Successor) {
        let ssa = self.ssa;
        let rt = self.b.region();
        let targets: Vec<ValueId> = match to {
            Successor::Region(i) => {
                let Some(&entry) = ssa.op(op).regions().get(i).and_then(|&r| ssa.region(r).blocks().first()) else { return };
                if self.filter.is_some_and(|f| !f.contains(&entry)) {
                    return;
                }
                self.mark_live(entry);
                ssa.block(entry).args().to_vec()
            }
            Successor::Parent => ssa.op(op).results().to_vec(),
        };
        let range = rt.input_range(ssa, op, to).unwrap_or(0..0);
        let others: Vec<ValueId> = targets.iter().enumerate().filter(|(k, _)| !range.contains(k)).map(|(_, &v)| v).collect();
        self.non_successor_inputs(op, to, &others);
        let inputs = &targets[range.start.min(targets.len())..range.end.min(targets.len())];
        match rt.successor_operands(ssa, op, from, to) {
            Some((owner, ops)) => {
                for (k, &input) in ops.zip(inputs) {
                    self.copy(input, ssa.op(owner).operand(k));
                }
            }
            None => self.max_all(inputs),
        }
    }

    /// 不是后继输入的块参数 / 结果（上游 `visitNonControlFlowArguments`）：循环的归纳变量按上下界、步长推，别的取整个范围
    fn non_successor_inputs(&mut self, op: OpId, to: Successor, vs: &[ValueId]) {
        let ssa = self.ssa;
        if let (Successor::Region(_), Some(f)) = (to, ssa.op(op).get::<scf::For>())
            && let Some(&iv) = vs.first()
        {
            let w = ConstantIntRanges::storage_width(ssa.value(iv).ty());
            if w > 0 {
                let bound = |v: ValueId, upper: bool| -> ApInt {
                    match self.get(v) {
                        Some(r) => {
                            if upper {
                                r.smax
                            } else {
                                r.smin
                            }
                        }
                        None => {
                            if upper {
                                ApInt::signed_max(w)
                            } else {
                                ApInt::signed_min(w)
                            }
                        }
                    }
                };
                let mut min = bound(f.lower_bound, false);
                let mut max = bound(f.upper_bound, true);
                let step = bound(f.step, true);
                if step.is_negative() {
                    core::mem::swap(&mut min, &mut max);
                } else {
                    max = max.sub(ApInt::new(w, 1));
                }
                if sge(max, min) {
                    self.join(iv, ConstantIntRanges::from_signed(min, max));
                }
            }
            self.max_all(&vs[1..]);
            return;
        }
        self.max_all(vs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunc_and_union() {
        let r = ConstantIntRanges::from_unsigned(ApInt::new(64, 0), ApInt::new(64, 0x1_0000_0000));
        let t = r.trunc(32);
        assert_eq!(t, ConstantIntRanges::max_range(32));
        let a = ConstantIntRanges::constant(ApInt::new(8, 3));
        let b = ConstantIntRanges::constant(ApInt::new(8, -2));
        let u = a.union(&b);
        assert_eq!((u.smin, u.smax), (ApInt::new(8, -2), ApInt::new(8, 3)));
        assert_eq!((u.umin, u.umax), (ApInt::new(8, 3), ApInt::new(8, -2)));
    }

    /// 摊平成 cf 的循环：打开边上收紧时，回边上 `cmpi slt %n, %ub` 收紧归纳变量，迭代次数远超加宽预算也收在
    /// `[0, ub − 1]`；不打开（上游的做法）加宽到整个 i32
    #[test]
    fn cf_loop_narrowed_on_back_edge() {
        use mlircontext::Context;
        use mlirformat::{dialect, Dialects};
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Arith));
        ds.add(dialect!(Cf));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let src = r#"module {
  func.func @f() {
    %c0 = arith.constant 0 : i32
    %c1 = arith.constant 1 : i32
    %ub = arith.constant 1000 : i32
    cf.br ^loop(%c0 : i32)
  ^loop(%i: i32):
    %n = arith.addi %i, %c1 : i32
    %c = arith.cmpi slt, %n, %ub : i32
    cf.cond_br %c, ^loop(%n : i32), ^exit
  ^exit:
    return
  }
}
"#;
        let ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let root = ssa.block(ssa.top()).ops().next().unwrap();
        let func = ssa.op(root).preorder().find(|&o| !ssa.op(o).regions().is_empty() && o != root).unwrap();
        let body = ssa.op(func).regions()[0];
        let header = ssa.region(body).blocks()[1];
        let i = ssa.block(header).args()[0];
        let mut t = IntRangeTable::upstream();
        let full = *IntRanges::solve(&Behaviors::upstream(), &t, &ssa, root, None).get(i).unwrap();
        assert_eq!(full, ConstantIntRanges::max_range(32));
        t.narrow_edges();
        let r = *IntRanges::solve(&Behaviors::upstream(), &t, &ssa, root, None).get(i).unwrap();
        assert_eq!((r.smin, r.smax), (ApInt::new(32, 0), ApInt::new(32, 999)));
    }
}
