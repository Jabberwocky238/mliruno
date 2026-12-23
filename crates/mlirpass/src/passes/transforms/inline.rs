//! `Inline`：把函数调用就地展开（MLIR 的 `-inline`，`Inliner.cpp` / `InliningUtils.cpp`）。
//!
//! - 调用图：节点是有函数体的 `func.func` / `llvm.func`，边是其中（不进入嵌套的函数）的 `func.call` / 直接 `llvm.call`。按强连通分量自底向上处理
//!   （先处理被调者）。每个分量反复做"整理 → 内联"，直到没有可内联的调用或做满 `max-iterations` 轮；整理就是对
//!   分量里的每个函数跑缺省管线（`default-pipeline`，缺省 `canonicalize`，可以为空）。
//! - 不内联：调用是终结符；被调者调用它自己或调用者（递归）；被调者是调用的祖先；被调者有多个块而调用者所在的
//!   region 只允许一个块；超出 `inlining-threshold`（被调者 op 数 / 调用者 op 数的百分比，缺省不限）；
//!   `no_inline`；参数类型对不上；被调者里有不能内联的 op（见 [`InlineTable`]）。
//! - 内联历史：内联后新出现的调用记下"来自哪个被调者"，同一条链上不再内联同一个被调者，免得无限展开。
//! - 可丢弃的函数（`private`，且不被符号表层的其它 op 引用）引用数降到 0 就删掉（最后统一删）。`llvm.func` 的
//!   `private` / `internal` 链接也算可丢弃（mliruno 扩展：同 LLVM 的 GlobalDCE，上游只看 `sym_visibility`）。
//! - `llvm.func`（MLIR `LLVMInlinerInterface`）：变参、带 `personality` / `garbageCollector` / `noduplicate` /
//!   `returns_twice`、参数带 `inalloca`、调用带 op bundle 的不内联；`byval` 参数在调用者入口块建 `llvm.alloca` 并 `memcpy` 过去
//!   （被调者只读参数内存且对齐够时直接用原指针，必要时提高原 `llvm.alloca` 的对齐；上游 `handleByValArgument`）；被调者入口块里常量大小的 `llvm.alloca`
//!   挪到调用者入口块开头，其余位置的 `llvm.alloca` 不内联（上游会加 stacksave/stackrestore）；`llvm.return` 改成 `llvm.br`。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Attribute, Context, IdMap, IdSet, NamedAttr, OpId, RegionId, Str, Traits, Type, ValueId};
use mlirformat::dialects::{cf, func, llvm};
use mlirformat::dialects::dlti::DlSpec;
use mlirformat::StructParams;
use mlirformat::{At, Def, Exec, Linkage, Mapping, SsaCfg, SymbolOp, SymbolTables, SymbolVisibility, Table};

use crate::passes::conversions::Build;
use crate::alias::{size_align, MlirDefaultLayout};
use super::symbol_dce::attr_refs;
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
    /// 方言允许、但这几个 op 不能内联（含有它们的函数体整个不内联）
    denied: IdSet<String>,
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
        t.allow_ops("llvm", OpRule::Anywhere);
        // LLVMInlinerInterface：变参取参数要靠自己的栈帧；blocktag 被 blockaddress 按函数名引用
        t.deny_op("llvm.intr.vastart").deny_op("llvm.blocktag");
        for d in ["func", "scf", "linalg", "memref", "tensor", "llvm"] {
            t.accept_regions(d);
        }
        // TosaInlinerInterface：op 都能内联；接收的 region 只有 tosa.cond_if / tosa.while_loop 的（tosa 只有这两个带 region）
        t.allow_ops("tosa", OpRule::Anywhere);
        t.accept_regions("tosa");
        // MLProgramInlinerInterface：op 都能内联
        t.allow_ops("ml_program", OpRule::Anywhere);
        // QuantInlinerInterface：op 都能内联
        t.allow_ops("quant", OpRule::Anywhere);
        // AMDGPUInlinerInterface：op 都能内联
        t.allow_ops("amdgpu", OpRule::Anywhere);
        // ShardInlinerinterface：op 都能内联
        t.allow_ops("shard", OpRule::Anywhere);
        t
    }

    /// 方言 `dialect` 的 op 按 `rule` 可以内联
    pub fn allow_ops(&mut self, dialect: &str, rule: OpRule) -> &mut Self {
        self.ops.insert(String::from(dialect), rule);
        self
    }

    /// 名为 `name` 的 op 不能内联
    pub fn deny_op(&mut self, name: &str) -> &mut Self {
        self.denied.insert(String::from(name));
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
            Some(OpRule::AffineScope) => ssa.region(dest).parent().is_some_and(|p| {
                ctx.has_trait(ssa.op(p).data(), Traits::AFFINE_SCOPE) || matches!(&**ssa.op(p).data().name(), "affine.for" | "affine.parallel" | "affine.if")
            }),
        };
        let name: &str = ssa.op(op).data().name();
        legal && !self.denied.contains(name) && ssa.op(op).regions().iter().all(|&r| ssa.region(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|o| self.op_legal(ctx, ssa, o, dest))))
    }

    /// `dest` 能接收内联的函数体
    fn region_legal(&self, ssa: &SsaCfg<'_>, dest: RegionId) -> bool {
        ssa.region(dest).parent().is_some_and(|p| self.regions.contains(dialect_of(ssa, p)))
    }
}

/// op 名里的方言部分
fn dialect_of<'s>(ssa: &'s SsaCfg<'_>, op: OpId) -> &'s str {
    let name: &str = ssa.op(op).data().name();
    name.split_once('.').map_or(name, |(d, _)| d)
}

/// 函数内联
pub struct Inline {
    /// 整理时跑 canonicalize（`default-pipeline=canonicalize`，缺省）；为假时不整理（`default-pipeline=`）
    canonicalize: bool,
    max_iterations: u32,
    /// 被调者 / 调用者 op 数的百分比上限；`None` 为不限
    threshold: Option<u32>,
    /// 被调者 op 数上限（mliruno 扩展，同 LLVM 的内联代价门限）；可丢弃的被调者只剩这一处调用时放宽到 `SINGLE_USE_LIMIT`；`None` 为不限
    callee_limit: Option<usize>,
    table: InlineTable,
    /// 只内联 `alwaysinline` 的被调者（同 LLVM -O0 的 AlwaysInliner）：rustc 后端 `-Copt-level=0` 的短流水线用
    always_only: bool,
    /// 临时诊断（内联代价取证，查完连同代码删）：MLIRUNO_INLINE_STATS 时每个判定往 stderr 打一行
    stats: bool,
}

