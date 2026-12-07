//! `Inline`：把函数调用就地展开（MLIR 的 `-inline`，`Inliner.cpp` / `InliningUtils.cpp`）。
//!
//! - 调用图：节点是有函数体的 `func.func`，边是其中（不进入嵌套的函数）的 `func.call`。按强连通分量自底向上处理
//!   （先处理被调者）。每个分量反复做"整理 → 内联"，直到没有可内联的调用或做满 `max-iterations` 轮；整理就是对
//!   分量里的每个函数跑缺省管线（`default-pipeline`，缺省 `canonicalize`，可以为空）。
//! - 不内联：调用是终结符；被调者调用它自己或调用者（递归）；被调者是调用的祖先；被调者有多个块而调用者所在的
//!   region 只允许一个块；超出 `inlining-threshold`（被调者 op 数 / 调用者 op 数的百分比，缺省不限）；
//!   `no_inline`；参数类型对不上；被调者里有不能内联的 op（见 [`InlineTable`]）。
//! - 内联历史：内联后新出现的调用记下"来自哪个被调者"，同一条链上不再内联同一个被调者，免得无限展开。
//! - 可丢弃的函数（`private`，且不被符号表层的其它 op 引用）引用数降到 0 就删掉（最后统一删）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, IdMap, IdSet, OpId, RegionId, Traits, Type, ValueId};
use mlirformat::dialects::{cf, func};
use mlirformat::{At, Exec, Mapping, SsaCfg};

use super::symbol_dce::{attr_refs, symbol_name, visibility};
use crate::{Canonicalize, Pass, PassCx, PassError};

/// 方言里的 op 能内联到哪里（MLIR 各方言 `DialectInlinerInterface::isLegalToInline(Operation*, Region*)`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpRule {
    /// 哪里都可以
    Anywhere,
    /// 目标 region 的父 op 是 `AffineScope`，或是 `affine.for` / `affine.parallel` / `affine.if`（affine 方言）
    AffineScope,
}

/// 内联的合法性：按方言登记
#[derive(Default)]
pub struct InlineTable {
    /// 方言 → 其 op 能内联到哪里；没登记的方言的 op 不能内联
    ops: IdMap<String, OpRule>,
    /// 父 op 属于这些方言的 region 可以接收内联进来的函数体（MLIR 的 `isLegalToInline(Region*, Region*)`）
    regions: IdSet<String>,
}

impl InlineTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 上游方言（同 mlir-opt 注册的各方言 inliner interface）
    pub fn upstream() -> Self {
        let mut t = Self::new();
        for d in ["arith", "bufferization", "cf", "complex", "func", "gpu", "index", "linalg", "math", "memref", "scf", "tensor", "ub", "vector"] {
            t.allow_ops(d, OpRule::Anywhere);
        }
        t.allow_ops("affine", OpRule::AffineScope);
        for d in ["func", "scf", "linalg", "memref", "tensor"] {
            t.accept_regions(d);
        }
        t
    }

    /// 方言 `dialect` 的 op 按 `rule` 可以内联
    pub fn allow_ops(&mut self, dialect: &str, rule: OpRule) -> &mut Self {
        self.ops.insert(String::from(dialect), rule);
        self
    }

    /// 父 op 属于方言 `dialect` 的 region 可以接收内联的函数体
    pub fn accept_regions(&mut self, dialect: &str) -> &mut Self {
        self.regions.insert(String::from(dialect));
        self
    }

    /// `op`（连同内部的 op）能内联进 `dest`
    fn op_legal(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, dest: RegionId) -> bool {
        let legal = match self.ops.get(dialect_of(ssa, op)) {
            None => false,
            Some(OpRule::Anywhere) => true,
            Some(OpRule::AffineScope) => ssa.region_parent(dest).is_some_and(|p| {
                ctx.has_trait(ssa.op(p), Traits::AFFINE_SCOPE) || matches!(&**ssa.op(p).name(), "affine.for" | "affine.parallel" | "affine.if")
            }),
        };
        legal && ssa.regions(op).iter().all(|&r| ssa.blocks(r).iter().all(|&b| ssa.block_ops(b).all(|o| self.op_legal(ctx, ssa, o, dest))))
    }

    /// `dest` 能接收内联的函数体
    fn region_legal(&self, ssa: &SsaCfg<'_>, dest: RegionId) -> bool {
        ssa.region_parent(dest).is_some_and(|p| self.regions.contains(dialect_of(ssa, p)))
    }
}

