//! `OwnershipBasedBufferDeallocation`：按所有权插入 `bufferization.dealloc`（MLIR 的
//! `-ownership-based-buffer-deallocation`，`OwnershipBasedBufferDeallocation.cpp` 与
//! `BufferDeallocationOpInterface.cpp`）；`BufferDeallocationPipeline` 是上游的 `-buffer-deallocation-pipeline`。
//!
//! 每个 memref 值在每个块里有一个所有权：未定、唯一（一个 `i1` 指示值）或不明。逐函数按支配序后序走各块：
//!
//! - 块入口：从同一 region 别的块活进来的 memref 沿用原块的所有权并记为要在本块释放；从外层 region 活进来的
//!   所有权为 `false`；函数入口块的 memref 参数所有权为 `false`，别的块的 memref 参数各添一个 `i1` 参数作所有权；
//! - 分配（非栈上、非 `bufferization.manual_deallocation`）的结果所有权为 `true`；
//! - 区域分支 op（`scf.for` / `scf.while` / `scf.if` / `scf.execute_region` / `scf.index_switch`）的入口 memref
//!   操作数各添一个 `false`，memref 结果各添一个 `i1` 结果作所有权；
//! - 分支（`cf.br`、`cf.cond_br`）与区域终结符（`scf.yield`、`scf.condition`、`func.return`）前插
//!   `bufferization.dealloc`：释放本块要释放的，保留转发出去的与之后还活着的，所得的新所有权跟着转发；
//! - 函数调用：私有函数且开了 `private-function-dynamic-ownership` 时结果各添一个所有权结果，否则所有权为 `true`；
//! - 公开函数（或没开动态所有权）返回的 memref 保证有所有权（必要时 `scf.if` + `bufferization.clone`）。
//!
//! 同上游：只支持结构化循环（块间有回边时报错），输入里不能已有 `bufferization.dealloc`。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::consts::ConstQuery;
use mlircontext::{ApInt, Attribute, BlockId, OpId, RegionId, ShapedKind, Ty, Type, ValueId};
use mlirformat::dialects::{arith, bufferization, cf, func, memref, scf};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::{BufferDeallocationSimplification, Canonicalize, CommonSubexpressionElimination, ExpandRealloc, LowerDeallocations};
use crate::alias::MemEffects;
use crate::{Behaviors, BufferAnalysis, LayoutMap, Pass, PassCx, PassError, Rewriter};
use mlirformat::{AccessKind, AccessResource};

/// 按所有权插入释放
pub struct OwnershipBasedBufferDeallocation {
    behaviors: Behaviors,
    private_dynamic: bool,
}

impl OwnershipBasedBufferDeallocation {
    /// `private_dynamic`：私有函数的 memref 结果带回所有权（`private-function-dynamic-ownership`）
    pub fn new(private_dynamic: bool) -> Self {
        Self { behaviors: Behaviors::upstream(), private_dynamic }
    }
}

