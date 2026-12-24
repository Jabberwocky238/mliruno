//! `LiftControlFlowToScf`：函数里的 CFG 提升成 `scf.while` / `scf.if` / `scf.index_switch`（MLIR 的 `-lift-cf-to-scf`，
//! `CFGToSCF.cpp` + `ControlFlowToSCF.cpp`）。
//!
//! 算法照上游（Bahmann 等 2015，"Perfect Reconstructability of Control Flow from Demand Dependence Graphs"）：
//! 1. 每种返回 op 合并成一个出口块；
//! 2. 对每个单入口单出口的区域，先把环（强连通分量）改成单入口、单回边单出口的 do-while 循环，再把第一个条件分支连同
//!    各分支独占的块、汇合处提升成条件 op；新得到的子区域再递归处理。
//!
//! 中间造出的分派都用 `cf.switch`（i32 的分派值是函数入口处的 `arith.constant`），用不到的值是 `ub.poison`。
//! 遍历次序（Tarjan 的强连通分量、支配树的先序）照 LLVM 的实现，前驱照 MLIR 使用链的次序（后加的在前）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use std::collections::HashMap;

use functable::MultiThreadExecutor;
use mlircontext::{ApInt, Attribute, BlockId, Const, IntoStatic, OpId, RegionId, Ty, Type, ValueId};
use mlirformat::dialects::{arith, cf, func, scf, ub};
use mlirformat::{At, SsaCfg};

use crate::passes::conversions::Build;
use crate::behaviors::{CfCase, cf_case_bits, cf_cases, make_cf_switch};
use crate::{BranchTable, Pass, PassCx, PassError};

/// `cf` → `scf`（`func.func` 里各 region，由内向外）
pub struct LiftControlFlowToScf {
    branch: BranchTable,
}

impl Default for LiftControlFlowToScf {
    fn default() -> Self {
        Self { branch: BranchTable::upstream() }
    }
}

impl LiftControlFlowToScf {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LiftControlFlowToScf {
    fn name(&self) -> &str {
        "lift-cf-to-scf"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _: &MultiThreadExecutor) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            if ssa.op(f).regions().first().is_none_or(|&r| ssa.region(r).blocks().is_empty()) {
                continue;
            }
            let results: Vec<Type<'static>> = ssa.op(f).get::<func::FuncOp>().and_then(|f| f.function_type.function().map(|t| t.results.clone())).unwrap_or_default();
            for o in ssa.op(f).postorder() {
                if !ssa.op(o).exists() {
                    continue;
                }
                for r in ssa.op(o).regions().to_vec() {
                    let mut l = Lift { b: Build::new(ssa, cx.dialects()), branch: &self.branch, region: r, results: &results, undef: Vec::new(), switch: Vec::new(), exits: Vec::new() };
                    l.run().map_err(|m| PassError::new(self.name(), m))?;
                }
            }
        }
        Ok(())
    }
}

/// 一条边：`from` 的第 `index` 个后继
#[derive(Clone, Copy, PartialEq, Eq)]
struct Edge {
    from: BlockId,
    index: usize,
}

/// 多入口汇成一个块（上游 `EdgeMultiplexer`）：原入口的参数依次排开，多于一个入口时再加一个分派值参数，最后是额外参数
struct Mux {
    block: BlockId,
    /// 各原入口与它的参数在汇合块参数中的起点
    entries: Vec<(BlockId, usize)>,
    discriminator: Option<ValueId>,
}

/// 处理一个 region 的状态
struct Lift<'s, 'b, 'a> {
    b: Build<'s, 'a>,
    branch: &'b BranchTable,
    region: RegionId,
    /// 所在函数的结果类型（造不可达的出口时 `func.return` 的 poison）
    results: &'b [Type<'static>],
    undef: Vec<(Type<'static>, ValueId)>,
    switch: Vec<Option<ValueId>>,
    /// 各种返回 op（代表）与它的出口块
    exits: Vec<(OpId, BlockId)>,
}

/// 支配树（LLVM 的编号：先序 DFS，后继逆序入栈；子节点按编号）
struct Dom {
    blocks: Vec<BlockId>,
    /// 块 → 在 `blocks` 里的下标（建树时的快照）
    at: HashMap<BlockId, usize>,
    idom: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
}

impl Dom {
    fn index(&self, b: BlockId) -> Option<usize> {
        self.at.get(&b).copied()
    }

