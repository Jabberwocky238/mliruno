//! `Sccp`：稀疏条件常量传播（MLIR 的 `-sccp`，`SCCP.cpp` + `DeadCodeAnalysis` + `SparseConstantPropagation`）。
//!
//! 分析（Wegman–Zadeck）：每个值的格是"未知 → 常量（值 + 折出它的方言）→ 不定"，只往上走；块分"活 / 没到"。
//! - pass 所在 op 各 region 的入口块是活的，入口块参数不定。
//! - 活块里的 op：
//!   - 分支（登记了"分支"行为）：操作数都已知时，按常量确定走哪个后继（定不了就全走）；去到的块变活，
//!     块参数并上传过去的操作数。没登记的带后继的 op：后继全活，块参数不定。
//!   - 带 region、登记了"region 分支"：操作数都已知时，按常量确定进哪些 region / 直接回到 op 之后，后继输入并上
//!     传过去的值；不是后继输入的块参数 / 结果（如 `scf.for` 的归纳变量）不定。region 里登记了的终结符同样处理。
//!     没登记的带 region 的 op：各 region 入口块活、入口块参数不定，结果不定。
//!   - 其余有结果的 op：操作数都已知时，用各操作数的常量折叠（不改 IR）：折成常量的结果为该常量，折成已有值的
//!     结果随那个值；折不动的结果不定。
//! - 值变了，活块里用到它的 op 重新看。
//!
//! 改写（同上游 `rewrite`）：按块（先外后内）逐个 op，常量结果换成物化出的常量（放在最近的隔离 op 入口块开头，
//! 同方言、同值、同类型的只做一个；后做的放在前面），结果全换掉且可以删的 op 删掉；块参数同样换。不删死块。

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, BlockId, Context, IdMap, IdSet, OpId, Traits, Type, ValueId};
use mlirformat::{At, Dialects, SsaCfg, SymbolOp, SymbolTables, SymbolVisibility, Table};

use super::symbol_dce::attr_refs;
use crate::behaviors::MemEffects;
use crate::{Behaviors, BranchCx, Folded, Pass, PassCx, PassError, Point, Successor};

/// 稀疏条件常量传播
pub struct Sccp {
    behaviors: Behaviors,
}

impl Default for Sccp {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Sccp {
    pub fn new() -> Self {
        Self::default()
    }

    /// 行为表：外部方言在这里登记折叠、跳转、region 分支，sccp 才看得懂它们的 op
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }
}

impl Pass for Sccp {
    fn name(&self) -> &str {
        "sccp"
    }

    /// 顶层没有 module 时也要包一层，才能跨函数传播
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let lat = {
            let mut s = Solver { ctx, b: &self.behaviors, ssa, lat: IdMap::default(), live: IdSet::default(), work: Vec::new(), known: IdSet::default(), root: None, callers: IdMap::default(), symbols: Table::symbols(), tables: SymbolTables::new() };
            s.run(op);
            s.lat
        };
        Rewrite { ctx, dialects: cx.dialects(), b: &self.behaviors, root: op, lat, made: IdMap::default() }.run(ssa, op);
        Ok(())
    }
}

/// 可达性分析的结果（上游 `DeadCodeAnalysis` + `SparseConstantPropagation`），给 `remove-dead-values` 用
pub(super) struct Reach {
    /// 活块
    pub(super) live: IdSet<BlockId>,
    /// 调用点都已知的函数（private、带函数体、符号只被 `func.call` 用）
    pub(super) known: IdSet<OpId>,
    /// `root` 之下各 `func.call`（不论死活）→ 被调的带函数体的 `func.func`
    pub(super) calls: IdMap<OpId, OpId>,
}

impl Sccp {
    /// 求 `root` 之下的可达性（不改 IR）
    pub(super) fn reach(&self, ctx: &Context, ssa: &SsaCfg<'_>, root: OpId) -> Reach {
        let mut s = Solver { ctx, b: &self.behaviors, ssa, lat: IdMap::default(), live: IdSet::default(), work: Vec::new(), known: IdSet::default(), root: None, callers: IdMap::default(), symbols: Table::symbols(), tables: SymbolTables::new() };
        s.run(root);
        let calls: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::Call>()).collect();
        let calls = calls.into_iter().filter_map(|c| Some((c, s.callee(c)?))).collect();
        Reach { live: s.live, known: s.known, calls }
    }
}

