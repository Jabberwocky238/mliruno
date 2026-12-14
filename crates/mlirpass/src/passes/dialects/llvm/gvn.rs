//! `GlobalValueNumbering`（`gvn`）：llvm 方言函数里的冗余消除（LLVM GVN 的常用部分）。纯运算的跨块公共子表达式已由 `cse`
//! 沿支配树做，这里补它做不了的两件：
//!
//! 1. **冗余读**：沿支配树记下"某地址现在的值"——读过的（`llvm.load` 的结果）与写进去的（`llvm.store` 的值，写→读转发）；
//!    再读同一地址、同一类型时直接用记下的值，删掉这次读。遇到可能写到该地址的 op 就忘掉它：
//!    - 地址拆成"基对象 + 常量偏移"（顺着常量偏移的 `getelementptr` 走），基对象是 `alloca`、全局量（`addressof`）、
//!      函数参数或别的值；同一基对象按字节区间判断重叠，不同的 `alloca` / 全局量互不重叠，`alloca` 也不会与参数重叠；
//!    - 地址只被读写和 `getelementptr` 用到的 `alloca`（没有逃逸）不会被调用和不认识的 op 改到；
//!    - volatile / 原子的读写、调用、副作用不明的 op 改到所有逃逸了的内存。
//!
//!    跨块：块 B 的直接支配者为 D 时，从 D 末尾到 B 开头的各条路径上经过的块（不含 D，B 在环里时含 B 自己）里的写都要算进去。
//! 2. **分支条件传播**：块 B 只有一个前驱、由条件跳转的一条边进入时，B 支配的范围里：条件为常量 `true` / `false`；
//!    `icmp eq x, C` 的真边（`icmp ne` 的假边）上 `x` 换成 `C`；`switch` 某个值专属的目标里，被比较的值换成该常量。
//!    同一对操作数的别的 `icmp` 被这次比较蕴含时（如 `ult a, b` 为真则 `ule a, b` 为真、`ugt a, b` 为假）也换成常量。
//!    换出来的常量交给之后的 `instcombine` 折叠掉分支与运算。
//! 3. **沿块参数的读（load PRE）**：块 H 开头（之前没有可能写内存的 op）读 H 的块参数 `p` 时，看每个前驱传给 `p` 的值 v：
//!    前驱末尾已经读过 v（之后没有写）就用读到的值；v 是 `select c, x, y` 而 x、y 都在前驱末尾读过时用 `select c, 读x, 读y`
//!    （LLVM GVN 把 load(select) 拆成 select(load, load)）；前驱以无条件 `br` 进 H 时在它末尾补一次读。每个前驱都有着落、
//!    且至少一个不用补读时，给 H 加一个块参数传读到的值，删掉 H 里的读。典型是循环里"读当前最优元素"的那次读，改成沿回边带过来。
//!
//! 指针宽度同 `llvm-sroa`，由选项 `ptr-bits` 给（缺省 64）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Context, IdSet, OpId, RegionId, Str, Traits, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::{Build, LlvmTy, case_values, parse_int};
use super::super::super::transforms::Dominators;
use super::sroa::gep_offset;
use crate::passes::manager::{isolated_children, run_each};
use super::loops::edge_operands;
use crate::{BranchTable, EffectKind, EffectsTable, Pass, PassCx, PassError, Resource};

/// 全局值编号：冗余读与分支条件传播
pub struct GlobalValueNumbering {
    ptr_bits: u32,
    effects: EffectsTable,
    branches: BranchTable,
}

impl Default for GlobalValueNumbering {
    fn default() -> Self {
        Self { ptr_bits: 64, effects: EffectsTable::upstream(), branches: BranchTable::upstream() }
    }
}

impl GlobalValueNumbering {
    /// 指针 64 位
    pub fn new() -> Self {
        Self::default()
    }

