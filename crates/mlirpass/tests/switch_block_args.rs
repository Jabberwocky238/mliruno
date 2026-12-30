//! 大 `llvm.switch` 的许多分支去同一块：各边传来同一个值的块参数换成这个值，且一个 switch 只解析一次。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, InstCombine, PassCx, PassManager};

fn canon(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(InstCombine::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// `n` 个分支都去 `^m(%a, 分支各自的值)`；`odd` 是最后一个分支传的第一个实参
fn many(n: usize, odd: &str) -> String {
    let cases: Vec<String> = (0..n).map(|i| format!("    {i}: ^m({}, %{} : i32, i32)", if i + 1 == n { odd } else { "%a" }, if i % 2 == 0 { "a" } else { "b" })).collect();
    format!(
        "module {{
  llvm.func @use(i32, i32)
  llvm.func @f(%v: i32, %a: i32, %b: i32) {{
  llvm.switch %v : i32, ^d [
{}
  ]
^d:
  llvm.call @use(%v, %v) : (i32, i32) -> ()
  llvm.return
^m(%p: i32, %q: i32):
  llvm.call @use(%p, %q) : (i32, i32) -> ()
  llvm.return
  }}
}}
",
        cases.join(",\n")
    )
}

/// 正例：第一个参数各边都是 `%a`，换掉；第二个各边不同，留着。600 个分支按立方级做要几分钟
#[test]
fn argument_equal_on_every_case_is_replaced() {
    let out = canon(&many(600, "%a"));
    let calls: Vec<&str> = out.lines().filter(|l| l.contains("llvm.call @use(")).collect();
    assert!(calls.iter().any(|l| l.contains("@use(%arg1, ")), "{calls:?}");
}

/// 反例：只有最后一条边传的不同，也不能换
#[test]
fn argument_differing_on_last_case_stays() {
    let out = canon(&many(600, "%b"));
    let calls: Vec<&str> = out.lines().filter(|l| l.contains("llvm.call @use(")).collect();
    assert!(calls.len() == 2 && calls.iter().all(|l| !l.contains("@use(%arg1, ") && !l.contains("@use(%arg2, ")), "{calls:?}");
}