/// 值的格（没在表里 = 未知）
#[derive(Clone, PartialEq)]
enum Lat {
    /// 常量：值，折出它的方言
    Const(Attribute<'static>, String),
    /// 不定
    Over,
}

fn dialect_of(ssa: &SsaCfg<'_>, op: OpId) -> String {
    let name = ssa.op(op).name();
    String::from(name.split_once('.').map_or(name, |(d, _)| d))
}

struct Solver<'s, 'a> {
    ctx: &'s Context,
    b: &'s Behaviors,
    ssa: &'s SsaCfg<'a>,
    lat: IdMap<ValueId, Lat>,
    /// 活块
    live: IdSet<BlockId>,
    work: Vec<OpId>,
    /// 调用点都已知的函数（private、符号只被 `func.call` 用）：入口块参数并上各调用点的实参
    known: IdSet<OpId>,
    root: Option<OpId>,
    /// 函数 → 活的调用点
    callers: IdMap<OpId, Vec<OpId>>,
    /// 带符号的 op
    symbols: Table<dyn SymbolOp>,
    /// 按符号表 op 缓存的"名字 → 符号"（求解时 IR 不变）
    tables: SymbolTables,
}

impl<'s, 'a> Solver<'s, 'a> {
    fn run(&mut self, root: OpId) {
        let ssa = self.ssa;
        self.root = Some(root);
        self.known = known_callables(self.ctx, &self.symbols, ssa, root);
        for &r in ssa.op(root).regions() {
            if let Some(&entry) = ssa.region(r).blocks().first() {
                self.over_all(ssa.block(entry).args());
                self.mark_live(entry);
            }
        }
        while let Some(o) = self.work.pop() {
            if ssa.op(o).exists() {
                self.visit(o);
            }
        }
    }

    fn konst(&self, v: ValueId) -> Option<Attribute<'static>> {
        match self.lat.get(&v)? {
            Lat::Const(a, _) => Some(a.clone()),
            Lat::Over => None,
        }
    }

    fn known(&self, o: OpId) -> bool {
        self.ssa.op(o).operands().iter().all(|v| self.lat.contains_key(v))
    }

    fn mark_live(&mut self, b: BlockId) {
        if self.live.insert(b) {
            self.work.extend(self.ssa.block(b).ops());
        }
    }

    /// `v` 的格并上 `new`；变了就把活块里用到它的 op 放回工作表
    fn join(&mut self, v: ValueId, new: Lat) {
        let next = match self.lat.get(&v) {
            None => new,
            Some(Lat::Over) => return,
            Some(old) if *old == new => return,
            Some(_) => Lat::Over,
        };
        self.lat.insert(v, next);
        for u in self.ssa.value(v).uses() {
            if self.ssa.op(u.op).parent_block().is_some_and(|b| self.live.contains(&b)) {
                self.work.push(u.op);
            }
        }
    }

    fn over_all(&mut self, vs: &[ValueId]) {
        for &v in vs {
            self.join(v, Lat::Over);
        }
    }

    /// `to` 并上 `from` 的格（`from` 未知时不动）
    fn copy(&mut self, to: ValueId, from: ValueId) {
        if let Some(l) = self.lat.get(&from).cloned() {
            self.join(to, l);
        }
    }

