//! `PassManager`：按顺序运行一串 pass；嵌套的管线按 op 并行。

use functable::{Executor, MultiThreadExecutor};
use mlircontext::{Context, Op, OpId, Traits};
use mlirformat::dialects::builtin;
use mlircontext::{At, LendPlan, StaticSingleAssignment, LendError};

use crate::{Pass, PassCx, PassError};

/// 一串 pass，依次跑在同一个 op 上；它自身也是 [`Pass`]。
///
/// ```ignore
/// let pm = PassManager::new().nest("func.func", PassManager::new().add(Canonicalize).add(CommonSubexpressionElimination));
/// pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &MultiThreadExecutor::default())?;
/// ```
pub struct PassManager {
    anchor: Option<String>,
    passes: Vec<Box<dyn Pass>>,
    /// 每个 pass 跑完往 stderr 打一行耗时（`MLIRUNO_TIME\t<pass>\t<微秒>`，按函数的 pass 每个函数一行）：环境变量
    /// MLIRUNO_TIME_PASSES 设了时为真，建管线时读一次（查编译慢在哪个 pass，SPEC 12.18.1）
    timing: bool,
    /// 每个 pass 跑完往 stderr 打一行"改了没有"（`MLIRUNO_STAT\t<pass>\t<0/1>\t<op 数>\t<函数名>`，按函数的 pass 每个函数一行）：
    /// 环境变量 MLIRUNO_PASS_STATS 设了时为真，建管线时读一次。找整条流水线上一处都没改过的遍（删掉它逐字节不变）
    stats: bool,
}

impl Default for PassManager {
    fn default() -> Self {
        Self { anchor: None, passes: Vec::new(), timing: std::env::var_os("MLIRUNO_TIME_PASSES").is_some(), stats: std::env::var_os("MLIRUNO_PASS_STATS").is_some() }
    }
}

impl PassManager {
    /// 不限定 op 的空管线
    pub fn new() -> Self {
        Self::default()
    }

    /// 只能跑在名为 `anchor` 的 op 上的空管线
    pub fn on(anchor: impl Into<String>) -> Self {
        Self { anchor: Some(anchor.into()), ..Self::default() }
    }