    /// 指针的宽度（32 或 64）
    pub fn ptr_bits(mut self, bits: u32) -> Self {
        self.ptr_bits = bits;
        self
    }
}

impl Pass for GlobalValueNumbering {
    fn name(&self) -> &str {
        "gvn"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            // 模块一类：各函数分别处理（可并行）
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            let mut f = Func { gvn: self, ctx, cx };
            f.region(ssa, r);
        }
        Ok(())
    }
}

/// 地址的基对象
#[derive(Debug, Clone, PartialEq, Eq)]
enum Base {
    /// `alloca` 的结果
    Alloca(ValueId),
    /// 全局量（`addressof` 的符号名）
    Global(Str<'static>),
    /// 函数参数（入口块的参数）
    Arg(ValueId),
    /// 别的值（读出来的指针、块参数等）
    Other(ValueId),
}

/// 一个内存位置：基对象、相对它的字节偏移（不是常量时为 `None`）、字节数（不知道时为 `None`）
#[derive(Debug, Clone)]
struct Loc {
    base: Base,
    off: Option<i64>,
    size: Option<u64>,
}

/// 一处写
#[derive(Debug, Clone)]
enum Clobber {
    /// 写到这个位置
    At(Loc),
    /// 什么逃逸了的内存都可能写
    Escaped,
}

/// 记下的"地址 → 值"
#[derive(Debug, Clone)]
struct Known {
    ptr: ValueId,
    loc: Loc,
    val: ValueId,
}

struct Func<'g, 'c> {
    gvn: &'g GlobalValueNumbering,
    ctx: &'c Context,
    cx: PassCx<'c>,
}

impl Func<'_, '_> {
    fn region(&mut self, ssa: &mut SsaCfg<'_>, r: RegionId) {
        let blocks = ssa.region(r).blocks().to_vec();
        if blocks.is_empty() {
            return;
        }
        let index = |b: BlockId| blocks.iter().position(|&x| x == b);
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |o| ssa.op(o).successors().iter().filter_map(|&s| index(s)).collect()))
            .collect();
        let mut preds = vec![Vec::new(); blocks.len()];
        for (v, ss) in succs.iter().enumerate() {
            for &s in ss {
                if !preds[s].contains(&v) {
                    preds[s].push(v);
                }
            }
        }
        let dom = Dominators::new(&succs);
        let children = dom.children();
        // 支配树先序区间：a 支配 b ⇔ pre[a] <= pre[b] < post[a]
        let n = blocks.len();
        let (mut pre, mut post) = (vec![usize::MAX; n], vec![0; n]);
        let mut t = 0;
        let mut stack = vec![(0usize, false)];
        while let Some((v, done)) = stack.pop() {
            if done {
                post[v] = t;
                continue;
            }
            pre[v] = t;
            t += 1;
            stack.push((v, true));
            for &c in children[v].iter().rev() {
                stack.push((c, false));
            }
        }
        let tree = Tree { blocks: &blocks, pre, post };

        // 1. 分支条件传播
        for b in 0..n {
            if tree.pre[b] == usize::MAX || preds[b].len() != 1 || b == 0 {
                continue;
            }
            self.propagate(ssa, &tree, preds[b][0], b);
        }

        // 2. 冗余读
        let entry_args: Vec<ValueId> = ssa.block(blocks[0]).args().to_vec();
        let escaped = self.escaped_allocas(ssa, r);
        let mem = Mem { bits: self.gvn.ptr_bits, args: &entry_args, escaped: &escaped };
        let clobbers: Vec<Vec<Clobber>> = blocks.iter().map(|&b| self.block_clobbers(ssa, &mem, b)).collect();
        let mut work = vec![(0usize, Vec::<Known>::new())];
        while let Some((b, mut known)) = work.pop() {
            self.loads(ssa, &mem, blocks[b], &mut known);
            for &c in &children[b] {
                let mut k = known.clone();
                if preds[c] != [b] {
                    for p in paths_between(&preds, b, c) {
                        for cl in &clobbers[p] {
                            mem.forget(&mut k, cl);
                        }
                    }
                }
                work.push((c, k));
            }
        }

