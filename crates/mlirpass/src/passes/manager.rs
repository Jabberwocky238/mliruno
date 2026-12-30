//! `PassManager`：按顺序运行一串 pass；嵌套的管线按 op 并行。

use functable::Executor;
use mlircontext::{Lend, Context, Op, OpId, Traits, AttrData, ControlFlowGraph};
use mlirformat::dialects::builtin;
use mlircontext::{At, StaticSingleAssignment, LendError};

use crate::{Pass, PassCx, PassError};

/// 一串 pass，依次跑在同一个 op 上；它自身也是 [`Pass`]。
///
/// ```ignore
/// let pm = PassManager::new().nest("func.func", PassManager::new().add(Canonicalize).add(CommonSubexpressionElimination));
/// let behaviors = Behaviors::upstream(&dialects);
/// pm.run((&MultiThreadExecutor::default(), PassCx::new(&ctx, &dialects, &behaviors)), &mut ssa)?;
/// ```
pub struct PassManager<E> {
    anchor: Option<String>,
    passes: Vec<Box<dyn Pass<E>>>,
    /// 每个 pass 跑完往 stderr 打一行耗时（`MLIRUNO_TIME\t<pass>\t<微秒>`，按函数的 pass 每个函数一行）：环境变量
    /// MLIRUNO_TIME_PASSES 设了时为真，建管线时读一次（查编译慢在哪个 pass，SPEC 12.18.1）
    timing: bool,
    /// 每个 pass 跑完往 stderr 打一行"改了没有"（`MLIRUNO_STAT\t<pass>\t<0/1>\t<op 数>\t<函数名>`，按函数的 pass 每个函数一行）：
    /// 环境变量 MLIRUNO_PASS_STATS 设了时为真，建管线时读一次。找整条流水线上一处都没改过的遍（删掉它逐字节不变）
    stats: bool,
}

impl<E> Default for PassManager<E> {
    fn default() -> Self {
        Self { anchor: None, passes: Vec::new(), timing: std::env::var_os("MLIRUNO_TIME_PASSES").is_some(), stats: std::env::var_os("MLIRUNO_PASS_STATS").is_some() }
    }
}

impl<E: Executor + Sync> PassManager<E> {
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
    pub fn add(mut self, pass: impl Pass<E> + 'static) -> Self {
        self.passes.push(Box::new(pass));
        self
    }

    /// 追加嵌套管线：对当前 op 的直接子 op 中名为 `anchor` 的每一个，并行运行 `inner`；
    /// `anchor` 为 `any` 时（MLIR 的不限 op 的管线）对每个与外隔离的直接子 op 运行
    pub fn nest(self, anchor: impl Into<String>, inner: PassManager<E>) -> Self
    where
        E: 'static,
    {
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
    pub fn split(self) -> Vec<(String, PassManager<E>)> {
        let anchor = self.anchor;
        let (timing, stats) = (self.timing, self.stats);
        self.passes.into_iter().map(|p| (String::from(p.name()), PassManager { anchor: anchor.clone(), passes: alloc::vec![p], timing, stats })).collect()
    }

    /// 入口：把顶层块看作根，对其中名字符合本管线锚点的每个 op 运行本管线（隔离的 op 并行）
    pub fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>) -> Result<(), PassError> {
        if !cx.behaviors().matches(cx.dialects()) {
            return Err(PassError::new("pass-manager", String::from("行为表不是按这一份 Dialects 建的")));
        }
        let top = ssa.cfg().top();
        if self.anchor.is_none() && self.needs_symbol_table() && ssa.block(top).ops().any(|o| !cx.ctx().has_trait(ssa.op(o).data(), Traits::SYMBOL_TABLE)) {
            return self.run_in_implicit_module((exec, cx), ssa);
        }
        let ops: Vec<OpId> = ssa.block(top).ops().filter(|&o| self.anchor.as_deref().is_none_or(|a| matches_anchor(cx, ssa, o, a))).collect();
        run_each((exec, cx), self, ssa, ops)
    }

