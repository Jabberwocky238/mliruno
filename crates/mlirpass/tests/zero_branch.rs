//! `icmp eq x, 0` 合进跳转：判的位数是 `x` 的位宽，不是寄存器的。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86"))]

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LlvmToAarch64, LlvmToX86, Pass, PassCx, PassManager};

/// `trunc` 时先把 `i64` 截成 `i32`；选完指令后跳转和它前面判零的那些行
fn select(pass: impl Pass<functable::MultiThreadExecutor> + 'static, trunc: bool) -> String {
    let (cast, v, ty) = if trunc { ("  %t = llvm.trunc %a : i64 to i32\n", "%t", "i32") } else { ("", "%a", "i64") };
    let ir = format!(
        "module {{
  llvm.func @f(%a: i64) -> i64 {{
{cast}  %k = llvm.mlir.constant(0 : {ty}) : {ty}
  %c = \"llvm.icmp\"({v}, %k) <{{predicate = 0 : i64}}> : ({ty}, {ty}) -> i1
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.return %a : i64
^bb2:
  %o = llvm.mlir.constant(1 : i64) : i64
  llvm.return %o : i64
  }}
}}
"
    );
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    ds.add(mlirformat::dialects::x86::X86::<mlirformat::dialects::x86::Bits64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(pass).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let out = ds.print((&exec, &ctx), &ssa, false);
    out.lines().filter(|l| ["aarch64.cb", "x86.test", "x86.cmp"].iter().any(|op| l.contains(op))).map(str::trim).collect::<Vec<_>>().join("\n")
}

/// 正例：截断后的高位不定义，只判低 32 位
#[test]
fn a_truncated_value_is_tested_in_its_low_word() {
    let out = select(LlvmToAarch64::new(), true);
    assert!(out.contains("aarch64.cbnz") && !out.contains("wide"), "{out}");
    let out = select(LlvmToX86::new(), true);
    assert!(out.contains("x86.test_rr") && out.contains("width = 32"), "{out}");
}

/// 反例：64 位的值整个判
#[test]
fn a_wide_value_is_tested_whole() {
    let out = select(LlvmToAarch64::new(), false);
    assert!(out.contains("aarch64.cbnz") && out.contains(" wide"), "{out}");
    let out = select(LlvmToX86::new(), false);
    assert!(out.contains("x86.test_rr") && out.contains("width = 64"), "{out}");
}