        // 3. 沿块参数的读
        let mut budget = 4 * n;
        while budget > 0 && self.phi_load(ssa, &mem, &blocks, &preds) {
            budget -= 1;
        }
    }

    /// 前驱块 `p` 末尾读 `addr`（类型 `ty`）已经得到的值：自下而上找同址同型的读，先碰到可能写内存的 op 就算没有
    fn available(&self, ssa: &SsaCfg<'_>, mem: &Mem<'_>, p: BlockId, addr: ValueId, ty: &Type<'_>) -> Option<ValueId> {
        let ops: Vec<OpId> = ssa.block(p).ops().collect();
        for &o in ops.iter().rev() {
            if let Some(l) = ssa.op(o).get::<llvm::LoadOp>()
                && !l.volatile_
                && l.ordering.is_none()
                && l.addr == addr
                && &l.res == ty
            {
                return Some(ssa.op(o).result(0));
            }
            if !self.clobber(ssa, mem, o).is_empty() {
                return None;
            }
        }
        None
    }

    /// 做一处沿块参数的读；做了返回 `true`
    fn phi_load(&self, ssa: &mut SsaCfg<'_>, mem: &Mem<'_>, blocks: &[BlockId], preds: &[Vec<usize>]) -> bool {
        /// 前驱的着落
        enum Src {
            Have(ValueId),
            Select(ValueId, ValueId, ValueId),
            Load(ValueId),
        }
        let branches = &self.gvn.branches;
        for (h, &hb) in blocks.iter().enumerate().skip(1) {
            let args: Vec<ValueId> = ssa.block(hb).args().to_vec();
            if args.is_empty() || preds[h].is_empty() {
                continue;
            }
            let ops: Vec<OpId> = ssa.block(hb).ops().collect();
            for &o in &ops {
                let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else {
                    if self.clobber(ssa, mem, o).is_empty() {
                        continue;
                    }
                    break;
                };
                if l.volatile_ || l.ordering.is_some() {
                    break;
                }
                let Some(k) = args.iter().position(|&a| a == l.addr) else { continue };
                let mut plan = Vec::new();
                let mut fresh = false;
                for &p in &preds[h] {
                    let pb = blocks[p];
                    let Some((term, _, ins)) = edge_operands(ssa, branches, pb, hb) else { break };
                    let Some(&v) = ins.get(k) else { break };
                    let src = if let Some(x) = self.available(ssa, mem, pb, v, &l.res) {
                        Src::Have(x)
                    } else if let Some(s) = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<llvm::SelectOp>())
                        && let (Some(a), Some(b)) = (self.available(ssa, mem, pb, s.true_value, &l.res), self.available(ssa, mem, pb, s.false_value, &l.res))
                    {
                        Src::Select(s.condition, a, b)
                    } else if ssa.op(term).is::<llvm::BrOp>() {
                        Src::Load(v)
                    } else {
                        break;
                    };
                    fresh |= !matches!(src, Src::Load(_));
                    plan.push((pb, term, src));
                }
                if plan.len() != preds[h].len() || !fresh {
                    continue;
                }
                let ty = l.res.clone();
                let arg = ssa.block_mut(hb).add_arg(ty.clone(), None);
                for (pb, term, src) in plan {
                    let val = match src {
                        Src::Have(x) => x,
                        Src::Select(c, a, b) => Build::new(ssa, self.cx.dialects()).value(&llvm::SelectOp { condition: c, true_value: a, false_value: b, res: ty.clone(), ..Default::default() }, At::Before(term)),
                        Src::Load(v) => {
                            let copy = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                            ssa.op_mut(copy).insert(At::Before(term));
                            ssa.op_mut(copy).set_operand(0, v);
                            ssa.op(copy).result(0)
                        }
                    };
                    let (_, i, mut ins) = edge_operands(ssa, branches, pb, hb).expect("checked");
                    ins.push(val);
                    branches.get(ssa.op(term).data().name()).expect("checked").set_operands(ssa, term, i, ins);
                }
                let res = ssa.op(o).result(0);
                ssa.value_mut(res).replace_all_uses(arg);
                ssa.op_mut(o).erase();
                return true;
            }
        }
        false
    }

    /// 由 `from` 的终结符进入 `to`（`to` 只有这一个前驱）：把能确定的值换成常量
    fn propagate(&mut self, ssa: &mut SsaCfg<'_>, tree: &Tree<'_>, from: usize, to: usize) {
        let (pb, tb) = (tree.blocks[from], tree.blocks[to]);
        let Some(term) = ssa.block(pb).last_op() else { return };
        let mut facts: Vec<(ValueId, u64)> = Vec::new();
        if let Some(c) = ssa.op(term).get::<llvm::CondBrOp>() {
            if c.true_dest == c.false_dest {
                return;
            }
            let taken = c.true_dest == tb;
            facts.push((c.condition, u64::from(taken)));
            if let Some(i) = ssa.value(c.condition).defining::<llvm::ICmpOp>() {
                // 同一对操作数的别的比较：结果被这次比较蕴含时是常量
                let known = orderings(i.predicate);
                let known = (known.0, if taken { known.1 } else { !known.1 & 7 });
                for u in ssa.value(i.lhs).uses() {
                    let Some(j) = ssa.op(u.op).get::<llvm::ICmpOp>() else { continue };
                    let r = ssa.op(u.op).result(0);
                    if r == c.condition {
                        continue;
                    }
                    let q = orderings(j.predicate);
                    let q = if (j.lhs, j.rhs) == (i.lhs, i.rhs) {
                        q
                    } else if (j.lhs, j.rhs) == (i.rhs, i.lhs) {
                        (q.0, mirror(q.1))
                    } else {
                        continue;
                    };
                    if known.0 != q.0 && known.0 != Domain::Any && q.0 != Domain::Any {
                        continue;
                    }
                    if known.1 & !q.1 == 0 {
                        facts.push((r, 1));
                    } else if known.1 & q.1 == 0 {
                        facts.push((r, 0));
                    }
                }
                let eq = match i.predicate {
                    ICmpPredicate::Eq => taken,
                    ICmpPredicate::Ne => !taken,
                    _ => false,
                };
                if eq {
                    if let Some(k) = const_int(ssa, i.rhs) {
                        facts.push((i.lhs, k));
                    } else if let Some(k) = const_int(ssa, i.lhs) {
                        facts.push((i.rhs, k));
                    }
                }
            }
        } else if let Some(s) = ssa.op(term).get::<llvm::SwitchOp>() {
            if s.default_destination == tb {
                return;
            }
            let Some(values) = case_values(&s.case_values) else { return };
            let mut hit = s.case_destinations.iter().zip(&values).filter(|(d, _)| **d == tb).map(|(_, v)| *v);
            if let (Some(k), None) = (hit.next(), hit.next()) {
                facts.push((s.value, k as u64));
            }
        } else {
            return;
        }
        for (v, k) in facts {
            if const_int(ssa, v).is_some() {
                continue;
            }
            let ty = ssa.value(v).ty().clone();
            let Some(w) = width(&ty) else { continue };
            let dominated = |ssa: &SsaCfg<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| tree.index(b)).is_some_and(|b| tree.dominates(to, b));
            if !ssa.value(v).uses().iter().any(|u| dominated(ssa, u.op)) {
                continue;
            }
            let value = if w == 1 {
                Attribute::Bool(k & 1 == 1)
            } else {
                let k = if w >= 64 { k as i64 } else { ((k << (64 - w)) as i64) >> (64 - w) };
                Attribute::Int { lit: Str::from(alloc::format!("{k}")), ty: Some(mlircontext::IntoStatic::into_static(ty.clone())) }
            };
            let mut b = Build::new(ssa, self.cx.dialects());
            let c = b.value(&llvm::ConstantOp { value, res: mlircontext::IntoStatic::into_static(ty), ..Default::default() }, At::Start(tb));
            let at = |ssa: &SsaCfg<'_>, o: OpId| o != ssa.value(c).defining_op().expect("constant") && dominated(ssa, o);
            let uses: Vec<_> = ssa.value(v).uses().iter().map(|u| u.op).filter(|&o| at(ssa, o)).collect();
            ssa.value_mut(v).replace_uses_if(c, |u| uses.contains(&u.op));
        }
    }

    /// 地址逃逸了的 `alloca`（不在这里的 `alloca` 只被读写与 `getelementptr` 用到）
    fn escaped_allocas(&self, ssa: &SsaCfg<'_>, r: RegionId) -> IdSet<ValueId> {
        let mut escaped = IdSet::default();
        for &b in ssa.region(r).blocks() {
            for o in ssa.block(b).ops() {
                if !ssa.op(o).is::<llvm::AllocaOp>() {
                    continue;
                }
                let a = ssa.op(o).result(0);
                let mut work = vec![a];
                let mut esc = false;
                while let Some(v) = work.pop() {
                    for u in ssa.value(v).uses() {
                        if let Some(g) = ssa.op(u.op).get::<llvm::GEPOp>() {
                            if g.base == v && !g.dynamic_indices.contains(&v) {
                                work.push(ssa.op(u.op).result(0));
                                continue;
                            }
                        } else if let Some(l) = ssa.op(u.op).get::<llvm::LoadOp>() {
                            if l.addr == v {
                                continue;
                            }
                        } else if let Some(s) = ssa.op(u.op).get::<llvm::StoreOp>() {
                            if s.addr == v && s.value != v {
                                continue;
                            }
                        }
                        esc = true;
                    }
                }
                if esc {
                    escaped.insert(a);
                }
            }
        }
        escaped
    }

    /// op 的写（不写为空）
    fn clobber(&self, ssa: &SsaCfg<'_>, mem: &Mem<'_>, o: OpId) -> Vec<Clobber> {
        if let Some(l) = ssa.op(o).get::<llvm::LoadOp>() {
            return if l.volatile_ || l.ordering.is_some() { vec![Clobber::Escaped] } else { Vec::new() };
        }
        if let Some(s) = ssa.op(o).get::<llvm::StoreOp>() {
            if s.volatile_ || s.ordering.is_some() {
                return vec![Clobber::Escaped];
            }
            return vec![Clobber::At(mem.loc(ssa, s.addr, ssa.value(s.value).ty()))];
        }
        let data = ssa.op(o).data();
        if self.ctx.has_trait(data, Traits::NO_MEMORY_EFFECT) {
            return Vec::new();
        }
        match self.gvn.effects.of(self.ctx, ssa, o) {
            Some(es) => es
                .iter()
                .filter(|e| matches!(e.kind, EffectKind::Write | EffectKind::Free) && e.resource == Resource::Memory)
                .map(|e| match e.on {
                    Some(v) => Clobber::At(Loc { base: mem.loc(ssa, v, ssa.value(v).ty()).base, off: None, size: None }),
                    None => Clobber::Escaped,
                })
                .collect(),
            None => vec![Clobber::Escaped],
        }
    }

    fn block_clobbers(&self, ssa: &SsaCfg<'_>, mem: &Mem<'_>, b: BlockId) -> Vec<Clobber> {
        ssa.block(b).ops().flat_map(|o| self.clobber(ssa, mem, o)).collect()
    }

    /// 块里自上而下：删冗余读、记下读写的值
    fn loads(&self, ssa: &mut SsaCfg<'_>, mem: &Mem<'_>, b: BlockId, known: &mut Vec<Known>) {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for o in ops {
            if let Some(l) = ssa.op(o).get::<llvm::LoadOp>()
                && !l.volatile_
                && l.ordering.is_none()
            {
                let loc = mem.loc(ssa, l.addr, &l.res);
                let res = ssa.op(o).result(0);
                let hit = known.iter().rev().find(|k| (k.ptr == l.addr || same_loc(&k.loc, &loc)) && ssa.value(k.val).ty() == &l.res).map(|k| k.val);
                match hit {
                    Some(v) => {
                        ssa.value_mut(res).replace_all_uses(v);
                        ssa.op_mut(o).erase();
                    }
                    None => known.push(Known { ptr: l.addr, loc, val: res }),
                }
                continue;
            }
            for cl in self.clobber(ssa, mem, o) {
                mem.forget(known, &cl);
            }
            if let Some(s) = ssa.op(o).get::<llvm::StoreOp>()
                && !s.volatile_
                && s.ordering.is_none()
            {
                let loc = mem.loc(ssa, s.addr, ssa.value(s.value).ty());
                known.push(Known { ptr: s.addr, loc, val: s.value });
            }
        }
    }
}