    /// 追加一个 pass
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, pass: impl Pass + 'static) -> Self {
        self.passes.push(Box::new(pass));
        self
    }

    /// 追加嵌套管线：对当前 op 的直接子 op 中名为 `anchor` 的每一个，并行运行 `inner`；
    /// `anchor` 为 `any` 时（MLIR 的不限 op 的管线）对每个与外隔离的直接子 op 运行
    pub fn nest(self, anchor: impl Into<String>, inner: PassManager) -> Self {
        let anchor = anchor.into();
        let inner = PassManager {
            anchor: (anchor != ANY).then(|| anchor.clone()),
            passes: inner.passes,
            timing: inner.timing,
            stats: inner.stats,
        };
        self.add(Nest { anchor, inner })
    }

    /// 拆成逐个 pass 的子管线（锚点不变），各带 pass 名：查错时逐个跑、每个之后看 IR。
    /// 子管线之间没有按函数成组并行，正常编译不用它
    pub fn split(self) -> Vec<(String, PassManager)> {
        let anchor = self.anchor;
        let (timing, stats) = (self.timing, self.stats);
        self.passes.into_iter().map(|p| (String::from(p.name()), PassManager { anchor: anchor.clone(), passes: alloc::vec![p], timing, stats })).collect()
    }

    /// 入口：把顶层块看作根，对其中名字符合本管线锚点的每个 op 运行本管线（隔离的 op 并行）
    pub fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let top = ssa.cfg().top();
        if self.anchor.is_none() && self.needs_symbol_table() && ssa.block(top).ops().any(|o| !cx.ctx().has_trait(ssa.op(o).data(), Traits::SYMBOL_TABLE)) {
            return self.run_in_implicit_module(cx, ssa, exec);
        }
        let ops: Vec<OpId> = ssa.block(top).ops().filter(|&o| self.anchor.as_deref().is_none_or(|a| matches_anchor(cx, ssa, o, a))).collect();
        run_each(self, cx, ssa, ops, exec)
    }

    /// 顶层的 op 临时套进一个 `builtin.module`（mlir-opt 的隐式 module），在它上面跑本管线，再把 op 放回顶层
    fn run_in_implicit_module<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let top = ssa.cfg().top();
        let module = builtin::ModuleOp::default();
        let name = alloc::format!("{}.{}", <builtin::ModuleOp as Op>::DIALECT, <builtin::ModuleOp as Op>::NAME);
        let mut state = Op::state(&module, ssa.cfg().interners());
        state.kind = cx.dialects().kind_of(&name);
        let m = ssa.create(name, state);
        let body = ssa.region_mut(ssa.op(m).regions()[0]).add_block();
        ssa.block_mut(top).splice(At::End(body));
        ssa.op_mut(m).insert(At::End(top));
        let r = self.run_on(cx, ssa, m, exec);
        if ssa.op(m).exists() {
            ssa.block_mut(body).splice(At::Before(m));
            ssa.op_mut(m).erase();
        }
        r
    }

    /// 在 `op` 上依次跑各个 pass（查锚点）；`op` 是模块时，相邻的按函数的 pass（[`Pass::per_function`]）成组按函数并行
    fn run_on<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let module = ssa.op(op).is::<builtin::ModuleOp>();
        let mut i = 0;
        while i < self.passes.len() {
            let p = &self.passes[i];
            if let Some(a) = p.anchor()
                && &**ssa.op(op).data().name() != a
            {
                return Err(PassError::new(p.name(), format!("只能跑在 {a} 上，当前 op 是 {}", ssa.op(op).data().name())).at(op));
            }
            let n = if module { self.passes[i..].iter().take_while(|q| q.per_function() && q.anchor().is_none()).count() } else { 0 };
            if n == 0 {
                timed((self.timing, self.stats), p.name(), ssa, op, |ssa| p.run(cx, ssa, op, exec))?;
                i += 1;
                continue;
            }
            let children = isolated_children(cx.ctx(), ssa, op);
            run_each(&Group(&self.passes[i..i + n], (self.timing, self.stats)), cx, ssa, children, exec)?;
            // 各函数跑完后，模块顶层（隔离的子 op 以外）由要管它的 pass 再看一遍（Pass::run_top）
            for q in &self.passes[i..i + n] {
                q.run_top(cx, ssa, op, exec)?;
            }
            i += n;
        }
        Ok(())
    }
}

/// 跑 `f`；`on` 时往 stderr 打一行 pass 名、耗时（微秒）、跑之前 `op` 里的 op 数与函数名（`llvm.func` 的符号名，别的 op 空）
fn timed<'a, T>((on, stats): (bool, bool), name: &str, ssa: &mut StaticSingleAssignment<'_>, op: OpId, f: impl FnOnce(&mut StaticSingleAssignment<'_>) -> T) -> T {
    if !on && !stats {
        return f(ssa);
    }
    let n = ssa.op(op).preorder().count();
    let sym = match ssa.op(op).get::<mlirformat::dialects::llvm::LLVMFuncOp>().map(|g| g.sym_name) {
        Some(AttrData::Str { lit, .. }) => String::from(&*lit),
        _ => String::new(),
    };
    let before = stats.then(|| fingerprint(ssa, op));
    let t = std::time::Instant::now();
    let r = f(ssa);
    if on {
        std::eprintln!("MLIRUNO_TIME\t{name}\t{}\t{n}\t{sym}", t.elapsed().as_micros());
    }
    if let Some(b) = before {
        // 跑完 op 被删掉 / 换掉（选指令换成新的函数 op）也算改过
        let changed = !ssa.op(op).exists() || fingerprint(ssa, op) != b;
        std::eprintln!("MLIRUNO_STAT\t{name}\t{}\t{n}\t{sym}", u8::from(changed));
    }
    r
}

/// `op` 连同内部的指纹（[`PassManager::stats`] 用）：先序各 op 的名字、操作数、结果、属性（Debug 形式）与各块参数个数的哈希
fn fingerprint(ssa: &StaticSingleAssignment<'_>, op: OpId) -> u64 {
    use core::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for o in ssa.op(op).preorder() {
        alloc::format!("{:?}", ssa.op(o).data()).hash(&mut h);
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                ssa.block(b).args().len().hash(&mut h);
            }
        }
    }
    h.finish()
}