    /// 顶层的 op 临时套进一个 `builtin.module`（mlir-opt 的隐式 module），在它上面跑本管线，再把 op 放回顶层
    fn run_in_implicit_module(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>) -> Result<(), PassError> {
        let top = ssa.cfg().top();
        let module = builtin::ModuleOp::default();
        let name = alloc::format!("{}.{}", <builtin::ModuleOp as Op>::DIALECT, <builtin::ModuleOp as Op>::NAME);
        let mut state = module.to_op(ssa.ctx());
        state.set_kind(cx.dialects().kind_of(&name));
        let m = ssa.create(state);
        let body = ssa.region_mut(ssa.op(m).regions()[0]).add_block();
        ssa.block_mut(top).splice(At::End(body));
        ssa.op_mut(m).insert(At::End(top));
        let r = self.run_on((exec, cx), ssa, m);
        if ssa.op(m).exists() {
            ssa.block_mut(body).splice(At::Before(m));
            ssa.op_mut(m).erase();
        }
        r
    }

    /// 在 `op` 上依次跑各个 pass（查锚点）；`op` 是模块时，相邻的按函数的 pass（[`Pass::per_function`]）成组按函数并行
    fn run_on(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let module = ssa.op(op).is::<builtin::ModuleOp>();
        let mut i = 0;
        while i < self.passes.len() {
            let p = &self.passes[i];
            if let Some(a) = p.anchor()
                && ctx.sym_str(ssa.op(op).data().name()) != a
            {
                return Err(PassError::new(p.name(), format!("只能跑在 {a} 上，当前 op 是 {}", ctx.sym_str(ssa.op(op).data().name()))).at(op));
            }
            let n = if module { self.passes[i..].iter().take_while(|q| q.per_function() && q.anchor().is_none()).count() } else { 0 };
            if n == 0 {
                timed((self.timing, self.stats), p.name(), ssa, op, |ssa| p.run((exec, cx), ssa, op))?;
                i += 1;
                continue;
            }
            let children = isolated_children(cx.ctx(), ssa, op);
            run_each((exec, cx), &Group(&self.passes[i..i + n], (self.timing, self.stats)), ssa, children)?;
            // 各函数跑完后，模块顶层（隔离的子 op 以外）由要管它的 pass 再看一遍（Pass::run_top）
            for q in &self.passes[i..i + n] {
                q.run_top((exec, cx), ssa, op)?;
            }
            i += n;
        }
        Ok(())
    }
}

/// 跑 `f`；`on` 时往 stderr 打一行 pass 名、耗时（微秒）、跑之前 `op` 里的 op 数与函数名（`llvm.func` 的符号名，别的 op 空）
fn timed<'a, T>((on, stats): (bool, bool), name: &str, ssa: &mut StaticSingleAssignment<'_>, op: OpId, f: impl FnOnce(&mut StaticSingleAssignment<'_>) -> T) -> T {
    let ctx = ssa.ctx();
    if !on && !stats {
        return f(ssa);
    }
    let n = ssa.op(op).preorder().count();
    let sym = match ssa.op(op).get::<mlirformat::dialects::llvm::LLVMFuncOp>().map(|g| g.sym_name).map(|x| ctx.attr_data(x)) {
        Some(AttrData::Str { text: lit, .. }) => String::from(ctx.sym_str(*lit)),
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
struct Group<'p, E>(&'p [Box<dyn Pass<E>>], (bool, bool));

impl<E: Executor + Sync> Pass<E> for Group<'_, E> {
    fn name(&self) -> &str {
        self.0.first().map_or("group", |p| p.name())
    }

    fn per_function(&self) -> bool {
        true
    }

    /// 依次跑；某个 pass 把函数换成了新 op（如选指令把 `llvm.func` 换成 `func.func`）时，后面的跑在新 op 上（按位置找：原来的
    /// 前一个之后、块首），删掉了（如删掉声明）时后面的不跑
    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let mut op = op;
        for p in self.0 {
            let (block, prev, next) = (ssa.op(op).parent_block(), ssa.op(op).prev(), ssa.op(op).next());
            timed(self.1, p.name(), ssa, op, |ssa| p.run((exec, cx), ssa, op))?;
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

impl<E: Executor + Sync> Pass<E> for PassManager<E> {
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

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.run_on((exec, cx), ssa, op)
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
    cx.ctx().sym_str(op.name()) == anchor
}

/// 嵌套：对直接子 op 中名为 `anchor` 的每一个运行 `inner`
struct Nest<E> {
    anchor: String,
    inner: PassManager<E>,
}

impl<E: Executor + Sync> Pass<E> for Nest<E> {
    fn name(&self) -> &str {
        "nest"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let mut ops = Vec::new();
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                ops.extend(ssa.block(b).ops().filter(|&o| matches_anchor(cx, ssa, o, &self.anchor)));
            }
        }
        run_each((exec, cx), &self.inner, ssa, ops)
    }
}