impl Default for Inline {
    fn default() -> Self {
        Self { canonicalize: true, max_iterations: 4, threshold: None, callee_limit: None, table: InlineTable::upstream(), stats: std::env::var_os("MLIRUNO_INLINE_STATS").is_some(), always_only: false }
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

    /// 被调者 op 数上限
    pub fn callee_limit(mut self, ops: Option<usize>) -> Self {
        self.callee_limit = ops;
        self
    }

    /// 只内联 `alwaysinline` 的被调者（同 LLVM -O0 的 AlwaysInliner；`#[inline(always)]`、NEON 内建这类不展开就不对的）
    pub fn always_only(mut self, on: bool) -> Self {
        self.always_only = on;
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
        if !ctx.has_trait(ssa.op(op).data(), Traits::SYMBOL_TABLE) {
            return Err(PassError::new(self.name(), alloc::format!("{} 不是符号表，不能跑 inline", ssa.op(op).data().name())).at(op));
        }
        let mut st = State { root: op, discardable: IdSet::default(), dead: IdSet::default(), symbols: Table::symbols(), tables: SymbolTables::new(), distinct_next: None, refs: None, growth: IdMap::default(), cyclic: IdSet::default(), sizes: IdMap::default(), callees: IdMap::default() };
        st.find_discardable(ctx, ssa);
        let nodes: Vec<OpId> = ssa.op(op).preorder().filter(|&o| is_node(ssa, o)).collect();
        let all = sccs(&mut st, ctx, ssa, &nodes);
        for scc in all.iter().filter(|c| c.len() > 1) {
            st.cyclic.extend(scc.iter().copied());
        }
        for scc in all {
            for _ in 0..self.max_iterations.max(1) {
                self.optimize(cx, ssa, &scc, &st, exec)?;
                if self.canonicalize {
                    // 规范化会删改 op，引用计数下次重建
                    st.refs = None;
                }
                // 整理改过分量里的函数：大小 / 调到谁的缓存作废
                for &f in &scc {
                    st.changed(f);
                }
                if !self.inline_scc(cx, ssa, &scc, &mut st) {
                    break;
                }
            }
        }
        // 最后删掉死了的函数
        for f in st.dead {
            if ssa.op(f).exists() {
                ssa.op_mut(f).erase();
            }
        }
        Ok(())
    }
}

/// 可调用 op（`func.func` / `llvm.func`）的函数体
/// （只按名字认 op、取它唯一的 region，不 `get` 出整个结构体：`llvm.func` 属性多，原来每次都克隆一遍——统筹采样 regex_lite
/// release 的 inline 里 callable_body 累计 7.7%、LLVMFuncOp::from_op 10.5%）
fn callable_body(ssa: &SsaCfg<'_>, o: OpId) -> Option<RegionId> {
    let op = ssa.op(o);
    if op.is::<func::FuncOp>() || op.is::<llvm::LLVMFuncOp>() {
        return op.regions().first().copied();
    }
    None
}

/// 调用图的节点：有函数体的 `func.func` / `llvm.func`
fn is_node(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    callable_body(ssa, o).is_some_and(|b| !ssa.region(b).blocks().is_empty())
}

/// 函数的返回：`func.return` / `llvm.return`
fn is_return(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    ssa.op(o).is::<func::Return>() || ssa.op(o).is::<llvm::ReturnOp>()
}

/// 跑一次的状态
struct State {
    root: OpId,
    /// 可丢弃的函数
    discardable: IdSet<OpId>,
    /// 已死、最后删掉的函数
    dead: IdSet<OpId>,
    /// 带符号的 op
    symbols: Table<dyn SymbolOp>,
    /// 按符号表 op 缓存的"名字 → 符号"（内联只改函数体，不增删符号；死函数最后才删）
    tables: SymbolTables,
    /// 下一个可用的 distinct 编号（第一次要用时扫一遍模块，之后递增；每次内联都扫是平方的）
    distinct_next: Option<i64>,
    /// 符号名 → 活着的 op（不在死函数里）对它的引用数：第一次要用时扫一遍模块，之后随内联、判死增量更新
    refs: Option<BTreeMap<String, usize>>,
    /// 各调用者（内联进它的节点）的（本次 pass 开始时的 op 数，现在的估计）：增长预算见 [`caller_budget`]
    growth: IdMap<OpId, (usize, usize)>,
    /// 在多个函数成环的调用图分量里的函数（互递归）
    cyclic: IdSet<OpId>,
    /// 函数的 op 数（[`count_ops`]）缓存：should_inline 每个调用点都要调用者 / 被调者的大小，每次现数是
    /// 调用点数 × 函数大小（hir-ty 单 crate inline 2832 s，op 数过 2 万的 80 次占 2408 s）。往函数里内联后作废
    sizes: IdMap<OpId, usize>,
    /// 函数体里调到的节点（[`calls_in`] 的被调者）缓存：判递归每个调用点都要扫一遍被调者。往函数里内联后作废
    callees: IdMap<OpId, Vec<OpId>>,
}

/// 调用者的增长预算（同 LLVM 内联器对调用者的增长上限）：一次 inline pass 里内联进同一个调用者的总量不超过
/// 原来的 16 倍再加 8000 个 op，且整体不超过 60000。正常函数远到不了；互递归 / 去虚化后成环的函数逐层内联会指数增长
/// （regex_lite 编译卡死、吃满 35G），到预算就不再往里内联
/// 只此一处调用的被调者内联的大小上限（op 数；同 LLVM LastCallToStaticBonus 15000 代价单位的量级）
const SINGLE_USE_LIMIT: usize = 3000;

fn caller_budget(initial: usize) -> usize {
    initial.saturating_mul(16).saturating_add(8000).min(60_000)
}

impl State {
    /// 可丢弃：符号表里 `private` 的函数，且不被符号表层的其它（不是函数的）op 引用（MLIR `CGUseList` 的 alwaysLive）
    fn find_discardable(&mut self, ctx: &Context, ssa: &SsaCfg<'_>) {
        let tables: Vec<OpId> = ssa.op(self.root).preorder().filter(|&o| ctx.has_trait(ssa.op(o).data(), Traits::SYMBOL_TABLE)).collect();
        let mut live: IdSet<String> = IdSet::default();
        for t in tables {
            for &r in ssa.op(t).regions().iter().take(1) {
                for &b in ssa.region(r).blocks() {
                    for o in ssa.block(b).ops() {
                        if is_node(ssa, o) {
                            let local = ssa.op(o).is::<llvm::LLVMFuncOp>() && matches!(self.symbols.symbol_linkage(ssa.op(o)), Some(Linkage::Private | Linkage::Internal));
                            if local || self.symbols.symbol_visibility(ssa.op(o)) == Some(SymbolVisibility::Private) {
                                self.discardable.insert(o);
                            }
                        } else if callable_body(ssa, o).is_none() {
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
        let symbols = &self.symbols;
        self.discardable.retain(|&f| symbols.symbol_name(ssa.op(f)).is_none_or(|n| !live.contains(&n)));
    }

    /// 可丢弃的 `f` 还有几处引用（不算已死的函数里的）；不可丢弃时 `None`
    fn uses(&mut self, ssa: &SsaCfg<'_>, f: OpId) -> Option<usize> {
        if !self.discardable.contains(&f) {
            return None;
        }
        let name = self.symbols.symbol_name(ssa.op(f))?;
        if self.refs.is_none() {
            let mut m: BTreeMap<String, usize> = BTreeMap::new();
            for o in ssa.op(self.root).preorder() {
                if self.dead.contains(&o) || ssa.op(o).ancestors().any(|a| self.dead.contains(&a)) {
                    continue;
                }
                for p in own_refs(ssa, o) {
                    if let [x] = p.as_slice() {
                        *m.entry(x.clone()).or_insert(0) += 1;
                    }
                }
            }
            self.refs = Some(m);
        }
        Some(self.refs.as_ref().and_then(|m| m.get(&*name)).copied().unwrap_or(0))
    }

    /// 引用计数随 `ops`（各自不含内部 op）增减：加入活代码为 `true`，离开（删掉、所在函数判死）为 `false`
    fn count_refs(&mut self, ssa: &SsaCfg<'_>, ops: &[OpId], add: bool) {
        let Some(m) = self.refs.as_mut() else { return };
        for &o in ops {
            for p in own_refs(ssa, o) {
                if let [x] = p.as_slice() {
                    let e = m.entry(x.clone()).or_insert(0);
                    *e = if add { *e + 1 } else { e.saturating_sub(1) };
                }
            }
        }
    }

    /// 函数 `f` 判死：它体内的引用不再算
    fn mark_dead(&mut self, ssa: &SsaCfg<'_>, f: OpId) {
        if self.dead.insert(f) {
            let inner: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
            self.count_refs(ssa, &inner, false);
        }
    }

    /// 函数 `f` 的 op 数（按函数缓存，见 [`State::sizes`]）
    fn size(&mut self, ssa: &SsaCfg<'_>, f: OpId) -> usize {
        *self.sizes.entry(f).or_insert_with(|| count_ops(ssa, f))
    }

    /// 函数 `f` 体里调到的节点（按函数缓存，见 [`State::callees`]）
    fn callees_of(&mut self, ctx: &Context, ssa: &SsaCfg<'_>, f: OpId) -> Vec<OpId> {
        if let Some(v) = self.callees.get(&f) {
            return v.clone();
        }
        let v: Vec<OpId> = calls_in(self, ctx, ssa, f).into_iter().map(|(_, t)| t).collect();
        self.callees.insert(f, v.clone());
        v
    }

    /// 往函数 `f` 里内联过：它的大小、调到谁都变了
    fn changed(&mut self, f: OpId) {
        self.sizes.remove(&f);
        self.callees.remove(&f);
    }

    /// 在离 `at` 最近的符号表里找函数 `name`（按符号表缓存）
    fn resolve(&mut self, ctx: &Context, ssa: &SsaCfg<'_>, at: OpId, name: &str) -> Option<OpId> {
        self.tables.lookup_near(ctx, &self.symbols, ssa, at, name)
    }
}

/// `o` 自己（不含内部 op）的属性里的符号引用
fn own_refs(ssa: &SsaCfg<'_>, o: OpId) -> Vec<Vec<String>> {
    let op = ssa.op(o).data();
    let mut out = Vec::new();
    for (_, v) in op.prop_list(ssa.interners()) {
        attr_refs(v, &mut out);
    }
    for (_, v) in op.attr_list(ssa.interners()) {
        attr_refs(v, &mut out);
    }
    out
}

/// `o` 及其内部的 op 的属性里的符号引用
fn refs_in(ssa: &SsaCfg<'_>, o: OpId) -> Vec<Vec<String>> {
    ssa.op(o).preorder().flat_map(|x| own_refs(ssa, x)).collect()
}

/// 调用（`func.call` / 直接的 `llvm.call`）的被调者名（只认扁平的 `@f`）
/// （只按名字认调用 op、直接借 `callee` 属性，不 `get` 出整个调用结构体：`llvm.call` 属性多，调用图与 calls_in 对每个调用都查——
/// 统筹采样 regex_lite release 的 inline 里 calls_in 累计 13%）
/// 函数 op 的符号名（临时诊断 MLIRUNO_INLINE_STATS 用）
fn callable_name(ssa: &SsaCfg<'_>, f: OpId) -> String {
    match ssa.op(f).data().prop_or_attr(ssa.interners(), "sym_name") {
        Some(a) => alloc::format!("{a:?}"),
        None => String::new(),
    }
}

fn callee_name(ssa: &SsaCfg<'_>, o: OpId) -> Option<String> {
    let op = ssa.op(o);
    if !(op.is::<func::Call>() || op.is::<llvm::CallOp>()) {
        return None;
    }
    let d = op.data();
    match d.prop_or_attr(ssa.interners(), "callee")? {
        Attribute::SymbolRef(path) if path.len() == 1 => Some(path[0].to_string()),
        _ => None,
    }
}

/// `node` 函数体里（不进入嵌套的函数）的调用：（调用，被调的节点）
fn calls_in(st: &mut State, ctx: &Context, ssa: &SsaCfg<'_>, node: OpId) -> Vec<(OpId, OpId)> {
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
            if let Some(t) = st.resolve(ctx, ssa, o, &n) {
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
fn sccs(st: &mut State, ctx: &Context, ssa: &SsaCfg<'_>, nodes: &[OpId]) -> Vec<Vec<OpId>> {
    let edges: IdMap<OpId, Vec<OpId>> = nodes.iter().map(|&n| (n, calls_in(st, ctx, ssa, n).into_iter().map(|(_, t)| t).collect())).collect();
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
/// 不出指令（或并进别的指令）的 op：内联代价里不计
fn free_op(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if let Some(dynamic) = llvm::GEPOp::dynamic_indices_of(ssa, o) {
        return dynamic.is_empty();
    }
    op.is::<llvm::BitcastOp>()
        || op.is::<llvm::TruncOp>()
        || op.is::<llvm::PtrToIntOp>()
        || op.is::<llvm::IntToPtrOp>()
        || op.is::<llvm::ExtractValueOp>()
        || op.is::<llvm::InsertValueOp>()
        || op.is::<llvm::UndefOp>()
        || op.is::<llvm::PoisonOp>()
        || op.is::<llvm::ZeroOp>()
        || op.is::<llvm::AssumeOp>()
        || op.is::<llvm::ExpectOp>()
        || op.is::<llvm::NoAliasScopeDeclOp>()
        || op.is::<llvm::ReturnOp>()
        // 同 LLVM InlineCost：无条件跳转（内联后多半并块）、unreachable、全局量的地址（常量）不计
        || op.is::<llvm::BrOp>()
        || op.is::<llvm::UnreachableOp>()
        || op.is::<llvm::AddressOfOp>()
}

/// 调用者已超过这么多 op 时，带循环的被调者即使只此一处调用也按普通上限判断（不给
/// `SINGLE_USE_LIMIT` 的放宽）。miniz_oxide inflate：decompress_fast（几百 op、热的解码循环）并进上千 op 的 decompress 状态机，
/// 循环里的状态（输出位置、输入指针、剩余长度）被挤到栈上、每圈存取七八次；LLVM 留着 decompress_fast 不内联
const BIG_CALLER: usize = 1000;

/// 被调者里有真调用：长度不是 ≤ 16 的常量的 memcpy / memmove / memset（选指令后是库函数调用），或直接调用同名库函数；
/// 只通向 unreachable 的冷路径上的不算（panic 之类的调用不算：只算 transfer 那种热路径上的大块复制 / 填充）
fn has_real_call(ssa: &SsaCfg<'_>, f: OpId) -> bool {
    use crate::consts::ConstQuery as _;
    let big = |len: mlircontext::ValueId| ssa.const_int(len).and_then(|n| n.as_u64()).is_none_or(|n| n > 16);
    let libc = |c: &llvm::CallOp| match &c.callee {
        Some(Attribute::SymbolRef(path)) => matches!(path.last().map(|s| &**s), Some("memcpy" | "memmove" | "memset")),
        _ => false,
    };
    ssa.op(f).preorder().skip(1).any(|o| {
        let x = ssa.op(o);
        if cold_site(ssa, o) {
            return false;
        }
        x.get::<llvm::CallOp>().is_some_and(|c| !c.cold && libc(&c))
            || x.get::<llvm::MemcpyOp>().is_some_and(|m| big(m.len))
            || x.get::<llvm::MemmoveOp>().is_some_and(|m| big(m.len))
            || x.get::<llvm::MemsetOp>().is_some_and(|m| big(m.len))
    })
}

/// 调用 `call` 所在的块在环上（从它的后继出发走得回它；至多看 4096 个块）
fn in_loop(ssa: &SsaCfg<'_>, call: OpId) -> bool {
    let Some(b) = ssa.op(call).parent_block() else { return false };
    let succs = |x: mlircontext::BlockId| ssa.block(x).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default();
    let mut seen: Vec<mlircontext::BlockId> = Vec::new();
    let mut work = succs(b);
    while let Some(x) = work.pop() {
        if x == b {
            return true;
        }
        if seen.contains(&x) || seen.len() > 4096 {
            continue;
        }
        seen.push(x);
        work.extend(succs(x));
    }
    false
}

/// 函数体里有回边（按块的次序，某个终结符跳到不在它之后的块）：带循环
fn has_loop(ssa: &SsaCfg<'_>, f: OpId) -> bool {
    let Some(body) = callable_body(ssa, f) else { return false };
    let blocks = ssa.region(body).blocks();
    // 块序号查表（原来每个后继 blocks.iter().position：块数²）
    let idx: IdMap<mlircontext::BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    blocks.iter().enumerate().any(|(i, &b)| ssa.block(b).last_op().is_some_and(|t| ssa.op(t).successors().iter().any(|s| idx.get(s).is_some_and(|&j| j <= i))))
}

fn count_ops(ssa: &SsaCfg<'_>, op: OpId) -> usize {
    ssa.op(op).preorder().count() - 1
}

/// 在调用点 `call` 内联 `target` 后大约剩下的 op 数（仿 LLVM 内联代价里的几项折扣）：
/// - 按常量实参折掉的分支：实参里的整数常量对应到入口块参数，从入口块出发，判断这些参数的 `llvm.switch` /
///   `llvm.cond_br`（`icmp` 参数与常量）只走选中的那支，只数走得到的块里的 op；
/// - 常量（`llvm.mlir.constant`）与 lifetime 标记不计；
/// - SROA 能消掉的访存（LLVM 的 `SROACostSavings`）：实参是调用者的 `llvm.alloca` 时，被调者里以它（或它上面的
///   常量偏移 gep）为地址的 load / store、以及这些 gep 不计。
/// - 不出指令的 op 不计（同 LLVM `TargetTransformInfo` 里免费的）：`bitcast`、`trunc`、`ptrtoint` / `inttoptr`、
///   下标全是常量的 `gep`（并进寻址）、`extractvalue` / `insertvalue`、`undef` / `poison` / `zero`、`assume` / `expect`、
///   `noalias.scope.decl`、`return`；
/// - 没折掉的 `llvm.switch` 按 case 数另计（[`switch_cost`]）；
/// - 内联后省掉调用本身：减去实参个数 + 1（LLVM 内联代价里调用点的节省）。
///
/// 第二个返回值：走得到的块只有一个（LLVM 的 `SingleBBBonus`，上限放宽一半）。
/// 不是 `llvm.call` 调 `llvm.func` 时同 [`count_ops`]
fn count_ops_at(ssa: &SsaCfg<'_>, call: OpId, target: OpId) -> (usize, bool) {
    let int_const = |v: ValueId| -> Option<i128> {
        let d = ssa.value(v).defining_op()?;
        let c = ssa.op(d).get::<llvm::ConstantOp>()?;
        c.value.int_at(&mlircontext::Type::int(128)).map(mlircontext::ApInt::signed)
    };
    let (Some(args), Some(body)) = (llvm::CallOp::callee_operands_of(ssa, call), callable_body(ssa, target)) else { return (count_ops(ssa, target), false) };
    let Some(&entry) = ssa.region(body).blocks().first() else { return (count_ops(ssa, target), false) };
    let mut known: IdMap<ValueId, i128> = IdMap::default();
    // 指向调用者 alloca 的指针（含其上的 gep）
    let mut local: IdSet<ValueId> = IdSet::default();
    for (&a, &v) in ssa.block(entry).args().iter().zip(args) {
        if let Some(k) = int_const(v) {
            known.insert(a, k);
        }
        if ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).is::<llvm::AllocaOp>()) {
            local.insert(a);
        }
    }
    let value_of = |v: ValueId| known.get(&v).copied().or_else(|| int_const(v));
    // `icmp` 两边都已知时的值
    let cond_of = |v: ValueId| -> Option<bool> {
        let d = ssa.value(v).defining_op()?;
        let i = ssa.op(d).get::<llvm::ICmpOp>()?;
        let (l, r) = (value_of(i.lhs)?, value_of(i.rhs)?);
        match i.predicate {
            llvm::ICmpPredicate::Eq => Some(l == r),
            llvm::ICmpPredicate::Ne => Some(l != r),
            _ => None,
        }
    };
    let mut seen: IdSet<mlircontext::BlockId> = IdSet::default();
    let mut work = alloc::vec![entry];
    let mut n = 0usize;
    while let Some(b) = work.pop() {
        if !seen.insert(b) {
            continue;
        }
        for o in ssa.block(b).ops() {
            // 常量与 lifetime 标记不计（同 LLVM 内联代价：lifetime 这类内建是免费的）
            if ssa.op(o).is::<llvm::ConstantOp>() || ssa.op(o).is::<llvm::LifetimeStartOp>() || ssa.op(o).is::<llvm::LifetimeEndOp>() || free_op(ssa, o) {
                continue;
            }
            // 只看基址 / 地址：按字段读，不转整个结构体（被内联的函数体里每个 op 都要过一遍）
            if let Some(base) = llvm::GEPOp::base_of(ssa, o) {
                if local.contains(&base) && llvm::GEPOp::dynamic_indices_of(ssa, o).is_some_and(<[ValueId]>::is_empty) {
                    local.insert(ssa.op(o).result(0));
                    continue;
                }
            }
            if llvm::LoadOp::addr_of(ssa, o).is_some_and(|a| local.contains(&a)) || llvm::StoreOp::addr_of(ssa, o).is_some_and(|a| local.contains(&a)) {
                continue;
            }
            n += if ssa.op(o).regions().is_empty() { 1 } else { ssa.op(o).preorder().count() };
            // 调用另罚（同 LLVM InlineCost：CallPenalty 25 + 每个实参 InstrCost 5，按我们一条 ≈ LLVM 5 的量纲折成 5 + 实参数）：
            // 内联后被调者里的调用还是调用，代价比一条普通指令高；不罚时带多次调用的被调者显得偏小
            if let Some(args) = llvm::CallOp::callee_operands_of(ssa, o) {
                n += CALL_PENALTY + args.len();
            }
        }
        let Some(t) = ssa.block(b).last_op() else { continue };
        if let Some(x) = llvm::SwitchOp::value_of(ssa, t) {
            // 值已知时才要各个 case
            if let (Some(k), Some(sw)) = (value_of(x), ssa.op(t).get::<llvm::SwitchOp>()) {
                let cases: Vec<i64> = sw.case_values.as_ref().and_then(|a| a.ints()).unwrap_or_default();
                let dest = cases.iter().position(|&c| i128::from(c) == k).map_or(sw.default_destination, |i| sw.case_destinations[i]);
                work.push(dest);
                continue;
            }
            n += switch_cost(ssa.op(t).successors().len().saturating_sub(1));
        } else if let Some(cond) = llvm::CondBrOp::condition_of(ssa, t) {
            if let Some(taken) = cond_of(cond) {
                let dest = if taken { llvm::CondBrOp::true_dest_of(ssa, t) } else { llvm::CondBrOp::false_dest_of(ssa, t) };
                work.extend(dest);
                continue;
            }
        }
        work.extend(ssa.op(t).successors().iter().copied());
    }
    (n.saturating_sub(args.len() + 1), seen.len() == 1)
}

impl Inline {
    /// 整理分量里的函数（MLIR `optimizeSCC`）：跳过已死的、含嵌套函数的
    fn optimize<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, scc: &[OpId], st: &State, exec: &dyn Exec) -> Result<(), PassError> {
        if !self.canonicalize {
            return Ok(());
        }
        let canon = Canonicalize::new();
        for &f in scc {
            if st.dead.contains(&f) || !ssa.op(f).exists() || ssa.op(f).preorder().skip(1).any(|o| is_node(ssa, o)) {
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
            if st.dead.contains(&f) || !ssa.op(f).exists() {
                continue;
            }
            if st.uses(ssa, f) == Some(0) {
                st.mark_dead(ssa, f);
                continue;
            }
            calls.extend(calls_in(st, ctx, ssa, f).into_iter().map(|(c, t)| (c, f, t, None)));
        }
        let mut history: Vec<(OpId, Option<usize>)> = Vec::new();
        let mut any = false;
        let mut i = 0;
        while i < calls.len() {
            let (call, source, target, hist) = calls[i];
            i += 1;
            if st.dead.contains(&source) || !ssa.op(call).exists() {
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
            if seen {
                continue;
            }
            let &mut (initial, now) = st.growth.entry(source).or_insert_with(|| {
                let n = count_ops(ssa, source);
                (n, n)
            });
            let budget_ok = now <= caller_budget(initial);
            let ok = budget_ok && self.should_inline(st, ctx, ssa, call, source, target);
            if self.stats {
                // 临时诊断：调用者、被调者、去留、预算、被调者 op 数、调用点折算后的大小 / 单块、使用次数、always / hint / 冷 / 环里 / 成环
                let name = |f: OpId| callable_name(ssa, f);
                let (at, single) = count_ops_at(ssa, call, target);
                let cold = llvm::LLVMFuncOp::cold_of(ssa, target) == Some(true)
                    || llvm::CallOp::cold_of(ssa, call) == Some(true)
                    || cold_site(ssa, call)
                    || cold_by_weights(ssa, call);
                std::eprintln!(
                    "INLINE\t{}\t{}\t{}\tbudget={}\tsize={}\tat={}\tsingle_bb={}\tuses={:?}\talways={}\thint={}\tcold={}\tloop={}\tcyclic={}\tcaller={}",
                    name(source),
                    name(target),
                    if ok { "yes" } else { "no" },
                    budget_ok,
                    count_ops(ssa, target),
                    at,
                    single,
                    st.uses(ssa, target),
                    llvm::LLVMFuncOp::always_inline_of(ssa, target) == Some(true),
                    llvm::LLVMFuncOp::inline_hint_of(ssa, target) == Some(true),
                    cold,
                    in_loop(ssa, call),
                    st.cyclic.contains(&target),
                    st.size(ssa, source),
                );
            }
            if !ok {
                continue;
            }
            let last_use = st.uses(ssa, target) == Some(1);
            let call_refs = own_refs(ssa, call);
            let Some(new_ops) = self.inline_call(cx, ssa, call, target, &mut st.distinct_next) else { continue };
            st.changed(source);
            // 被调者带 personality（里面有落地块 / resume）、调用者没有：调用者取被调者的（同 LLVM 内联的要求）
            if let (Some(mut f), Some(p)) = (ssa.op(source).get::<llvm::LLVMFuncOp>(), ssa.op(target).get::<llvm::LLVMFuncOp>().and_then(|x| x.personality)) {
                if f.personality.is_none() {
                    f.personality = Some(p);
                    ssa.op_mut(source).update(&f).expect("同名 op 写回");
                }
            }
            // 调用没了、内联进来的 op 加入活代码
            if let Some(m) = st.refs.as_mut() {
                for p in call_refs {
                    if let [x] = p.as_slice()
                        && let Some(e) = m.get_mut(x)
                    {
                        *e = e.saturating_sub(1);
                    }
                }
            }
            st.count_refs(ssa, &new_ops, true);
            if let Some(g) = st.growth.get_mut(&source) {
                g.1 = g.1.saturating_add(new_ops.len());
            }
            any = true;
            history.push((target, hist));
            let id = history.len() - 1;
            // 内联进来的 op 里的调用接着处理（记下来自 target）
            for o in new_ops {
                if let Some(n) = callee_name(ssa, o) {
                    if let Some(t) = st.resolve(ctx, ssa, o, &n) {
                        if is_node(ssa, t) {
                            calls.push((o, source, t, Some(id)));
                        }
                    }
                }
            }
            if last_use {
                st.mark_dead(ssa, target);
            }
        }
        any
    }

    /// MLIR `Inliner::Impl::shouldInline`
    fn should_inline(&self, st: &mut State, ctx: &Context, ssa: &SsaCfg<'_>, call: OpId, source: OpId, target: OpId) -> bool {
        // 终结符（含 llvm.invoke：要改写落地块，SPEC 12.22 之后再做）不内联
        if ctx.has_trait(ssa.op(call).data(), Traits::IS_TERMINATOR) {
            return false;
        }
        // 展开：两边的 personality 不同不内联（同 LLVM；调用者没有的内联后取被调者的，见 inline_scc）
        let personality = |f: OpId| ssa.op(f).get::<llvm::LLVMFuncOp>().and_then(|x| x.personality);
        if let (Some(a), Some(b)) = (personality(source), personality(target)) {
            if a != b {
                return false;
            }
        }
        // 被调者调用自己或调用者：递归
        if st.callees_of(ctx, ssa, target).iter().any(|&t| t == target || t == source) {
            return false;
        }
        // 被调者在互递归的环里（mliruno 扩展，有被调者上限时）：内联一次就把环往外展开一层，下一个调用又是环里的函数，
        // 一直展到调用者增长预算为止（同 LLVM 的内联历史防的情形）。regex_lite 的 Hir：drop_glue<Hir> → Hir::drop →
        // drop_glue<Vec<Hir>> → drop_glue<Hir>，凡是丢一个 Hir 的函数都长到 8–9 万条指令（LLVM 两三千）
        // 只剩这一处引用的不受这条限制（内联不复制代码，展不出指数；递归检查与内联历史照旧，
        // 环至多拆开一处）。serde_json 反序列化 deserialize_any → visit_seq / visit_map → next_element_seed / next_entry_seed →
        // Value::deserialize 成环、各只一处调用，LLVM 全并进 deserialize（73M），我们各自留成函数（合计 202M）
        // 调用点折算后很小（不超过 CYCLIC_SMALL）的照常内联：展一层只多几条，反复展开由内联历史与调用者增长预算兜住（同 LLVM
        // 环里的小被调者照常内联、靠 InlineHistory 防同一条链上反复展开）。BTreeMap Dying 节点的 drop ↔ Value 的 drop 成环，
        // node::Handle 的小操作（at 5–27）原来被这条挡住（LLVM 119 / 0 全内联）；Hir 一类大的仍挡
        if self.callee_limit.is_some()
            && st.cyclic.contains(&target)
            && st.uses(ssa, target) != Some(1)
            && count_ops_at(ssa, call, target).0 > CYCLIC_SMALL
        {
            return false;
        }
        // 被调者是调用的祖先
        if ssa.op(call).ancestors().any(|a| a == target) {
            return false;
        }
        let Some(body) = callable_body(ssa, target) else { return false };
        if ssa.region(body).blocks().len() > 1 {
            let Some(parent) = ssa.op(call).parent_op() else { return false };
            let same = ssa.op(parent).data().name() == ssa.op(target).data().name();
            if !same && ctx.has_trait(ssa.op(parent).data(), Traits::SINGLE_BLOCK) {
                return false;
            }
        }
        // `alwaysinline` 不受上限；`inlinehint` 上限放宽一倍（同 LLVM 的 InlineHintThreshold）
        // 只读两个开关：按字段读，不转整个函数 op（属性很多）
        let (always, hint) = (llvm::LLVMFuncOp::always_inline_of(ssa, target) == Some(true), llvm::LLVMFuncOp::inline_hint_of(ssa, target) == Some(true));
        if self.always_only && !always {
            return false;
        }
        let limit = self.callee_limit.map(|l| if hint { l * 2 } else { l });
        // 被调者带 cold（#[cold]）：不内联（同 LLVM 对冷被调者的极低门限，结果是不内联）。原来按 COLD_LIMIT 的 op 数放行，
        // 小的冷函数（RawVec 的 do_reserve_and_handle）内联后，它里面对 grow_amortized / finish_grow 的调用落在普通块里不再算冷，
        // 一层层把扩容冷路径整个展开进调用者（hex 的 hexrt 945 条，LLVM 260 条、保留 3 次 do_reserve_and_handle 调用）
        if !always && self.callee_limit.is_some() && llvm::LLVMFuncOp::cold_of(ssa, target) == Some(true) {
            return false;
        }
        // 被调者自己有真调用（调用、长度不是小常量的 memcpy / memmove / memset——选指令后都是
        // 调用）、调用点在调用者的环里、调用者已经很大时不内联：内联后那次调用落进外层环，跨环活着的值只能放被调者保存寄存器，
        // 放不下就整段溢出（miniz_oxide transfer 并进 decompress_fast；LLVM 把 transfer 留成调用）
        // 被调者本身没超过普通上限的（copy_from_slice、Vec::push 这类小函数）照常内联：留成调用只多调用开销
        if !always
            && self.callee_limit.is_some_and(|l| st.size(ssa, target) > l)
            && has_real_call(ssa, target)
            && st.size(ssa, source) > BIG_CALLER
            && in_loop(ssa, call)
        {
            return false;
        }
        if !always && let Some(limit) = limit {
            // 只有一个块的被调者上限放宽一半（LLVM 的 SingleBBBonus）；只此一处调用的放宽到 SINGLE_USE_LIMIT
            // （LLVM 的 LastCallToStaticBonus 也有上限：原来不限，regex_lite 的 Parser::parse_inner 两轮内联后 11 万条指令，
            // LLVM 2500 条——单处调用的大函数层层并进来，里面的 Vec::push / drop 再各复制几百份）
            let (n, single) = count_ops_at(ssa, call, target);
            // 冷调用（被调者带 cold——Rust 的 #[cold]，serde_json 的 error()、panic 格式化——或调用点之后只通向 unreachable）：
            // 上限降到 COLD_LIMIT（同 LLVM InlineCost 的 ColdThreshold）；冷路径上展开大函数只让代码变大
            let cold = llvm::LLVMFuncOp::cold_of(ssa, target) == Some(true)
                || llvm::CallOp::cold_of(ssa, call) == Some(true)
                || cold_site(ssa, call)
                || cold_by_weights(ssa, call);
            let cap = if cold {
                COLD_LIMIT
            } else if st.uses(ssa, target) == Some(1) && !(has_loop(ssa, target) && st.size(ssa, source) > BIG_CALLER) {
                SINGLE_USE_LIMIT.max(limit)
            } else if single {
                limit + limit / 2
            } else {
                limit
            };
            if n > cap {
                return false;
            }
        }
        if let Some(limit) = self.threshold {
            if limit == 0 {
                return false;
            }
            let caller = st.size(ssa, source);
            if caller > 0 && st.size(ssa, target) * 100 / caller > limit as usize {
                return false;
            }
        }
        true
    }

    /// 把 `call` 换成 `target` 的函数体（MLIR `inlineCall` / `inlineRegionImpl`）；返回内联进来的 op（含内部的）。
    /// 不合法时不动 IR、返回 `None`
    fn inline_call<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, call: OpId, target: OpId, distinct_next: &mut Option<i64>) -> Option<Vec<OpId>> {
        let ctx = cx.ctx();
        let is_llvm = ssa.op(target).is::<llvm::LLVMFuncOp>();
        let body = if is_llvm {
            let c = ssa.op(call).get::<llvm::CallOp>()?;
            let f = ssa.op(target).get::<llvm::LLVMFuncOp>()?;
            if !llvm_legal(&c, &f) {
                return None;
            }
            // 内联进来以后就不在尾部了，保证的尾调用会变成普通调用
            if ssa.region(f.body).blocks().iter().any(|&b| ssa.block(b).last_op().and_then(|t| ssa.op(t).prev()).and_then(|o| ssa.op(o).get::<llvm::CallOp>()).is_some_and(|c| c.is_musttail())) {
                return None;
            }
            f.body
        } else {
            let c = ssa.op(call).get::<func::Call>()?;
            let f = ssa.op(target).get::<func::FuncOp>()?;
            if c.no_inline || f.no_inline {
                return None;
            }
            f.body
        };
        let entry = *ssa.region(body).blocks().first()?;
        let args = ssa.block(entry).args().to_vec();
        let operands = ssa.op(call).operands().to_vec();
        if args.len() != operands.len() || args.iter().zip(&operands).any(|(a, o)| ssa.value(*a).ty_id() != ssa.value(*o).ty_id()) {
            return None;
        }
        let results = ssa.op(call).results().to_vec();
        let dest = ssa.block(ssa.op(call).parent_block()?).parent()?;
        if !self.table.region_legal(ssa, dest) {
            return None;
        }
        if !ssa.region(body).blocks().iter().all(|&b| ssa.block(b).ops().all(|o| self.table.op_legal(ctx, ssa, o, dest))) {
            return None;
        }
        // 各个返回的值要和调用的结果类型一致
        for &b in ssa.region(body).blocks() {
            let Some(ret) = ssa.block(b).last_op().filter(|&t| is_return(ssa, t)) else { continue };
            let vals = ssa.op(ret).operands();
            if vals.len() != results.len() || vals.iter().zip(&results).any(|(v, r)| ssa.value(*v).ty_id() != ssa.value(*r).ty_id()) {
                return None;
            }
        }
        // llvm（上游 `handleInlinedAllocas`）：入口块里常量大小的 `llvm.alloca` 挪到调用者入口块；入口块里大小不是常量、
        // 或其它块里大小不是常量的算动态分配，要 stacksave / stackrestore
        let mut allocas: Vec<usize> = Vec::new();
        let mut dynamic = false;
        if is_llvm {
            for (bi, &b) in ssa.region(body).blocks().iter().enumerate() {
                for (oi, o) in ssa.block(b).ops().enumerate() {
                    if ssa.op(o).preorder().skip(1).any(|x| ssa.op(x).is::<llvm::AllocaOp>()) {
                        return None;
                    }
                    let Some(a) = ssa.op(o).get::<llvm::AllocaOp>() else { continue };
                    let constant = ssa.value(a.array_size).defining::<llvm::ConstantOp>().is_some();
                    if bi == 0 && constant {
                        allocas.push(oi);
                    } else if !constant {
                        dynamic = true;
                    }
                }
            }
        }
        let byval = if is_llvm { byval_plan(ssa, target)? } else { Vec::new() };
        let caller_entry = if allocas.is_empty() && byval.is_empty() && !dynamic {
            None
        } else {
            let f = ssa.op(call).ancestors().find(|&a| callable_body(ssa, a).is_some())?;
            Some(*ssa.region(callable_body(ssa, f)?).blocks().first()?)
        };
        let mut operands = operands;
        let mut byval_args: Vec<usize> = Vec::new();
        if let Some(ce) = caller_entry {
            for b in byval {
                byval_args.push(b.arg);
                operands[b.arg] = handle_byval(cx, ssa, call, ce, operands[b.arg], &b);
            }
        }
        // 上游 `handleArgument`：其余实参先过一个 `llvm.intr.ssa.copy`（noalias 参数的带 `noalias`），内联后用来认出
        // 指针源自哪个参数，处理完删掉
        let mut copies: Vec<(OpId, bool)> = Vec::new();
        if is_llvm {
            let f = ssa.op(target).get::<llvm::LLVMFuncOp>()?;
            let noalias: Vec<bool> = (0..operands.len()).map(|i| arg_has(&f.arg_attrs, i, "llvm.noalias")).collect();
            if noalias.iter().any(|&n| n) {
                for (i, o) in operands.iter_mut().enumerate() {
                    if byval_args.contains(&i) {
                        continue;
                    }
                    let ty = ssa.value(*o).ty_id();
                    let c = Build::new(ssa, cx.dialects()).op(&llvm::SSACopyOp { operand: *o, res: ty, ..Default::default() }, At::Before(call));
                    *o = ssa.op(c).result(0);
                    copies.push((c, noalias[i]));
                }
            }
        }

        // 复制整个函数，把它的块挪到调用处：调用所在块从调用处切开，函数体的块放在两半之间
        let mut map = Mapping::new();
        let copy = ssa.op_mut(target).clone_op(&mut map);
        let body = ssa.op(copy).regions()[0];
        let blocks = ssa.region(body).blocks().to_vec();
        let head = ssa.op(call).parent_block()?;
        let post = ssa.op_mut(call).split_block();
        let at = (ssa.block(post).parent() == Some(dest)).then(|| ssa.block(post).index())?;
        // 整段挪（逐块 move_to 是平方的）
        ssa.region_mut(body).splice(dest, at);
        let new_entry = blocks[0];
        for (a, o) in ssa.block(new_entry).args().to_vec().into_iter().zip(operands) {
            ssa.value_mut(a).replace_all_uses(o);
        }
        // 上游 `handleInlinedAllocas`：常量大小的 alloca 挪到调用者入口块开头（各配一个新的大小常量），原处补
        // `lifetime.start`、各个返回前补 `lifetime.end`（大小不为 0、本来没有 lifetime 标记的）；有动态分配时入口
        // `stacksave`、各个返回前 `stackrestore`
        if let Some(ce) = caller_entry.filter(|&ce| ce != new_entry) {
            let ops: Vec<OpId> = ssa.block(new_entry).ops().collect();
            let moved: Vec<OpId> = allocas.iter().map(|&k| ops[k]).collect();
            let h2 = ssa.interners().legacy_ty(&Type::Extended(alloc::boxed::Box::new(mlircontext::Extended { name: Str::from("llvm.ptr"), body: None, params: Vec::new() })));
            let stack = dynamic.then(|| Build::new(ssa, cx.dialects()).value(&llvm::StackSaveOp { res: h2, ..Default::default() }, At::Start(new_entry)));
            let mut lifetimes: Vec<OpId> = Vec::new();
            let mut at = At::Start(ce);
            for &a in &moved {
                let Some(ao) = ssa.op(a).get::<llvm::AllocaOp>() else { continue };
                let Some(c) = ssa.value(ao.array_size).defining::<llvm::ConstantOp>() else { continue };
                let size = c.value.as_i64().unwrap_or(0);
                let k = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: c.value.clone(), res: c.res.clone(), ..Default::default() }, at);
                if size != 0 && !has_lifetime_markers(ssa, a) {
                    let r = ssa.op(a).result(0);
                    Build::new(ssa, cx.dialects()).op(&llvm::LifetimeStartOp { ptr: r, ..Default::default() }, At::Before(a));
                    lifetimes.push(a);
                }
                let kop = ssa.value(k).defining_op().expect("常量");
                ssa.op_mut(a).move_to(At::After(kop));
                ssa.op_mut(a).set_operand(0, k);
                at = At::After(a);
            }
            if stack.is_some() || !lifetimes.is_empty() {
                for &b in &blocks {
                    let Some(term) = ssa.block(b).last_op().filter(|&t| is_return(ssa, t)) else { continue };
                    let mut bld = Build::new(ssa, cx.dialects());
                    if let Some(sp) = stack {
                        bld.op(&llvm::StackRestoreOp { ptr: sp, ..Default::default() }, At::Before(term));
                    }
                    for &a in &lifetimes {
                        let r = bld.ssa.op(a).result(0);
                        bld.op(&llvm::LifetimeEndOp { ptr: r, ..Default::default() }, At::Before(term));
                    }
                }
            }
        }
        // 上游 `handleAliasScopes`
        if is_llvm {
            alias_scopes(cx, ssa, call, target, &blocks, &copies, distinct_next);
        }
        // 上游 `handleAccessGroups`：调用带 `access_groups` 时，追加到内联进来的块里直接的访存 op 上
        if let Some(Attribute::Array(extra)) = ssa.op(call).get::<llvm::CallOp>().and_then(|c| c.access_groups) {
            for &b in &blocks {
                for o in ssa.block(b).ops().collect::<Vec<_>>() {
                    append_access_groups(ssa, o, &extra);
                }
            }
        }
        let new_ops: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).collect();
        if blocks.len() == 1 && ssa.block(new_entry).last_op().is_some_and(|t| is_return(ssa, t)) {
            // 一个块、以返回结束：返回值直接替换调用的结果，块接回调用前后两半（以 unreachable 等结束的走下面多块的路）
            let term = ssa.block(new_entry).last_op()?;
            let vals = ssa.op(term).operands().to_vec();
            for (r, v) in results.iter().zip(vals) {
                ssa.value_mut(*r).replace_all_uses(v);
            }
            ssa.op_mut(term).erase();
            ssa.op_mut(call).erase();
            ssa.block_mut(new_entry).splice(At::End(head));
            ssa.block_mut(post).splice(At::End(head));
            ssa.erase_blocks(&[new_entry, post]);
        } else {
            // 多个块：后一半带上结果作参数，各个返回改成跳到后一半。llvm 的字面结构体结果（Rust 的标量对返回）按字段拆成
            // 几个块参数：结构体块参数选指令放不进寄存器（async-std 的 futures_lite Unfold::poll_next）；后一半开头再拼回
            // 结构体（undef + insertvalue），之后 instcombine 把 extractvalue(insertvalue) 折掉
            let tys: Vec<Type<'a>> = results.iter().map(|r| ssa.value(*r).ty().clone()).collect();
            let split: Vec<Option<Vec<Type<'static>>>> = tys
                .iter()
                .map(|t| match crate::alias::agg(t) {
                    Some(crate::alias::Agg::Struct { fields, .. }) if is_llvm && !fields.is_empty() && fields.iter().all(|f| crate::alias::agg(f).is_none()) => Some(fields),
                    _ => None,
                })
                .collect();
            let mut k = 0;
            for ((r, ty), fields) in results.iter().zip(tys).zip(&split) {
                let loc = ssa.value(*r).loc().cloned();
                match fields {
                    None => {
                        let h_ty = ssa.interners().legacy_ty(&ty);
                        let a = ssa.block_mut(post).insert_arg(k, h_ty, loc);
                        ssa.value_mut(*r).replace_all_uses(a);
                        k += 1;
                    }
                    Some(fields) => {
                        let args: Vec<ValueId> = fields
                            .iter()
                            .map(|f| {
                                let h_ty = ssa.interners().legacy_ty(&f);
                                let a = ssa.block_mut(post).insert_arg(k, h_ty, loc.clone());
                                k += 1;
                                a
                            })
                            .collect();
                        let at = ssa.block(post).first_op().map_or(At::End(post), At::Before);
                        let sty = mlircontext::IntoStatic::into_static(ty);
                        let mut b = Build::new(ssa, cx.dialects());
                        let h_res = b.ssa.interners().legacy_ty(&sty);
                        let mut acc = b.value(&llvm::UndefOp { res: h_res, ..Default::default() }, at);
                        for (i, &a) in args.iter().enumerate() {
                            let position = Attribute::dense_array(64, &[i]);
                            acc = b.value(&llvm::InsertValueOp { container: acc, value: a, position, res: b.ssa.interners().legacy_ty(&sty), ..Default::default() }, at);
                        }
                        ssa.value_mut(*r).replace_all_uses(acc);
                    }
                }
            }
            for &b in &blocks {
                let Some(term) = ssa.block(b).last_op().filter(|&t| is_return(ssa, t)) else { continue };
                let raw: Vec<ValueId> = ssa.op(term).operands().to_vec();
                let mut vals: Vec<ValueId> = Vec::with_capacity(raw.len());
                for (v, fields) in raw.into_iter().zip(&split) {
                    match fields {
                        None => vals.push(v),
                        Some(fields) => {
                            let mut bb = Build::new(ssa, cx.dialects());
                            for (i, f) in fields.iter().enumerate() {
                                let position = Attribute::dense_array(64, &[i]);
                                let h_res = bb.ssa.interners().legacy_ty(f);
                                vals.push(bb.value(&llvm::ExtractValueOp { container: v, position, res: h_res, ..Default::default() }, At::Before(term)));
                            }
                        }
                    }
                }
                let (name, state) = if is_llvm {
                    let br = llvm::BrOp { dest: post, dest_operands: vals, ..Default::default() };
                    (alloc::format!("{}.{}", <llvm::BrOp as mlircontext::Op<'a>>::DIALECT, <llvm::BrOp as mlircontext::Op<'a>>::NAME), mlircontext::Op::state(&br, ssa.interners()))
                } else {
                    let br = cf::Br { dest: post, dest_operands: vals, ..Default::default() };
                    (alloc::format!("{}.{}", <cf::Br as mlircontext::Op<'a>>::DIALECT, <cf::Br as mlircontext::Op<'a>>::NAME), mlircontext::Op::state(&br, ssa.interners()))
                };
                cx.dialects().create_state(ssa, name, state, At::Before(term));
                ssa.op_mut(term).erase();
            }
            ssa.op_mut(call).erase();
            ssa.block_mut(new_entry).splice(At::End(head));
            ssa.erase_blocks(&[new_entry]);
        }
        // 复制出来的空函数壳
        ssa.op_mut(copy).erase();
        Some(new_ops.into_iter().filter(|&o| ssa.op(o).exists()).collect())
    }
}

/// 冷调用的被调者上限（op 数；同 LLVM 的 ColdThreshold = 45）
const COLD_LIMIT: usize = 45;

/// 被调者里每个调用另计的代价（LLVM InlineCost 的 CallPenalty 25，按一条 ≈ 5 的量纲折成 5 条；实参另各计 1）
const CALL_PENALTY: usize = 5;

/// 没被常量实参折掉的 `llvm.switch` 另计的代价（它自己那一条之外；同 LLVM InlineCost 的 `onFinalizeSwitch`，按一条 ≈ 5 的量纲）：
/// 不超过 3 个 case 按每个一次比较加跳转（各 2 条），更多的按跳转表（每个 case 1 条，另加取表、跳转 4 条）。
/// 原来整个 switch 只算一条：gimli 的 `DwAt::static_string`（281 路的 `match`）算下来不到 30 条，被并进 `Display::fmt`
/// （13760 字节；LLVM 留成调用，172 字节）
fn switch_cost(cases: usize) -> usize {
    if cases <= 3 { cases * 2 } else { cases + 4 }
}

/// 环里不止一处调用的被调者，调用点折算后不超过这么多条时仍内联（见 [`Inline::should_inline`] 的成环规则；与冷调用上限同一量级）
const CYCLIC_SMALL: usize = 45;

/// [`cold_site`] 往后看的块数
const COLD_WALK: usize = 8;

/// 调用 `call` 之后只会走到 `llvm.unreachable`（panic 路径）：从所在块往后走（至多 [`COLD_WALK`] 个块），
/// 碰到的出口都是 unreachable、没有 return / 回到走过的块以外的环
fn cold_site(ssa: &SsaCfg<'_>, call: OpId) -> bool {
    let Some(b) = ssa.op(call).parent_block() else { return false };
    let mut seen: Vec<mlircontext::BlockId> = Vec::new();
    let mut work = alloc::vec![b];
    while let Some(x) = work.pop() {
        if seen.contains(&x) {
            continue;
        }
        if seen.len() >= COLD_WALK {
            return false;
        }
        seen.push(x);
        let Some(t) = ssa.block(x).last_op() else { return false };
        if ssa.op(t).is::<llvm::UnreachableOp>() {
            continue;
        }
        let succs = ssa.op(t).successors().to_vec();
        if succs.is_empty() {
            // return 或别的出口
            return false;
        }
        work.extend(succs);
    }
    true
}

/// 调用 `call` 所在的块沿唯一前驱往上走（至多 [`COLD_WALK`] 个块），是从一条冷边进来的：前驱以带 `branch_weights` 的
/// `llvm.cond_br` 结束、这条边的权重不超过总和的 1/16（前端按 #[cold] / cold_path / likely / unlikely 给 2000 : 1；同 73 的
/// 冷调用判据）。Vec 的扩容（reserve / grow）、错误分支：hex 的 hexrt 原来把这些冷路径整个内联进来
fn cold_by_weights(ssa: &SsaCfg<'_>, call: OpId) -> bool {
    let Some(mut b) = ssa.op(call).parent_block() else { return false };
    for _ in 0..COLD_WALK {
        let [u] = ssa.block(b).preds() else { return false };
        let t = u.op;
        if let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() {
            let Some(mlircontext::Attribute::DenseArray { values, .. }) = &cb.branch_weights else { return false };
            let ws: Vec<u64> = values.iter().filter_map(|&v| u64::try_from(v).ok()).collect();
            let [wt, wf] = ws[..] else { return false };
            let mine = if u.index == 0 { wt } else { wf };
            return (wt + wf) > 0 && mine * 16 <= wt + wf;
        }
        if !ssa.op(t).is::<llvm::BrOp>() {
            return false;
        }
        let Some(p) = ssa.op(t).parent_block() else { return false };
        b = p;
    }
    false
}

/// 一个 `byval` 参数：序号、元素类型、要求的对齐、元素字节数与 ABI 对齐、被调者是否只读参数内存
struct ByVal {
    arg: usize,
    elem: Type<'static>,
    align: u64,
    size: u64,
    abi: u64,
    read_only: bool,
}

/// 参数属性表 `[{..}, ..]` 第 `i` 项里名为 `name` 的属性
fn arg_attr<'s, 'a>(attrs: &'s Option<Attribute<'a>>, i: usize, name: &str) -> Option<&'s Attribute<'a>> {
    let Some(Attribute::Array(all)) = attrs else { return None };
    let Some(Attribute::Dict(d)) = all.get(i) else { return None };
    d.iter().find(|n| &*n.name == name).and_then(|n| n.value.as_ref())
}

/// 第 `i` 个参数有没有属性 `name`（含 `llvm.noalias` 这种没有值的）
fn arg_has(attrs: &Option<Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(all)) = attrs else { return false };
    let Some(Attribute::Dict(d)) = all.get(i) else { return false };
    d.iter().any(|n| &*n.name == name)
}

fn int_of(a: &Attribute<'_>) -> Option<u64> {
    match a {
        a @ Attribute::Int { .. } => a.as_i64().and_then(|v| u64::try_from(v).ok()),
        _ => None,
    }
}

/// 被调者的 `byval` 参数；元素类型算不出大小时不内联（`None`）
fn byval_plan(ssa: &SsaCfg<'_>, target: OpId) -> Option<Vec<ByVal>> {
    let f = ssa.op(target).get::<llvm::LLVMFuncOp>()?;
    // 没有 memory_effects 就当会写；argMem 不是 write / readwrite 才算只读
    let read_only = f.memory_effects.as_ref().and_then(|m| m.struct_param("argMem")).is_some_and(|a| a != "readwrite" && a != "write");
    let Some(Attribute::Array(all)) = &f.arg_attrs else { return Some(Vec::new()) };
    let mut out = Vec::new();
    for i in 0..all.len() {
        let Some(Attribute::Type(elem)) = arg_attr(&f.arg_attrs, i, "llvm.byval") else { continue };
        let align = arg_attr(&f.arg_attrs, i, "llvm.align").and_then(int_of).unwrap_or(1);
        let (size, abi) = size_align(&MlirDefaultLayout, elem)?;
        out.push(ByVal { arg: i, elem: elem.clone(), align, size, abi, read_only });
    }
    Some(out)
}

/// 值的位置（结果取定义 op 的）
fn value_loc<'a>(ssa: &SsaCfg<'a>, v: ValueId) -> Option<Str<'a>> {
    match ssa.value(v).def() {
        Def::Result(o, _) => ssa.op(o).loc().cloned(),
        _ => ssa.value(v).loc().cloned(),
    }
}

fn i64_attr(v: u64) -> Attribute<'static> {
    Attribute::of_int(v as i128, Type::int(64))
}