/// 一组按函数的 pass：在一个函数上依次跑完（第二项：是否计时，见 [`PassManager::timing`]）
struct Group<'p>(&'p [Box<dyn Pass>], (bool, bool));

impl Pass for Group<'_> {
    fn name(&self) -> &str {
        self.0.first().map_or("group", |p| p.name())
    }

    fn per_function(&self) -> bool {
        true
    }

    /// 依次跑；某个 pass 把函数换成了新 op（如选指令把 `llvm.func` 换成 `func.func`）时，后面的跑在新 op 上（按位置找：原来的
    /// 前一个之后、块首），删掉了（如删掉声明）时后面的不跑
    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut op = op;
        for p in self.0 {
            let (block, prev, next) = (ssa.op(op).parent_block(), ssa.op(op).prev(), ssa.op(op).next());
            timed(self.1, p.name(), ssa, op, |ssa| p.run(cx, ssa, op, exec))?;
            if ssa.op(op).exists() {
                continue;
            }
            let Some(block) = block else { return Ok(()) };
            let at = match prev {
                Some(q) => ssa.op(q).next(),
                None => ssa.block(block).first_op(),
            };
            match at {
                Some(n) if Some(n) != next => op = n,
                _ => return Ok(()),
            }
        }
        Ok(())
    }
}

impl Pass for PassManager {
    fn name(&self) -> &str {
        "pass-manager"
    }

    fn anchor(&self) -> Option<&str> {
        self.anchor.as_deref()
    }

    fn needs_symbol_table(&self) -> bool {
        self.passes.iter().any(|p| p.needs_symbol_table())
    }

    fn reads_outer_symbols(&self) -> bool {
        self.passes.iter().any(|p| p.reads_outer_symbols())
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.run_on(cx, ssa, op, exec)
    }
}

/// 不限 op 的锚点
const ANY: &str = "any";

/// `o` 符合锚点 `anchor`：同名，或锚点是 `any` 且 `o` 与外隔离
fn matches_anchor(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, o: OpId, anchor: &str) -> bool {
    let op = ssa.op(o).data();
    if anchor == ANY {
        return cx.ctx().has_trait(op, Traits::IS_ISOLATED_FROM_ABOVE);
    }
    **op.name() == *anchor
}

/// 嵌套：对直接子 op 中名为 `anchor` 的每一个运行 `inner`
struct Nest {
    anchor: String,
    inner: PassManager,
}

impl Pass for Nest {
    fn name(&self) -> &str {
        "nest"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut ops = Vec::new();
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                ops.extend(ssa.block(b).ops().filter(|&o| matches_anchor(cx, ssa, o, &self.anchor)));
            }
        }
        run_each(&self.inner, cx, ssa, ops, exec)
    }
}

/// 在每个 `ops` 上运行 `pass`：只有一个 op（或 pass 要看外面的符号）时原地依次运行；否则各自借出成独立的 IR 并行运行，再归还。
///
/// 分批借出（每批是线程数的若干倍）：同一时刻只有少数 op 在子 IR 中（父 IR 的槽位不释放，全部一次借出会让内存翻倍）。
/// 借出、归还要独占父 IR，只能一个线程做：每一轮里并行跑这一批的同时，另一个任务归还上一批、借出下一批，
/// 借还不占关键路径
pub(super) fn run_each<'a>(pass: &dyn Pass, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, ops: Vec<OpId>, exec: &MultiThreadExecutor) -> Result<(), PassError> {
    // 单线程也照样借出（只是不并行）：原地跑与借出跑的编号次序不同，后面按编号排序的地方产物会分叉；借出与否只看 op，
    // 不看线程数，任何线程数产物逐字节相同
    if ops.len() <= 1 || pass.reads_outer_symbols() {
        return ops.into_iter().try_for_each(|op| pass.run(cx, ssa, op, exec));
    }
    let chunks: Vec<&[OpId]> = ops.chunks(exec.threads() * 32).collect();
    let mut cur = lend_all(pass, ssa, chunks[0], exec)?;
    let mut prev: Lent<'a> = Vec::new();
    for k in 0..chunks.len() {
        let mut results: Vec<Result<(), PassError>> = (0..cur.len()).map(|_| Ok(())).collect();
        let mut next: Result<Lent<'a>, PassError> = Ok(Vec::new());
        let upcoming = chunks.get(k + 1).copied();
        {
            let (parent, done, next) = (&mut *ssa, &mut prev, &mut next);
            exec.scope(|s| {
                // 借还只能一个线程依次做，是这一轮里最长的一件：最先加（先加的先被领走），免得别的都做完了还在等它
                s.execute(move || {
                    give_back(parent, core::mem::take(done));
                    if let Some(c) = upcoming {
                        *next = lend_all(pass, parent, c, exec);
                    }
                }, None);
                for ((op, child), out) in cur.iter_mut().zip(results.iter_mut()) {
                    let op = *op;
                    s.execute(move || *out = pass.run(cx, child, op, exec), None);
                }
            });
        }
        prev = core::mem::replace(&mut cur, Vec::new());
        let ran: Result<(), PassError> = results.into_iter().collect();
        match (ran, next) {
            (Ok(()), Ok(n)) => cur = n,
            (ran, next) => {
                give_back(ssa, prev);
                if let Ok(n) = next {
                    give_back(ssa, n);
                    return ran;
                }
                return ran.and(next.map(drop));
            }
        }
    }
    give_back(ssa, prev);
    Ok(())
}

