//! `cse` 合并读：同一块里、中间没有写的两个相同的读才合并；没有副作用的 op 不受写与块的限制。
//!
//! 每组都有正例（该合并的合并）与反例（不该合并的留着）。

use mlircontext::StaticSingleAssignment;
use std::time::{Duration, Instant};

use mlircontext::Context;
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, CommonSubexpressionElimination, PassCx, PassManager};

/// 跑 `cse`：（打印出的结果，这一遍的用时）
fn run(ir: &str) -> (String, Duration) {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Arith));
    ds.add(dialect!(Scf));
    ds.add(dialect!(Memref));
    ds.add(dialect!(Llvm));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let at = Instant::now();
    PassManager::new().add(CommonSubexpressionElimination::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let took = at.elapsed();
    (ds.print((&exec, &ctx), &ssa, false), took)
}

/// `body` 放进读 `%p` 的函数里，跑完还剩几个 `what`
fn left(body: &str, what: &str) -> usize {
    let (out, _) = run(&format!("llvm.func @g()\nllvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %x: i32, %c: i1) -> i32 {{\n{body}}}\n"));
    out.matches(what).count()
}

const LOAD: &str = "llvm.load";
const ADD: &str = "llvm.add";

/// 两个读（与两个相同的加法）之间夹着 `between`
fn pair(between: &str) -> String {
    format!(
        "  %a = llvm.load %p : !llvm.ptr -> i32\n  %s = llvm.add %x, %x : i32\n{between}  %b = llvm.load %p : !llvm.ptr -> i32\n  %t = llvm.add %x, %x : i32\n  %m = llvm.mul %a, %b : i32\n  %n = llvm.mul %s, %t : i32\n  %r = llvm.xor %m, %n : i32\n  llvm.return %r : i32\n"
    )
}

/// 正例：中间没有写（什么都没有、或只有别处的读）
#[test]
fn reads_merge_without_a_write_between() {
    assert_eq!(left(&pair(""), LOAD), 1);
    assert_eq!(left(&pair("  %o = llvm.load %q : !llvm.ptr -> i32\n  llvm.br ^bb1(%o : i32)\n^bb1(%u: i32):\n  %v = llvm.load %q : !llvm.ptr -> i32\n  %w = llvm.load %q : !llvm.ptr -> i32\n  %z = llvm.mul %v, %w : i32\n  llvm.store %z, %q : i32, !llvm.ptr\n"), LOAD), 4);
}

/// 反例：中间有写内存的 op，或可能写内存的调用；没有副作用的加法照样合并
#[test]
fn reads_stay_across_a_write() {
    for between in ["  llvm.store %x, %q : i32, !llvm.ptr\n", "  llvm.call @g() : () -> ()\n"] {
        assert_eq!(left(&pair(between), LOAD), 2, "{between}");
        assert_eq!(left(&pair(between), ADD), 1, "{between}");
    }
}

/// 写之后重新算起：写前一个、写后相同的两个，剩两个
#[test]
fn reads_merge_again_after_a_write() {
    let body = "  %a = llvm.load %p : !llvm.ptr -> i32
  llvm.store %x, %q : i32, !llvm.ptr
  %b = llvm.load %p : !llvm.ptr -> i32
  %c1 = llvm.load %p : !llvm.ptr -> i32
  %m = llvm.mul %a, %b : i32
  %r = llvm.xor %m, %c1 : i32
  llvm.return %r : i32
";
    assert_eq!(left(body, LOAD), 2);
}

/// 跨块：读只在本块里合并（支配块、循环头、有两个前驱的汇合块都不接着用），加法照支配关系合并
#[test]
fn reads_stay_across_blocks() {
    let straight = pair("  llvm.br ^bb1\n^bb1:\n");
    let join = pair("  llvm.cond_br %c, ^bb1, ^bb2\n^bb1:\n  llvm.br ^bb3\n^bb2:\n  llvm.br ^bb3\n^bb3:\n");
    // 循环体里有写：循环头的读每圈都可能不同
    let header = "  %a = llvm.load %p : !llvm.ptr -> i32
  %s = llvm.add %x, %x : i32
  llvm.br ^bb1
^bb1:
  %b = llvm.load %p : !llvm.ptr -> i32
  %t = llvm.add %x, %x : i32
  %m = llvm.mul %b, %t : i32
  llvm.store %m, %p : i32, !llvm.ptr
  llvm.cond_br %c, ^bb1, ^bb2
^bb2:
  %r = llvm.xor %a, %s : i32
  llvm.return %r : i32
";
    for body in [straight.as_str(), join.as_str(), header] {
        assert_eq!(left(body, LOAD), 2, "{body}");
        assert_eq!(left(body, ADD), 1, "{body}");
    }
}