/// 别名分析 op（上游 `AliasAnalysisOpInterface`）的（alias_scopes, noalias_scopes）与访问的指针
fn alias_info(ssa: &SsaCfg<'_>, o: OpId) -> Option<(Option<Attribute<'static>>, Option<Attribute<'static>>, Vec<ValueId>)> {
    let op = ssa.op(o);
    // 最常见的读 / 写：按名字认、直接借两个别名域属性、按位置取地址（读的操作数只有地址，写是 [值, 地址]），不 get 出整个结构体
    // （读写的属性多，内联的每个 op 都要查：统筹采样 regex_lite release 的 inline 里 alias_scopes 累计 23%、LoadOp::from_op 6.8%）
    let is_load = op.is::<llvm::LoadOp>();
    if is_load || op.is::<llvm::StoreOp>() {
        let d = op.data();
        let scope = |name: &str| d.prop_or_attr(ssa.interners(), name).map(|a| mlircontext::IntoStatic::into_static(a.clone()));
        let addr = *op.operands().get(if is_load { 0 } else { 1 })?;
        return Some((scope("alias_scopes"), scope("noalias_scopes"), alloc::vec![addr]));
    }
    if let Some(x) = op.get::<llvm::LoadOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.addr]));
    }
    if let Some(x) = op.get::<llvm::StoreOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.addr]));
    }
    if let Some(x) = op.get::<llvm::CallOp>() {
        let ptrs = x.callee_operands.iter().copied().filter(|&v| is_ptr(ssa.value(v).ty())).collect();
        return Some((x.alias_scopes, x.noalias_scopes, ptrs));
    }
    if let Some(x) = op.get::<llvm::AtomicRMWOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.ptr]));
    }
    if let Some(x) = op.get::<llvm::AtomicCmpXchgOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.ptr]));
    }
    if let Some(x) = op.get::<llvm::MemcpyOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.dst, x.src]));
    }
    if let Some(x) = op.get::<llvm::MemcpyInlineOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.dst, x.src]));
    }
    if let Some(x) = op.get::<llvm::MemmoveOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.dst, x.src]));
    }
    if let Some(x) = op.get::<llvm::MemsetOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.dst]));
    }
    if let Some(x) = op.get::<llvm::MemsetInlineOp>() {
        return Some((x.alias_scopes, x.noalias_scopes, alloc::vec![x.dst]));
    }
    None
}

