//! 条件是两条比较的与、拆成两次跳转：定了要拆就不再改主意，推迟的比较都有人转。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86", feature = "dialect-riscv"))]

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, Pass, PassCx, PassManager};

const AND: &str = "%c = llvm.and %c0, %c1 : i1";
/// 先做的比较在值的位置上：不能靠 `select` 的条件位兜住
const SELECT: &str = "%f = llvm.mlir.constant(false) : i1\n  %c = llvm.select %c1, %c0, %f : i1, i1";

/// 两条比较（第二条比的是 `second` 给出的 `%y`，夹在两条之间）按 `both` 合成一个条件再跳；选完指令的函数
fn select(pass: impl Pass<functable::MultiThreadExecutor> + 'static, second: &str, both: &str) -> String {
    let ir = format!(
        "module {{
  llvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %a: i64, %b: i64) -> i64 {{
  %x = llvm.load %p : !llvm.ptr -> i64
  %c0 = \"llvm.icmp\"(%x, %a) <{{predicate = 0 : i64}}> : (i64, i64) -> i1
  {second}
  %c1 = \"llvm.icmp\"(%y, %b) <{{predicate = 0 : i64}}> : (i64, i64) -> i1
  {both}
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.return %a : i64
^bb2:
  llvm.return %b : i64
  }}
}}
"
    );
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    ds.add(mlirformat::dialects::riscv::Riscv::<mlirformat::dialects::riscv::Rv64>::default());
    ds.add(mlirformat::dialects::x86::X86::<mlirformat::dialects::x86::Bits64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(pass).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// 正例：第二个值在第一条比较之后才读、带扩展（x86 选成 `movsxd` 后认不出是读）：仍拆成两次跳转，不物化成 0 / 1
#[test]
fn a_compare_put_off_for_the_branch_is_selected_there() {
    let read = "%n = llvm.load %q : !llvm.ptr -> i32\n  %y = llvm.sext %n : i32 to i64";
    for both in [AND, SELECT] {
        let out = select(LlvmToX86::new(), read, both);
        assert!(out.matches("x86.jcc").count() == 2 && !out.contains("x86.set"), "{out}");
        let out = select(LlvmToAarch64::new(), read, both);
        assert!(out.matches("aarch64.b_cond").count() == 2 && !out.contains("cset"), "{out}");
        let out = select(<LlvmToRiscv>::rv64(), read, both);
        assert!(!out.contains("llvm."), "{out}");
    }
}

/// 反例：第二个值不是读出来的，不拆，只跳一次；标记也不留在产物里
#[test]
fn a_compare_of_a_computed_value_is_not_split() {
    for both in [AND, SELECT] {
        let out = select(LlvmToX86::new(), "%y = llvm.mul %a, %b : i64", both);
        assert!(out.matches("x86.jcc").count() == 1 && !out.contains("split"), "{out}");
    }
}