/// 两个分支互不支配：加法也不合并
#[test]
fn siblings_do_not_share() {
    let arm = |b: &str, v: &str| format!("^{b}:\n  %{v} = llvm.add %x, %x : i32\n  llvm.return %{v} : i32\n");
    assert_eq!(left(&format!("  llvm.cond_br %c, ^bb1, ^bb2\n{}{}", arm("bb1", "s"), arm("bb2", "t")), ADD), 2);
}

/// 中间是带 region 的 op：里面只读则外面的两个读仍合并，里面有写则不合并；里面的读不与外面的合并
#[test]
fn region_between_reads() {
    let ir = |inner: &str| {
        format!(
            "func.func @f(%m: memref<i32>, %x: i32, %c: i1) -> i32 {{
  %a = memref.load %m[] : memref<i32>
  %i = scf.if %c -> (i32) {{
{inner}    %k = memref.load %m[] : memref<i32>
    scf.yield %k : i32
  }} else {{
    scf.yield %x : i32
  }}
  %b = memref.load %m[] : memref<i32>
  %s = arith.addi %a, %b : i32
  %r = arith.muli %s, %i : i32
  return %r : i32
}}
"
        )
    };
    assert_eq!(run(&ir("")).0.matches("memref.load").count(), 2);
    assert_eq!(run(&ir("    memref.store %x, %m[] : memref<i32>\n")).0.matches("memref.load").count(), 3);
}

/// 同一地址反复读写的长块：长度到八倍，用时不该接近六十四倍（原来每个读都与前面每个相同的读比、再一路走回来找写）
#[test]
fn long_block_is_not_quadratic() {
    let block = |n: usize| {
        let mut s = String::new();
        for i in 0..n {
            s += &format!("  %l{i} = llvm.load %p : !llvm.ptr -> i32\n  %a{i} = llvm.add %l{i}, %x : i32\n  llvm.store %a{i}, %p : i32, !llvm.ptr\n");
        }
        format!("llvm.func @f(%p: !llvm.ptr, %x: i32) {{\n{s}  llvm.return\n}}\n")
    };
    let best = |ir: &str| (0..3).map(|_| run(ir).1).min().unwrap();
    let (short, long) = (block(200), block(1600));
    // 机器忙时单独一轮会偏，有一轮落在线内就算；真是平方级的每轮都在六十四倍上下
    let rounds: Vec<_> = (0..10).map(|_| (best(&short), best(&long))).take_while(|&(a, b)| b >= a * 20).collect();
    assert!(rounds.len() < 10, "200 组与 1600 组，十轮都超出：{rounds:?}");
}

/// 图 region（module 顶层）可以先用后定义：使用者没人用、删掉之后，后面才走到的定义也没人用了，一起删
#[test]
fn graph_region_drops_defs_after_dead_users() {
    let (out, _) = run("module {\n  %1 = arith.addi %0, %0 : i32\n  %0 = arith.constant 7 : i32\n}\n");
    assert!(!out.contains("arith."), "{out}");
}

/// 普通 region：走到定义时使用者还在，定义留到下一遍；使用者本身删掉，别的使用者与它们的次序不变
#[test]
fn dead_users_leave_the_definition() {
    let uses: String = (0..40).map(|i| format!("  %d{i} = arith.muli %k, %x : i32\n  %v{i} = memref.load %m[] : memref<i32>\n  memref.store %k, %m[] : memref<i32>\n")).collect();
    let (out, _) = run(&format!("func.func @f(%m: memref<i32>, %x: i32) -> i32 {{\n  %k = arith.constant 7 : i32\n{uses}  return %k : i32\n}}\n"));
    assert_eq!((out.matches("arith.constant 7").count(), out.matches("arith.muli").count(), out.matches("memref.load").count(), out.matches("memref.store").count()), (1, 0, 0, 40), "{out}");
}