fn is_ptr(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if &*e.name == "llvm.ptr")
}

/// 改写别名分析 op 的 alias_scopes / noalias_scopes
fn set_alias_info(ssa: &mut SsaCfg<'_>, o: OpId, scopes: Option<Attribute<'static>>, noalias: Option<Attribute<'static>>) {
    let op = ssa.op(o);
    // 最常见的读 / 写：两个别名域都是 property 时按槽位直接改这两项，不 get 出整个结构体再 update 写回（结果相同）。
    // 统筹采样（rel-prof-1216i，CYCLIC1 转默认后 regex_lite 单线程 inline 132 → 447）：inline_call 里 alias_scopes 75%，
    // 其中 set_alias_info 七成，几乎全在 LoadOp / StoreOp 的 from_op 与 update
    if op.is::<llvm::LoadOp>() || op.is::<llvm::StoreOp>() {
        let done = ssa.op_mut(o).edit_attrs(|n, itn| {
            let (Some(ks), Some(kn)) = (n.prop_index(itn, "alias_scopes"), n.prop_index(itn, "noalias_scopes")) else { return false };
            let props = n.props_mut();
            if ks >= props.len() || kn >= props.len() {
                return false;
            }
            props[ks] = scopes.as_ref().map(|a| itn.legacy_attr_id(a));
            props[kn] = noalias.as_ref().map(|a| itn.legacy_attr_id(a));
            true
        });
        if done {
            return;
        }
    }
    let op = ssa.op(o);
    let r = if let Some(mut x) = op.get::<llvm::LoadOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::StoreOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::CallOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::AtomicRMWOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::AtomicCmpXchgOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemcpyOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemcpyInlineOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemmoveOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemsetOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemsetInlineOp>() {
        (x.alias_scopes, x.noalias_scopes) = (scopes, noalias);
        ssa.op_mut(o).update(&x)
    } else {
        Ok(())
    };
    r.expect("同名同形的 op");
}