    fn visit(&mut self, o: OpId) {
        let ssa = self.ssa;
        if !ssa.op(o).successors().is_empty() {
            return self.visit_branch(o);
        }
        if self.known.contains(&o) {
            // 调用点都已知的函数：有活的调用点时才进入
            return;
        }
        if !ssa.op(o).regions().is_empty() {
            return self.visit_region_op(o);
        }
        match ssa.op(o).name() {
            "func.call" => return self.visit_call(o),
            "func.return" => return self.visit_return(o),
            _ => {}
        }
        if let Some(parent) = ssa.op(o).parent_op()
            && self.b.region().is_terminator(ssa, o)
        {
            return self.visit_region_terminator(parent, o);
        }
        if ssa.op(o).results().is_empty() || !self.known(o) {
            return;
        }
        let held: Vec<Option<Attribute<'static>>> = ssa.op(o).operands().iter().map(|&v| self.konst(v)).collect();
        let consts: Vec<Option<&Attribute<'_>>> = held.iter().map(Option::as_ref).collect();
        let results = ssa.op(o).results();
        match self.b.fold().fold_with(self.ctx, ssa, o, &consts) {
            Some(rs) if rs.len() == results.len() => {
                let dialect = dialect_of(ssa, o);
                for (&r, f) in results.iter().zip(rs) {
                    match f {
                        Folded::Attr(a) => self.join(r, Lat::Const(a, dialect.clone())),
                        Folded::Value(v) => self.copy(r, v),
                    }
                }
            }
            _ => self.over_all(results),
        }
    }

    /// `func.call`：被调者是本 pass 范围内带函数体的 `func.func` 时，结果并上它各个 `func.return` 的操作数；
    /// 被调者调用点都已知时，入口块参数并上实参、入口块变活。否则结果不定
    fn visit_call(&mut self, call: OpId) {
        let ssa = self.ssa;
        let Some(f) = self.callee(call) else { return self.over_all(ssa.op(call).results()) };
        let callers = self.callers.entry(f).or_default();
        if !callers.contains(&call) {
            callers.push(call);
            // 已经看过的 return 要再看一遍，把值传给这个新调用点
            for &r in ssa.op(f).regions() {
                for &b in ssa.region(r).blocks() {
                    if self.live.contains(&b) {
                        self.work.extend(ssa.block(b).last_op());
                    }
                }
            }
        }
        if self.known.contains(&f) {
            let Some(&entry) = ssa.op(f).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return };
            for (&a, &v) in ssa.block(entry).args().iter().zip(ssa.op(call).operands()) {
                self.copy(a, v);
            }
            self.mark_live(entry);
        }
    }

    /// `func.return`：把操作数并到所在函数各活调用点的结果上
    fn visit_return(&mut self, ret: OpId) {
        let ssa = self.ssa;
        let Some(f) = ssa.op(ret).parent_op() else { return };
        let Some(callers) = self.callers.get(&f).cloned() else { return };
        for c in callers {
            for (&r, &v) in ssa.op(c).results().iter().zip(ssa.op(ret).operands()) {
                self.copy(r, v);
            }
        }
    }

    /// `func.call` 的被调者：本 pass 所在符号表里带函数体的 `func.func`
    fn callee(&mut self, call: OpId) -> Option<OpId> {
        let ssa = self.ssa;
        let o = ssa.op(call).data();
        let Some(Attribute::SymbolRef(path)) = o.prop_or_attr(ssa.interners(), "callee") else { return None };
        let [name] = path.as_slice() else { return None };
        let f = self.tables.lookup_near(self.ctx, &self.symbols, ssa, call, name)?;
        let body = ssa.op(f).regions().first().is_some_and(|&r| !ssa.region(r).blocks().is_empty());
        (ssa.op(f).is::<mlirformat::dialects::func::FuncOp>() && body && self.in_scope(f)).then_some(f)
    }

    /// `op` 在本 pass 范围内（pass 所在 op 之下）
    fn in_scope(&self, op: OpId) -> bool {
        self.ssa.op(op).ancestors().any(|p| Some(p) == self.root)
    }

    /// 带后继的终结符
    fn visit_branch(&mut self, o: OpId) {
        let ssa = self.ssa;
        let succs = ssa.op(o).successors();
        if !self.b.branch().is_branch(ssa, o) {
            for &s in succs {
                self.over_all(ssa.block(s).args());
                self.mark_live(s);
            }
            return;
        }
        if !self.known(o) {
            return;
        }
        let taken = self.b.branch().taken_successor(ssa, o, &|v| self.konst(v));
        let which: Vec<usize> = match taken {
            Some(i) if i < succs.len() => alloc::vec![i],
            _ => (0..succs.len()).collect(),
        };
        for i in which {
            let dest = succs[i];
            let args = ssa.block(dest).args();
            match self.b.branch().operands(ssa, o, i) {
                Some(vs) => {
                    for (k, &a) in args.iter().enumerate() {
                        match vs.get(k) {
                            Some(&v) => self.copy(a, v),
                            None => self.join(a, Lat::Over),
                        }
                    }
                }
                None => self.over_all(args),
            }
            self.mark_live(dest);
        }
    }

    /// 带 region 的 op
    fn visit_region_op(&mut self, o: OpId) {
        let ssa = self.ssa;
        let konst = |v| self.konst(v).map(Cow::Owned);
        let succs = match self.b.region().successors(&BranchCx::new(ssa, &konst, true), o, Point::Parent) {
            Some(s) => s,
            None => {
                // 没登记：各 region 入口块活、入口块参数不定，结果不定
                for &r in ssa.op(o).regions() {
                    if let Some(&entry) = ssa.region(r).blocks().first() {
                        self.over_all(ssa.block(entry).args());
                        self.mark_live(entry);
                    }
                }
                return self.over_all(ssa.op(o).results());
            }
        };
        if !self.known(o) {
            return;
        }
        for to in succs {
            self.flow(o, Point::Parent, to);
        }
    }

    /// region 里登记了的终结符
    fn visit_region_terminator(&mut self, parent: OpId, t: OpId) {
        if !self.known(t) {
            return;
        }
        let ssa = self.ssa;
        let konst = |v| self.konst(v).map(Cow::Owned);
        let Some(succs) = self.b.region().successors(&BranchCx::new(ssa, &konst, true), parent, Point::Terminator(t)) else { return };
        for to in succs {
            self.flow(parent, Point::Terminator(t), to);
        }
    }

    /// 从 `from` 去 `to`：去到的 region 入口块变活；后继输入并上传过去的值，其余块参数 / 结果不定
    fn flow(&mut self, op: OpId, from: Point, to: Successor) {
        let ssa = self.ssa;
        let rt = self.b.region();
        let targets: &[ValueId] = match to {
            Successor::Region(i) => {
                let Some(&entry) = ssa.op(op).regions().get(i).and_then(|&r| ssa.region(r).blocks().first()) else { return };
                self.mark_live(entry);
                ssa.block(entry).args()
            }
            Successor::Parent => ssa.op(op).results(),
        };
        let range = rt.input_range(ssa, op, to).unwrap_or(0..0);
        for (k, &v) in targets.iter().enumerate() {
            if !range.contains(&k) {
                self.join(v, Lat::Over);
            }
        }
        let inputs = &targets[range.start.min(targets.len())..range.end.min(targets.len())];
        match rt.successor_operands(ssa, op, from, to) {
            Some((owner, ops)) => {
                for (k, &input) in ops.zip(inputs) {
                    self.copy(input, ssa.op(owner).operand(k));
                }
            }
            None => self.over_all(inputs),
        }
    }
}