/// 支配树（先序区间）
struct Tree<'b> {
    blocks: &'b [BlockId],
    pre: Vec<usize>,
    post: Vec<usize>,
}

impl Tree<'_> {
    fn index(&self, b: BlockId) -> Option<usize> {
        self.blocks.iter().position(|&x| x == b)
    }

    fn dominates(&self, a: usize, b: usize) -> bool {
        self.pre[a] != usize::MAX && self.pre[b] != usize::MAX && self.pre[a] <= self.pre[b] && self.pre[b] < self.post[a]
    }
}

/// 从 `d` 末尾到 `b` 开头的路径上经过的块（不含 `d`；`b` 在不经过 `d` 的环里时含 `b`）
fn paths_between(preds: &[Vec<usize>], d: usize, b: usize) -> Vec<usize> {
    let mut seen = vec![false; preds.len()];
    let mut out = Vec::new();
    let mut work: Vec<usize> = preds[b].clone();
    while let Some(p) = work.pop() {
        if p == d || seen[p] {
            continue;
        }
        seen[p] = true;
        out.push(p);
        work.extend(preds[p].iter().copied());
    }
    out
}

/// 地址分析
struct Mem<'m> {
    bits: u32,
    /// 函数参数
    args: &'m [ValueId],
    /// 逃逸了的 `alloca`
    escaped: &'m IdSet<ValueId>,
}