/// `root` 的 region 里可以借出单独处理的 op：隔离，且没有 operand、结果、后继
pub(super) fn isolated_children(ctx: &Context, ssa: &StaticSingleAssignment<'_>, root: OpId) -> Vec<OpId> {
    let mut out = Vec::new();
    for &r in ssa.op(root).regions() {
        for &b in ssa.region(r).blocks() {
            out.extend(ssa.block(b).ops().filter(|&o| {
                let op = ssa.op(o).data();
                ctx.has_trait(op, Traits::IS_ISOLATED_FROM_ABOVE) && op.operands().is_empty() && op.results().is_empty() && op.successors().is_empty()
            }));
        }
    }
    out
}

/// 借出的 IR：（op，它的子 IR）
type Lent<'a> = Vec<(OpId, StaticSingleAssignment<'_>)>;

/// 借出 `ops`；有一个借不出就一个也不借，报错（报的是次序上第一个借不出的）。
///
/// 能不能借出的检查与遍历只读父 IR，分给各线程同时做（[`StaticSingleAssignment::lend_plan`]）；把 op 搬进子 IR 也由各线程同时做
/// （[`StaticSingleAssignment::lend_many`]）。编译速度：原来整个借出都在一个线程上，30000 个函数时占 pass 阶段墙钟的六成（量过）
fn lend_all<'a>(pass: &dyn Pass, ssa: &mut StaticSingleAssignment<'_>, ops: &[OpId], exec: &MultiThreadExecutor) -> Result<Lent<'a>, PassError> {
    let mut plans: Vec<Option<Result<LendPlan, LendError>>> = ops.iter().map(|_| None).collect();
    {
        let shared = &*ssa;
        let group = ops.len().div_ceil(exec.threads() * 4).max(1);
        exec.scope(|s| {
            for (ops, outs) in ops.chunks(group).zip(plans.chunks_mut(group)) {
                s.execute(move || {
                    for (&op, out) in ops.iter().zip(outs) {
                        *out = Some(shared.lend_plan(op));
                    }
                }, None);
            }
        });
    }
    let mut ready = Vec::with_capacity(ops.len());
    for (&op, plan) in ops.iter().zip(plans) {
        match plan.expect("每个 op 都准备过") {
            Ok(p) => ready.push((op, p)),
            Err(e) => return Err(PassError::new(pass.name(), format!("{} 不能并行处理：{e}", ssa.op(op).data().name())).at(op)),
        }
    }
    let (roots, plans): (Vec<OpId>, Vec<LendPlan>) = ready.into_iter().unzip();
    Ok(roots.into_iter().zip(ssa.lend_many(plans, exec)).collect())
}