/// 调用点都已知的函数（MLIR `DeadCodeAnalysis::initializeSymbolCallables` + `SymbolTable::walkSymbolTables`）：
/// 各符号表里带函数体、不是 public 的 `func.func`，所在符号表的符号用处都看得见，且它的符号除了 `func.call` 以外没人引用。
/// 用处看得见：pass 所在 op 是最外层；或者某层外层（含自身）符号表没有名字或是 private；或者某层外层不是符号表
fn known_callables(ctx: &Context, symbols: &Table<dyn SymbolOp>, ssa: &SsaCfg<'_>, root: OpId) -> IdSet<OpId> {
    let mut out = IdSet::default();
    walk_tables(ctx, symbols, ssa, root, ssa.op(root).parent_op().is_none(), &mut out);
    out
}

fn walk_tables(ctx: &Context, symbols: &Table<dyn SymbolOp>, ssa: &SsaCfg<'_>, op: OpId, mut visible: bool, out: &mut IdSet<OpId>) {
    let o = ssa.op(op).data();
    let table = ctx.has_trait(o, Traits::SYMBOL_TABLE);
    if table {
        let r = ssa.op(op);
        visible |= symbols.symbol_name(r).is_none() || symbols.symbol_visibility(r) == Some(SymbolVisibility::Private);
    } else {
        visible = true;
    }
    for &r in ssa.op(op).regions() {
        for &b in ssa.region(r).blocks() {
            for x in ssa.block(b).ops() {
                walk_tables(ctx, symbols, ssa, x, visible, out);
            }
        }
    }
    if table && visible {
        table_callables(symbols, ssa, op, out);
    }
}