impl Default for OwnershipBasedBufferDeallocation {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Pass for OwnershipBasedBufferDeallocation {
    fn name(&self) -> &str {
        "ownership-based-buffer-deallocation"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for f in funcs {
            let body = rw.ssa().op(f).region(0);
            if rw.ssa().region(body).blocks().is_empty() {
                continue;
            }
            let state = State::new(rw.ssa(), f);
            let mut d = Dealloc { rw: &mut rw, st: state, private_dynamic: self.private_dynamic, name: self.name() };
            d.function(f)?;
        }
        Ok(())
    }
}

/// 上游的 `-buffer-deallocation-pipeline`：expand-realloc（不释放）、canonicalize、按所有权释放、canonicalize、
/// 化简 dealloc、降低 dealloc、cse、canonicalize
pub struct BufferDeallocationPipeline {
    private_dynamic: bool,
}

impl BufferDeallocationPipeline {
    pub fn new(private_dynamic: bool) -> Self {
        Self { private_dynamic }
    }
}

impl Default for BufferDeallocationPipeline {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Pass for BufferDeallocationPipeline {
    fn name(&self) -> &str {
        "buffer-deallocation-pipeline"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        ExpandRealloc::new(false).run(cx, ssa, op, exec)?;
        Canonicalize::new().run(cx, ssa, op, exec)?;
        OwnershipBasedBufferDeallocation::new(self.private_dynamic).run(cx, ssa, op, exec)?;
        Canonicalize::new().run(cx, ssa, op, exec)?;
        BufferDeallocationSimplification::new().run(cx, ssa, op, exec)?;
        LowerDeallocations::new().run(cx, ssa, op, exec)?;
        CommonSubexpressionElimination::new().run(cx, ssa, op, exec)?;
        Canonicalize::new().run(cx, ssa, op, exec)
    }
}

fn is_memref(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef)
}

/// 所有权（上游 `Ownership`）
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Ownership {
    #[default]
    Uninitialized,
    /// 唯一，由这个 `i1` 值指示
    Unique(ValueId),
    Unknown,
}

impl Ownership {
    fn combined(self, other: Self, ssa: &SsaCfg<'_>) -> Self {
        match (self, other) {
            (x, Self::Uninitialized) | (Self::Uninitialized, x) => x,
            (Self::Unique(a), Self::Unique(b)) if a == b || ssa.const_int(a).is_some_and(|x| ssa.const_int(b) == Some(x)) => self,
            _ => Self::Unknown,
        }
    }
}

/// 块级活跃性（上游 `Liveness`）：值在块入口 / 出口是否活着；嵌套 region 里的使用算在外层块里
struct Liveness {
    live_in: BTreeMap<BlockId, BTreeSet<ValueId>>,
    live_out: BTreeMap<BlockId, BTreeSet<ValueId>>,
}

impl Liveness {
    fn new(ssa: &SsaCfg<'_>, root: OpId) -> Self {
        let blocks: Vec<BlockId> = ssa.op(root).preorder().flat_map(|o| ssa.op(o).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().copied()).collect::<Vec<_>>()).collect();
        let mut defs: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut uses: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut live_in: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut live_out: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        for &b in &blocks {
            let region = ssa.block(b).parent();
            let mut def: BTreeSet<ValueId> = ssa.block(b).args().iter().copied().collect();
            let mut used = BTreeSet::new();
            let mut out = BTreeSet::new();
            // 本块定义、在本 region 别的块里用到的值活出本块
            let top: Vec<ValueId> = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().to_vec())).collect();
            for v in top {
                let elsewhere = ssa.value(v).uses().iter().any(|u| Self::ancestor_block(ssa, u.op, region) != Some(b));
                if elsewhere {
                    out.insert(v);
                }
            }
            for o in ssa.block(b).ops() {
                for x in ssa.op(o).preorder() {
                    def.extend(ssa.op(x).results().iter().copied());
                    used.extend(ssa.op(x).operands().iter().copied());
                    for &r in ssa.op(x).regions() {
                        for &c in ssa.region(r).blocks() {
                            def.extend(ssa.block(c).args().iter().copied());
                        }
                    }
                }
            }
            let used: BTreeSet<ValueId> = used.difference(&def).copied().collect();
            defs.insert(b, def);
            uses.insert(b, used);
            live_out.insert(b, out);
            live_in.insert(b, BTreeSet::new());
        }
        let update_in = |b: BlockId, live_in: &mut BTreeMap<BlockId, BTreeSet<ValueId>>, live_out: &BTreeMap<BlockId, BTreeSet<ValueId>>| -> bool {
            let mut n: BTreeSet<ValueId> = uses[&b].union(&live_out[&b]).copied().collect();
            n.retain(|v| !defs[&b].contains(v));
            let changed = n.len() != live_in[&b].len();
            if changed {
                live_in.insert(b, n);
            }
            changed
        };
        let preds = |b: BlockId| -> Vec<BlockId> { ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect() };
        let mut work: Vec<BlockId> = Vec::new();
        let push = |work: &mut Vec<BlockId>, ps: Vec<BlockId>| {
            for p in ps {
                if !work.contains(&p) {
                    work.push(p);
                }
            }
        };
        for &b in &blocks {
            if update_in(b, &mut live_in, &live_out) {
                push(&mut work, preds(b));
            }
        }
        while let Some(b) = work.pop() {
            let succs: Vec<BlockId> = ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default();
            for s in succs {
                let add: Vec<ValueId> = live_in.get(&s).map(|x| x.iter().copied().collect()).unwrap_or_default();
                if let Some(out) = live_out.get_mut(&b) {
                    out.extend(add);
                }
            }
            if update_in(b, &mut live_in, &live_out) {
                push(&mut work, preds(b));
            }
        }
        Self { live_in, live_out }
    }

    /// `op` 在 `region` 里的祖先块
    fn ancestor_block(ssa: &SsaCfg<'_>, op: OpId, region: Option<RegionId>) -> Option<BlockId> {
        let mut x = op;
        loop {
            let b = ssa.op(x).parent_block()?;
            if ssa.block(b).parent() == region {
                return Some(b);
            }
            x = ssa.block(b).parent_op()?;
        }
    }
}

/// region 的序号（在父 op 里第几个）与它的外层 region
fn region_number(ssa: &SsaCfg<'_>, r: RegionId) -> usize {
    ssa.region(r).parent().and_then(|o| ssa.op(o).regions().iter().position(|&x| x == r)).unwrap_or(0)
}

fn parent_region(ssa: &SsaCfg<'_>, r: RegionId) -> Option<RegionId> {
    let o = ssa.region(r).parent()?;
    let b = ssa.op(o).parent_block()?;
    ssa.block(b).parent()
}

fn op_before(ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
    a != b && ssa.op(a).is_before(b)
}

/// 值的确定次序（上游 `ValueComparator`）：块参数在前；同 region 里按位置；否则按所在 region 的嵌套位置
fn value_less(ssa: &SsaCfg<'_>, l: ValueId, r: ValueId) -> bool {
    if l == r {
        return false;
    }
    let (ld, rd) = (ssa.value(l).def(), ssa.value(r).def());
    let (mut lr, mut rr) = match (ld, rd) {
        (Def::Arg(..), Def::Result(..)) => return true,
        (Def::Result(..), Def::Arg(..)) => return false,
        (Def::Arg(lb, li), Def::Arg(rb, ri)) => {
            if li != ri {
                return li < ri;
            }
            let (a, b) = (ssa.block(lb).parent(), ssa.block(rb).parent());
            if a == b {
                return ssa.block(lb).index() < ssa.block(rb).index();
            }
            (a, b)
        }
        (Def::Result(lo, ln), Def::Result(ro, rn)) => {
            if lo == ro {
                return ln < rn;
            }
            let (Some(lb), Some(rb)) = (ssa.op(lo).parent_block(), ssa.op(ro).parent_block()) else { return false };
            let (a, b) = (ssa.block(lb).parent(), ssa.block(rb).parent());
            if a == b {
                if lb == rb {
                    return op_before(ssa, lo, ro);
                }
                return ssa.block(lb).index() < ssa.block(rb).index();
            }
            (a, b)
        }
        _ => return false,
    };
    while let (Some(a), Some(b)) = (lr, rr) {
        let (an, bn) = (region_number(ssa, a), region_number(ssa, b));
        if an != bn {
            return an < bn;
        }
        let (pa, pb) = (parent_region(ssa, a), parent_region(ssa, b));
        if pa == pb {
            let (Some(oa), Some(ob)) = (ssa.region(a).parent(), ssa.region(b).parent()) else { return false };
            let (Some(ba), Some(bb)) = (ssa.op(oa).parent_block(), ssa.op(ob).parent_block()) else { return false };
            if ba == bb {
                return op_before(ssa, oa, ob);
            }
            return ssa.block(ba).index() < ssa.block(bb).index();
        }
        lr = pa;
        rr = pb;
    }
    rr.is_some()
}