/// 归还借出的 IR（按借出顺序）
fn give_back<'a>(ssa: &mut StaticSingleAssignment<'_>, lent: Lent<'a>) {
    for (_, child) in lent {
        ssa.unlend(child).expect("归还借出的 op");
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func};
    use mlirformat::{Dialect, Dialects};
    use core::num::NonZeroUsize;

    use super::*;

    /// 测试用的小 pass：删掉函数里结果没被使用的 `arith.constant`
    struct DeadConstants;

    impl Pass for DeadConstants {
        fn name(&self) -> &str {
            "dead-constants"
        }

        fn anchor(&self) -> Option<&str> {
            Some("func.func")
        }

        fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
            let dead: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<arith::Constant>() && !ssa.value(ssa.op(o).result(0)).has_uses()).collect();
            for o in dead {
                ssa.op_mut(o).erase();
            }
            Ok(())
        }
    }

    fn dialects() -> Dialects {
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        let mut d = Dialects::new();
        d.add(f);
        d.add(a);
        d
    }

    const SRC: &str = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  return %0 : i32
}
func.func @g(%arg0: i32) -> i32 {
  %c3_i32 = arith.constant 3 : i32
  return %arg0 : i32
}
func.func @h() -> i32 {
  %c4_i32 = arith.constant 4 : i32
  return %c4_i32 : i32
}
";

    const WANT: &str = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  return %0 : i32
}
func.func @g(%arg0: i32) -> i32 {
  return %arg0 : i32
}
func.func @h() -> i32 {
  %c4_i32 = arith.constant 4 : i32
  return %c4_i32 : i32
}
";

    /// 单线程（原地依次）与多线程（借出、并行、归还）结果相同
    #[test]
    fn nested_parallel_matches_serial() {
        let ctx = Context::new();
        let ds = dialects();
        let pm = PassManager::on("func.func").add(DeadConstants);
        for exec in &[MultiThreadExecutor::from(NonZeroUsize::MIN), MultiThreadExecutor::default()] {
            let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
            pm.run(PassCx::new(&ctx, &ds), &mut ssa, exec).unwrap();
            assert_eq!(ds.print(&ctx, &ssa, false, &crate::test_exec()), WANT, "threads = {}", exec.threads());
        }
    }

    /// 一个函数上的 pass panic：别的函数照样跑完，然后在调用处抛出那个 panic
    #[test]
    fn panic_in_a_task_reaches_the_caller() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        struct Trap<'n>(&'n AtomicUsize);
        impl Pass for Trap<'_> {
            fn name(&self) -> &str {
                "trap"
            }

            fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
                assert!(ssa.op(op).get::<func::FuncOp>().is_some_and(|f| &*f.sym_name != "f"), "在 @f 上出错");
                self.0.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
        }
        let ctx = Context::new();
        let ds = dialects();
        for threads in [1, 4] {
            let exec = MultiThreadExecutor::from(NonZeroUsize::new(threads).unwrap());
            let mut ssa = ds.parse(&ctx, SRC, &exec).unwrap();
            let ran = AtomicUsize::new(0);
            let ops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
            let run = core::panic::AssertUnwindSafe(|| run_each(&Trap(&ran), PassCx::new(&ctx, &ds), &mut ssa, ops, &exec));
            let panic = std::panic::catch_unwind(run).unwrap_err();
            assert_eq!(panic.downcast_ref::<&str>(), Some(&"在 @f 上出错"), "threads = {threads}");
            assert_eq!(ran.into_inner(), 2, "threads = {threads}");
            // 执行器还能接着用
            let again = ds.parse(&ctx, SRC, &exec).unwrap();
            assert_eq!(ds.print(&ctx, &again, false, &exec), SRC, "threads = {threads}");
        }
    }

    /// 锚点对不上的 pass 报错，不静默跳过
    #[test]
    fn anchor_mismatch_is_an_error() {
        let ctx = Context::new();
        let ds = dialects();
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        PassManager::new()
            .add(DeadConstants)
            .run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec())
            .expect("顶层 op 都是 func.func，应当能跑");
        let f = ssa.block(ssa.cfg().top()).first_op().unwrap();
        let ret = ssa.block(ssa.region(ssa.op(f).regions()[0]).blocks()[0]).last_op().unwrap();
        let pm = PassManager::new().add(DeadConstants);
        let err = Pass::run(&pm, PassCx::new(&ctx, &ds), &mut ssa, ret, &crate::test_exec()).unwrap_err();
        assert_eq!(err.pass(), "dead-constants");
    }
}