/// 符号表 `table` 里调用点都已知的函数
fn table_callables(symbols: &Table<dyn SymbolOp>, ssa: &SsaCfg<'_>, table: OpId, out: &mut IdSet<OpId>) {
    let Some(&r) = ssa.op(table).regions().first() else { return };
    let mut by_name: Vec<(String, OpId)> = Vec::new();
    for &b in ssa.region(r).blocks() {
        for f in ssa.block(b).ops() {
            let body = ssa.op(f).regions().first().is_some_and(|&r| !ssa.region(r).blocks().is_empty());
            if ssa.op(f).is::<mlirformat::dialects::func::FuncOp>() && body && symbols.symbol_visibility(ssa.op(f)).unwrap_or_default() != SymbolVisibility::Public
                && let Some(n) = symbols.symbol_name(ssa.op(f))
            {
                by_name.push((n, f));
            }
        }
    }
    if by_name.is_empty() {
        return;
    }
    // 符号表里除调用以外的引用（路径上任何一段同名都算，从严）
    let mut refs = Vec::new();
    for o in ssa.op(table).preorder().skip(1) {
        if ssa.op(o).is::<mlirformat::dialects::func::Call>() {
            continue;
        }
        let op = ssa.op(o).data();
        for (_, v) in op.prop_list(ssa.interners()) {
            attr_refs(v, &mut refs);
        }
        for (_, v) in op.attr_list(ssa.interners()) {
            attr_refs(v, &mut refs);
        }
    }
    for (n, f) in by_name {
        if !refs.iter().any(|p| p.contains(&n)) {
            out.insert(f);
        }
    }
}

/// 改写：常量换成物化出的常量 op
struct Rewrite<'s, 'a> {
    ctx: &'s Context,
    dialects: &'s Dialects,
    b: &'s Behaviors,
    root: OpId,
    lat: IdMap<ValueId, Lat>,
    /// 插入块 → 做过的常量（方言, 值, 类型, 结果）
    made: IdMap<BlockId, Vec<(String, Attribute<'static>, Type<'a>, ValueId)>>,
}

