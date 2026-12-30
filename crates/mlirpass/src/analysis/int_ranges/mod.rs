//! 整数范围分析（上游 `IntegerRangeAnalysis`）[`IntRanges`]：稀疏前向数据流求解，给出各值的范围。各 op 怎么推由行为
//! "整数范围"（[`InferRanges`]）给，控制流怎么传值由行为"分支"、"区域分支"给，这里只负责求到不动点。
//!
//! 块按控制流从根的入口块走到才算活（可以再用外部给的活块集合收窄，比如 sccp 的可达性）；区域分支（`scf.for` / `scf.if` 等）
//! 在入口、出口间传值，`scf.for` 的归纳变量按上下界与步长推；没登记推导的 op 结果取整个类型的范围。一个值的范围变了
//! 128 次以后直接取整个类型的范围（同上游的加宽）。边上收紧、方言类型的位宽由调用方给（[`IntRangeOptions`]）。

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, IdMap, IdSet, OpId, Ty, TypeData, TypeTrait, ValueId};
use mlirformat::ApInt;
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::scf;

use crate::behaviors::{sge, slt, sgt, ugt, ult, Behaviors, BranchCx, ConstantIntRanges, InferRanges, Point, Successor};

/// 一个值的范围最多变这么多次，再变就取整个类型的范围
const WIDENING_BUDGET: u32 = 128;

/// 求范围的选项：缺省同上游（边上不收紧、只推导内建的整数类型）
#[derive(Clone, Default)]
pub struct IntRangeOptions {
    /// 见 [`Self::narrow_edges`]
    edges: bool,
    /// （是不是这个方言类型, 位宽）
    widths: Vec<(fn(&TypeData, &Context) -> bool, u32)>,
}

impl IntRangeOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// 打开条件跳转边上的收紧：走 `cond_br` 的某条边时，按条件的比较收紧传过去的值（类似 LLVM 的 LVI），
    /// 加宽只在块参数与带 region 的 op 的结果上做、先加宽到收紧的界。摊平成 CFG 的循环（没有 `scf.for`）靠它收住归纳变量
    pub fn narrow_edges(mut self) -> Self {
        self.edges = true;
        self
    }

    /// 方言类型 `T`（如指针）在目标上按 `width` 位整数推导范围；同一类型给多次以最后一次为准
    pub fn type_width<T: TypeTrait>(mut self, width: u32) -> Self {
        self.widths.push((|t, ctx| T::from_type(t, ctx).is_some(), width));
        self
    }

    /// 推导用的位宽：内建的（[`ConstantIntRanges::storage_width`]），或目标给的；不推导为 0
    fn width(&self, ctx: &Context, ty: Ty) -> u32 {
        match ctx.ty_data(ty) {
            t @ TypeData::Extended { .. } => self.widths.iter().rev().find(|(is, _)| is(t, ctx)).map_or(0, |&(_, w)| w),
            _ => ConstantIntRanges::storage_width(ctx, ty),
        }
    }
}

/// 各值的范围（上游 `IntegerRangeAnalysis` 的结果）
#[derive(Default)]
pub struct IntRanges {
    map: IdMap<ValueId, ConstantIntRanges>,
}

impl IntRanges {
    /// 按缺省选项求 `root` 之下各值的范围（块按控制流走到即算活）
    pub(crate) fn analyze(b: &Behaviors, ssa: &StaticSingleAssignment<'_>, root: OpId) -> Self {
        Self::solve(b, &IntRangeOptions::default(), ssa, root, None)
    }