fn sort_values(ssa: &SsaCfg<'_>, vs: &mut [ValueId]) {
    vs.sort_by(|&a, &b| {
        if value_less(ssa, a, b) {
            Ordering::Less
        } else if value_less(ssa, b, a) {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
}

/// 释放状态（上游 `DeallocationState`）
struct State {
    liveness: Liveness,
    ownership: BTreeMap<(ValueId, BlockId), Ownership>,
    to_dealloc: BTreeMap<BlockId, Vec<ValueId>>,
    /// 重建 op 后旧结果 → 新结果（活跃性是按旧 IR 算的）
    mapping: BTreeMap<ValueId, ValueId>,
}

impl State {
    fn new(ssa: &SsaCfg<'_>, func: OpId) -> Self {
        Self { liveness: Liveness::new(ssa, func), ownership: BTreeMap::new(), to_dealloc: BTreeMap::new(), mapping: BTreeMap::new() }
    }

    fn get(&self, v: ValueId, b: BlockId) -> Ownership {
        self.ownership.get(&(v, b)).copied().unwrap_or_default()
    }

    fn translate(&self, v: ValueId) -> ValueId {
        self.mapping.get(&v).copied().unwrap_or(v)
    }

    /// 块里活进来的 memref，排好序
    fn live_memrefs_in(&self, ssa: &SsaCfg<'_>, b: BlockId) -> Vec<ValueId> {
        let mut out: Vec<ValueId> = self.liveness.live_in.get(&b).into_iter().flatten().map(|&v| self.translate(v)).filter(|&v| is_memref(ssa.value(v).ty())).collect();
        sort_values(ssa, &mut out);
        out
    }

    /// 要保留的：转发出去的 memref，再加上从 `from` 活到 `to`（没有 `to` 时活出 `from`）的 memref
    fn to_retain(&self, ssa: &SsaCfg<'_>, from: BlockId, to: Option<BlockId>, forwarded: &[ValueId]) -> Vec<ValueId> {
        let mut out: Vec<ValueId> = forwarded.iter().copied().filter(|&v| is_memref(ssa.value(v).ty())).collect();
        let set = |m: Option<&BTreeSet<ValueId>>| -> BTreeSet<ValueId> { m.into_iter().flatten().map(|&v| self.translate(v)).filter(|&v| is_memref(ssa.value(v).ty())).collect() };
        let mut live = set(self.liveness.live_out.get(&from));
        if let Some(t) = to {
            let i = set(self.liveness.live_in.get(&t));
            live.retain(|v| i.contains(v));
        }
        let mut live: Vec<ValueId> = live.into_iter().collect();
        sort_values(ssa, &mut live);
        out.extend(live);
        out
    }
}

/// 处理一个函数
struct Dealloc<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    st: State,
    private_dynamic: bool,
    name: &'r str,
}

impl Dealloc<'_, '_, '_> {
    fn fail(&self, op: OpId, m: &str) -> PassError {
        PassError::new(self.name, String::from(m)).at(op)
    }

    fn update(&mut self, v: ValueId, o: Ownership, b: Option<BlockId>) {
        let Some(b) = b.or_else(|| self.rw.ssa().value(v).block()) else { return };
        let ssa = self.rw.ssa();
        let e = self.st.ownership.entry((v, b)).or_default();
        *e = e.combined(o, ssa);
    }

    fn reset(&mut self, vs: &[ValueId], b: BlockId) {
        for &v in vs {
            self.st.ownership.insert((v, b), Ownership::Uninitialized);
        }
    }

    fn add_dealloc(&mut self, v: ValueId, b: Option<BlockId>) {
        let Some(b) = b.or_else(|| self.rw.ssa().value(v).block()) else { return };
        self.st.to_dealloc.entry(b).or_default().push(v);
    }

    /// 块开头（同上游 `OpBuilder::atBlockBegin`：之后连续建的 op 依次排在原来的第一个 op 之前）
    fn begin(&self, b: BlockId) -> At {
        self.rw.ssa().block(b).first_op().map_or(At::End(b), At::Before)
    }

    fn boolean(&mut self, v: bool, at: At) -> ValueId {
        let c = self.rw.create_at(&arith::Constant { value: Attribute::Bool(v), result: Type::I1, ..Default::default() }, at);
        self.rw.ssa().op(c).result(0)
    }

    fn result(&self, o: OpId, i: usize) -> ValueId {
        self.rw.ssa().op(o).result(i)
    }

    fn is_memref_value(&self, v: ValueId) -> bool {
        is_memref(self.rw.ssa().value(v).ty())
    }

    fn block_of(&self, op: OpId) -> BlockId {
        self.rw.ssa().op(op).parent_block().unwrap_or_else(|| self.rw.ssa().top())
    }

    // ------------------------------------------------------------ 函数与块

    fn function(&mut self, f: OpId) -> Result<(), PassError> {
        if Backedges::count(self.rw.ssa(), f) > 0 {
            return Err(self.fail(f, "Only structured control-flow loops are supported."));
        }
        let mut blocks = Vec::new();
        post_order_blocks(self.rw.ssa(), f, &mut blocks);
        for b in blocks {
            self.block(b)?;
        }
        self.update_signature(f)
    }

    fn update_signature(&mut self, f: OpId) -> Result<(), PassError> {
        let Some(mut x) = self.rw.ssa().op(f).get::<func::FuncOp>() else { return Ok(()) };
        let body = self.rw.ssa().op(f).region(0);
        let blocks = self.rw.ssa().region(body).blocks().to_vec();
        let mut types: Option<Vec<Type<'static>>> = None;
        for &b in &blocks {
            for o in self.rw.ssa().block(b).ops().collect::<Vec<_>>() {
                let Some(r) = self.rw.ssa().op(o).get::<func::Return>() else { continue };
                let ts: Vec<Type<'static>> = r.operands.iter().map(|&v| self.rw.ssa().value(v).ty().owned()).collect();
                match &types {
                    Some(t) if *t != ts => return Err(self.fail(f, "there are multiple return operations with different operand types")),
                    _ => types = Some(ts),
                }
            }
        }
        let Type::Function(sig) = &x.function_type else { return Ok(()) };
        let mut sig = (**sig).clone();
        sig.inputs = self.rw.ssa().block(blocks[0]).args().iter().map(|&a| self.rw.ssa().value(a).ty().owned()).collect();
        if let Some(t) = types {
            sig.results = t;
        }
        x.function_type = Type::Function(alloc::boxed::Box::new(sig));
        self.rw.update(f, &x);
        Ok(())
    }

    fn block(&mut self, b: BlockId) -> Result<(), PassError> {
        let begin = self.begin(b);
        let region = self.rw.ssa().block(b).parent();
        for li in self.st.live_memrefs_in(self.rw.ssa(), b) {
            let Some(lb) = self.rw.ssa().value(li).block() else { continue };
            let lr = self.rw.ssa().block(lb).parent();
            if lr == region {
                let o = self.st.get(li, lb);
                self.update(li, o, Some(b));
                self.add_dealloc(li, Some(b));
                continue;
            }
            if self.properly_encloses(lr, region) {
                let f = self.boolean(false, begin);
                self.update(li, Ownership::Unique(f), Some(b));
            }
        }
        let parent = self.rw.ssa().block(b).parent_op();
        let entry_of_func = parent.is_some_and(|p| self.rw.ssa().op(p).is::<func::FuncOp>()) && self.rw.ssa().block(b).index() == 0;
        for a in self.rw.ssa().block(b).args().to_vec() {
            if !self.is_memref_value(a) {
                continue;
            }
            let ind = if entry_of_func { self.boolean(false, begin) } else { self.rw.add_arg(b, Type::I1) };
            self.update(a, Ownership::Unique(ind), None);
            self.add_dealloc(a, Some(b));
        }
        let mut cur = self.rw.ssa().block(b).first_op();
        while let Some(o) = cur {
            let next = self.rw.ssa().op(o).next();
            if let Some(r) = self.op(o)? {
                self.remaining(r);
            }
            cur = next;
        }
        Ok(())
    }

    /// `outer` 是 `inner` 的真外层 region
    fn properly_encloses(&self, outer: Option<RegionId>, inner: Option<RegionId>) -> bool {
        let (Some(outer), Some(mut r)) = (outer, inner) else { return false };
        while let Some(p) = parent_region(self.rw.ssa(), r) {
            if p == outer {
                return true;
            }
            r = p;
        }
        false
    }

    /// 没定下所有权的 memref 结果：沿用 memref 操作数的，都没有时为 `false`
    fn remaining(&mut self, op: OpId) {
        let b = self.block_of(op);
        for res in self.rw.ssa().op(op).results().to_vec() {
            if !self.is_memref_value(res) || self.st.get(res, b) != Ownership::Uninitialized {
                continue;
            }
            for x in self.rw.ssa().op(op).operands().to_vec() {
                if !self.is_memref_value(x) {
                    continue;
                }
                let Some(xb) = self.rw.ssa().value(x).block() else { continue };
                let o = self.st.get(x, xb);
                self.update(res, o, Some(b));
            }
            if self.st.get(res, b) == Ownership::Uninitialized {
                let f = self.boolean(false, At::Before(op));
                self.update(res, Ownership::Unique(f), None);
            }
        }
    }

    // ------------------------------------------------------------ 各类 op

    /// 处理一个 op；给出（可能重建过的）op，`None` 为已删
    fn op(&mut self, o: OpId) -> Result<Option<OpId>, PassError> {
        if let Some(x) = self.rw.ssa().op(o).get::<cf::CondBr>() {
            self.cond_br(o, &x)?;
            return Ok(Some(o));
        }
        if self.rw.ssa().op(o).is::<arith::Select>() {
            return Ok(Some(o));
        }
        if self.rw.ssa().op(o).is::<scf::InParallelOp>() {
            let body = self.rw.ssa().op(o).region(0);
            if self.rw.ssa().region(body).blocks().iter().any(|&b| self.rw.ssa().block(b).first_op().is_some()) {
                return Err(self.fail(o, "only supported when nested region is empty"));
            }
            self.dealloc_for_return_like(o, &[])?;
            return Ok(Some(o));
        }
        if let Some(x) = self.rw.ssa().op(o).get::<scf::ReduceReturnOp>() {
            if self.is_memref_value(x.result) {
                return Err(self.fail(o, "only supported when operand is not a MemRef"));
            }
            self.dealloc_for_return_like(o, &[])?;
            return Ok(Some(o));
        }
        self.preconditions(o)?;
        let mut o = o;
        if self.rw.ssa().op(o).regions().is_empty() && self.effects(o).is_some() {
            self.memory_effects(o)?;
        }
        if self.is_region_branch(o) {
            o = self.region_branch(o)?;
        }
        if self.rw.ssa().op(o).is::<func::Call>() {
            o = self.call(o);
        }
        if self.rw.ssa().op(o).is::<cf::Br>() {
            self.branch(o)?;
        }
        if self.rw.ssa().op(o).is::<scf::YieldOp>() || self.rw.ssa().op(o).is::<scf::ConditionOp>() || self.rw.ssa().op(o).is::<func::Return>() {
            self.terminator(o)?;
        }
        Ok(Some(o))
    }

    fn effects(&self, o: OpId) -> Option<Vec<mlirformat::Access>> {
        self.rw.dialects().effects(self.rw.ctx(), self.rw.ssa(), o)
    }

    fn is_region_branch(&self, o: OpId) -> bool {
        let op = self.rw.ssa().op(o);
        op.is::<scf::For>() || op.is::<scf::While>() || op.is::<scf::If>() || op.is::<scf::ExecuteRegion>() || op.is::<scf::IndexSwitch>()
    }

    fn manual(&self, o: OpId) -> bool {
        self.rw.ssa().op(o).attrs().iter().any(|a| &*a.name == "bufferization.manual_deallocation")
    }

    /// 上游 `verifyOperationPreconditions`
    fn preconditions(&self, o: OpId) -> Result<(), PassError> {
        let ssa = self.rw.ssa();
        let op = ssa.op(o);
        let effects = self.effects(o);
        let may = |k: AccessKind| effects.as_ref().is_none_or(|es| es.iter().any(|e| e.kind == k));
        let regions_with_memref_args = op.regions().iter().any(|&r| ssa.region(r).blocks().first().is_some_and(|&b| ssa.block(b).args().iter().any(|&a| is_memref(ssa.value(a).ty()))));
        let buffer = op.operands().iter().chain(op.results()).any(|&v| is_memref(ssa.value(v).ty())) || regions_with_memref_args;
        if !buffer && !may(AccessKind::Alloc) && !may(AccessKind::Free) {
            return Ok(());
        }
        if op.is::<bufferization::DeallocOp>() {
            return Err(self.fail(o, "No deallocation operations must be present when running this pass!"));
        }
        if effects.is_none() && op.regions().is_empty() && !op.is::<func::Call>() {
            return Err(self.fail(o, "ops with unknown memory side effects are not supported"));
        }
        let n = op.regions().len();
        if ((n == 1 && !op.results().is_empty()) || n > 1) && !self.is_region_branch(o) {
            return Err(self.fail(o, "All operations with attached regions need to implement the RegionBranchOpInterface."));
        }
        if op.successors().len() > 1 && !op.is::<cf::CondBr>() {
            return Err(self.fail(o, "Terminators with more than one successor are not supported!"));
        }
        Ok(())
    }

    /// 分配与释放（上游 `handleInterface(MemoryEffectOpInterface)`）
    fn memory_effects(&mut self, o: OpId) -> Result<(), PassError> {
        let b = self.block_of(o);
        let begin = self.begin(b);
        let effects = self.effects(o).unwrap_or_default();
        for x in self.rw.ssa().op(o).operands().to_vec() {
            if !self.is_memref_value(x) || !effects.iter().any(|e| e.kind == AccessKind::Free && e.addr == Some(x)) {
                continue;
            }
            if !self.manual(o) {
                return Err(self.fail(o, "memory free side-effect on MemRef value not supported!"));
            }
            if let Ownership::Unique(ind) = self.st.get(x, b) {
                let t = self.boolean(true, At::Before(o));
                let inv = self.rw.create(&arith::XOrI { lhs: ind, rhs: t, result: Type::I1, ..Default::default() }, o);
                let inv = self.result(inv, 0);
                self.rw.create(&cf::Assert { arg: inv, msg: String::from("expected that the block does not have ownership"), ..Default::default() }, o);
            }
        }
        for res in self.rw.ssa().op(o).results().to_vec() {
            if !self.is_memref_value(res) {
                continue;
            }
            let Some(e) = effects.iter().find(|e| e.kind == AccessKind::Alloc && e.addr == Some(res)) else { continue };
            if e.resource == AccessResource::AutomaticAllocationScope || self.manual(o) {
                self.reset(&[res], b);
                let f = self.boolean(false, begin);
                self.update(res, Ownership::Unique(f), None);
                continue;
            }
            let t = self.boolean(true, begin);
            self.update(res, Ownership::Unique(t), None);
            self.add_dealloc(res, Some(b));
        }
        Ok(())
    }

    /// 区域分支 op：入口 memref 操作数各添 `false`，memref 结果各添一个所有权结果
    fn region_branch(&mut self, o: OpId) -> Result<OpId, PassError> {
        let b = self.block_of(o);
        let begin = self.begin(b);
        let ssa = self.rw.ssa();
        let entry: Vec<ValueId> = if let Some(x) = ssa.op(o).get::<scf::For>() {
            x.init_args
        } else if let Some(x) = ssa.op(o).get::<scf::While>() {
            x.inits
        } else {
            Vec::new()
        };
        let n_operands = entry.iter().filter(|&&v| is_memref(ssa.value(v).ty())).count();
        let n_results = ssa.op(o).results().iter().filter(|&&v| is_memref(ssa.value(v).ty())).count();
        let f = self.boolean(false, begin);
        let n_old = self.rw.ssa().op(o).results().len();
        let new = self.append(o, &vec![f; n_operands], n_results)?;
        let mut k = n_old;
        for r in self.rw.ssa().op(new).results()[..n_old].to_vec() {
            if !self.is_memref_value(r) {
                continue;
            }
            let ind = self.result(new, k);
            k += 1;
            self.update(r, Ownership::Unique(ind), None);
            self.add_dealloc(r, Some(b));
        }
        Ok(new)
    }

    /// 重建 op：末尾添操作数与 `n` 个 `i1` 结果；旧结果换成新结果（上游 `appendOpResults`）
    fn append(&mut self, o: OpId, operands: &[ValueId], n: usize) -> Result<OpId, PassError> {
        if operands.is_empty() && n == 0 {
            return Ok(o);
        }
        let i1 = || vec![Ty::I1; n];
        let ssa = self.rw.ssa();
        let new = if let Some(mut x) = ssa.op(o).get::<scf::For>() {
            x.init_args.extend_from_slice(operands);
            x.results.extend(i1());
            self.rw.create(&x, o)
        } else if let Some(mut x) = ssa.op(o).get::<scf::While>() {
            x.inits.extend_from_slice(operands);
            x.results.extend(i1());
            self.rw.create(&x, o)
        } else if let (Some(mut x), true) = (ssa.op(o).get::<scf::If>(), operands.is_empty()) {
            x.results.extend(i1());
            self.rw.create(&x, o)
        } else if let (Some(mut x), true) = (ssa.op(o).get::<scf::ExecuteRegion>(), operands.is_empty()) {
            x.result.extend(i1());
            self.rw.create(&x, o)
        } else if let (Some(mut x), true) = (ssa.op(o).get::<scf::IndexSwitch>(), operands.is_empty()) {
            x.results.extend(i1());
            self.rw.create(&x, o)
        } else if let (Some(mut x), true) = (ssa.op(o).get::<func::Call>(), operands.is_empty()) {
            x.results.extend(i1());
            self.rw.create(&x, o)
        } else {
            return Err(self.fail(o, "cannot append ownership operands / results to this operation"));
        };
        let (old_regions, new_regions) = (self.rw.ssa().op(o).regions().to_vec(), self.rw.ssa().op(new).regions().to_vec());
        for (a, b) in old_regions.into_iter().zip(new_regions) {
            self.rw.swap_regions(a, b);
        }
        let old = self.rw.ssa().op(o).results().to_vec();
        let fresh = self.rw.ssa().op(new).results()[..old.len()].to_vec();
        for (&a, &b) in old.iter().zip(&fresh) {
            self.st.mapping.insert(a, b);
        }
        self.rw.replace(o, &fresh);
        Ok(new)
    }

    /// 被调函数
    fn callee(&self, o: OpId) -> Option<OpId> {
        let ssa = self.rw.ssa();
        let x = ssa.op(o).get::<func::Call>()?;
        let name = match &x.callee {
            Attribute::SymbolRef(s) if s.len() == 1 => String::from(&*s[0]),
            _ => return None,
        };
        let module = ssa.op(o).ancestors().find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>())?;
        let r = ssa.op(module).region(0);
        let b = *ssa.region(r).blocks().first()?;
        ssa.block(b).ops().find(|&f| ssa.op(f).get::<func::FuncOp>().is_some_and(|y| y.sym_name == name))
    }

    fn call(&mut self, o: OpId) -> OpId {
        let private = self.callee(o).is_some_and(|f| {
            let ssa = self.rw.ssa();
            let body = ssa.op(f).region(0);
            ssa.op(f).get::<func::FuncOp>().is_some_and(|y| y.sym_visibility.as_deref() == Some("private")) && !ssa.region(body).blocks().is_empty()
        });
        let memrefs: Vec<usize> = (0..self.rw.ssa().op(o).results().len()).filter(|&i| self.is_memref_value(self.result(o, i))).collect();
        if self.private_dynamic && private {
            let n_old = self.rw.ssa().op(o).results().len();
            let Ok(new) = self.append(o, &[], memrefs.len()) else { return o };
            for (k, &i) in memrefs.iter().enumerate() {
                let r = self.result(new, i);
                let ind = self.result(new, n_old + k);
                self.update(r, Ownership::Unique(ind), None);
                self.add_dealloc(r, None);
            }
            return new;
        }
        let t = self.boolean(true, At::Before(o));
        for i in memrefs {
            let r = self.result(o, i);
            self.update(r, Ownership::Unique(t), None);
            self.add_dealloc(r, None);
        }
        o
    }

    /// 本块要释放的 memref（取基址）及其条件
    fn to_dealloc(&mut self, b: BlockId, at: At) -> Result<(Vec<ValueId>, Vec<ValueId>), PassError> {
        let mut memrefs = Vec::new();
        let mut conds = Vec::new();
        for m in self.st.to_dealloc.get(&b).cloned().unwrap_or_default() {
            let Ownership::Unique(ind) = self.st.get(m, b) else {
                let ssa = self.rw.ssa();
                let e = PassError::new(self.name, String::from("MemRef value does not have valid ownership"));
                return Err(match ssa.value(m).defining_op().or_else(|| ssa.block(b).parent_op()) {
                    Some(at_op) => e.at(at_op),
                    None => e,
                });
            };
            let ty = self.rw.ssa().value(m).ty().owned();
            let elem = ty.element_type().owned();
            let space = ty.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
            let scalar = BufferAnalysis::memref_of(&Type::tensor(&[], elem), LayoutMap::Identity, space);
            let mut src = m;
            let mut rank = ty.dims().map_or(0, |d| d.len());
            if ty.dims().is_none() {
                let c = memref::ReinterpretCastOp { source: m, static_offsets: Attribute::dense_i64(&[0]), static_sizes: Attribute::dense_i64(&[]), static_strides: Attribute::dense_i64(&[]), result: self.rw.ssa().interners().legacy_ty(&scalar), ..Default::default() };
                let c = self.rw.create_at(&c, at);
                src = self.result(c, 0);
                rank = 0;
            }
            let md = memref::ExtractStridedMetadataOp { source: src, base_buffer: self.rw.ssa().interners().legacy_ty(&scalar), offset: self.rw.ssa().interners().legacy_ty(&Type::Index), sizes: vec![self.rw.ssa().interners().legacy_ty(&Type::Index); rank], strides: vec![self.rw.ssa().interners().legacy_ty(&Type::Index); rank], ..Default::default() };
            let md = self.rw.create_at(&md, at);
            memrefs.push(self.result(md, 0));
            conds.push(ind);
        }
        Ok((memrefs, conds))
    }

    fn dealloc_op(&mut self, memrefs: Vec<ValueId>, conditions: Vec<ValueId>, retained: Vec<ValueId>, at: At) -> OpId {
        let n = retained.len();
        self.rw.create_at(&bufferization::DeallocOp { memrefs, conditions, retained, updated_conditions: vec![Ty::I1; n], ..Default::default() }, at)
    }

    /// 释放后记下各保留值的新所有权；给出它们
    fn record_retained(&mut self, d: OpId, b: BlockId) -> Vec<(ValueId, ValueId)> {
        let x = self.rw.ssa().op(d).get::<bufferization::DeallocOp>().unwrap_or_default();
        self.reset(&x.retained, b);
        let pairs: Vec<(ValueId, ValueId)> = x.retained.iter().copied().zip(self.rw.ssa().op(d).results().iter().copied()).collect();
        for &(r, c) in &pairs {
            self.update(r, Ownership::Unique(c), Some(b));
        }
        pairs
    }

    /// 无后继的终结符前插释放（上游 `insertDeallocOpForReturnLike`）；给出转发的 memref 的新所有权
    fn dealloc_for_return_like(&mut self, o: OpId, operands: &[ValueId]) -> Result<Option<Vec<ValueId>>, PassError> {
        let b = self.block_of(o);
        let (memrefs, conds) = self.to_dealloc(b, At::Before(o))?;
        let retain = self.st.to_retain(self.rw.ssa(), b, None, operands);
        if memrefs.is_empty() && retain.is_empty() {
            return Ok(None);
        }
        let d = self.dealloc_op(memrefs, conds, retain, At::Before(o));
        let pairs = self.record_retained(d, b);
        let n = operands.iter().filter(|&&v| self.is_memref_value(v)).count();
        Ok(Some(pairs[..n].iter().map(|&(_, c)| c).collect()))
    }

    fn branch(&mut self, o: OpId) -> Result<(), PassError> {
        let Some(x) = self.rw.ssa().op(o).get::<cf::Br>() else { return Ok(()) };
        let b = self.block_of(o);
        let (memrefs, conds) = self.to_dealloc(b, At::Before(o))?;
        let retain = self.st.to_retain(self.rw.ssa(), b, Some(x.dest), &x.dest_operands);
        let d = self.dealloc_op(memrefs, conds, retain, At::Before(o));
        let pairs = self.record_retained(d, b);
        let n = x.dest_operands.iter().filter(|&&v| self.is_memref_value(v)).count();
        let mut ops = x.dest_operands.clone();
        ops.extend(pairs[..n].iter().map(|&(_, c)| c));
        self.rw.update(o, &cf::Br { dest_operands: ops, ..x });
        Ok(())
    }

    fn cond_br(&mut self, o: OpId, x: &cf::CondBr) -> Result<(), PassError> {
        let b = self.block_of(o);
        let at = At::Before(o);
        let (memrefs, conds) = self.to_dealloc(b, at)?;
        let mut maps: Vec<BTreeMap<ValueId, ValueId>> = Vec::new();
        let mut retained: Vec<Vec<ValueId>> = Vec::new();
        let mut new_operands: Vec<Vec<ValueId>> = Vec::new();
        for (then, dest, operands) in [(true, x.true_dest, &x.true_dest_operands), (false, x.false_dest, &x.false_dest_operands)] {
            let retain = self.st.to_retain(self.rw.ssa(), b, Some(dest), operands);
            let mut adapted = Vec::new();
            for &c in &conds {
                let v = if then {
                    let a = self.rw.create_at(&arith::AndI { lhs: c, rhs: x.condition, result: Type::I1, ..Default::default() }, at);
                    self.result(a, 0)
                } else {
                    let t = self.boolean(true, at);
                    let neg = self.rw.create_at(&arith::XOrI { lhs: t, rhs: x.condition, result: Type::I1, ..Default::default() }, at);
                    let neg = self.result(neg, 0);
                    let a = self.rw.create_at(&arith::AndI { lhs: c, rhs: neg, result: Type::I1, ..Default::default() }, at);
                    self.result(a, 0)
                };
                adapted.push(v);
            }
            let d = self.dealloc_op(memrefs.clone(), adapted, retain, at);
            let pairs = self.record_retained(d, b);
            let map: BTreeMap<ValueId, ValueId> = pairs.iter().copied().collect();
            let mut ops = operands.clone();
            for &v in operands {
                if self.is_memref_value(v) {
                    ops.push(map[&v]);
                }
            }
            retained.push(pairs.iter().map(|&(r, _)| r).collect());
            maps.push(map);
            new_operands.push(ops);
        }
        let falses = new_operands.pop().unwrap_or_default();
        let trues = new_operands.pop().unwrap_or_default();
        self.rw.update(o, &cf::CondBr { true_dest_operands: trues, false_dest_operands: falses, ..x.clone() });
        let mut common: Vec<ValueId> = Vec::new();
        for &v in &retained[1] {
            if retained[0].contains(&v) && !common.contains(&v) {
                common.push(v);
            }
        }
        for v in common {
            self.reset(&[v], b);
            let s = self.rw.create_at(&arith::Select { condition: x.condition, true_value: maps[0][&v], false_value: maps[1][&v], result: Type::I1, ..Default::default() }, at);
            let s = self.result(s, 0);
            self.update(v, Ownership::Unique(s), Some(b));
        }
        Ok(())
    }

    /// 函数没有动态所有权（公开、外部，或没开动态所有权）
    fn without_dynamic_ownership(&self, op: Option<OpId>) -> bool {
        let Some(op) = op else { return false };
        let ssa = self.rw.ssa();
        let Some(f) = ssa.op(op).get::<func::FuncOp>() else { return false };
        let external = ssa.region(ssa.op(op).region(0)).blocks().is_empty();
        !self.private_dynamic || f.sym_visibility.as_deref() != Some("private") || external
    }

    fn terminator(&mut self, o: OpId) -> Result<(), PassError> {
        let b = self.block_of(o);
        let fixed = self.without_dynamic_ownership(self.rw.ssa().op(o).parent_op());
        if fixed {
            for (i, v) in self.rw.ssa().op(o).operands().to_vec().into_iter().enumerate() {
                if self.is_memref_value(v) {
                    let n = self.guaranteed(v, b, At::Before(o));
                    self.rw.set_operand(o, i, n);
                }
            }
        }
        // 转回父 op 的操作数
        let ssa = self.rw.ssa();
        let forwarded: Vec<ValueId> = match ssa.op(o).get::<scf::ConditionOp>() {
            Some(c) => c.args,
            None => ssa.op(o).operands().to_vec(),
        };
        let Some(own) = self.dealloc_for_return_like(o, &forwarded)? else { return Ok(()) };
        if fixed || own.is_empty() {
            return Ok(());
        }
        let ssa = self.rw.ssa();
        if let Some(mut y) = ssa.op(o).get::<scf::YieldOp>() {
            y.results.extend(own);
            self.rw.update(o, &y);
        } else if let Some(mut c) = ssa.op(o).get::<scf::ConditionOp>() {
            c.args.extend(own);
            self.rw.update(o, &c);
        } else if let Some(mut r) = ssa.op(o).get::<func::Return>() {
            r.operands.extend(own);
            self.rw.update(o, &r);
        }
        Ok(())
    }

    /// 带唯一所有权的 memref（上游 `materializeUniqueOwnership`）
    fn unique(&mut self, m: ValueId, b: BlockId, at: At) -> (ValueId, ValueId) {
        if self.rw.ssa().value(m).block() == Some(b)
            && let Some(s) = self.rw.ssa().value(m).defining::<arith::Select>()
        {
            if let (Ownership::Unique(t), Ownership::Unique(f)) = (self.st.get(s.true_value, b), self.st.get(s.false_value, b)) {
                let o = self.rw.create_at(&arith::Select { condition: s.condition, true_value: t, false_value: f, result: Type::I1, ..Default::default() }, at);
                return (m, self.result(o, 0));
            }
        }
        self.with_unique(m, b, at)
    }

    /// 上游 `getMemrefWithUniqueOwnership`：所有权不唯一时克隆一份
    fn with_unique(&mut self, m: ValueId, b: BlockId, at: At) -> (ValueId, ValueId) {
        if let Ownership::Unique(ind) = self.st.get(m, b) {
            return (m, ind);
        }
        let ty = self.rw.ssa().value(m).ty().owned();
        let output_ty = self.rw.ssa().interners().legacy_ty(&ty);
        let c = self.rw.create_at(&bufferization::CloneOp { input: m, output: output_ty, ..Default::default() }, at);
        let c = self.result(c, 0);
        let t = self.boolean(true, at);
        self.update(c, Ownership::Unique(t), None);
        self.add_dealloc(c, None);
        (c, t)
    }

    /// 保证有所有权（上游 `materializeMemrefWithGuaranteedOwnership`）：条件不是 `true` 时 `scf.if` 里按需克隆
    fn guaranteed(&mut self, m: ValueId, b: BlockId, at: At) -> ValueId {
        let (n, cond) = self.unique(m, b, at);
        if self.rw.ssa().const_int(cond).is_some_and(ApInt::is_one) {
            return n;
        }
        let ty = self.rw.ssa().value(n).ty().owned();
        let results_ty: Vec<Ty> = vec![self.rw.ssa().interners().legacy_ty(&ty)];
        let i = self.rw.create_at(&scf::If { condition: cond, results: results_ty, ..Default::default() }, at);
        let then_r = self.rw.ssa().op(i).region(0);
        let then_b = self.rw.add_block(then_r);
        self.rw.create_at(&scf::YieldOp { results: vec![n], ..Default::default() }, At::End(then_b));
        let else_r = self.rw.ssa().op(i).region(1);
        let else_b = self.rw.add_block(else_r);
        let output_ty = self.rw.ssa().interners().legacy_ty(&ty);
        let c = self.rw.create_at(&bufferization::CloneOp { input: n, output: output_ty, ..Default::default() }, At::End(else_b));
        let c = self.result(c, 0);
        self.rw.create_at(&scf::YieldOp { results: vec![c], ..Default::default() }, At::End(else_b));
        let r = self.result(i, 0);
        let t = self.boolean(true, at);
        self.update(r, Ownership::Unique(t), None);
        self.add_dealloc(r, None);
        r
    }
}