impl<'s, 'a> Rewrite<'s, 'a> {
    fn run(&mut self, ssa: &mut SsaCfg<'a>, root: OpId) {
        let mut work: Vec<BlockId> = Vec::new();
        let push = |ssa: &SsaCfg<'a>, o: OpId, work: &mut Vec<BlockId>| {
            for &r in ssa.op(o).regions() {
                work.extend(ssa.region(r).blocks().iter().rev());
            }
        };
        push(ssa, root, &mut work);
        while let Some(b) = work.pop() {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            for o in ops {
                if !ssa.op(o).exists() {
                    continue;
                }
                let results = ssa.op(o).results().to_vec();
                let mut all = !results.is_empty();
                for r in results {
                    all &= self.replace(ssa, r, b);
                }
                if all && self.dialects.would_be_trivially_dead(self.ctx, ssa, o) {
                    ssa.op_mut(o).erase();
                    continue;
                }
                push(ssa, o, &mut work);
            }
            for a in ssa.block(b).args().to_vec() {
                self.replace(ssa, a, b);
            }
        }
    }

    /// 块 `b` 外面最近的隔离 op（或 pass 所在的 op）第一个 region 的入口块
    fn insertion_block(&self, ssa: &SsaCfg<'_>, mut b: BlockId) -> Option<BlockId> {
        loop {
            let op = ssa.region(ssa.block(b).parent()?).parent()?;
            if op == self.root || self.ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                return ssa.region(*ssa.op(op).regions().first()?).blocks().first().copied();
            }
            b = ssa.op(op).parent_block()?;
        }
    }

    /// 把常量值 `v` 换成物化出的常量（`at`：`v` 所在的块，用来找插入块）；换了返回 `true`
    fn replace(&mut self, ssa: &mut SsaCfg<'a>, v: ValueId, at: BlockId) -> bool {
        let Some(Lat::Const(a, dialect)) = self.lat.get(&v) else { return false };
        let Some(ib) = self.insertion_block(ssa, at) else { return false };
        let ty_id = ssa.value(v).ty_id();
        let ty = ssa.value(v).ty().clone();
        let made = self.made.entry(ib).or_default();
        let c = match made.iter().find(|m| m.0 == *dialect && m.1 == *a && m.2 == ty) {
            Some(m) => m.3,
            None => {
                let Some((name, st)) = self.b.fold().materialize(ssa, dialect, a, ty_id) else { return false };
                let c = self.dialects.create_state(ssa, name, st, At::Start(ib));
                if !self.ctx.has_trait(ssa.op(c).data(), Traits::CONSTANT_LIKE) || ssa.op(c).results().len() != 1 {
                    ssa.op_mut(c).erase();
                    return false;
                }
                let r = ssa.op(c).result(0);
                made.push((dialect.clone(), a.clone(), ty, r));
                r
            }
        };
        if c != v {
            ssa.value_mut(v).replace_all_uses(c);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Arith));
        ds.add(dialect!(Cf));
        ds.add(dialect!(Scf));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Sccp::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 与 `mlir-opt --sccp` 的输出一致：只走一条边的分支、块参数、跨函数（private 函数的实参与返回值）、
    /// scf.if 两边不同的值不定；新做的常量放在函数入口块开头（后做的在前），原来的常量删掉
    #[test]
    fn matches_mlir_opt() {
        let src = r#"module {
  func.func private @callee(%a: i32) -> i32 {
    %c = arith.constant 2 : i32
    %r = arith.muli %a, %c : i32
    return %r : i32
  }
  func.func @f(%x: i32, %p: i1) -> (i32, i32, i32) {
    %t = arith.constant true
    %one = arith.constant 1 : i32
    %five = arith.constant 5 : i32
    cf.cond_br %t, ^b1, ^b2(%x : i32)
  ^b1:
    cf.br ^b2(%one : i32)
  ^b2(%v: i32):
    %s = arith.addi %v, %five : i32
    %k = func.call @callee(%five) : (i32) -> i32
    %y = scf.if %p -> i32 {
      scf.yield %s : i32
    } else {
      %z = arith.subi %k, %five : i32
      cf.assert %p, "x"
      scf.yield %z : i32
    }
    return %s, %k, %y : i32, i32, i32
  }
}
"#;
        let want = r#"module {
  func.func private @callee(%arg0: i32) -> i32 {
    %c5_i32 = arith.constant 5 : i32
    %c10_i32 = arith.constant 10 : i32
    %c2_i32 = arith.constant 2 : i32
    return %c10_i32 : i32
  }
  func.func @f(%arg0: i32, %arg1: i1) -> (i32, i32, i32) {
    %c10_i32 = arith.constant 10 : i32
    %c6_i32 = arith.constant 6 : i32
    %c5_i32 = arith.constant 5 : i32
    %c1_i32 = arith.constant 1 : i32
    %true = arith.constant true
    cf.cond_br %true, ^bb1, ^bb2(%arg0 : i32)
  ^bb1:  // pred: ^bb0
    cf.br ^bb2(%c1_i32 : i32)
  ^bb2(%0: i32):  // 2 preds: ^bb0, ^bb1
    %1 = call @callee(%c5_i32) : (i32) -> i32
    %2 = scf.if %arg1 -> (i32) {
      scf.yield %c6_i32 : i32
    } else {
      cf.assert %arg1, "x"
      scf.yield %c5_i32 : i32
    }
    return %c6_i32, %c10_i32, %2 : i32, i32, i32
  }
}
"#;
        assert_eq!(run(src), want);
    }
}