/// 在每个 `ops` 上运行 `pass`：只有一个 op（或 pass 要看外面的符号）时原地依次运行；否则各自借出成独立的 IR 并行运行，再归还。
///
/// 分批借出（每批是线程数的若干倍）：同一时刻只有少数 op 在单独的图里。检查能不能借出、把 op 搬成单独的图都在各自的任务里做，
/// 只有归还要独占原来的 IR，一批做完后依次归还
pub(super) fn run_each<E: Executor + Sync>((exec, cx): (&E, PassCx<'_>), pass: &dyn Pass<E>, ssa: &mut StaticSingleAssignment<'_>, ops: Vec<OpId>) -> Result<(), PassError> {
    // 单线程也照样借出（只是不并行）：原地跑与借出跑的编号次序不同，后面按编号排序的地方产物会分叉；借出与否只看 op，
    // 不看线程数，任何线程数产物逐字节相同
    if ops.len() <= 1 || pass.reads_outer_symbols() {
        return ops.into_iter().try_for_each(|op| pass.run((exec, cx), ssa, op));
    }
    for chunk in ops.chunks(exec.threads() * 32) {
        let mut results: Vec<Option<Result<(ControlFlowGraph, Result<(), PassError>), LendError>>> = chunk.iter().map(|_| None).collect();
        exec.scope(|s| {
            for (loan, out) in ssa.lend(chunk).into_iter().zip(results.iter_mut()) {
                s.execute(move || {
                    let op = loan.op();
                    *out = Some(loan.take().map(|mut child| {
                        let ran = pass.run((exec, cx), &mut StaticSingleAssignment::new(&mut child), op);
                        (child, ran)
                    }));
                }, None);
            }
        });
        // 先全部归还，再报次序上第一个错
        let (mut first, mut children) = (Ok(()), Vec::with_capacity(chunk.len()));
        for (&op, r) in chunk.iter().zip(results) {
            let ran = match r.expect("任务都跑完了") {
                Ok((child, ran)) => {
                    children.push(child);
                    ran
                }
                Err(e) => Err(PassError::new(pass.name(), format!("{} 不能并行处理：{e}", ssa.op(op).name())).at(op)),
            };
            first = first.and(ran);
        }
        ssa.unlend(exec, children).expect("归还借出的 op");
        first?;
    }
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


#[cfg(test)]
mod tests {
    use functable::MultiThreadExecutor;
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func};
    use mlirformat::{Dialect, Dialects};
    use crate::Behaviors;
    use core::num::NonZeroUsize;

    use super::*;

    /// 测试用的小 pass：删掉函数里结果没被使用的 `arith.constant`
    struct DeadConstants;

    impl<E: Executor + Sync> Pass<E> for DeadConstants {
        fn name(&self) -> &str {
            "dead-constants"
        }

        fn anchor(&self) -> Option<&str> {
            Some("func.func")
        }

        fn run(&self, _: (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
            let dead: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<arith::Constant>() && !ssa.value(ssa.op(o).results()[0]).has_uses()).collect();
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
        let b = Behaviors::new(&ds);
        let pm = PassManager::on("func.func").add(DeadConstants);
        for exec in &[MultiThreadExecutor::from(NonZeroUsize::MIN), MultiThreadExecutor::default()] {
            let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
            let mut ssa = StaticSingleAssignment::new(&mut cfg);
            pm.run((exec, PassCx::new(&ctx, &ds, &b)), &mut ssa).unwrap();
            assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), WANT, "threads = {}", exec.threads());
        }
    }

    /// 一个函数上的 pass panic：别的函数照样跑完，然后在调用处抛出那个 panic
    #[test]
    fn panic_in_a_task_reaches_the_caller() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        struct Trap<'n>(&'n AtomicUsize);
        impl<E: Executor + Sync> Pass<E> for Trap<'_> {
            fn name(&self) -> &str {
                "trap"
            }

            fn run(&self, _: (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
                assert!(ssa.op(op).get::<func::FuncOp>().is_some_and(|f| &*f.sym_name != "f"), "在 @f 上出错");
                self.0.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
        }
        let ctx = Context::new();
        let ds = dialects();
        let b = Behaviors::new(&ds);
        for threads in [1, 4] {
            let exec = MultiThreadExecutor::from(NonZeroUsize::new(threads).unwrap());
            let mut cfg = ds.parse((&exec, &ctx), SRC).unwrap();
            let mut ssa = StaticSingleAssignment::new(&mut cfg);
            let ran = AtomicUsize::new(0);
            let ops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
            let run = core::panic::AssertUnwindSafe(|| run_each((&exec, PassCx::new(&ctx, &ds, &b)), &Trap(&ran), &mut ssa, ops));
            let panic = std::panic::catch_unwind(run).unwrap_err();
            assert_eq!(panic.downcast_ref::<&str>(), Some(&"在 @f 上出错"), "threads = {threads}");
            assert_eq!(ran.into_inner(), 2, "threads = {threads}");
            // 执行器还能接着用
            let mut again_cfg = ds.parse((&exec, &ctx), SRC).unwrap();
            let again = StaticSingleAssignment::new(&mut again_cfg);
            assert_eq!(ds.print((&exec, &ctx), &again, false), SRC, "threads = {threads}");
        }
    }

    /// 锚点对不上的 pass 报错，不静默跳过
    #[test]
    fn anchor_mismatch_is_an_error() {
        let ctx = Context::new();
        let ds = dialects();
        let b = Behaviors::new(&ds);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new()
            .add(DeadConstants)
            .run((&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa)
            .expect("顶层 op 都是 func.func，应当能跑");
        let f = ssa.block(ssa.cfg().top()).first_op().unwrap();
        let ret = ssa.block(ssa.region(ssa.op(f).regions()[0]).blocks()[0]).last_op().unwrap();
        let pm = PassManager::new().add(DeadConstants);
        let err = Pass::run(&pm, (&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa, ret).unwrap_err();
        assert_eq!(err.pass(), "dead-constants");
    }

    /// 行为表只能配建它用的那一份 `Dialects`：配对了照常跑，配错了报错、不动 IR
    #[test]
    fn behaviors_of_other_dialects_are_rejected() {
        let ctx = Context::new();
        let ds = dialects();
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let pm = PassManager::on("func.func").add(DeadConstants);
        let mut other = Dialects::new();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        other.add(a);
        let wrong = Behaviors::new(&other);
        assert!(pm.run((&crate::test_exec(), PassCx::new(&ctx, &ds, &wrong)), &mut ssa).is_err());
        assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), SRC);
        let right = Behaviors::new(&ds);
        pm.run((&crate::test_exec(), PassCx::new(&ctx, &ds, &right)), &mut ssa).unwrap();
        assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), WANT);
    }
}