/// 块间回边（上游 `Backedges`）
struct Backedges<'s, 'a> {
    ssa: &'s SsaCfg<'a>,
    visited: BTreeSet<BlockId>,
    edges: BTreeSet<(BlockId, BlockId)>,
}

impl<'s, 'a> Backedges<'s, 'a> {
    fn count(ssa: &'s SsaCfg<'a>, op: OpId) -> usize {
        let mut b = Self { ssa, visited: BTreeSet::new(), edges: BTreeSet::new() };
        b.op(op);
        b.edges.len()
    }

    fn op(&mut self, o: OpId) {
        let cur = self.ssa.op(o).parent_block().unwrap_or_else(|| self.ssa.top());
        for &s in self.ssa.op(o).successors() {
            self.block(s, cur);
        }
        for &r in self.ssa.op(o).regions() {
            if let Some(&e) = self.ssa.region(r).blocks().first() {
                self.block(e, cur);
            }
        }
    }

    fn block(&mut self, b: BlockId, pred: BlockId) {
        if !self.visited.insert(b) {
            self.edges.insert((pred, b));
            return;
        }
        for o in self.ssa.block(b).ops().collect::<Vec<_>>() {
            self.op(o);
        }
        self.visited.remove(&b);
    }
}

/// 后序走各块：每个 region 里按支配序（从入口深度优先），块里的 op 的 region 先于块本身
fn post_order_blocks(ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<BlockId>) {
    for &r in ssa.op(op).regions() {
        let Some(&entry) = ssa.region(r).blocks().first() else { continue };
        let mut seen = BTreeSet::new();
        let mut order = Vec::new();
        let mut stack = vec![entry];
        while let Some(b) = stack.pop() {
            if !seen.insert(b) {
                continue;
            }
            order.push(b);
            let succs: Vec<BlockId> = ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default();
            for &s in succs.iter().rev() {
                if !seen.contains(&s) {
                    stack.push(s);
                }
            }
        }
        for b in order {
            for o in ssa.block(b).ops() {
                post_order_blocks(ssa, o, out);
            }
            out.push(b);
        }
    }
}
