//! 行为与 trait 位的接入检验：test 方言（[`test_dialect`]）的 op 实现行为、登记进 pass 的表，或带 trait 位，
//! 检验 pass 确实按 trait 生效，而不是只认上游 op 的名字。每个行为 / trait 位一个文件，正反例各自一个 `#[test]`（"登记前不生效、登记后生效"、条件不满足不生效）。

mod test_dialect;

mod branch;
mod bufferize;
mod combine;
mod effects;
mod elementwise;
mod fold;
mod graph_region;
mod inline;
mod int_range;
mod isolated;
mod partition;
mod promote_buffers;
mod promote;
mod region_branch;
mod rewrite;
mod shared;
mod speculate;
mod symbol_table;
mod terminator;
#[cfg(feature = "dialect-aarch64")]
mod widen;

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, Pass, PassCx, PassManager};
use functable::MultiThreadExecutor;

use test_dialect::TestDialect;

/// 多线程执行器：线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
fn exec() -> MultiThreadExecutor {
    MultiThreadExecutor::default()
}

/// 解析 `src`、跑 `pass`、打印
pub(crate) fn run(pass: impl Pass<functable::MultiThreadExecutor> + 'static, src: &str) -> String {
    run_with(pass, |_| {}, src)
}

/// 同 [`run`]，跑之前用 `setup` 往共用的行为表上登记
pub(crate) fn run_with(pass: impl Pass<functable::MultiThreadExecutor> + 'static, setup: impl FnOnce(&mut Behaviors), src: &str) -> String {
    try_run(pass, setup, src).unwrap_or_else(|e| panic!("pass 失败：{e}"))
}

/// 同 [`run_with`]，pass 失败时返回错误
pub(crate) fn try_run(pass: impl Pass<functable::MultiThreadExecutor> + 'static, setup: impl FnOnce(&mut Behaviors), src: &str) -> Result<String, String> {
    let ds = dialects();
    let ctx = context(&ds);
    let exec = exec();
    let mut cfg = ds.parse((&exec, &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    // 锚在 func.func 上的 pass 嵌进 module
    let pm = match pass.anchor().map(String::from) {
        Some(f) if f == "func.func" && src.trim_start().starts_with("module") => PassManager::new().nest(f, PassManager::new().add(pass)),
        _ => PassManager::new().add(pass),
    };
    let mut behaviors = Behaviors::upstream(&ds);
    setup(&mut behaviors);
    pm.run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).map_err(|e| format!("{e:?}"))?;
    Ok(ds.print((&exec, &ctx), &ssa, false))
}

/// `op` 那一行在不在循环体里（循环体的行比 `scf.for` 多缩进）
pub(crate) fn in_loop(out: &str, op: &str) -> bool {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let for_indent = out.lines().find(|l| l.contains("scf.for")).map(indent).expect("没有 scf.for");
    let line = out.lines().find(|l| l.contains(op)).unwrap_or_else(|| panic!("没有 {op}：\n{out}"));
    indent(line) > for_indent
}


/// 测试用到的全部方言（含 test 方言）
fn dialects() -> Dialects {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Arith));
    ds.add(dialect!(Scf));
    ds.add(dialect!(Affine));
    ds.add(dialect!(Vector));
    ds.add(dialect!(Memref));
    ds.add(dialect!(Ub));
    ds.add(dialect!(Bufferization));
    ds.add(dialect!(Tensor));
    ds.add(dialect!(Shard));
    ds.add(dialect!(Llvm));
    ds.add(dialect!(Linalg));
    ds.add(dialect!(Cf));
    ds.add(TestDialect::all());
    ds
}

fn context(ds: &Dialects) -> Context {
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    ctx
}

/// 解析 `src` 后跑校验器
pub(crate) fn verify(src: &str) -> Result<(), String> {
    let ds = dialects();
    let ctx = context(&ds);
    let mut cfg = ds.parse((&exec(), &ctx), src).map_err(|e| format!("{e:?}"))?;
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    mlirpass::Verifier::new().verify(&ctx, &ssa, top).map_err(|e| String::from(e.message()))
}