    /// 按 `options` 求 `root` 之下各值的范围；给了 `live`（可达性另算好时）块只在它里面才算活
    pub fn solve(b: &Behaviors, options: &IntRangeOptions, ssa: &StaticSingleAssignment<'_>, root: OpId, live: Option<&IdSet<mlircontext::BlockId>>) -> Self {
        let mut s = Solver { b, infer: b.int_range(), options, ssa, filter: live, lat: IdMap::default(), live: IdSet::default(), work: VecDeque::new(), queued: IdSet::default() };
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
    infer: InferRanges<'s>,
    options: &'s IntRangeOptions,
    ssa: &'s StaticSingleAssignment<'a>,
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
        let ctx = self.ssa.ctx();
        let ssa = self.ssa;
        let w = self.options.width(ctx, ssa.value(v).ty());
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
                    let joint = !self.options.edges
                        || match ssa.value(v).def() {
                            mlircontext::Def::Result(d, _) => !ssa.op(d).regions().is_empty(),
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
        let ctx = self.ssa.ctx();
        let w = self.options.width(ctx, self.ssa.value(v).ty());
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
            self.max_all(ssa.op(o).results());
            return self.visit_branch(o);
        }
        if !ssa.op(o).regions().is_empty() {
            return self.visit_region_op(o);
        }
        if let Some(parent) = ssa.op(o).parent_op()
            && self.b.region().is_terminator(ssa, o)
            && self.b.region().is_branch_op(ssa, parent)
        {
            return self.visit_terminator(parent, o);
        }
        let results = ssa.op(o).results().to_vec();
        if results.is_empty() {
            return;
        }
        let args: Vec<Option<ConstantIntRanges>> = ssa.op(o).operands().iter().map(|&v| self.get(v)).collect();
        match self.infer.infer(ssa, o, &args) {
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
                    let narrowed = if i < 2 && self.options.edges { self.edge(o, i == 0) } else { Vec::new() };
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
        let mlircontext::Def::Result(cmp, _) = ssa.value(c).def() else { return Vec::new() };
        let operands = ssa.op(cmp).operands().to_vec();
        let args: Vec<Option<ConstantIntRanges>> = operands.iter().map(|&v| self.get(v)).collect();
        let Some(cs) = self.infer.narrow(ssa, cmp, &args, truth) else { return Vec::new() };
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
        let none = |_: ValueId| -> Option<Attr> { None };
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
        let none = |_: ValueId| -> Option<Attr> { None };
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
                    self.copy(input, ssa.op(owner).operands()[k]);
                }
            }
            None => self.max_all(inputs),
        }
    }

    /// 不是后继输入的块参数 / 结果（上游 `visitNonControlFlowArguments`）：循环的归纳变量按上下界、步长推，别的取整个范围
    fn non_successor_inputs(&mut self, op: OpId, to: Successor, vs: &[ValueId]) {
        let ctx = self.ssa.ctx();
        let ssa = self.ssa;
        if let (Successor::Region(_), Some(f)) = (to, ssa.op(op).get::<scf::For>())
            && let Some(&iv) = vs.first()
        {
            let w = ConstantIntRanges::storage_width(ctx, ssa.value(iv).ty());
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
        ds.declare(&mut ctx);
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
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let root = ssa.block(ssa.cfg().top()).ops().next().unwrap();
        let func = ssa.op(root).preorder().find(|&o| !ssa.op(o).regions().is_empty() && o != root).unwrap();
        let body = ssa.op(func).regions()[0];
        let header = ssa.region(body).blocks()[1];
        let i = ssa.block(header).args()[0];
        let b = Behaviors::upstream(&ds);
        let full = *IntRanges::solve(&b, &IntRangeOptions::new(), &ssa, root, None).get(i).unwrap();
        assert_eq!(full, ConstantIntRanges::max_range(32));
        let r = *IntRanges::solve(&b, &IntRangeOptions::new().narrow_edges(), &ssa, root, None).get(i).unwrap();
        assert_eq!((r.smin, r.smax), (ApInt::new(32, 0), ApInt::new(32, 999)));
    }

    /// 方言类型只在给了位宽时才推导：`!llvm.ptr` 按 32 位给（后给的顶替先给的）；没给、给的是别的类型时没有范围
    #[test]
    fn dialect_type_width_is_given_by_caller() {
        use mlircontext::Context;
        use mlirformat::{dialect, Dialects};
        use mlirformat::dialects::llvm::{LlvmArray, LlvmPtr};
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let src = "func.func @f(%p: !llvm.ptr) {\n  return\n}\n";
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let func = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let p = ssa.block(ssa.region(ssa.op(func).regions()[0]).blocks()[0]).args()[0];
        let b = Behaviors::upstream(&ds);
        let range = |o: IntRangeOptions| IntRanges::solve(&b, &o, &ssa, func, None).get(p).copied();
        assert_eq!(range(IntRangeOptions::new().type_width::<LlvmPtr>(64).type_width::<LlvmPtr>(32)), Some(ConstantIntRanges::max_range(32)));
        assert_eq!(range(IntRangeOptions::new()), None);
        assert_eq!(range(IntRangeOptions::new().type_width::<LlvmArray>(32)), None);
    }
}