impl Mem<'_> {
    /// 地址 `p` 处类型为 `ty` 的位置
    fn loc(&self, ssa: &SsaCfg<'_>, mut p: ValueId, ty: &Type<'_>) -> Loc {
        let mut off = Some(0i64);
        while let Some(g) = ssa.value(p).defining::<llvm::GEPOp>() {
            off = match (off, gep_offset(ssa, &g, self.bits)) {
                (Some(a), Some(d)) => a.checked_add(d),
                _ => None,
            };
            p = g.base;
        }
        let base = if ssa.value(p).defining::<llvm::AllocaOp>().is_some() {
            Base::Alloca(p)
        } else if let Some(a) = ssa.value(p).defining::<llvm::AddressOfOp>() {
            match &a.global_name {
                Attribute::SymbolRef(path) => Base::Global(Str::from(path.iter().map(|s| s.trim_matches('"')).collect::<Vec<_>>().join("::"))),
                _ => Base::Other(p),
            }
        } else if matches!(ssa.value(p).def(), Def::Arg(..)) && self.args.contains(&p) {
            Base::Arg(p)
        } else {
            Base::Other(p)
        };
        Loc { base, off, size: LlvmTy::of_xlen(ty, self.bits).map(|t| t.size()) }
    }

    /// `a` 与 `b` 可能重叠
    fn may_alias(&self, a: &Loc, b: &Loc) -> bool {
        if a.base == b.base {
            return match (a.off, a.size, b.off, b.size) {
                (Some(x), Some(m), Some(y), Some(n)) => x < y + n as i64 && y < x + m as i64,
                _ => true,
            };
        }
        let identified = |x: &Base| matches!(x, Base::Alloca(_) | Base::Global(_));
        match (&a.base, &b.base) {
            _ if identified(&a.base) && identified(&b.base) => false,
            (Base::Alloca(_), Base::Arg(_)) | (Base::Arg(_), Base::Alloca(_)) => false,
            // 没逃逸的 `alloca` 只经它自己的地址访问
            (Base::Alloca(x), _) | (_, Base::Alloca(x)) => self.escaped.contains(x),
            _ => true,
        }
    }

    /// 写 `cl` 之后忘掉可能被改的值
    fn forget(&self, known: &mut Vec<Known>, cl: &Clobber) {
        known.retain(|k| match cl {
            Clobber::At(l) => !self.may_alias(&k.loc, l),
            Clobber::Escaped => matches!(k.loc.base, Base::Alloca(a) if !self.escaped.contains(&a)),
        });
    }
}