/// 别名分析 op 的两个别名域的驻留句柄（槽位序号、句柄）；读 / 写另给访问的地址。[`alias_scopes`] 用它按句柄记住算过的结果。
/// 只在与 [`alias_info`] 读到的完全一样时给：两项都是 property，缺席的那项也没有同名的可丢弃属性
fn scope_handles(ssa: &SsaCfg<'_>, o: OpId) -> Option<ScopeHandles> {
    let op = ssa.op(o);
    let is_load = op.is::<llvm::LoadOp>();
    let rw = is_load || op.is::<llvm::StoreOp>();
    // 与 `alias_info` 认的种类相同
    if !rw
        && !(op.is::<llvm::CallOp>()
            || op.is::<llvm::AtomicRMWOp>()
            || op.is::<llvm::AtomicCmpXchgOp>()
            || op.is::<llvm::MemcpyOp>()
            || op.is::<llvm::MemcpyInlineOp>()
            || op.is::<llvm::MemmoveOp>()
            || op.is::<llvm::MemsetOp>()
            || op.is::<llvm::MemsetInlineOp>())
    {
        return None;
    }
    let (d, itn) = (op.data(), ssa.interners());
    let (ks, kn) = (d.prop_index(itn, "alias_scopes")?, d.prop_index(itn, "noalias_scopes")?);
    let props = d.props();
    if ks >= props.len() || kn >= props.len() {
        return None;
    }
    if (props[ks].is_none() && d.attr(itn, "alias_scopes").is_some()) || (props[kn].is_none() && d.attr(itn, "noalias_scopes").is_some()) {
        return None;
    }
    let addr = if rw { Some(*op.operands().get(if is_load { 0 } else { 1 })?) } else { None };
    Some(ScopeHandles { ks, kn, scopes: props[ks], noalias: props[kn], addr })
}