/// op 名里的方言部分
fn dialect_of<'s>(ssa: &'s SsaCfg<'_>, op: OpId) -> &'s str {
    let name: &str = ssa.op(op).name();
    name.split_once('.').map_or(name, |(d, _)| d)
}

/// 函数内联
pub struct Inline {
    /// 整理时跑 canonicalize（`default-pipeline=canonicalize`，缺省）；为假时不整理（`default-pipeline=`）
    canonicalize: bool,
    max_iterations: u32,
    /// 被调者 / 调用者 op 数的百分比上限；`None` 为不限
    threshold: Option<u32>,
    table: InlineTable,
}

impl Default for Inline {
    fn default() -> Self {
        Self { canonicalize: true, max_iterations: 4, threshold: None, table: InlineTable::upstream() }
    }
}

impl Inline {
    pub fn new() -> Self {
        Self::default()
    }

    /// 整理时是否跑 canonicalize
    pub fn canonicalize(mut self, on: bool) -> Self {
        self.canonicalize = on;
        self
    }

    /// 每个分量最多几轮"整理 → 内联"
    pub fn max_iterations(mut self, n: u32) -> Self {
        self.max_iterations = n;
        self
    }

    /// 被调者 / 调用者 op 数的百分比上限
    pub fn threshold(mut self, percent: Option<u32>) -> Self {
        self.threshold = percent;
        self
    }

    /// 合法性表：外部扩展在这里登记自己的方言
    pub fn table_mut(&mut self) -> &mut InlineTable {
        &mut self.table
    }
}

impl Pass for Inline {
    fn name(&self) -> &str {
        "inline"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op), Traits::SYMBOL_TABLE) {
            return Err(PassError::new(self.name(), alloc::format!("{} 不是符号表，不能跑 inline", ssa.op(op).name())));
        }
        let mut st = State { root: op, discardable: IdSet::default(), dead: IdSet::default() };
        st.find_discardable(ctx, ssa);
        let nodes: Vec<OpId> = ssa.preorder(op).filter(|&o| is_node(ssa, o)).collect();
        for scc in sccs(ctx, ssa, &nodes) {
            for _ in 0..self.max_iterations.max(1) {
                self.optimize(cx, ssa, &scc, &st, exec)?;
                if !self.inline_scc(cx, ssa, &scc, &mut st) {
                    break;
                }
            }
        }
        // 最后删掉死了的函数
        for f in st.dead {
            if ssa.contains(f) {
                ssa.erase(f);
            }
        }
        Ok(())
    }
}

/// 调用图的节点：有函数体的 `func.func`
fn is_node(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    ssa.get::<func::FuncOp>(o).is_some_and(|f| !ssa.blocks(f.body).is_empty())
}

/// 跑一次的状态
struct State {
    root: OpId,
    /// 可丢弃的函数
    discardable: IdSet<OpId>,
    /// 已死、最后删掉的函数
    dead: IdSet<OpId>,
}

