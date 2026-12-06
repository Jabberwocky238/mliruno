//! `PassManager`：按顺序运行一串 pass；嵌套的管线按 op 并行。

use mlircontext::OpId;
use mlirformat::SsaCfg;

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
        let ops: Vec<OpId> = ssa.block_ops(ssa.top()).filter(|&o| self.anchor.as_deref().is_none_or(|a| &**ssa.op(o).name() == a)).collect();
        run_each(self, cx, ssa, ops, exec)
    }
}

impl Pass for PassManager {
    fn name(&self) -> &str {
        "pass-manager"
    }

    fn anchor(&self) -> Option<&str> {
        self.anchor.as_deref()
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        for p in &self.passes {
            if let Some(a) = p.anchor()
                && &**ssa.op(op).name() != a
            {
                return Err(PassError::new(p.name(), format!("只能跑在 {a} 上，当前 op 是 {}", ssa.op(op).name())));
            }
            p.run(cx, ssa, op, exec)?;
        }
        Ok(())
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
        for &r in ssa.regions(op) {
            for &b in ssa.blocks(r) {
                ops.extend(ssa.block_ops(b).filter(|&o| **ssa.op(o).name() == self.anchor));
            }
        }
        run_each(&self.inner, cx, ssa, ops, exec)
    }
}

/// 在每个 `ops` 上运行 `pass`：只有一个 op 或执行器单线程时原地依次运行；否则各自借出成独立的 IR 并行运行，再归还
pub(super) fn run_each<'a>(pass: &dyn Pass, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, ops: Vec<OpId>, exec: &dyn Exec) -> Result<(), PassError> {
    if ops.len() <= 1 || exec.threads() <= 1 {
        return ops.into_iter().try_for_each(|op| pass.run(cx, ssa, op, exec));
    }
    // 分批借出：同一时刻只有一批 op 同时存在于子 IR 中（父 IR 的槽位不释放，全部一次借出会让它们的内存翻倍）；
    // 每批是线程数的若干倍，批内仍按 op 并行
    let batch = exec.threads() * 8;
    for chunk in ops.chunks(batch) {
        let mut lent: Vec<(OpId, SsaCfg<'a>)> = Vec::with_capacity(chunk.len());
        for &op in chunk {
            match ssa.lend(op) {
                Ok(child) => lent.push((op, child)),
                Err(e) => {
                    give_back(ssa, lent);
                    return Err(PassError::new(pass.name(), format!("{} 不能并行处理：{e}", ssa.op(op).name())));
                }
            }
        }
        let mut results: Vec<Result<(), PassError>> = (0..lent.len()).map(|_| Ok(())).collect();
        exec.split(|s| {
            for ((op, child), out) in lent.iter_mut().zip(results.iter_mut()) {
                let op = *op;
                s.spawn(move || *out = pass.run(cx, child, op, exec));
            }
        });
        give_back(ssa, lent);
        results.into_iter().collect::<Result<(), PassError>>()?;
    }
    Ok(())
}

/// 归还借出的 IR（按借出顺序）
fn give_back<'a>(ssa: &mut SsaCfg<'a>, lent: Vec<(OpId, SsaCfg<'a>)>) {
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
            let dead: Vec<OpId> = ssa.preorder(op).filter(|&o| ssa.is::<arith::Constant>(o) && !ssa.has_uses(ssa.result(o, 0))).collect();
            for o in dead {
                ssa.erase(o);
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
        let f = ssa.first_op(ssa.top()).unwrap();
        let ret = ssa.last_op(ssa.blocks(ssa.regions(f)[0])[0]).unwrap();
        let pm = PassManager::new().add(DeadConstants);
        let err = Pass::run(&pm, PassCx::new(&ctx, &ds), &mut ssa, ret, &ThreadSingle).unwrap_err();
        assert_eq!(err.pass(), "dead-constants");
    }
}