    /// `a` 支配 `b`（`b` 不可达时算被支配，同 LLVM）
    fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        if a == b {
            return true;
        }
        let Some(bi) = self.index(b).filter(|&i| self.idom[i].is_some()) else { return true };
        let Some(ai) = self.index(a).filter(|&i| self.idom[i].is_some()) else { return false };
        let mut cur = bi;
        while let Some(p) = self.idom[cur].filter(|&p| p != cur) {
            if p == ai {
                return true;
            }
            cur = p;
        }
        false
    }

    /// `b` 支配的块，支配树先序
    fn subtree(&self, b: BlockId) -> Vec<BlockId> {
        let Some(i) = self.index(b).filter(|&i| self.idom[i].is_some()) else { return Vec::new() };
        let mut out = Vec::new();
        let mut stack = vec![i];
        while let Some(v) = stack.pop() {
            out.push(self.blocks[v]);
            stack.extend(self.children[v].iter().rev());
        }
        out
    }
}

impl<'s, 'b, 'a> Lift<'s, 'b, 'a> {
    fn ssa(&self) -> &SsaCfg<'a> {
        self.b.ssa
    }

    fn term(&self, b: BlockId) -> Option<OpId> {
        self.ssa().block(b).last_op()
    }

    fn succs(&self, b: BlockId) -> Vec<BlockId> {
        self.term(b).map(|t| self.ssa().op(t).successors().to_vec()).unwrap_or_default()
    }

    fn succ(&self, e: Edge) -> BlockId {
        self.succs(e.from)[e.index]
    }

    fn set_succ(&mut self, e: Edge, to: BlockId) {
        let t = self.term(e.from).expect("终结符");
        self.b.ssa.op_mut(t).set_successor(e.index, to);
    }

    fn edge_ops(&self, e: Edge) -> Vec<ValueId> {
        let t = self.term(e.from).expect("终结符");
        self.branch.operands(self.ssa(), t, e.index).unwrap_or_default()
    }

    fn set_edge_ops(&mut self, e: Edge, vs: Vec<ValueId>) {
        let t = self.term(e.from).expect("终结符");
        let ok = self.branch.set_operands(self.b.ssa, t, e.index, vs);
        debug_assert!(ok, "前提里查过：终结符都登记了分支行为");
    }

    fn edges(&self, b: BlockId) -> Vec<Edge> {
        (0..self.succs(b).len()).map(|index| Edge { from: b, index }).collect()
    }

    /// 指向 `b` 的边，MLIR 使用链的次序（后加的在前）
    fn preds(&self, b: BlockId) -> Vec<Edge> {
        self.ssa().block(b).preds().iter().rev().filter_map(|u| Some(Edge { from: self.ssa().op(u.op).parent_block()?, index: u.index as usize })).collect()
    }

    fn args(&self, b: BlockId) -> Vec<ValueId> {
        self.ssa().block(b).args().to_vec()
    }

    fn ty(&self, v: ValueId) -> Type<'static> {
        self.ssa().value(v).ty().clone().into_static()
    }

    fn add_arg(&mut self, b: BlockId, ty: Ty) -> ValueId {
        self.b.ssa.block_mut(b).add_arg(ty, None)
    }

    /// 新建块放在 `after` 后面
    fn new_block_after(&mut self, after: BlockId) -> BlockId {
        let nb = self.b.ssa.create_block();
        let r = self.ssa().block(after).parent().expect("块在 region 里");
        let i = self.ssa().block(after).index();
        self.b.ssa.block_mut(nb).move_to(r, i + 1);
        nb
    }

    fn front(&self) -> BlockId {
        self.ssa().region(self.region).blocks()[0]
    }

    /// 分派值 `v`（i32 常量，建在入口块开头并缓存）
    fn switch_value(&mut self, v: u32) -> ValueId {
        if let Some(Some(c)) = self.switch.get(v as usize) {
            return *c;
        }
        let ty = Type::int(32);
        let value = Attribute::from(Const::int(ApInt::new(32, i128::from(v)), ty.clone()));
        let at = At::Start(self.front());
        let h_result = self.b.ssa.interners().legacy_ty(&ty);
        let c = self.b.value(&arith::Constant { value, result: h_result, ..Default::default() }, at);
        if self.switch.len() <= v as usize {
            self.switch.resize(v as usize + 1, None);
        }
        self.switch[v as usize] = Some(c);
        c
    }

    /// `ty` 的 poison（建在入口块开头并缓存）
    fn undef(&mut self, ty: Type<'static>) -> ValueId {
        if let Some((_, v)) = self.undef.iter().find(|(t, _)| *t == ty) {
            return *v;
        }
        let at = At::Start(self.front());
        let h_result = self.b.ssa.interners().legacy_ty(&ty);
        let v = self.b.value(&ub::PoisonOp { result: h_result, ..Default::default() }, at);
        self.undef.push((ty, v));
        v
    }

    /// `cf.switch`（上游 `createCFGSwitchOp`；分派值类型的分支值）
    fn cf_switch(&mut self, at: At, flag: ValueId, cases: &[(u32, BlockId, Vec<ValueId>)], default: BlockId, default_args: Vec<ValueId>) {
        let cases = cases.iter().map(|(v, dest, ops)| CfCase { value: alloc::format!("{v}"), dest: *dest, operands: ops.clone() }).collect();
        let s = make_cf_switch(self.ssa(), flag, default, default_args, cases);
        self.b.op(&s, at);
    }

    // ------------------------------------------------------------ 多入口汇合

    fn mux_create(&mut self, entries: &[BlockId], extra: &[Type<'static>]) -> Mux {
        let block = self.new_block_after(entries[0]);
        let mut map: Vec<(BlockId, usize)> = Vec::new();
        for &e in entries {
            if map.iter().any(|(b, _)| *b == e) {
                continue;
            }
            map.push((e, self.ssa().block(block).args().len()));
            for a in self.args(e) {
                let t = self.ty(a);
                let h_ty = self.ssa().interners().legacy_ty(&t);
                self.add_arg(block, h_ty);
            }
        }
        let discriminator = if map.len() > 1 {
            let s = self.switch_value(0);
            let t = self.ty(s);
            Some({ let h_ty = self.ssa().interners().legacy_ty(&t); self.add_arg(block, h_ty) })
        } else {
            None
        };
        for t in extra {
            let h_ty = self.ssa().interners().legacy_ty(&t);
            self.add_arg(block, h_ty);
        }
        Mux { block, entries: map, discriminator }
    }

    fn redirect(&mut self, m: &Mux, e: Edge, extra: &[ValueId]) {
        let succ = self.succ(e);
        let k = m.entries.iter().position(|(b, _)| *b == succ).expect("边原本指向汇合的某个入口");
        let off = m.entries[k].1;
        let n_succ = self.args(succ).len();
        let old = self.edge_ops(e);
        let args = self.args(m.block);
        let extra_begin = args.len() - extra.len();
        let disc = m.discriminator.map(|_| extra_begin - 1);
        let mut new = Vec::with_capacity(args.len());
        for (i, &a) in args.iter().enumerate() {
            new.push(if i >= off && i < off + n_succ {
                old[i - off]
            } else if Some(i) == disc {
                self.switch_value(k as u32)
            } else if i >= extra_begin {
                extra[i - extra_begin]
            } else {
                let t = self.ty(a);
                self.undef(t)
            });
        }
        self.set_succ(e, m.block);
        self.set_edge_ops(e, new);
    }

    /// 在 `block` 开头按分派值转到各入口（除去 `excluded`）；末一个是默认分支
    fn mux_switch(&mut self, m: &Mux, block: BlockId, excluded: Option<BlockId>) {
        let args = self.args(m.block);
        let mut cases: Vec<(u32, BlockId, Vec<ValueId>)> = Vec::new();
        for (i, &(succ, off)) in m.entries.iter().enumerate() {
            if Some(succ) == excluded {
                continue;
            }
            let n = self.args(succ).len();
            cases.push((i as u32, succ, args[off..off + n].to_vec()));
        }
        let flag = match m.discriminator {
            Some(d) if cases.len() != 1 => d,
            _ => self.switch_value(0),
        };
        let (_, default, default_args) = cases.pop().expect("至少一个入口");
        self.cf_switch(At::Start(block), flag, &cases, default, default_args);
    }

    fn single_entry(&mut self, edges: &[Edge]) -> Mux {
        let succs: Vec<BlockId> = edges.iter().map(|&e| self.succ(e)).collect();
        let m = self.mux_create(&succs, &[]);
        for &e in edges {
            self.redirect(&m, e, &[]);
        }
        self.mux_switch(&m, m.block, None);
        m
    }

    // ------------------------------------------------------------ 出口合并

    /// 两个返回 op 只差操作数（上游 `ReturnLikeOpEquivalence`）
    fn same_return(&self, a: OpId, b: OpId) -> bool {
        let (x, y) = (self.ssa().op(a), self.ssa().op(b));
        let tys = |o: OpId| -> Vec<Type<'static>> { self.ssa().op(o).operands().iter().map(|&v| self.ty(v)).collect() };
        x.name() == y.name() && x.attrs() == y.attrs() && x.results().len() == y.results().len() && x.regions().len() == y.regions().len() && x.successors().len() == y.successors().len() && tys(a) == tys(b)
    }

    fn combine_exit(&mut self, ret: OpId) {
        let found = self.exits.iter().find(|(r, _)| self.same_return(*r, ret)).copied();
        if found.is_some_and(|(r, _)| r == ret) {
            return;
        }
        let operands = self.ssa().op(ret).operands().to_vec();
        let exit = match found {
            Some((_, b)) => b,
            None => {
                let b = self.b.ssa.create_block();
                let n = self.ssa().region(self.region).blocks().len();
                self.b.ssa.block_mut(b).move_to(self.region, n);
                for &v in &operands {
                    let t = self.ty(v);
                    let h_ty = self.ssa().interners().legacy_ty(&t);
                    self.add_arg(b, h_ty);
                }
                self.exits.push((ret, b));
                b
            }
        };
        let flag = self.switch_value(0);
        self.cf_switch(At::Before(ret), flag, &[], exit, operands);
        if found.is_some() {
            self.b.ssa.op_mut(ret).erase();
            return;
        }
        self.b.ssa.op_mut(ret).move_to(At::End(exit));
        for (i, a) in self.args(exit).into_iter().enumerate() {
            self.b.ssa.op_mut(ret).set_operand(i, a);
        }
    }

    // ------------------------------------------------------------ 分析

    /// `entry` 所在 region 的支配树
    fn dom(&self, entry: BlockId) -> Dom {
        let r = self.ssa().block(entry).parent().expect("块在 region 里");
        let blocks = self.ssa().region(r).blocks().to_vec();
        let pos: HashMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let at = |b: BlockId| pos.get(&b).copied();
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| self.succs(b).into_iter().filter_map(at).collect()).collect();
        let n = blocks.len();
        let mut num = vec![usize::MAX; n];
        let mut order = Vec::new();
        let mut stack = vec![0usize];
        while let Some(v) = stack.pop() {
            if num[v] != usize::MAX {
                continue;
            }
            num[v] = order.len();
            order.push(v);
            stack.extend(succs[v].iter().rev().filter(|&&s| num[s] == usize::MAX));
        }
        let d = moremath::DomTree::new(&succs[..], 0);
        // 直接支配者按原来的约定：入口指向自己，不可达的为 None
        let idom: Vec<Option<usize>> = (0..n).map(|v| d.reachable(v).then(|| d.idom(v).unwrap_or(v))).collect();
        let mut children = vec![Vec::new(); n];
        for &v in order.iter().skip(1) {
            if let Some(p) = idom[v] {
                children[p].push(v);
            }
        }
        Dom { blocks, at: pos, idom, children }
    }

    /// 从 `entry` 起的强连通分量，按 LLVM `scc_iterator` 的次序逐个给出；图在两次之间可以变（后继现读）
    fn scc_next(&self, st: &mut Scc) -> Option<Vec<BlockId>> {
        'outer: while let Some(top) = st.visit.len().checked_sub(1) {
            // 走完栈顶的后继
            loop {
                let (n, next) = (st.visit[top].0, st.visit[top].1);
                let succs = self.succs(n);
                if next >= succs.len() {
                    break;
                }
                st.visit[top].1 += 1;
                let c = succs[next];
                match st.number(c) {
                    None => {
                        st.visit_one(c);
                        continue 'outer;
                    }
                    Some(k) => {
                        if st.visit[top].2 > k {
                            st.visit[top].2 = k;
                        }
                    }
                }
            }
            let (n, _, min) = st.visit.pop().expect("非空");
            if let Some(last) = st.visit.last_mut()
                && last.2 > min
            {
                last.2 = min;
            }
            if Some(min) != st.number(n) {
                continue;
            }
            let mut scc = Vec::new();
            loop {
                let x = st.nodes.pop().expect("栈里有");
                st.done(x);
                scc.push(x);
                if x == n {
                    break;
                }
            }
            return Some(scc);
        }
        None
    }

    // ------------------------------------------------------------ 环 → 循环

    fn cycles_to_loops(&mut self, entry: BlockId) -> Result<Vec<BlockId>, String> {
        let mut out = Vec::new();
        let mut st = Scc::new(entry);
        let mut cur = self.scc_next(&mut st);
        while let Some(scc) = cur {
            let cyclic = scc.len() > 1 || self.succs(scc[0]).contains(&scc[0]);
            if !cyclic {
                cur = self.scc_next(&mut st);
                continue;
            }
            let mut set = scc;
            cur = self.scc_next(&mut st);

            // 入口边、出口边、回边
            let mut entries = Vec::new();
            let mut exits = Vec::new();
            let mut entry_blocks = Vec::new();
            for &b in &set {
                for p in self.preds(b) {
                    if set.contains(&p.from) {
                        continue;
                    }
                    entries.push(p);
                    if !entry_blocks.contains(&b) {
                        entry_blocks.push(b);
                    }
                }
                for e in self.edges(b) {
                    if !set.contains(&self.succ(e)) {
                        exits.push(e);
                    }
                }
            }
            let mut backs = Vec::new();
            for &b in &set {
                for e in self.edges(b) {
                    if entry_blocks.contains(&self.succ(e)) {
                        backs.push(e);
                    }
                }
            }
            let mut header = self.succ(entries[0]);
            if entries.len() > 1 {
                let mut to = entries.clone();
                to.extend_from_slice(&backs);
                header = self.single_entry(&to).block;
            }
            if !set.contains(&header) {
                set.push(header);
            }
            let (latch, cond, exit) = self.single_exiting_latch(&backs, &exits)?;
            for b in [latch, header] {
                if !set.contains(&b) {
                    set.push(b);
                }
            }
            let iter_values = self.reduce_loop(header, exit, &set);

            // 循环的父块：参数同循环头
            let parent = self.b.ssa.create_block();
            let r = self.ssa().block(header).parent().expect("块在 region 里");
            let hi = self.ssa().block(header).index();
            self.b.ssa.block_mut(parent).move_to(r, hi);
            for a in self.args(header) {
                let t = self.ty(a);
                let h_ty = self.ssa().interners().legacy_ty(&t);
                self.add_arg(parent, h_ty);
            }
            let inits = self.args(parent);
            let types: Vec<Type<'static>> = inits.iter().map(|&v| self.ty(v)).collect();
            let results_ty: Vec<Ty> = (&types).iter().map(|t| self.b.ssa.interners().legacy_ty(t)).collect();
            let w = self.b.op(&scf::While { inits: inits.clone(), results: results_ty, ..Default::default() }, At::Start(parent));
            let (before, after) = (self.ssa().op(w).region(0), self.ssa().op(w).region(1));
            let mut body = vec![header];
            body.extend(set.iter().copied().filter(|&b| b != latch && b != header));
            body.push(latch);
            for (i, b) in body.into_iter().enumerate() {
                self.b.ssa.block_mut(b).move_to(before, i);
            }
            let old = self.term(latch).expect("闩块的分支");
            self.b.ssa.op_mut(old).erase();
            let t = self.b.value(&arith::TruncI { input: cond, out: Ty::I1, ..Default::default() }, At::End(latch));
            self.b.op(&scf::ConditionOp { condition: t, args: iter_values, ..Default::default() }, At::End(latch));
            let ab = self.b.ssa.region_mut(after).add_block();
            let aargs: Vec<ValueId> = types.iter().map(|t| { let h_ty = self.ssa().interners().legacy_ty(&t); self.add_arg(ab, h_ty) }).collect();
            self.b.op(&scf::YieldOp { results: aargs, ..Default::default() }, At::End(ab));
            out.push(header);

            let results = self.ssa().op(w).results().to_vec();
            for (old, new) in self.args(exit).into_iter().zip(results) {
                self.b.ssa.value_mut(old).replace_all_uses(new);
            }
            self.b.ssa.block_mut(header).replace_all_uses(parent);
            self.b.ssa.block_mut(exit).splice(At::End(parent));
            for i in (0..self.args(exit).len()).rev() {
                self.b.ssa.block_mut(exit).erase_arg(i);
            }
            self.b.ssa.block_mut(exit).erase();
        }
        Ok(out)
    }

    /// 回边与出口边都改到新的闩块：闩块按最后一个参数（1 = 再来一次）回到循环头或去出口块。返回（闩块，条件，出口块）
    fn single_exiting_latch(&mut self, backs: &[Edge], exits: &[Edge]) -> Result<(BlockId, ValueId, BlockId), String> {
        let mut succs: Vec<BlockId> = backs.iter().map(|&e| self.succ(e)).collect();
        succs.extend(exits.iter().map(|&e| self.succ(e)));
        let s0 = self.switch_value(0);
        let flag_ty = self.ty(s0);
        let m = self.mux_create(&succs, &[flag_ty]);
        let latch = m.block;
        let exit = self.new_block_after(latch);
        let header = self.succ(backs[0]);
        for &e in backs {
            let one = self.switch_value(1);
            self.redirect(&m, e, &[one]);
        }
        for &e in exits {
            let zero = self.switch_value(0);
            self.redirect(&m, e, &[zero]);
        }
        let args = self.args(latch);
        let repeat = *args.last().expect("分派参数");
        let n = self.args(header).len();
        self.cf_switch(At::Start(latch), repeat, &[(0, exit, Vec::new())], header, args[..n].to_vec());
        if !exits.is_empty() {
            self.mux_switch(&m, exit, Some(header));
        } else {
            // 没有出口：造一个不可达的 `func.return`（结果都是 poison），并入返回出口
            // poison 就地建在出口块里（上游直接调接口的 `getUndefValue`，不走入口处的缓存）
            let ops: Vec<ValueId> = self.results.iter().map(|t| { let result = self.b.ssa.interners().legacy_ty(t); self.b.value(&ub::PoisonOp { result, ..Default::default() }, At::End(exit)) }).collect();
            let ret = self.b.op(&func::Return { operands: ops, ..Default::default() }, At::End(exit));
            self.combine_exit(ret);
        }
        Ok((latch, repeat, exit))
    }

    /// 循环里定义、循环外使用的值改经循环头参数（迭代值）带出；返回闩块传回循环头的值（上游 `transformToReduceLoop`）
    fn reduce_loop(&mut self, header: BlockId, exit: BlockId, blocks: &[BlockId]) -> Vec<ValueId> {
        let latch = self.preds(exit)[0].from;
        let (hi, ei) = if self.succs(latch)[0] == header { (0, 1) } else { (1, 0) };
        let (he, ee) = (Edge { from: latch, index: hi }, Edge { from: latch, index: ei });
        let mut header_ops = self.edge_ops(he);
        let header_region = self.ssa().block(header).parent();
        let block_of = |ssa: &SsaCfg<'_>, op: OpId| ssa.op(op).parent_block();
        for &arg in &header_ops.clone() {
            let t = self.ty(arg);
            let h_ty = self.ssa().interners().legacy_ty(&t);
            let ea = self.add_arg(exit, h_ty);
            let mut ops = self.edge_ops(ee);
            ops.push(arg);
            self.set_edge_ops(ee, ops);
            let uses = self.ssa().value(arg).uses().to_vec();
            for u in uses {
                if !block_of(self.ssa(), u.op).is_some_and(|b| blocks.contains(&b)) {
                    self.b.ssa.op_mut(u.op).set_operand(u.index as usize, ea);
                }
            }
        }
        let latch_prior = self.args(latch);
        let header_prior = self.args(header);
        let dom = self.dom(header);
        for &lb in blocks {
            let mut values = if lb == latch {
                latch_prior.clone()
            } else if lb == header {
                header_prior.clone()
            } else {
                self.args(lb)
            };
            let mut o = self.ssa().block(lb).first_op();
            while let Some(op) = o {
                values.extend_from_slice(self.ssa().op(op).results());
                o = self.ssa().op(op).next();
            }
            for v in values {
                let mut block_arg = None;
                for u in self.ssa().value(v).uses().to_vec() {
                    // 使用者所在、与循环头同一 region 的块
                    let mut cur = block_of(self.ssa(), u.op);
                    while let Some(c) = cur
                        && self.ssa().block(c).parent() != header_region
                    {
                        cur = self.ssa().block(c).parent_op().and_then(|p| block_of(self.ssa(), p));
                    }
                    if cur.is_some_and(|c| blocks.contains(&c)) {
                        continue;
                    }
                    let ba = match block_arg {
                        Some(a) => a,
                        None => {
                            let t = self.ty(v);
                            let h_ty = self.ssa().interners().legacy_ty(&t);
                            let a = self.add_arg(exit, h_ty);
                            let h_ty = self.ssa().interners().legacy_ty(&t);
                            self.add_arg(header, h_ty);
                            let mut argument = v;
                            let vblock = self.ssa().value(v).block();
                            if vblock != Some(latch) && self.preds(latch).iter().any(|p| !dom.dominates(lb, p.from)) {
                                argument = { let h_ty = self.ssa().interners().legacy_ty(&t); self.add_arg(latch, h_ty) };
                                for p in self.preds(latch) {
                                    let x = if dom.dominates(lb, p.from) { v } else { self.undef(t.clone()) };
                                    let mut ops = self.edge_ops(p);
                                    ops.push(x);
                                    self.set_edge_ops(p, ops);
                                }
                            }
                            header_ops.push(argument);
                            for e in self.edges(latch) {
                                let mut ops = self.edge_ops(e);
                                ops.push(argument);
                                self.set_edge_ops(e, ops);
                            }
                            block_arg = Some(a);
                            a
                        }
                    };
                    self.b.ssa.op_mut(u.op).set_operand(u.index as usize, ba);
                }
            }
        }
        for p in self.preds(header) {
            if p.from == latch {
                continue;
            }
            let mut ops = self.edge_ops(p);
            for a in self.args(header).into_iter().skip(ops.len()) {
                let t = self.ty(a);
                ops.push(self.undef(t));
            }
            self.set_edge_ops(p, ops);
        }
        header_ops
    }

    // ------------------------------------------------------------ 条件分支 → 条件 op

    fn branches(&mut self, entry: BlockId) -> Result<Vec<BlockId>, String> {
        let succs = self.succs(entry);
        if succs.is_empty() {
            return Ok(Vec::new());
        }
        if succs.len() == 1 {
            let s = succs[0];
            let ops = self.edge_ops(Edge { from: entry, index: 0 });
            for (old, new) in self.args(s).into_iter().zip(ops) {
                self.b.ssa.value_mut(old).replace_all_uses(new);
            }
            let t = self.term(entry).expect("终结符");
            self.b.ssa.op_mut(t).erase();
            self.b.ssa.block_mut(s).splice(At::End(entry));
            for i in (0..self.args(s).len()).rev() {
                self.b.ssa.block_mut(s).erase_arg(i);
            }
            self.b.ssa.block_mut(s).erase();
            return Ok(vec![entry]);
        }
        let dom = self.dom(entry);
        let mut not_cont = vec![entry];
        let mut regions: Vec<Vec<BlockId>> = vec![Vec::new(); succs.len()];
        for (list, &s) in regions.iter_mut().zip(&succs) {
            let p = self.preds(s);
            if p.len() != 1 || p[0].from != entry {
                continue;
            }
            for b in dom.subtree(s) {
                list.push(b);
                not_cont.push(b);
            }
        }
        let mut cont_edges = Vec::new();
        let mut post_dominates = true;
        let mut none_continues = true;
        for (index, region) in regions.iter().enumerate() {
            if region.is_empty() {
                cont_edges.push(Edge { from: entry, index });
                none_continues = false;
                continue;
            }
            for &b in region {
                if self.succs(b).is_empty() {
                    post_dominates = false;
                    cont_edges.extend(self.preds(b));
                    continue;
                }
                for e in self.edges(b) {
                    if not_cont.contains(&self.succ(e)) {
                        continue;
                    }
                    cont_edges.push(e);
                    none_continues = false;
                }
            }
        }
        if none_continues {
            return Ok(succs);
        }
        let first = self.succ(cont_edges[0]);
        let mut cont = cont_edges.iter().all(|&e| self.succ(e) == first).then_some(first);
        if cont.is_none() || !post_dominates {
            cont = Some(self.single_entry(&cont_edges).block);
        }
        if !post_dominates {
            return Ok(vec![entry]);
        }
        let cont = cont.expect("汇合块");

        let mut out = Vec::new();
        let mut empties: Vec<(BlockId, Vec<ValueId>)> = Vec::new();
        let mut tmp: Vec<RegionId> = Vec::new();
        for (index, region) in regions.iter().enumerate() {
            let cr = self.b.ssa.create_region();
            tmp.push(cr);
            let e = Edge { from: entry, index };
            if region.is_empty() {
                let nb = self.b.ssa.create_block();
                self.b.ssa.block_mut(nb).move_to(cr, 0);
                let ops = self.edge_ops(e);
                empties.push((nb, ops));
                continue;
            }
            self.single_exit_region(region, cont, &mut empties, cr);
            let sub = self.ssa().region(cr).blocks()[0];
            let ops = self.edge_ops(e);
            for (old, new) in self.args(sub).into_iter().zip(ops) {
                self.b.ssa.value_mut(old).replace_all_uses(new);
            }
            for i in (0..self.args(sub).len()).rev() {
                self.b.ssa.block_mut(sub).erase_arg(i);
            }
            out.push(sub);
        }

        let term = self.term(entry).expect("终结符");
        let types: Vec<Type<'static>> = self.args(cont).into_iter().map(|a| self.ty(a)).collect();
        let types_ty: Vec<Ty> = types.iter().map(|t| self.b.ssa.interners().legacy_ty(t)).collect();
        let cond_op = if let Some(c) = self.ssa().op(term).get::<cf::CondBr>() {
            self.b.op(&scf::If { condition: c.condition, results: types_ty, ..Default::default() }, At::Before(term))
        } else if let Some(s) = self.ssa().op(term).get::<cf::Switch>() {
            let flag_ty = self.ty(s.flag);
            let cast = self.b.value(&arith::IndexCastUI { input: s.flag, out: Ty::INDEX, ..Default::default() }, At::Before(term));
            let cases: Vec<i64> = cf_cases(&s).iter().map(|c| cf_case_bits(&c.value, &flag_ty).unwrap_or(0) as i64).collect();
            let n = cases.len();
            self.b.op(
                &scf::IndexSwitch { arg: cast, cases: Attribute::dense_i64(&cases), case_regions: vec![RegionId::default(); n], results: types_ty, ..Default::default() },
                At::Before(term),
            )
        } else {
            return Err(String::from("不能转换的控制流 op（只支持 cf.cond_br、cf.switch）"));
        };
        let dst = self.ssa().op(cond_op).regions().to_vec();
        for (&src, &d) in tmp.iter().zip(&dst) {
            self.b.ssa.region_mut(src).splice(d, 0);
            self.b.ssa.region_mut(src).erase();
        }
        self.b.ssa.op_mut(term).erase();
        for (b, vs) in empties {
            self.b.op(&scf::YieldOp { results: vs, ..Default::default() }, At::End(b));
        }
        let users: Vec<OpId> = self.ssa().block(cont).preds().iter().map(|u| u.op).collect();
        for u in users {
            let ub = self.ssa().op(u).parent_block().expect("在块里");
            let vs = self.edge_ops(Edge { from: ub, index: 0 });
            self.b.op(&scf::YieldOp { results: vs, ..Default::default() }, At::Before(u));
            self.b.ssa.op_mut(u).erase();
        }
        let results = self.ssa().op(cond_op).results().to_vec();
        for (old, new) in self.args(cont).into_iter().zip(results) {
            self.b.ssa.value_mut(old).replace_all_uses(new);
        }
        self.b.ssa.block_mut(cont).splice(At::End(entry));
        for i in (0..self.args(cont).len()).rev() {
            self.b.ssa.block_mut(cont).erase_arg(i);
        }
        self.b.ssa.block_mut(cont).erase();
        out.push(entry);
        Ok(out)
    }

    /// 分支独占的块挪进 `cr`；去汇合块的边多于一条时改去一个新的空块（之后放 `scf.yield`）
    fn single_exit_region(&mut self, region: &[BlockId], cont: BlockId, empties: &mut Vec<(BlockId, Vec<ValueId>)>, cr: RegionId) {
        let mut single: Option<BlockId> = None;
        let mut prev: Option<Edge> = None;
        for &b in region {
            for e in self.edges(b) {
                if self.succ(e) != cont {
                    continue;
                }
                let Some(p) = prev else {
                    prev = Some(e);
                    continue;
                };
                let s = match single {
                    Some(s) => s,
                    None => {
                        let s = self.b.ssa.create_block();
                        let vs: Vec<ValueId> = self.args(cont).into_iter().map(|a| {
                            let t = self.ty(a);
                            let h_ty = self.ssa().interners().legacy_ty(&t);
                            self.add_arg(s, h_ty)
                        }).collect();
                        self.set_succ(p, s);
                        empties.push((s, vs));
                        single = Some(s);
                        s
                    }
                };
                self.set_succ(e, s);
            }
            let n = self.ssa().region(cr).blocks().len();
            self.b.ssa.block_mut(b).move_to(cr, n);
        }
        if let Some(s) = single {
            let n = self.ssa().region(cr).blocks().len();
            self.b.ssa.block_mut(s).move_to(cr, n);
        }
    }

    // ------------------------------------------------------------ 入口

    /// 前提（上游 `checkTransformationPreconditions`）：块都可达；带后继的 op 都登记了分支行为；多后继的只有 `cf.cond_br`、`cf.switch`
    fn check(&self) -> Result<(), String> {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let mut seen = vec![blocks[0]];
        let mut stack = vec![blocks[0]];
        while let Some(b) = stack.pop() {
            for s in self.succs(b) {
                if !seen.contains(&s) {
                    seen.push(s);
                    stack.push(s);
                }
            }
        }
        if blocks.iter().any(|b| !seen.contains(b)) {
            return Err(String::from("transformation does not support unreachable blocks"));
        }
        let owner = self.ssa().region(self.region).parent();
        let ops = owner.map(|o| self.ssa().op(o).postorder()).unwrap_or_default();
        for o in ops {
            if Some(o) == owner || self.ssa().op(o).successors().is_empty() {
                continue;
            }
            if !self.branch.is_branch(self.ssa(), o) {
                return Err(String::from("transformation does not support terminators with successors not implementing BranchOpInterface"));
            }
        }
        for &b in &blocks {
            if self.succs(b).len() > 1 {
                let t = self.term(b).expect("终结符");
                if !(self.ssa().op(t).is::<cf::CondBr>() || self.ssa().op(t).is::<cf::Switch>()) {
                    return Err(String::from("cannot convert unknown control flow op to structured control flow"));
                }
            }
        }
        Ok(())
    }

    fn run(&mut self) -> Result<bool, String> {
        if self.ssa().region(self.region).blocks().len() <= 1 {
            return Ok(false);
        }
        self.check()?;
        for b in self.ssa().region(self.region).blocks().to_vec() {
            if self.succs(b).is_empty()
                && let Some(t) = self.term(b)
            {
                self.combine_exit(t);
            }
        }
        let mut work = vec![self.front()];
        while let Some(cur) = work.pop() {
            let new = self.cycles_to_loops(cur)?;
            work.extend(new);
            let new = self.branches(cur)?;
            work.extend(new);
        }
        Ok(true)
    }
}

/// LLVM `scc_iterator` 的状态
struct Scc {
    count: u32,
    /// 已访问的块与编号（`u32::MAX`：所在分量已给出）
    numbers: Vec<(BlockId, u32)>,
    nodes: Vec<BlockId>,
    /// （块，下一个后继，能到的最小编号）
    visit: Vec<(BlockId, usize, u32)>,
}

impl Scc {
    fn new(entry: BlockId) -> Self {
        let mut s = Self { count: 0, numbers: Vec::new(), nodes: Vec::new(), visit: Vec::new() };
        s.visit_one(entry);
        s
    }

    fn number(&self, b: BlockId) -> Option<u32> {
        self.numbers.iter().find(|(x, _)| *x == b).map(|(_, k)| *k)
    }

    fn visit_one(&mut self, b: BlockId) {
        self.count += 1;
        self.numbers.push((b, self.count));
        self.nodes.push(b);
        self.visit.push((b, 0, self.count));
    }

    fn done(&mut self, b: BlockId) {
        if let Some(e) = self.numbers.iter_mut().find(|(x, _)| *x == b) {
            e.1 = u32::MAX;
        }
    }
}
