//! `PassManager`：按顺序运行一串 pass；嵌套的管线按 op 并行。

use mlircontext::{Context, Op, OpId, Traits};
use mlirformat::dialects::builtin;
use mlirformat::{At, SsaCfg};

use mlirformat::Exec;

use crate::{Pass, PassCx, PassError};

/// 一串 pass，依次跑在同一个 op 上；它自身也是 [`Pass`]。
///
/// ```ignore
/// let pm = PassManager::new().nest("func.func", PassManager::new().add(Canonicalize).add(CommonSubexpressionElimination));
/// pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &ThreadMulti::default())?;
/// ```
#[derive(Default)]
pub struct PassManager {
    anchor: Option<String>,
    passes: Vec<Box<dyn Pass>>,
}

impl PassManager {
    /// 不限定 op 的空管线
    pub fn new() -> Self {
        Self::default()
    }

    /// 只能跑在名为 `anchor` 的 op 上的空管线
    pub fn on(anchor: impl Into<String>) -> Self {
        Self {
            anchor: Some(anchor.into()),
            passes: Vec::new(),
        }
    }

    /// 追加一个 pass
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, pass: impl Pass + 'static) -> Self {
        self.passes.push(Box::new(pass));
        self
    }

    /// 追加嵌套管线：对当前 op 的直接子 op 中名为 `anchor` 的每一个，并行运行 `inner`
    pub fn nest(self, anchor: impl Into<String>, inner: PassManager) -> Self {
        let anchor = anchor.into();
        let inner = PassManager {
            anchor: Some(anchor.clone()),
            passes: inner.passes,
        };
        self.add(Nest { anchor, inner })
    }

    /// 入口：把顶层块看作根，对其中名字符合本管线锚点的每个 op 运行本管线（隔离的 op 并行）
    pub fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, exec: &dyn Exec) -> Result<(), PassError> {
        let top = ssa.top();
        if self.anchor.is_none() && self.needs_symbol_table() && ssa.block(top).ops().any(|o| !cx.ctx().has_trait(ssa.op_ref(o).data(), Traits::SYMBOL_TABLE)) {
            return self.run_in_implicit_module(cx, ssa, exec);
        }
        let ops: Vec<OpId> = ssa.block(top).ops().filter(|&o| self.anchor.as_deref().is_none_or(|a| &**ssa.op_ref(o).data().name() == a)).collect();
        run_each(self, cx, ssa, ops, exec)
    }

    /// 顶层的 op 临时套进一个 `builtin.module`（mlir-opt 的隐式 module），在它上面跑本管线，再把 op 放回顶层
    fn run_in_implicit_module<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, exec: &dyn Exec) -> Result<(), PassError> {
        let top = ssa.top();
        let module = builtin::ModuleOp::default();
        let name = alloc::format!("{}.{}", <builtin::ModuleOp as Op<'a>>::DIALECT, <builtin::ModuleOp as Op<'a>>::NAME);
        let mut state = Op::state(&module);
        state.kind = cx.dialects().kind_of(&name);
        let m = ssa.create(name, state);
        let body = ssa.region_mut(ssa.op_ref(m).regions()[0]).add_block();
        ssa.block_mut(top).splice(At::End(body));
        ssa.op_mut(m).insert(At::End(top));
        let r = self.run_on(cx, ssa, m, exec);
        if ssa.op_ref(m).exists() {
            ssa.block_mut(body).splice(At::Before(m));
            ssa.op_mut(m).erase();
        }
        r
    }

    /// 在 `op` 上依次跑各个 pass（查锚点）
    fn run_on<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        for p in &self.passes {
            if let Some(a) = p.anchor()
                && &**ssa.op_ref(op).data().name() != a
            {
                return Err(PassError::new(p.name(), format!("只能跑在 {a} 上，当前 op 是 {}", ssa.op_ref(op).data().name())));
            }
            p.run(cx, ssa, op, exec)?;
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.run_on(cx, ssa, op, exec)
    }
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let mut ops = Vec::new();
        for &r in ssa.op_ref(op).regions() {
            for &b in ssa.region_ref(r).blocks() {
                ops.extend(ssa.block(b).ops().filter(|&o| **ssa.op_ref(o).data().name() == self.anchor));
            }
        }
        run_each(&self.inner, cx, ssa, ops, exec)
    }
}