struct ScopeHandles {
    ks: usize,
    kn: usize,
    scopes: Option<Attr>,
    noalias: Option<Attr>,
    /// 读 / 写访问的地址；别的种类（调用、memcpy 等）为 `None`，要指针时走 [`alias_info`]
    addr: Option<ValueId>,
}

/// 按槽位直接写两个别名域的句柄（同 [`set_alias_info`] 对读 / 写的快路径，省掉再驻留一次）
fn set_scope_handles(ssa: &mut SsaCfg<'_>, o: OpId, h: &ScopeHandles, scopes: Option<Attr>, noalias: Option<Attr>) {
    ssa.op_mut(o).edit_attrs(|n, _| {
        let props = n.props_mut();
        props[h.ks] = scopes;
        props[h.kn] = noalias;
    });
}

/// `old` 后接 `extra`，按句柄进出（同 `concat_groups` 再驻留）
fn concat_handles(ssa: &SsaCfg<'_>, old: Option<Attr>, extra: &[Attribute<'static>]) -> Option<Attr> {
    let itn = ssa.interners();
    let old = old.map(|a| itn.legacy_attr(a).clone());
    concat_groups(&old, extra).as_ref().map(|a| itn.legacy_attr_id(a))
}

/// 属性文本里出现过的最大 distinct 编号
fn max_distinct(text: &str, max: &mut i64) {
    for part in text.split("distinct[").skip(1) {
        let n: String = part.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(k) = n.parse::<i64>() {
            *max = (*max).max(k);
        }
    }
}

/// `#name<..>` 形式的方言属性
fn ext_attr(text: &str) -> Attribute<'static> {
    let t = text.trim_start_matches('#');
    let (name, body) = t.split_at(t.find('<').unwrap_or(t.len()));
    Attribute::Extended { ext: alloc::boxed::Box::new(mlircontext::Extended { name: Str::from(String::from(name)), body: (!body.is_empty()).then(|| Str::from(String::from(body))), params: Vec::new() }), ty: None }
}

/// 属性 `x` 里的 `distinct[N]` 按 `map` 换成新编号，结果为 `#name<..>` 形式的方言属性（同 `ext_attr(remap_distinct(x 的文本))`）。
/// 已经是 `Extended`（名字里没有 `#`、`<`、`distinct[`，体以 `<` 开头，不带类型）时直接改体：打印出来就是 `#` + 名字 + 体，
/// 结果逐字相同，省掉整个属性打印成文本再拆（统筹采样 regex_lite release 的 inline 里 alias_scopes 23%，其中打印、拼串、
/// 拆回属性占了大半）
fn remap_attr(x: &Attribute<'static>, map: &mut BTreeMap<i64, i64>, next: &mut i64) -> Attribute<'static> {
    if let Attribute::Extended { ext, ty: None } = x
        && ext.params.is_empty()
        && let Some(body) = &ext.body
        && body.starts_with('<')
        && !ext.name.starts_with('#')
        && !ext.name.contains('<')
        && !ext.name.contains("distinct[")
    {
        let body = remap_distinct(body, map, next);
        return Attribute::Extended { ext: alloc::boxed::Box::new(mlircontext::Extended { name: ext.name.clone(), body: Some(Str::from(body)), params: Vec::new() }), ty: None };
    }
    ext_attr(&remap_distinct(&alloc::format!("{x}"), map, next))
}

/// 文本里的 `distinct[N]` 按 `map` 换成新编号（没见过的从 `next` 起分配）
fn remap_distinct(text: &str, map: &mut BTreeMap<i64, i64>, next: &mut i64) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("distinct[") {
        out.push_str(&rest[..i + 9]);
        rest = &rest[i + 9..];
        let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
        rest = &rest[n.len()..];
        let old: i64 = n.parse().unwrap_or(0);
        let new = *map.entry(old).or_insert_with(|| {
            *next += 1;
            *next
        });
        out.push_str(&alloc::format!("{new}"));
    }
    out.push_str(rest);
    out
}

/// 上游 `handleAliasScopes`：深拷贝内联进来的别名域与范围；按 noalias 参数新建别名域；接上调用自己的范围
fn alias_scopes(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, call: OpId, target: OpId, blocks: &[mlircontext::BlockId], copies: &[(OpId, bool)], distinct_next: &mut Option<i64>) {
    let inlined: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).collect();
    // 没有要拷的别名域、没有 noalias 参数、调用自己也没带范围时什么都不用做
    let call_has = ssa.op(call).get::<llvm::CallOp>().is_some_and(|c| c.alias_scopes.is_some() || c.noalias_scopes.is_some());
    let inlined_has = inlined.iter().any(|&o| alias_info(ssa, o).is_some_and(|(sc, na, _)| sc.is_some() || na.is_some()) || ssa.op(o).is::<llvm::NoAliasScopeDeclOp>());
    if !call_has && !inlined_has && !copies.iter().any(|c| c.1) {
        return;
    }
    // 模块里已用的最大 distinct 编号：只在第一次扫，之后沿用递增后的值
    let mut next = match *distinct_next {
        Some(n) => n,
        None => {
            let top = ssa.op(call).ancestors().last().unwrap_or(call);
            let mut m = -1i64;
            for o in ssa.op(top).preorder() {
                for (_, a) in ssa.op(o).data().attr_list(ssa.interners()).chain(ssa.op(o).data().prop_list(ssa.interners())) {
                    max_distinct(&alloc::format!("{a}"), &mut m);
                }
            }
            m
        }
    };
    // 1. 深拷贝（上游 `deepCloneAliasScopes`）
    let mut map: BTreeMap<i64, i64> = BTreeMap::new();
    let clone_list = |a: &Option<Attribute<'static>>, map: &mut BTreeMap<i64, i64>, next: &mut i64| -> Option<Attribute<'static>> {
        let Some(Attribute::Array(xs)) = a else { return a.clone() };
        Some(Attribute::Array(xs.iter().map(|x| remap_attr(x, map, next)).collect()))
    };
    // 编译速度：内联进来的读 / 写成百上千，带的别名域列表却只有几种（同一段代码里的访问共用一份，列表随内联层数变长）。
    // 原来每个 op 都把列表拷出来、改好、再整个驻留一遍（散列与逐项比较整张列表）；这里按输入的驻留句柄记住结果，
    // 每种列表只算一次。结果相同：同一份列表第二次深拷贝时里面的编号都已在 `map` 里，不再分配新编号
    // （采样：syn release，inline 单线程 9.2 s 里 alias_scopes 6.5 s，几乎全在 `legacy_attr_id`）
    let mut cloned: IdMap<Attr, Option<Attr>> = IdMap::default();
    for &o in &inlined {
        if let Some(h) = scope_handles(ssa, o) {
            if h.scopes.is_some() || h.noalias.is_some() {
                let mut deep = |a: Option<Attr>, map: &mut BTreeMap<i64, i64>, next: &mut i64| -> Option<Attr> {
                    let a = a?;
                    if let Some(&r) = cloned.get(&a) {
                        return r;
                    }
                    let itn = ssa.interners();
                    let r = clone_list(&Some(itn.legacy_attr(a).clone()), map, next).as_ref().map(|x| itn.legacy_attr_id(x));
                    cloned.insert(a, r);
                    r
                };
                let sc = deep(h.scopes, &mut map, &mut next);
                let na = deep(h.noalias, &mut map, &mut next);
                set_scope_handles(ssa, o, &h, sc, na);
            }
            continue;
        }
        if let Some((sc, na, _)) = alias_info(ssa, o) {
            if sc.is_some() || na.is_some() {
                let (sc, na) = (clone_list(&sc, &mut map, &mut next), clone_list(&na, &mut map, &mut next));
                set_alias_info(ssa, o, sc, na);
            }
        } else if let Some(mut d) = ssa.op(o).get::<llvm::NoAliasScopeDeclOp>() {
            d.scope = remap_attr(&d.scope, &mut map, &mut next);
            ssa.op_mut(o).update(&d).expect("同一个 op");
        }
    }
    // 2. noalias 参数（上游 `createNewAliasScopesFromNoAliasParameter`）
    let noalias: Vec<ValueId> = copies.iter().filter(|c| c.1).map(|c| ssa.op(c.0).result(0)).collect();
    let all: Vec<ValueId> = copies.iter().map(|c| ssa.op(c.0).result(0)).collect();
    if !noalias.is_empty() {
        let name = ssa.op(call).get::<llvm::CallOp>().and_then(|c| c.callee).map(|a| alloc::format!("{a}")).unwrap_or_default();
        let name = name.trim_start_matches('@').trim_matches('"').to_string();
        let _ = target;
        next += 1;
        let domain = alloc::format!("#llvm.alias_scope_domain<id = distinct[{next}]<>, description = \"{name}\">");
        let mut scopes: Vec<(ValueId, Attribute<'static>)> = Vec::new();
        // 声明放在内联进来的代码之前（上游插在调用前，那时调用还在内联进来的块之前）
        let first = blocks.first().and_then(|&b| ssa.block(b).first_op());
        let mut at = first.map_or(At::Before(call), At::Before);
        for &c in &noalias {
            next += 1;
            let scope = ext_attr(&alloc::format!("#llvm.alias_scope<id = distinct[{next}]<>, domain = {domain}>"));
            let d = Build::new(ssa, cx.dialects()).op(&llvm::NoAliasScopeDeclOp { scope: scope.clone(), ..Default::default() }, at);
            at = At::After(d);
            scopes.push((c, scope));
        }
        // （原列表的句柄，接上的是 `scopes` 里哪几项）→ 接好的列表的句柄
        let mut joined: IdMap<(Option<Attr>, Vec<u32>), Option<Attr>> = IdMap::default();
        for &o in &inlined {
            // 读 / 写：地址按位置取，不物化列表；别的种类指针要从结构体里取，仍走 `alias_info`
            let fast = scope_handles(ssa, o).filter(|h| h.addr.is_some());
            let (sc, na, ptrs) = match &fast {
                Some(h) => (None, None, h.addr.into_iter().collect()),
                None => match alias_info(ssa, o) {
                    Some(x) => x,
                    None => continue,
                },
            };
            let mut based: Vec<ValueId> = Vec::new();
            let mut ok = true;
            for p in ptrs {
                match crate::alias::underlying_objects(ssa, p) {
                    Some(objs) => based.extend(objs),
                    None => ok = false,
                }
            }
            if !ok {
                continue;
            }
            let mut other_known = false;
            let unknown = based.iter().any(|&obj| {
                let Some(d) = ssa.value(obj).defining_op() else { return true };
                if ssa.op(d).is::<llvm::ConstantOp>() || ssa.op(d).is::<llvm::ZeroOp>() {
                    return false;
                }
                if ssa.op(d).is::<llvm::SSACopyOp>() && all.contains(&obj) {
                    other_known |= !noalias.contains(&obj);
                    return false;
                }
                if ssa.op(d).is::<llvm::AllocaOp>() || ssa.op(d).is::<llvm::AddressOfOp>() {
                    other_known = true;
                    return false;
                }
                true
            });
            if unknown {
                continue;
            }
            if let Some(h) = fast {
                let mut join = |old: Option<Attr>, keep: bool| -> Option<Attr> {
                    let which: Vec<u32> = scopes.iter().enumerate().filter(|(_, (c, _))| based.contains(c) == keep).map(|(k, _)| k as u32).collect();
                    if which.is_empty() {
                        return old;
                    }
                    if let Some(&r) = joined.get(&(old, which.clone())) {
                        return r;
                    }
                    let extra: Vec<Attribute<'static>> = which.iter().map(|&k| scopes[k as usize].1.clone()).collect();
                    let r = concat_handles(ssa, old, &extra);
                    joined.insert((old, which), r);
                    r
                };
                let na = join(h.noalias, false);
                // 读 / 写不是调用：只看 other_known
                let sc = if other_known { h.scopes } else { join(h.scopes, true) };
                set_scope_handles(ssa, o, &h, sc, na);
                continue;
            }
            let no: Vec<Attribute<'static>> = scopes.iter().filter(|(c, _)| !based.contains(c)).map(|(_, s)| s.clone()).collect();
            let na = if no.is_empty() { na } else { concat_groups(&na, &no) };
            let sc = if other_known || ssa.op(o).is::<llvm::CallOp>() {
                sc
            } else {
                let yes: Vec<Attribute<'static>> = scopes.iter().filter(|(c, _)| based.contains(c)).map(|(_, s)| s.clone()).collect();
                if yes.is_empty() { sc } else { concat_groups(&sc, &yes) }
            };
            set_alias_info(ssa, o, sc, na);
        }
    }
    for &(c, _) in copies {
        let src = ssa.op(c).operands()[0];
        let r = ssa.op(c).result(0);
        ssa.value_mut(r).replace_all_uses(src);
        ssa.op_mut(c).erase();
    }
    // 3. 调用自己的范围（上游 `appendCallOpAliasScopes`）
    if let Some((sc, na, _)) = alias_info(ssa, call) {
        if sc.is_some() || na.is_some() {
            let extra = |a: &Option<Attribute<'static>>| match a {
                Some(Attribute::Array(xs)) => xs.clone(),
                _ => Vec::new(),
            };
            let (es, en) = (extra(&sc), extra(&na));
            let (mut with_es, mut with_en): (IdMap<Option<Attr>, Option<Attr>>, IdMap<Option<Attr>, Option<Attr>>) = (IdMap::default(), IdMap::default());
            for &o in &inlined {
                if let Some(h) = scope_handles(ssa, o) {
                    let s1 = if es.is_empty() { h.scopes } else { *with_es.entry(h.scopes).or_insert_with(|| concat_handles(ssa, h.scopes, &es)) };
                    let n1 = if en.is_empty() { h.noalias } else { *with_en.entry(h.noalias).or_insert_with(|| concat_handles(ssa, h.noalias, &en)) };
                    set_scope_handles(ssa, o, &h, s1, n1);
                    continue;
                }
                if let Some((s0, n0, _)) = alias_info(ssa, o) {
                    let s1 = if es.is_empty() { s0 } else { concat_groups(&s0, &es) };
                    let n1 = if en.is_empty() { n0 } else { concat_groups(&n0, &en) };
                    set_alias_info(ssa, o, s1, n1);
                }
            }
        }
    }
    *distinct_next = Some(next);
}