impl State {
    /// 可丢弃：符号表里 `private` 的函数，且不被符号表层的其它（不是函数的）op 引用（MLIR `CGUseList` 的 alwaysLive）
    fn find_discardable(&mut self, ctx: &Context, ssa: &SsaCfg<'_>) {
        let tables: Vec<OpId> = ssa.preorder(self.root).filter(|&o| ctx.has_trait(ssa.op(o), Traits::SYMBOL_TABLE)).collect();
        let mut live: IdSet<String> = IdSet::default();
        for t in tables {
            for &r in ssa.regions(t).iter().take(1) {
                for &b in ssa.blocks(r) {
                    for o in ssa.block_ops(b) {
                        if is_node(ssa, o) {
                            if visibility(ssa.op(o)) == "private" {
                                self.discardable.insert(o);
                            }
                        } else if ssa.get::<func::FuncOp>(o).is_none() {
                            for path in refs_in(ssa, o) {
                                if let [name] = path.as_slice() {
                                    live.insert(name.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
        self.discardable.retain(|&f| symbol_name(ssa.op(f)).is_none_or(|n| !live.contains(n)));
    }

    /// 可丢弃的 `f` 还有几处引用（不算已死的函数里的）；不可丢弃时 `None`
    fn uses(&self, ssa: &SsaCfg<'_>, f: OpId) -> Option<usize> {
        if !self.discardable.contains(&f) {
            return None;
        }
        let name = symbol_name(ssa.op(f))?;
        let mut n = 0;
        for o in ssa.preorder(self.root) {
            if self.dead.contains(&o) || ssa.ancestors(o).any(|a| self.dead.contains(&a)) {
                continue;
            }
            n += own_refs(ssa, o).iter().filter(|p| matches!(p.as_slice(), [x] if x == name)).count();
        }
        Some(n)
    }
}

/// `o` 自己（不含内部 op）的属性里的符号引用
fn own_refs(ssa: &SsaCfg<'_>, o: OpId) -> Vec<Vec<String>> {
    let op = ssa.op(o);
    let mut out = Vec::new();
    if let Some(p) = op.props() {
        attr_refs(p, &mut out);
    }
    for a in op.attrs() {
        if let Some(v) = &a.value {
            attr_refs(v, &mut out);
        }
    }
    out
}

/// `o` 及其内部的 op 的属性里的符号引用
fn refs_in(ssa: &SsaCfg<'_>, o: OpId) -> Vec<Vec<String>> {
    ssa.preorder(o).flat_map(|x| own_refs(ssa, x)).collect()
}

/// 调用的被调者名（只认扁平的 `@f`）
fn callee_name<'s>(call: &'s func::Call) -> Option<&'s str> {
    match &call.callee {
        Attribute::SymbolRef(path) if path.len() == 1 => Some(&path[0]),
        _ => None,
    }
}

/// 在离 `at` 最近的符号表里找函数 `name`
fn resolve(ctx: &Context, ssa: &SsaCfg<'_>, at: OpId, name: &str) -> Option<OpId> {
    let table = ssa.ancestors(at).find(|&a| ctx.has_trait(ssa.op(a), Traits::SYMBOL_TABLE))?;
    let r = *ssa.regions(table).first()?;
    ssa.blocks(r).iter().find_map(|&b| ssa.block_ops(b).find(|&o| symbol_name(ssa.op(o)) == Some(name)))
}

/// `node` 函数体里（不进入嵌套的函数）的调用：（调用，被调的节点）
fn calls_in(ctx: &Context, ssa: &SsaCfg<'_>, node: OpId) -> Vec<(OpId, OpId)> {
    let mut out = Vec::new();
    let mut work: Vec<OpId> = Vec::new();
    for &r in ssa.regions(node) {
        for &b in ssa.blocks(r) {
            work.extend(ssa.block_ops(b));
        }
    }
    // 按程序顺序：栈里倒着放
    work.reverse();
    while let Some(o) = work.pop() {
        if let Some(c) = ssa.get::<func::Call>(o) {
            if let Some(t) = callee_name(&c).and_then(|n| resolve(ctx, ssa, o, n)) {
                if is_node(ssa, t) {
                    out.push((o, t));
                }
            }
            continue;
        }
        if ssa.get::<func::FuncOp>(o).is_some() {
            continue;
        }
        let mut inner = Vec::new();
        for &r in ssa.regions(o) {
            for &b in ssa.blocks(r) {
                inner.extend(ssa.block_ops(b));
            }
        }
        work.extend(inner.into_iter().rev());
    }
    out
}

/// 强连通分量，按被调者在前的顺序（Tarjan；节点按出现顺序出发）
fn sccs(ctx: &Context, ssa: &SsaCfg<'_>, nodes: &[OpId]) -> Vec<Vec<OpId>> {
    let edges: IdMap<OpId, Vec<OpId>> = nodes.iter().map(|&n| (n, calls_in(ctx, ssa, n).into_iter().map(|(_, t)| t).collect())).collect();
    let mut index: IdMap<OpId, (usize, usize)> = IdMap::default();
    let mut on_stack: IdSet<OpId> = IdSet::default();
    let mut stack: Vec<OpId> = Vec::new();
    let mut out = Vec::new();
    let mut next = 0;
    // 迭代式 Tarjan：（节点，下一条边）
    for &start in nodes {
        if index.contains_key(&start) {
            continue;
        }
        let mut frames: Vec<(OpId, usize)> = vec![(start, 0)];
        index.insert(start, (next, next));
        next += 1;
        stack.push(start);
        on_stack.insert(start);
        while let Some(&(v, e)) = frames.last() {
            let succ = edges.get(&v).map_or(&[][..], Vec::as_slice);
            if e < succ.len() {
                let w = succ[e];
                if let Some(top) = frames.last_mut() {
                    top.1 += 1;
                }
                if !index.contains_key(&w) {
                    index.insert(w, (next, next));
                    next += 1;
                    stack.push(w);
                    on_stack.insert(w);
                    frames.push((w, 0));
                } else if on_stack.contains(&w) {
                    let wi = index[&w].0;
                    let l = &mut index.get_mut(&v).expect("visited").1;
                    *l = (*l).min(wi);
                }
                continue;
            }
            frames.pop();
            let (vi, vl) = index[&v];
            if let Some(&(p, _)) = frames.last() {
                let l = &mut index.get_mut(&p).expect("visited").1;
                *l = (*l).min(vl);
            }
            if vi == vl {
                let mut scc = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack.remove(&w);
                    scc.push(w);
                    if w == v {
                        break;
                    }
                }
                scc.reverse();
                out.push(scc);
            }
        }
    }
    out
}

/// `op` 内部 op 的个数（不含它自己）
fn count_ops(ssa: &SsaCfg<'_>, op: OpId) -> usize {
    ssa.preorder(op).count() - 1
}

impl Inline {
    /// 整理分量里的函数（MLIR `optimizeSCC`）：跳过已死的、含嵌套函数的
    fn optimize<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, scc: &[OpId], st: &State, exec: &dyn Exec) -> Result<(), PassError> {
        if !self.canonicalize {
            return Ok(());
        }
        let canon = Canonicalize::new();
        for &f in scc {
            if st.dead.contains(&f) || !ssa.contains(f) || ssa.preorder(f).skip(1).any(|o| is_node(ssa, o)) {
                continue;
            }
            canon.run(cx, ssa, f, exec)?;
        }
        Ok(())
    }

    /// 内联分量里的调用（MLIR `inlineCallsInSCC`）；内联了任何调用时返回真
    fn inline_scc<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, scc: &[OpId], st: &mut State) -> bool {
        let ctx = cx.ctx();
        // （调用，所在节点，被调节点，内联历史）；历史：`history` 中的下标链
        let mut calls: Vec<(OpId, OpId, OpId, Option<usize>)> = Vec::new();
        for &f in scc {
            if st.dead.contains(&f) || !ssa.contains(f) {
                continue;
            }
            if st.uses(ssa, f) == Some(0) {
                st.dead.insert(f);
                continue;
            }
            calls.extend(calls_in(ctx, ssa, f).into_iter().map(|(c, t)| (c, f, t, None)));
        }
        let mut history: Vec<(OpId, Option<usize>)> = Vec::new();
        let mut any = false;
        let mut i = 0;
        while i < calls.len() {
            let (call, source, target, hist) = calls[i];
            i += 1;
            if st.dead.contains(&source) || !ssa.contains(call) {
                continue;
            }
            let mut h = hist;
            let mut seen = false;
            while let Some(k) = h {
                if history[k].0 == target {
                    seen = true;
                    break;
                }
                h = history[k].1;
            }
            if seen || !self.should_inline(ctx, ssa, call, source, target) {
                continue;
            }
            let last_use = st.uses(ssa, target) == Some(1);
            let Some(new_ops) = self.inline_call(cx, ssa, call, target) else { continue };
            any = true;
            history.push((target, hist));
            let id = history.len() - 1;
            // 内联进来的 op 里的调用接着处理（记下来自 target）
            for o in new_ops {
                if let Some(c) = ssa.get::<func::Call>(o) {
                    if let Some(t) = callee_name(&c).and_then(|n| resolve(ctx, ssa, o, n)) {
                        if is_node(ssa, t) {
                            calls.push((o, source, t, Some(id)));
                        }
                    }
                }
            }
            if last_use {
                st.dead.insert(target);
            }
        }
        any
    }

    /// MLIR `Inliner::Impl::shouldInline`
    fn should_inline(&self, ctx: &Context, ssa: &SsaCfg<'_>, call: OpId, source: OpId, target: OpId) -> bool {
        if ctx.has_trait(ssa.op(call), Traits::IS_TERMINATOR) {
            return false;
        }
        // 被调者调用自己或调用者：递归
        if calls_in(ctx, ssa, target).iter().any(|&(_, t)| t == target || t == source) {
            return false;
        }
        // 被调者是调用的祖先
        if ssa.ancestors(call).any(|a| a == target) {
            return false;
        }
        let Some(body) = ssa.get::<func::FuncOp>(target).map(|f| f.body) else { return false };
        if ssa.blocks(body).len() > 1 {
            let Some(parent) = ssa.parent_op(call) else { return false };
            let same = ssa.op(parent).name() == ssa.op(target).name();
            if !same && ctx.has_trait(ssa.op(parent), Traits::SINGLE_BLOCK) {
                return false;
            }
        }
        if let Some(limit) = self.threshold {
            if limit == 0 {
                return false;
            }
            let caller = count_ops(ssa, source);
            if caller > 0 && count_ops(ssa, target) * 100 / caller > limit as usize {
                return false;
            }
        }
        true
    }

    /// 把 `call` 换成 `target` 的函数体（MLIR `inlineCall` / `inlineRegionImpl`）；返回内联进来的 op（含内部的）。
    /// 不合法时不动 IR、返回 `None`
    fn inline_call<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, call: OpId, target: OpId) -> Option<Vec<OpId>> {
        let ctx = cx.ctx();
        let c = ssa.get::<func::Call>(call)?;
        let f = ssa.get::<func::FuncOp>(target)?;
        if c.no_inline || f.no_inline {
            return None;
        }
        let entry = *ssa.blocks(f.body).first()?;
        let args = ssa.args(entry).to_vec();
        let operands = ssa.operands(call).to_vec();
        if args.len() != operands.len() || args.iter().zip(&operands).any(|(a, o)| ssa.value_type(*a) != ssa.value_type(*o)) {
            return None;
        }
        let results = ssa.results(call).to_vec();
        let dest = ssa.block_parent(ssa.parent_block(call)?)?;
        if !self.table.region_legal(ssa, dest) {
            return None;
        }
        if !ssa.blocks(f.body).iter().all(|&b| ssa.block_ops(b).all(|o| self.table.op_legal(ctx, ssa, o, dest))) {
            return None;
        }
        // 各个返回（以 `func.return` 结尾的块）的值要和调用的结果类型一致
        for &b in ssa.blocks(f.body) {
            let Some(ret) = ssa.last_op(b).and_then(|t| ssa.get::<func::Return>(t)) else { continue };
            if ret.operands.len() != results.len() || ret.operands.iter().zip(&results).any(|(v, r)| ssa.value_type(*v) != ssa.value_type(*r)) {
                return None;
            }
        }

        // 复制整个函数，把它的块挪到调用处：调用所在块从调用处切开，函数体的块放在两半之间
        let mut map = Mapping::new();
        let copy = ssa.clone_op(target, &mut map);
        let body = ssa.regions(copy)[0];
        let blocks = ssa.blocks(body).to_vec();
        let head = ssa.parent_block(call)?;
        let post = ssa.split_block(call);
        let at = ssa.blocks(dest).iter().position(|&b| b == post)?;
        for (k, &b) in blocks.iter().enumerate() {
            ssa.move_block(b, dest, at + k);
        }
        let new_entry = blocks[0];
        for (a, o) in ssa.args(new_entry).to_vec().into_iter().zip(operands) {
            ssa.replace_all_uses(a, o);
        }
        let new_ops: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block_ops(b).collect::<Vec<_>>()).flat_map(|o| ssa.preorder(o).collect::<Vec<_>>()).collect();
        if blocks.len() == 1 {
            // 一个块：返回值直接替换调用的结果，块接回调用前后两半
            let term = ssa.last_op(new_entry)?;
            let vals = ssa.operands(term).to_vec();
            for (r, v) in results.iter().zip(vals) {
                ssa.replace_all_uses(*r, v);
            }
            ssa.erase(term);
            ssa.erase(call);
            ssa.splice(new_entry, At::End(head));
            ssa.splice(post, At::End(head));
            ssa.erase_blocks(&[new_entry, post]);
        } else {
            // 多个块：后一半带上结果作参数，各个返回改成跳到后一半
            let tys: Vec<Type<'a>> = results.iter().map(|r| ssa.value_type(*r).clone()).collect();
            for (k, (r, ty)) in results.iter().zip(tys).enumerate() {
                let loc = ssa.value_loc(*r).cloned();
                let a = ssa.insert_arg(post, k, ty, loc);
                ssa.replace_all_uses(*r, a);
            }
            for &b in &blocks {
                let Some(term) = ssa.last_op(b).filter(|&t| ssa.get::<func::Return>(t).is_some()) else { continue };
                let vals: Vec<ValueId> = ssa.operands(term).to_vec();
                let br = cf::Br { dest: post, dest_operands: vals, ..Default::default() };
                let name = alloc::format!("{}.{}", <cf::Br as mlircontext::Op<'a>>::DIALECT, <cf::Br as mlircontext::Op<'a>>::NAME);
                let mut state = mlircontext::Op::state(&br);
                state.kind = cx.dialects().kind_of(&name);
                let made = ssa.create(name, state);
                ssa.insert(made, At::Before(term));
                ssa.erase(term);
            }
            ssa.erase(call);
            ssa.splice(new_entry, At::End(head));
            ssa.erase_blocks(&[new_entry]);
        }
        // 复制出来的空函数壳
        ssa.erase(copy);
        Some(new_ops.into_iter().filter(|&o| ssa.contains(o)).collect())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};
    use moremath::ThreadSingle;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Arith));
        ds.add(dialect!(Cf));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &ThreadSingle).unwrap();
        PassManager::new().add(Inline::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
        ds.print(&ctx, &ssa, false, &ThreadSingle)
    }

    /// 多个块的被调者：调用处切开，各个返回改成跳到后一半（与 `mlir-opt --inline` 一致，canonicalize 后成 select）
    #[test]
    fn multi_block() {
        let src = r#"module {
  func.func @pick(%c: i1, %a: i32, %b: i32) -> i32 {
    cf.cond_br %c, ^bb1, ^bb2
  ^bb1:
    return %a : i32
  ^bb2:
    return %b : i32
  }
  func.func @caller(%c: i1, %x: i32) -> i32 {
    %c2 = arith.constant 2 : i32
    %r = call @pick(%c, %x, %c2) : (i1, i32, i32) -> i32
    %d = arith.muli %r, %x : i32
    return %d : i32
  }
}
"#;
        let want = r#"module {
  func.func @pick(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    return %arg1 : i32
  ^bb2:  // pred: ^bb0
    return %arg2 : i32
  }
  func.func @caller(%arg0: i1, %arg1: i32) -> i32 {
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.select %arg0, %arg1, %c2_i32 : i32
    %1 = arith.muli %0, %arg1 : i32
    return %1 : i32
  }
}
"#;
        assert_eq!(run(src), want);
    }

    /// 一个块、多个结果：返回值直接替换调用结果；内联后没人引用的 private 函数删掉（与 `mlir-opt --inline` 一致）
    #[test]
    fn single_block_and_dead_callee() {
        let src = r#"module {
  func.func private @add(%a: i32, %b: i32) -> (i32, i32) {
    %0 = arith.addi %a, %b : i32
    %1 = arith.muli %a, %b : i32
    return %0, %1 : i32, i32
  }
  func.func @caller(%x: i32) -> i32 {
    %c1 = arith.constant 1 : i32
    %s, %p = call @add(%x, %c1) : (i32, i32) -> (i32, i32)
    %r = arith.subi %s, %p : i32
    return %r : i32
  }
}
"#;
        let want = r#"module {
  func.func @caller(%arg0: i32) -> i32 {
    %c1_i32 = arith.constant 1 : i32
    return %c1_i32 : i32
  }
}
"#;
        assert_eq!(run(src), want);
    }

    /// 递归的被调者、`no_inline`（函数上或调用上）都不内联（与 `mlir-opt --inline` 一致）
    #[test]
    fn recursive_and_no_inline() {
        let src = r#"module {
  func.func private @rec(%a: i32) -> i32 {
    %0 = call @rec(%a) : (i32) -> i32
    return %0 : i32
  }
  func.func private @keep(%a: i32) -> i32 attributes {no_inline} {
    return %a : i32
  }
  func.func @caller(%x: i32) -> i32 {
    %0 = call @rec(%x) : (i32) -> i32
    %1 = call @keep(%0) : (i32) -> i32
    %2 = call @keep(%1) {no_inline} : (i32) -> i32
    return %2 : i32
  }
}
"#;
        let want = r#"module {
  func.func private @rec(%arg0: i32) -> i32 {
    %0 = call @rec(%arg0) : (i32) -> i32
    return %0 : i32
  }
  func.func private @keep(%arg0: i32) -> i32 attributes {no_inline} {
    return %arg0 : i32
  }
  func.func @caller(%arg0: i32) -> i32 {
    %0 = call @rec(%arg0) : (i32) -> i32
    %1 = call @keep(%0) : (i32) -> i32
    %2 = call @keep(%1) {no_inline} : (i32) -> i32
    return %2 : i32
  }
}
"#;
        assert_eq!(run(src), want);
    }

    /// 没有外层 module（mlir-opt 的隐式 module）：入口临时套一个 module 跑，跑完拆掉，输出仍没有外层 module
    #[test]
    fn implicit_module() {
        let src = r#"func.func private @one() -> i32 {
  %c = arith.constant 1 : i32
  return %c : i32
}
func.func @caller() -> i32 {
  %0 = call @one() : () -> i32
  return %0 : i32
}
"#;
        let want = r#"func.func @caller() -> i32 {
  %c1_i32 = arith.constant 1 : i32
  return %c1_i32 : i32
}
"#;
        assert_eq!(run(src), want);
    }
}