/// 在每个 `ops` 上运行 `pass`：只有一个 op 或执行器单线程时原地依次运行；否则各自借出成独立的 IR 并行运行，再归还。
///
/// 分批借出（每批是线程数的若干倍）：同一时刻只有少数 op 在子 IR 中（父 IR 的槽位不释放，全部一次借出会让内存翻倍）。
/// 借出、归还要独占父 IR，只能一个线程做：每一轮里并行跑这一批的同时，另一个任务归还上一批、借出下一批，
/// 借还不占关键路径
pub(super) fn run_each<'a>(pass: &dyn Pass, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, ops: Vec<OpId>, exec: &dyn Exec) -> Result<(), PassError> {
    if ops.len() <= 1 || exec.threads() <= 1 {
        return ops.into_iter().try_for_each(|op| pass.run(cx, ssa, op, exec));
    }
    let chunks: Vec<&[OpId]> = ops.chunks(exec.threads() * 32).collect();
    let mut cur = lend_all(pass, ssa, chunks[0])?;
    let mut prev: Lent<'a> = Vec::new();
    for k in 0..chunks.len() {
        let mut results: Vec<Result<(), PassError>> = (0..cur.len()).map(|_| Ok(())).collect();
        let mut next: Result<Lent<'a>, PassError> = Ok(Vec::new());
        let upcoming = chunks.get(k + 1).copied();
        {
            let (parent, done, next) = (&mut *ssa, &mut prev, &mut next);
            exec.split(|s| {
                for ((op, child), out) in cur.iter_mut().zip(results.iter_mut()) {
                    let op = *op;
                    s.spawn(move || *out = pass.run(cx, child, op, exec));
                }
                s.spawn(move || {
                    give_back(parent, core::mem::take(done));
                    if let Some(c) = upcoming {
                        *next = lend_all(pass, parent, c);
                    }
                });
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
pub(super) fn isolated_children(ctx: &Context, ssa: &SsaCfg<'_>, root: OpId) -> Vec<OpId> {
    let mut out = Vec::new();
    for &r in ssa.op_ref(root).regions() {
        for &b in ssa.region_ref(r).blocks() {
            out.extend(ssa.block(b).ops().filter(|&o| {
                let op = ssa.op_ref(o).data();
                ctx.has_trait(op, Traits::IS_ISOLATED_FROM_ABOVE) && op.operands().is_empty() && op.results().is_empty() && op.successors().is_empty()
            }));
        }
    }
    out
}

/// 借出的 IR：（op，它的子 IR）
type Lent<'a> = Vec<(OpId, SsaCfg<'a>)>;

/// 借出 `ops`；有一个借不出就归还已借出的，报错
fn lend_all<'a>(pass: &dyn Pass, ssa: &mut SsaCfg<'a>, ops: &[OpId]) -> Result<Lent<'a>, PassError> {
    let mut lent: Lent<'a> = Vec::with_capacity(ops.len());
    for &op in ops {
        match ssa.lend(op) {
            Ok(child) => lent.push((op, child)),
            Err(e) => {
                give_back(ssa, lent);
                return Err(PassError::new(pass.name(), format!("{} 不能并行处理：{e}", ssa.op_ref(op).data().name())));
            }
        }
    }
    Ok(lent)
}

/// 归还借出的 IR（按借出顺序）
fn give_back<'a>(ssa: &mut SsaCfg<'a>, lent: Lent<'a>) {
    for (_, child) in lent {
        ssa.unlend(child).expect("归还借出的 op");
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func};
    use mlirformat::{Dialect, Dialects};
    use moremath::{ThreadMulti, ThreadSingle};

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

        fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
            let dead: Vec<OpId> = ssa.op_ref(op).preorder().filter(|&o| ssa.op_ref(o).is::<arith::Constant>() && !ssa.value(ssa.op_ref(o).result(0)).has_uses()).collect();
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
        for exec in [&ThreadSingle as &dyn Exec, &ThreadMulti::default()] {
            let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
            pm.run(PassCx::new(&ctx, &ds), &mut ssa, exec).unwrap();
            assert_eq!(ds.print(&ctx, &ssa, false, &moremath::ThreadSingle), WANT, "threads = {}", exec.threads());
        }
    }

    /// 锚点对不上的 pass 报错，不静默跳过
    #[test]
    fn anchor_mismatch_is_an_error() {
        let ctx = Context::new();
        let ds = dialects();
        let mut ssa = ds.parse(&ctx, SRC, &moremath::ThreadSingle).unwrap();
        PassManager::new()
            .add(DeadConstants)
            .run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle)
            .expect("顶层 op 都是 func.func，应当能跑");
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let ret = ssa.block(ssa.region_ref(ssa.op_ref(f).regions()[0]).blocks()[0]).last_op().unwrap();
        let pm = PassManager::new().add(DeadConstants);
        let err = Pass::run(&pm, PassCx::new(&ctx, &ds), &mut ssa, ret, &ThreadSingle).unwrap_err();
        assert_eq!(err.pass(), "dead-constants");
    }
}
