//! 调用图 [`CallGraph`]：`func.func` / `llvm.func` 之间的直接调用，与按被调者在前排好的强连通分量。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, Context, IdMap, IdSet, OpId, RegionId};
use mlirformat::dialects::{func, llvm};
use mlircontext::StaticSingleAssignment;
use mlirformat::{SymbolOp, SymbolTables, Table};

/// 可调用 op（`func.func` / `llvm.func`）的函数体
/// （只按名字认 op、取它唯一的 region，不 `get` 出整个结构体：`llvm.func` 属性多，原来每次都克隆一遍——统筹采样 regex_lite
/// release 的 inline 里 callable_body 累计 7.7%、LLVMFuncOp::from_op 10.5%）
pub(crate) fn callable_body(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<RegionId> {
    let op = ssa.op(o);
    if op.is::<func::FuncOp>() || op.is::<llvm::LLVMFuncOp>() {
        return op.regions().first().copied();
    }
    None
}

/// 调用图的节点：有函数体的 `func.func` / `llvm.func`
pub(crate) fn is_node(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    callable_body(ssa, o).is_some_and(|b| !ssa.region(b).blocks().is_empty())
}

pub(crate) fn callee_name(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<String> {
    let ctx = ssa.ctx();
    let op = ssa.op(o);
    if !(op.is::<func::Call>() || op.is::<llvm::CallOp>()) {
        return None;
    }
    let d = op.data();
    match ctx.attr_data(d.prop_or_attr(ssa.ctx(), "callee")?) {
        AttrData::SymbolRef(path) if path.len() == 1 => Some(String::from(ctx.sym_str(path[0]))),
        _ => None,
    }
}

/// 调用图：按需查，各函数调到谁有缓存
pub(crate) struct CallGraph {
    /// 带符号的 op
    pub(crate) symbols: Table<dyn SymbolOp>,
    /// 按符号表 op 缓存的"名字 → 符号"（用着的时候不增删符号）
    tables: SymbolTables,
    /// 函数体里调到的节点（[`Self::calls_in`] 的被调者）缓存；函数体变了调 [`Self::changed`] 作废
    callees: IdMap<OpId, Vec<OpId>>,
}

impl CallGraph {
    pub(crate) fn new() -> Self {
        Self { symbols: Table::symbols(), tables: SymbolTables::new(), callees: IdMap::default() }
    }

    /// 函数 `f` 的体变了
    pub(crate) fn changed(&mut self, f: OpId) {
        self.callees.remove(&f);
    }

    /// 在离 `at` 最近的符号表里找函数 `name`（按符号表缓存）
    pub(crate) fn resolve(&mut self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, at: OpId, name: &str) -> Option<OpId> {
        self.tables.lookup_near(ctx, &self.symbols, ssa, at, name)
    }

    /// 函数 `f` 体里调到的节点（按函数缓存）
    pub(crate) fn callees_of(&mut self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, f: OpId) -> &[OpId] {
        if !self.callees.contains_key(&f) {
            let v = self.calls_in(ctx, ssa, f).into_iter().map(|(_, t)| t).collect();
            self.callees.insert(f, v);
        }
        &self.callees[&f]
    }

    /// `node` 函数体里（不进入嵌套的函数）的调用：（调用，被调的节点）
    pub(crate) fn calls_in(&mut self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, node: OpId) -> Vec<(OpId, OpId)> {
        let mut out = Vec::new();
        let mut work: Vec<OpId> = Vec::new();
        for &r in ssa.op(node).regions() {
            for &b in ssa.region(r).blocks() {
                work.extend(ssa.block(b).ops());
            }
        }
        // 按程序顺序：栈里倒着放
        work.reverse();
        while let Some(o) = work.pop() {
            if let Some(n) = callee_name(ssa, o) {
                if let Some(t) = self.resolve(ctx, ssa, o, &n) {
                    if is_node(ssa, t) {
                        out.push((o, t));
                    }
                }
                continue;
            }
            if callable_body(ssa, o).is_some() {
                continue;
            }
            let mut inner = Vec::new();
            for &r in ssa.op(o).regions() {
                for &b in ssa.region(r).blocks() {
                    inner.extend(ssa.block(b).ops());
                }
            }
            work.extend(inner.into_iter().rev());
        }
        out
    }

    /// 强连通分量，按被调者在前的顺序（Tarjan；节点按出现顺序出发）
    pub(crate) fn sccs(&mut self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, nodes: &[OpId]) -> Vec<Vec<OpId>> {
        let edges: IdMap<OpId, Vec<OpId>> = nodes.iter().map(|&n| (n, self.calls_in(ctx, ssa, n).into_iter().map(|(_, t)| t).collect())).collect();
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
                    if let std::collections::hash_map::Entry::Vacant(e) = index.entry(w) {
                        e.insert((next, next));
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
}