/// `old` 后接 `extra`（上游 `concatArrayAttr`）
fn concat_groups(old: &Option<Attribute<'static>>, extra: &[Attribute<'static>]) -> Option<Attribute<'static>> {
    let mut v = match old {
        Some(Attribute::Array(xs)) => xs.clone(),
        _ => Vec::new(),
    };
    v.extend_from_slice(extra);
    Some(Attribute::Array(v))
}

/// 访存 op（上游实现了 `AccessGroupOpInterface` 的）的 `access_groups` 后面接上 `extra`
fn append_access_groups(ssa: &mut SsaCfg<'_>, o: OpId, extra: &[Attribute<'static>]) {
    let op = ssa.op(o);
    let ok = if let Some(mut x) = op.get::<llvm::LoadOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::StoreOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::CallOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::AtomicRMWOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::AtomicCmpXchgOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemcpyOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemcpyInlineOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemmoveOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemsetOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else if let Some(mut x) = op.get::<llvm::MemsetInlineOp>() {
        x.access_groups = concat_groups(&x.access_groups, extra);
        ssa.op_mut(o).update(&x)
    } else {
        Ok(())
    };
    ok.expect("同名同形的 op");
}

/// `op` 及其祖先上最近的 `dlti.dl_spec` 里的自然栈对齐（位，`dlti.stack_alignment`）；没写为 0
fn stack_alignment_bits(ssa: &SsaCfg<'_>, op: OpId) -> u64 {
    let mut cur = Some(op);
    while let Some(o) = cur {
        if let Some(spec) = ssa.op(o).data().attr(ssa.interners(), "dlti.dl_spec") {
            let v = DlSpec::of(spec).and_then(|s| s.string_entry("dlti.stack_alignment")).and_then(|v| v.as_i64());
            return v.and_then(|v| u64::try_from(v).ok()).unwrap_or(0);
        }
        cur = ssa.op(o).parent_op();
    }
    0
}

/// 上游 `hasLifetimeMarkers`：alloca（经 bitcast）已有 lifetime 标记
fn has_lifetime_markers(ssa: &SsaCfg<'_>, alloca: OpId) -> bool {
    crate::alias::uses_of(ssa, ssa.op(alloca).result(0), &crate::alias::LlvmLayout::<crate::alias::P64>::new()).iter().any(|u| matches!(u.kind, crate::alias::UseKind::Lifetime))
}

/// 指针 `v` 已知的对齐；不够 `want` 时尽量提高（原 `llvm.alloca` 改对齐；缺省数据布局没有栈对齐上限）。
/// 返回之后的对齐（上游 `tryToEnforceAlignment`）
fn enforce_alignment(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, v: ValueId, want: u64) -> u64 {
    match ssa.value(v).def() {
        Def::Result(o, _) => {
            if let Some(a) = ssa.op(o).get::<llvm::AllocaOp>() {
                let have = a.alignment.as_ref().and_then(int_of).unwrap_or(1);
                if want <= have {
                    return have;
                }
                // 超过自然栈对齐会触发动态栈重对齐：宁可复制一份（除非原 alloca 已经超过了）
                let natural = stack_alignment_bits(ssa, o);
                if natural != 0 && 8 * want > natural && 8 * have <= natural {
                    return have;
                }
                let loc = ssa.op(o).loc().cloned();
                let new = Build::new(ssa, cx.dialects()).value(&llvm::AllocaOp { alignment: Some(i64_attr(want)), ..a.clone() }, At::Before(o));
                if let Def::Result(n, _) = ssa.value(new).def() {
                    ssa.op_mut(n).set_loc(loc);
                }
                ssa.value_mut(v).replace_all_uses(new);
                ssa.op_mut(o).erase();
                return want;
            }
            if let Some(a) = ssa.op(o).get::<llvm::AddressOfOp>() {
                let Attribute::SymbolRef(path) = &a.global_name else { return 1 };
                let Some(name) = path.last() else { return 1 };
                let top = ssa.op(o).ancestors().last().unwrap_or(o);
                return ssa.op(top).preorder().find_map(|g| ssa.op(g).get::<llvm::GlobalOp>().filter(|g| g.sym_name == **name)).and_then(|g| g.alignment.as_ref().and_then(int_of)).unwrap_or(1);
            }
            1
        }
        Def::Arg(b, i) => {
            let Some(f) = ssa.block(b).parent().and_then(|r| ssa.region(r).parent()).and_then(|f| ssa.op(f).get::<llvm::LLVMFuncOp>()) else { return 1 };
            if ssa.region(f.body).blocks().first() != Some(&b) {
                return 1;
            }
            arg_attr(&f.arg_attrs, i as usize, "llvm.align").and_then(int_of).unwrap_or(1)
        }
        Def::Forward => 1,
    }
}

/// `byval` 实参：需要时在调用者入口块建副本并在调用前 `memcpy`，返回内联后代替形参的指针（上游 `handleByValArgument`）
fn handle_byval(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, call: OpId, entry: mlircontext::BlockId, arg: ValueId, b: &ByVal) -> ValueId {
    if b.read_only && (b.align <= b.abi || enforce_alignment(cx, ssa, arg, b.align) >= b.align) {
        // 提高对齐时原 alloca 换了新的：从调用上重新取实参
        return ssa.op(call).operands()[b.arg];
    }
    let arg = ssa.op(call).operands()[b.arg];
    let align = b.align.max(b.abi);
    let loc = value_loc(ssa, arg);
    let ptr = ssa.value(arg).ty_id();
    let one = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: i64_attr(1), res: mlircontext::Ty::I64, ..Default::default() }, At::Start(entry));
    let alloca = llvm::AllocaOp { array_size: one, alignment: Some(i64_attr(align)), elem_type: Attribute::Type(b.elem.clone()), res: ptr, ..Default::default() };
    let one_op = ssa.value(one).defining_op().expect("constant");
    let copy = Build::new(ssa, cx.dialects()).value(&alloca, At::After(one_op));
    let size = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: i64_attr(b.size), res: mlircontext::Ty::I64, ..Default::default() }, At::Before(call));
    let attrs = Attribute::Array(alloc::vec![Attribute::Dict(alloc::vec![NamedAttr { name: Str::from("llvm.align"), value: Some(i64_attr(align)) }])]);
    let memcpy = llvm::MemcpyOp { dst: copy, src: arg, len: size, is_volatile: Attribute::Bool(false), arg_attrs: Some(attrs), ..Default::default() };
    let m = Build::new(ssa, cx.dialects()).op(&memcpy, At::Before(call));
    for o in [ssa.value(one).defining_op(), ssa.value(copy).defining_op(), ssa.value(size).defining_op(), Some(m)].into_iter().flatten() {
        ssa.op_mut(o).set_loc(loc.clone());
    }
    copy
}