/// 两个位置相同（同一基对象、同一常量偏移）
fn same_loc(a: &Loc, b: &Loc) -> bool {
    a.base == b.base && a.off.is_some() && a.off == b.off
}

/// 整数常量（`llvm.mlir.constant`）的值（`i1` 的 `true` 为 1）
fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<u64> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    match &c.value {
        Attribute::Bool(b) => Some(u64::from(*b)),
        Attribute::Int { lit, .. } => match lit.trim() {
            "true" => Some(1),
            "false" => Some(0),
            s => parse_int(s).map(|x| x as u64),
        },
        _ => None,
    }
}

/// 比较的取值域
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Domain {
    /// `eq` / `ne`：两种都适用
    Any,
    Signed,
    Unsigned,
}

/// 两个操作数的大小关系：小于 1、等于 2、大于 4
const LT: u8 = 1;
const EQ: u8 = 2;
const GT: u8 = 4;

/// 比较为真时 `lhs` 与 `rhs` 可能的大小关系
fn orderings(p: ICmpPredicate) -> (Domain, u8) {
    match p {
        ICmpPredicate::Eq => (Domain::Any, EQ),
        ICmpPredicate::Ne => (Domain::Any, LT | GT),
        ICmpPredicate::Slt => (Domain::Signed, LT),
        ICmpPredicate::Sle => (Domain::Signed, LT | EQ),
        ICmpPredicate::Sgt => (Domain::Signed, GT),
        ICmpPredicate::Sge => (Domain::Signed, GT | EQ),
        ICmpPredicate::Ult => (Domain::Unsigned, LT),
        ICmpPredicate::Ule => (Domain::Unsigned, LT | EQ),
        ICmpPredicate::Ugt => (Domain::Unsigned, GT),
        ICmpPredicate::Uge => (Domain::Unsigned, GT | EQ),
    }
}