/// `llvm.call` 调 `llvm.func` 能否内联（MLIR `LLVMInlinerInterface::isLegalToInline`）
fn llvm_legal(c: &llvm::CallOp, f: &llvm::LLVMFuncOp) -> bool {
    // passthrough 的各项是字符串，或 [键, 值] 数组
    let passthrough = |words: &[&str]| {
        matches!(&f.passthrough, Some(Attribute::Array(xs)) if xs.iter().any(|x| {
            let key = match x {
                Attribute::Array(kv) => kv.first(),
                x => Some(x),
            };
            matches!(key, Some(Attribute::Str { lit, .. }) if words.contains(&&**lit))
        }))
    };
    // 某个参数的属性字典里有 `name`
    let arg_has = |name: &str| matches!(&f.arg_attrs, Some(Attribute::Array(ds)) if ds.iter().any(|d| matches!(d, Attribute::Dict(xs) if xs.iter().any(|a| &*a.name == name))));
    let vararg = matches!(&f.function_type, Attribute::Type(t) if llvm::LlvmType::llvm_func_vararg(t) == Some(true));
    !(c.no_inline || f.no_inline || f.optimize_none || vararg || f.personality.is_some() || f.garbage_collector.is_some() || f.noduplicate || f.returns_twice || c.noduplicate || c.returns_twice)
        && c.var_callee_type.is_none()
        && c.op_bundle_operands.is_empty()
        && !passthrough(&["noduplicate", "presplitcoroutine", "returns_twice", "strictfp"])
        && !arg_has("llvm.inalloca")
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
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Inline::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 多块的被调者返回字面结构体（Rust 的标量对）：后一半按字段拆成两个块参数，开头拼回结构体；不留结构体块参数
    #[test]
    fn struct_result_split_into_fields() {
        let src = r#"module {
  llvm.func internal @g(%c: i1, %a: i64, %p: !llvm.ptr) -> !llvm.struct<(i64, !llvm.ptr)> {
    %u = llvm.mlir.undef : !llvm.struct<(i64, !llvm.ptr)>
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %s0 = llvm.insertvalue %a, %u[0] : !llvm.struct<(i64, !llvm.ptr)>
    %s1 = llvm.insertvalue %p, %s0[1] : !llvm.struct<(i64, !llvm.ptr)>
    llvm.return %s1 : !llvm.struct<(i64, !llvm.ptr)>
  ^bb2:
    llvm.return %u : !llvm.struct<(i64, !llvm.ptr)>
  }
  llvm.func @f(%c: i1, %a: i64, %p: !llvm.ptr) -> i64 {
    %r = llvm.call @g(%c, %a, %p) : (i1, i64, !llvm.ptr) -> !llvm.struct<(i64, !llvm.ptr)>
    %x = llvm.extractvalue %r[0] : !llvm.struct<(i64, !llvm.ptr)>
    llvm.return %x : i64
  }
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.call @g"), "{got}");
        assert!(!got.lines().any(|l| l.trim_start().starts_with('^') && l.contains("!llvm.struct")), "不留结构体块参数：{got}");
    }

    /// 6 个函数成环、每个调下一个 4 次（互递归 / 去虚化后成环的样子）：逐层内联是 4^k 增长；有调用者增长预算
    /// （caller_budget）时很快停下，输出有界（以前 regex_lite 卡死 22 分钟、35G）
    #[test]
    fn recursive_cycle_budget() {
        let mut src = alloc::string::String::from("module {\n");
        for i in 0..6 {
            let next = (i + 1) % 6;
            src += &alloc::format!("  llvm.func @f{i}(%x: i64) -> i64 {{\n");
            for k in 0..4 {
                src += &alloc::format!("    %c{k} = llvm.call @f{next}(%x) : (i64) -> i64\n");
            }
            src += "    %s0 = llvm.add %c0, %c1 : i64\n    %s1 = llvm.add %c2, %c3 : i64\n    %s2 = llvm.add %s0, %s1 : i64\n    llvm.return %s2 : i64\n  }\n";
        }
        src += "}\n";
        let got = run(&src);
        assert!(got.lines().count() < 6 * 70_000, "{}", got.lines().count());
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

    /// llvm：含 vastart / blocktag 的不内联；以 unreachable 结束的单块被调者照样内联（调用结果由后一半的块参数接）
    #[test]
    fn llvm_denied_and_unreachable() {
        let src = r#"module {
  llvm.func @vs() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.ptr : (i32) -> !llvm.ptr
    llvm.intr.vastart %1 : !llvm.ptr
    llvm.return
  }
  llvm.func @bt(%a: i32) -> i32 {
    llvm.blocktag <id = 1>
    llvm.return %a : i32
  }
  llvm.func @trap(%a: i32) -> i32 {
    "llvm.intr.trap"() : () -> ()
    llvm.unreachable
  }
  llvm.func @caller(%x: i32) -> i32 {
    llvm.call @vs() : () -> ()
    %y = llvm.call @bt(%x) : (i32) -> i32
    %z = llvm.call @trap(%y) : (i32) -> i32
    llvm.return %z : i32
  }
}
"#;
        let got = run(src);
        let caller = &got[got.find("@caller").unwrap()..];
        assert!(caller.contains("llvm.call @vs()") && caller.contains("llvm.call @bt("), "{got}");
        assert!(!caller.contains("llvm.call @trap") && caller.contains("llvm.intr.trap") && caller.contains("llvm.unreachable"), "{got}");
    }

    /// byval：可能写参数内存的被调者拿到入口块里的副本（memcpy 带对齐）；只读且对齐够（原 alloca 提高对齐）时用原指针
    #[test]
    fn llvm_byval() {
        let src = r#"module {
  llvm.func @use(!llvm.ptr)
  llvm.func @writes(%p: !llvm.ptr {llvm.byval = i32, llvm.align = 16}) {
    llvm.call @use(%p) : (!llvm.ptr) -> ()
    llvm.return
  }
  llvm.func @reads(%p: !llvm.ptr {llvm.byval = i16, llvm.align = 16}) attributes {memory_effects = #llvm.memory_effects<other = read, argMem = read, inaccessibleMem = read, errnoMem = none, targetMem0 = none, targetMem1 = none>} {
    llvm.call @use(%p) : (!llvm.ptr) -> ()
    llvm.return
  }
  llvm.func @caller(%q: !llvm.ptr) {
    %n = llvm.mlir.constant(4 : i64) : i64
    %a = llvm.alloca %n x i16 {alignment = 1 : i64} : (i64) -> !llvm.ptr
    llvm.br ^bb1
  ^bb1:
    llvm.call @writes(%q) : (!llvm.ptr) -> ()
    llvm.call @reads(%a) : (!llvm.ptr) -> ()
    llvm.return
  }
}
"#;
        let got = run(src);
        let caller = &got[got.find("@caller").unwrap()..];
        let (entry, rest) = caller.split_at(caller.find("^bb1").unwrap());
        assert!(entry.contains("x i32 {alignment = 16 : i64}"), "{got}");
        assert!(entry.contains("x i16 {alignment = 16 : i64}") && !entry.contains("alignment = 1 :"), "{got}");
        assert_eq!(rest.matches("llvm.intr.memcpy").count(), 1, "{got}");
        assert!(rest.contains("llvm.align = 16 : i64"), "{got}");
        assert!(!rest.contains("@writes") && !rest.contains("@reads"), "{got}");
    }

    /// llvm.func：入口块常量大小的 alloca 挪到调用者入口块，`llvm.return` 改成 `llvm.br`；内部链接的被调者用完删掉；
    /// 变参的被调者不内联
    #[test]
    fn llvm_func() {
        let src = r#"module {
  llvm.func internal @pick(%c: i1, %a: i32) -> i32 {
    %one = llvm.mlir.constant(1 : i64) : i64
    %p = llvm.alloca %one x i32 : (i64) -> !llvm.ptr
    llvm.store %a, %p : i32, !llvm.ptr
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %v = llvm.load %p : !llvm.ptr -> i32
    llvm.return %v : i32
  ^bb2:
    llvm.return %a : i32
  }
  llvm.func @va(%a: i32, ...) -> i32 {
    llvm.return %a : i32
  }
  llvm.func @caller(%c: i1, %x: i32) -> i32 {
    %r = llvm.call @pick(%c, %x) : (i1, i32) -> i32
    %s = llvm.call @va(%r) vararg(!llvm.func<i32 (i32, ...)>) : (i32) -> i32
    llvm.return %s : i32
  }
}
"#;
        let want = r#"module {
  llvm.func @va(%arg0: i32, ...) -> i32 {
    llvm.return %arg0 : i32
  }
  llvm.func @caller(%arg0: i1, %arg1: i32) -> i32 {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    llvm.intr.lifetime.start %1 : !llvm.ptr
    llvm.store %arg1, %1 : i32, !llvm.ptr
    llvm.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %2 = llvm.load %1 : !llvm.ptr -> i32
    llvm.intr.lifetime.end %1 : !llvm.ptr
    llvm.br ^bb3(%2 : i32)
  ^bb2:  // pred: ^bb0
    llvm.intr.lifetime.end %1 : !llvm.ptr
    llvm.br ^bb3(%arg1 : i32)
  ^bb3(%3: i32):  // 2 preds: ^bb1, ^bb2
    %4 = llvm.call @va(%3) vararg(!llvm.func<i32 (i32, ...)>) : (i32) -> i32
    llvm.return %4 : i32
  }
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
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

    /// 被调者带 cold：再小也不内联（扩容冷路径 do_reserve_and_handle 留成调用）
    #[test]
    fn cold_callee_not_inlined() {
        let src = r#"module {
  llvm.func internal @slow(%x: i64) -> i64 attributes {cold} {
    %a = llvm.add %x, %x : i64
    llvm.return %a : i64
  }
  llvm.func @f(%x: i64) -> i64 {
    %b = llvm.call @slow(%x) : (i64) -> i64
    llvm.return %b : i64
  }
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Inline::new().callee_limit(Some(200))).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        let f = &got[got.find("llvm.func @f").expect("f")..];
        assert!(f.contains("llvm.call @slow"), "{got}");
    }

    /// 60 路的 switch（各路只传常量）：op 没几条，按 case 数计超过上限，不内联；常量实参把 switch 折掉的调用点照常内联
    #[test]
    fn big_switch_counts_cases() {
        let cases: String = (0..60).map(|i| format!("      {i}: ^m(%k{} : i64)", i % 3)).collect::<Vec<_>>().join(",\n");
        let src = format!(
            r#"module {{
  llvm.func internal @name(%x: i64) -> i64 {{
    %k0 = llvm.mlir.constant(10 : i64) : i64
    %k1 = llvm.mlir.constant(11 : i64) : i64
    %k2 = llvm.mlir.constant(12 : i64) : i64
    llvm.switch %x : i64, ^m(%k0 : i64) [
{cases}
    ]
  ^m(%r: i64):
    llvm.return %r : i64
  }}
  llvm.func @f(%x: i64) -> i64 {{
    %a = llvm.call @name(%x) : (i64) -> i64
    llvm.return %a : i64
  }}
  llvm.func @g() -> i64 {{
    %c = llvm.mlir.constant(7 : i64) : i64
    %a = llvm.call @name(%c) : (i64) -> i64
    llvm.return %a : i64
  }}
}}
"#
        );
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, &src, &crate::test_exec()).unwrap();
        PassManager::new().add(Inline::new().callee_limit(Some(30))).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        let f = &got[got.find("llvm.func @f").expect("f")..got.find("llvm.func @g").expect("g")];
        assert!(f.contains("llvm.call @name"), "{got}");
        let g = &got[got.find("llvm.func @g").expect("g")..];
        assert!(!g.contains("llvm.call @name"), "{got}");
    }

    /// 冷调用点（调用之后只通向 unreachable，panic 路径）：超过 COLD_LIMIT 的被调者不内联；同一个被调者在热路径上照常内联
    #[test]
    fn cold_site_not_inlined() {
        let src = r#"module {
  llvm.func internal @big(%v0: i64) -> i64 {
    %v1 = llvm.add %v0, %v0 : i64
    %v2 = llvm.add %v1, %v1 : i64
    %v3 = llvm.add %v2, %v2 : i64
    %v4 = llvm.add %v3, %v3 : i64
    %v5 = llvm.add %v4, %v4 : i64
    %v6 = llvm.add %v5, %v5 : i64
    %v7 = llvm.add %v6, %v6 : i64
    %v8 = llvm.add %v7, %v7 : i64
    %v9 = llvm.add %v8, %v8 : i64
    %v10 = llvm.add %v9, %v9 : i64
    %v11 = llvm.add %v10, %v10 : i64
    %v12 = llvm.add %v11, %v11 : i64
    %v13 = llvm.add %v12, %v12 : i64
    %v14 = llvm.add %v13, %v13 : i64
    %v15 = llvm.add %v14, %v14 : i64
    %v16 = llvm.add %v15, %v15 : i64
    %v17 = llvm.add %v16, %v16 : i64
    %v18 = llvm.add %v17, %v17 : i64
    %v19 = llvm.add %v18, %v18 : i64
    %v20 = llvm.add %v19, %v19 : i64
    %v21 = llvm.add %v20, %v20 : i64
    %v22 = llvm.add %v21, %v21 : i64
    %v23 = llvm.add %v22, %v22 : i64
    %v24 = llvm.add %v23, %v23 : i64
    %v25 = llvm.add %v24, %v24 : i64
    %v26 = llvm.add %v25, %v25 : i64
    %v27 = llvm.add %v26, %v26 : i64
    %v28 = llvm.add %v27, %v27 : i64
    %v29 = llvm.add %v28, %v28 : i64
    %v30 = llvm.add %v29, %v29 : i64
    %v31 = llvm.add %v30, %v30 : i64
    %v32 = llvm.add %v31, %v31 : i64
    %v33 = llvm.add %v32, %v32 : i64
    %v34 = llvm.add %v33, %v33 : i64
    %v35 = llvm.add %v34, %v34 : i64
    %v36 = llvm.add %v35, %v35 : i64
    %v37 = llvm.add %v36, %v36 : i64
    %v38 = llvm.add %v37, %v37 : i64
    %v39 = llvm.add %v38, %v38 : i64
    %v40 = llvm.add %v39, %v39 : i64
    %v41 = llvm.add %v40, %v40 : i64
    %v42 = llvm.add %v41, %v41 : i64
    %v43 = llvm.add %v42, %v42 : i64
    %v44 = llvm.add %v43, %v43 : i64
    %v45 = llvm.add %v44, %v44 : i64
    %v46 = llvm.add %v45, %v45 : i64
    %v47 = llvm.add %v46, %v46 : i64
    %v48 = llvm.add %v47, %v47 : i64
    %v49 = llvm.add %v48, %v48 : i64
    %v50 = llvm.add %v49, %v49 : i64
    %v51 = llvm.add %v50, %v50 : i64
    %v52 = llvm.add %v51, %v51 : i64
    %v53 = llvm.add %v52, %v52 : i64
    %v54 = llvm.add %v53, %v53 : i64
    %v55 = llvm.add %v54, %v54 : i64
    %v56 = llvm.add %v55, %v55 : i64
    %v57 = llvm.add %v56, %v56 : i64
    %v58 = llvm.add %v57, %v57 : i64
    %v59 = llvm.add %v58, %v58 : i64
    %v60 = llvm.add %v59, %v59 : i64
    llvm.return %v60 : i64
  }
  llvm.func @panic(i64)
  llvm.func @f(%c: i1, %x: i64) -> i64 {
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %a = llvm.call @big(%x) : (i64) -> i64
    llvm.call @panic(%a) : (i64) -> ()
    llvm.unreachable
  ^bb2:
    %b = llvm.call @big(%x) : (i64) -> i64
    llvm.return %b : i64
  }
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Inline::new().callee_limit(Some(200))).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        let f = &got[got.find("llvm.func @f").expect("f")..];
        assert_eq!(f.matches("llvm.call @big").count(), 1, "冷路径上的那次留着、热路径上的内联：{got}");
    }
}