/// 操作数互换后的大小关系
const fn mirror(o: u8) -> u8 {
    (o & EQ) | ((o & LT) << 2) | ((o & GT) >> 2)
}

/// 不超过 64 位的整数类型的位宽
fn width(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } if (1..=64).contains(width) => Some(*width),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::Dialects;
    use mlirformat::dialects::{builtin, llvm};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(GlobalValueNumbering::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 写→读转发、重复读合并；调用改不到没逃逸的槽，但会改到参数指向的内存
    #[test]
    fn redundant_loads() {
        let src = "llvm.func @g()
llvm.func @f(%p: !llvm.ptr, %x: i32) -> i32 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i32 : (i64) -> !llvm.ptr
  llvm.store %x, %a : i32, !llvm.ptr
  %0 = llvm.load %p : !llvm.ptr -> i32
  %1 = llvm.load %p : !llvm.ptr -> i32
  llvm.call @g() : () -> ()
  %2 = llvm.load %a : !llvm.ptr -> i32
  %3 = llvm.load %p : !llvm.ptr -> i32
  %4 = llvm.add %0, %1 : i32
  %5 = llvm.add %4, %2 : i32
  %6 = llvm.add %5, %3 : i32
  llvm.return %6 : i32
}
";
        let out = run(src);
        assert_eq!(out.matches("llvm.load").count(), 2, "{out}");
        assert!(out.contains("llvm.add %0, %0"), "{out}");
        assert!(out.contains(", %arg1 : i32"), "{out}");
    }

    /// 跨块：路径上有写就不转发
    #[test]
    fn clobber_on_path() {
        let src = "llvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %c: i1) -> i32 {
  %0 = llvm.load %p : !llvm.ptr -> i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  %k = llvm.mlir.constant(7 : i32) : i32
  llvm.store %k, %q : i32, !llvm.ptr
  llvm.br ^bb2
^bb2:
  %1 = llvm.load %p : !llvm.ptr -> i32
  %2 = llvm.add %0, %1 : i32
  llvm.return %2 : i32
}
";
        let out = run(src);
        assert_eq!(out.matches("llvm.load").count(), 2, "{out}");
    }

    /// 分支条件传播：`icmp eq x, 3` 的真边里 `x` 是 3，蕴含的比较与同一条件的分支折掉
    #[test]
    fn branch_facts() {
        let src = "llvm.func @f(%x: i64, %y: i64) -> i64 {
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %0 = llvm.icmp \"eq\" %x, %c3 : i64
  llvm.cond_br %0, ^bb1, ^bb2
^bb1:
  %1 = llvm.mul %x, %y : i64
  llvm.return %1 : i64
^bb2:
  %2 = llvm.icmp \"ult\" %x, %y : i64
  llvm.cond_br %2, ^bb3, ^bb4
^bb3:
  %3 = llvm.icmp \"ule\" %x, %y : i64
  %4 = llvm.zext %3 : i1 to i64
  llvm.return %4 : i64
^bb4:
  llvm.return %y : i64
}
";
        let out = run(src);
        assert!(out.contains("llvm.mul %arg1, %"), "{out}");
        assert!(!out.contains("\"ule\""), "{out}");
    }

    /// 求最大元素：`load p`（p 是循环头的块参数，回边传 `select c, p, q`）沿块参数带过来，每圈只读一次；入口补读
    #[test]
    fn load_through_select_phi() {
        let src = r#"llvm.func @f(%base: !llvm.ptr, %n: i64) -> i32 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%base, %c0 : !llvm.ptr, i64)
^bb1(%best: !llvm.ptr, %i: i64):
  %q = llvm.getelementptr %base[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %x = llvm.load %q : !llvm.ptr -> i32
  %m = llvm.load %best : !llvm.ptr -> i32
  %lt = llvm.icmp "ult" %x, %m : i32
  %nb = llvm.select %lt, %best, %q : i1, !llvm.ptr
  %ni = llvm.add %i, %c1 : i64
  %go = llvm.icmp "ult" %ni, %n : i64
  llvm.cond_br %go, ^bb1(%nb, %ni : !llvm.ptr, i64), ^bb2
^bb2:
  %r = llvm.load %nb : !llvm.ptr -> i32
  llvm.return %r : i32
}
"#;
        let out = run(src);
        let body = out.split("\n^bb1(").nth(1).unwrap().split("^bb2:").next().unwrap();
        assert_eq!(body.matches("llvm.load").count(), 1, "{out}");
        assert_eq!(out.split("\n^bb1(").next().unwrap().matches("llvm.load").count(), 1, "{out}");
    }
}
