//! 带溢出标志的加减选成设标志的加减（aarch64 `adds` / `subs` + `b.vs`，x86 `add` / `sub` + `jo`），以及选指令前把
//! "在 64 位里做 32 位加减、再看放不放得回去"的写法认成它。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86"))]

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, Canonicalize, LlvmToAarch64, LlvmToX86, Pass, PassCx, PassError, PassManager, X86Sched};

fn run(pass: impl Pass<functable::MultiThreadExecutor> + 'static, ir: &str) -> String {
    pipeline(PassManager::new().add(pass), ir).unwrap()
}

fn pipeline(passes: PassManager<functable::MultiThreadExecutor>, ir: &str) -> Result<String, PassError> {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    ds.add(mlirformat::dialects::x86::X86::<mlirformat::dialects::x86::Bits64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    passes.run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa)?;
    Ok(ds.print((&exec, &ctx), &ssa, false))
}

fn count(out: &str, op: &str) -> usize {
    out.matches(op).count()
}

/// `a op b` 溢出去 `^x`；`fused` 为假时溢出位当返回值
fn intrinsic(op: &str, fused: bool) -> String {
    let tail = if fused {
        "  llvm.cond_br %o, ^x, ^n
^n:
  llvm.return %v : i32
^x:
  llvm.return %a : i32"
    } else {
        "  %z = llvm.zext %o : i1 to i32
  %r = llvm.add %z, %v : i32
  llvm.return %r : i32"
    };
    format!(
        "module {{
  llvm.func @f(%a: i32, %b: i32) -> i32 {{
  %s = \"llvm.intr.{op}.with.overflow\"(%a, %b) : (i32, i32) -> !llvm.struct<(i32, i1)>
  %v = llvm.extractvalue %s[0] : !llvm.struct<(i32, i1)>
  %o = llvm.extractvalue %s[1] : !llvm.struct<(i32, i1)>
{tail}
  }}
}}
"
    )
}

/// 溢出位只给跳转用：直接按标志跳，不物化
#[test]
fn overflow_bit_fuses_into_branch() {
    for op in ["sadd", "ssub", "uadd", "usub"] {
        let out = run(LlvmToAarch64::new(), &intrinsic(op, true));
        assert_eq!((count(&out, "aarch64.adds_") + count(&out, "aarch64.subs_"), count(&out, "aarch64.csinc")), (1, 0), "{op}: {out}");
        let out = run(LlvmToX86::new(), &intrinsic(op, true));
        assert_eq!((count(&out, "x86.jcc"), count(&out, "x86.cmp_"), count(&out, "x86.set")), (1, 0, 0), "{op}: {out}");
    }
}

/// 溢出位另有用处：物化成 0 / 1，不剩没转换的 llvm op
#[test]
fn overflow_bit_as_value_is_materialized() {
    for op in ["sadd", "ssub", "uadd", "usub"] {
        let out = run(LlvmToAarch64::new(), &intrinsic(op, false));
        assert!(!out.contains("llvm.") && out.contains("aarch64.csinc"), "{op}: {out}");
        let out = run(LlvmToX86::new(), &intrinsic(op, false));
        assert!(!out.contains("llvm.") && out.contains("x86.set"), "{op}: {out}");
    }
}

/// 64 位写法；`extra` 是加法与比较之间另加的一条，`ret` 是不溢出时返回的 i64
fn idiom(op: &str, pred: &str, extra: &str, ret: &str) -> String {
    format!(
        "module {{
  llvm.func @f(%a: i32, %b: i32, %p: !llvm.ptr) -> i64 {{
  %x = llvm.sext %a : i32 to i64
  %y = llvm.sext %b : i32 to i64
  %s = llvm.{op} %x, %y : i64
  %t = llvm.trunc %s : i64 to i32
  %e = llvm.sext %t : i32 to i64
{extra}  %c = llvm.icmp \"{pred}\" %e, %s : i64
  llvm.cond_br %c, ^x, ^n
^n:
  llvm.return {ret} : i64
^x:
  llvm.return %e : i64
  }}
}}
"
    )
}

/// 正例：换成 32 位设标志的加减，64 位的加减与比较都不出；符号扩展只在后面用它的块里算
#[test]
fn widened_check_becomes_flag_setting_add() {
    for (op, set) in [("add", "aarch64.adds_"), ("sub", "aarch64.subs_")] {
        for pred in ["ne", "eq"] {
            let out = run(LlvmToAarch64::new(), &idiom(op, pred, "", "%e"));
            assert_eq!((count(&out, set), count(&out, "aarch64.b_cond")), (1, 1), "{out}");
            let entry = out.split("^bb1").next().unwrap();
            assert!(!entry.contains("aarch64.sbfm"), "{out}");
            let out = run(LlvmToX86::new(), &idiom(op, pred, "", "%e"));
            assert_eq!((count(&out, "x86.cmp_"), count(&out, "x86.jcc")), (0, 1), "{out}");
        }
    }
}

/// 反例：64 位的和另有用处，不能只算低 32 位
#[test]
fn wide_sum_used_elsewhere_stays_wide() {
    let out = run(LlvmToAarch64::new(), &idiom("add", "ne", "", "%s"));
    assert!(!out.contains("aarch64.adds_"), "{out}");
}

/// 截回的值在跳转之前就要用：值在原处算，跳转处再算一次只取标志；不物化溢出位
#[test]
fn result_used_before_branch_recomputes_flags() {
    let out = run(LlvmToAarch64::new(), &idiom("add", "ne", "  llvm.store %t, %p : i32, !llvm.ptr\n", "%e"));
    assert_eq!((count(&out, "aarch64.adds_"), count(&out, "aarch64.csinc"), count(&out, "aarch64.subs_")), (2, 0, 0), "{out}");
}

/// 扩展回去的值传给后继块（跳转之前就读）：扩展跟着挪到加减之后，只加一次
#[test]
fn extended_result_passed_to_successor() {
    let ir = "module {
  llvm.func @f(%a: i32, %b: i32) -> i64 {
  %x = llvm.sext %a : i32 to i64
  %y = llvm.sext %b : i32 to i64
  %s = llvm.add %x, %y : i64
  %t = llvm.trunc %s : i64 to i32
  %e = llvm.sext %t : i32 to i64
  %c = llvm.icmp \"ne\" %e, %s : i64
  llvm.cond_br %c, ^x, ^n(%e : i64)
^n(%v: i64):
  llvm.return %v : i64
^x:
  llvm.return %x : i64
  }
}
";
    let out = run(LlvmToAarch64::new(), ir);
    assert_eq!((count(&out, "aarch64.adds_"), count(&out, "aarch64.csinc")), (1, 0), "{out}");
    assert!(out.find("aarch64.adds_") < out.rfind("aarch64.sbfm"), "{out}");
}

/// 同一个判断的各种写法（LLVM 归成一样的那些）；两边是不是扩展看值用到几位，不看写法
#[test]
fn equivalent_spellings() {
    let wide = |defs: &str, cmp: &str| {
        format!(
            "module {{
  llvm.func @f(%a: i32, %b: i32, %p: !llvm.ptr) -> i32 {{
  %c32 = llvm.mlir.constant(32 : i64) : i64
  %c33 = llvm.mlir.constant(33 : i64) : i64
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %bias = llvm.mlir.constant(2147483648 : i64) : i64
  %lim = llvm.mlir.constant(4294967296 : i64) : i64
  %max = llvm.mlir.constant(4294967295 : i64) : i64
{defs}  %t = llvm.trunc %s : i64 to i32
{cmp}  llvm.cond_br %c, ^x, ^n
^n:
  llvm.return %t : i32
^x:
  llvm.return %a : i32
  }}
}}
"
        )
    };
    let sext = "  %x = llvm.sext %a : i32 to i64\n  %y = llvm.sext %b : i32 to i64\n  %s = llvm.add %x, %y : i64\n";
    let zext = "  %x = llvm.zext %a : i32 to i64\n  %y = llvm.zext %b : i32 to i64\n  %s = llvm.add %x, %y : i64\n";
    // 一边是算术右移 33 位的装载（31 位有效），不是扩展
    let load = "  %x = llvm.sext %a : i32 to i64\n  %l = llvm.load %p : !llvm.ptr -> i64\n  %y = llvm.ashr %l, %c33 : i64\n  %s = llvm.add %x, %y : i64\n";
    let full = "  %x = llvm.sext %a : i32 to i64\n  %y = llvm.load %p : !llvm.ptr -> i64\n  %s = llvm.add %x, %y : i64\n";
    let shifts = "  %h = llvm.shl %s, %c32 : i64\n  %e = llvm.ashr %h, %c32 : i64\n  %c = llvm.icmp \"ne\" %e, %s : i64\n";
    let bias = "  %h = llvm.add %s, %bias : i64\n  %c = llvm.icmp \"uge\" %h, %lim : i64\n";
    let bias_max = "  %h = llvm.add %s, %bias : i64\n  %c = llvm.icmp \"ugt\" %h, %max : i64\n";
    let high = "  %h = llvm.lshr %s, %c32 : i64\n  %c = llvm.icmp \"ne\" %h, %c0 : i64\n";
    let mask = "  %e = llvm.and %s, %max : i64\n  %c = llvm.icmp \"ne\" %e, %s : i64\n";
    let above = "  %c = llvm.icmp \"ugt\" %s, %max : i64\n";
    for (defs, cmp, cond, hit) in [
        (sext, shifts, 6, true),
        (sext, bias, 6, true),
        (sext, bias_max, 6, true),
        (load, bias, 6, true),
        (zext, high, 2, true),
        (zext, mask, 2, true),
        (zext, above, 2, true),
        // 反例：有一边是 64 位都有效的；有符号扩展的值上做无符号判断
        (full, bias, 6, false),
        (sext, above, 2, false),
        (zext, bias, 6, false),
    ] {
        let out = run(LlvmToAarch64::new(), &wide(defs, cmp));
        let fused = out.contains(&format!("[cond = {cond}]")) || out.contains(&format!("[cond = {}]", cond ^ 1));
        assert_eq!(out.contains("aarch64.adds_") && fused, hit, "{defs}{cmp}{out}");
    }
}

/// 同宽的无符号写法：`a + b <u a`、有 `a - b` 时的 `a <u b`。反例：没有那次减法
#[test]
fn unsigned_carry_and_borrow() {
    let f = |body: &str, ret: &str| {
        format!("module {{\n  llvm.func @f(%a: i64, %b: i64) -> i64 {{\n{body}  llvm.cond_br %c, ^x, ^n\n^n:\n  llvm.return {ret} : i64\n^x:\n  llvm.return %b : i64\n  }}\n}}\n")
    };
    let sel = |ir: String| run(LlvmToAarch64::new(), &ir);
    let add = sel(f("  %s = llvm.add %a, %b : i64\n  %c = llvm.icmp \"ult\" %s, %a : i64\n", "%s"));
    assert_eq!((count(&add, "aarch64.adds_"), count(&add, "aarch64.subs_")), (1, 0), "{add}");
    // 借位只在 x86 上合成（同 LLVM 的 shouldFormOverflowOp）：aarch64 照旧一条 sub 一条 cmp
    let borrow = f("  %c = llvm.icmp \"ult\" %a, %b : i64\n  %s = llvm.sub %a, %b : i64\n", "%s");
    let sub = run(LlvmToX86::new(), &borrow);
    assert_eq!((count(&sub, "x86.sub_"), count(&sub, "x86.cmp_")), (1, 0), "{sub}");
    let sub = sel(borrow);
    assert_eq!((count(&sub, "aarch64.sub_"), count(&sub, "aarch64.subs_")), (1, 1), "{sub}");
    let none = sel(f("  %c = llvm.icmp \"ult\" %a, %b : i64\n", "%a"));
    assert_eq!(count(&none, "aarch64.subs_"), 1, "{none}");
}

/// 反例：不是"放得回 32 位"的比较
#[test]
fn other_predicate_stays() {
    let out = run(LlvmToAarch64::new(), &idiom("add", "slt", "", "%e"));
    assert!(!out.contains("aarch64.adds_"), "{out}");
}

/// `x | 0` 折成 `x`（两边都算）；`x | 1` 不折
#[test]
fn or_with_zero_folds() {
    let f = |k: i32, l: &str, r: &str| run(Canonicalize::new(), &format!("llvm.func @f(%x: i32) -> i32 {{\n  %k = llvm.mlir.constant({k} : i32) : i32\n  %r = llvm.or {l}, {r} : i32\n  llvm.return %r : i32\n}}\n"));
    assert!(!f(0, "%x", "%k").contains("llvm.or"));
    assert!(!f(0, "%k", "%x").contains("llvm.or"));
    assert!(f(1, "%x", "%k").contains("llvm.or"));
}

/// `zext` 到 64 位再加常量折成 `lea`：零扩展的结果类型是 `r32`，地址要写明按 64 位算，否则和在 32 位处截断
#[test]
fn x86_lea_of_zero_extended_value_is_64_bit() {
    let out = run(LlvmToX86::new(), "llvm.func @f(%a: i32) -> i64 {\n  %k = llvm.mlir.constant(100000 : i64) : i64\n  %x = llvm.zext %a : i32 to i64\n  %s = llvm.add %x, %k : i64\n  llvm.return %s : i64\n}\n");
    let lea = out.lines().find(|l| l.contains("x86.lea_rm")).unwrap_or_else(|| panic!("{out}"));
    assert!(lea.contains("a64"), "{out}");
}

/// 宽的和只拿来问溢出（没人取低 32 位）：删比较时连带删掉宽的加减，不能再删一次；反例是和还要返回，加减留着宽的
#[test]
fn wide_sum_used_only_by_check() {
    let ir = |op: &str, ext: &str, check: &str, ret: &str| {
        format!(
            "module {{
  llvm.func @f(%a: i32, %b: i32) -> i64 {{
  %k = llvm.mlir.constant(4294967295 : i64) : i64
  %h = llvm.mlir.constant(2147483648 : i64) : i64
  %z = llvm.mlir.constant(7 : i64) : i64
  %x = llvm.{ext} %a : i32 to i64
  %y = llvm.{ext} %b : i32 to i64
  %s = llvm.{op} %x, %y : i64
{check}
  llvm.cond_br %c, ^x, ^n
^n:
  llvm.return {ret} : i64
^x:
  llvm.return %k : i64
  }}
}}
"
        )
    };
    let unsigned = "  %c = llvm.icmp \"ugt\" %s, %k : i64";
    let signed = "  %q = llvm.add %s, %h : i64\n  %c = llvm.icmp \"ugt\" %q, %k : i64";
    for (op, set) in [("add", "aarch64.adds_"), ("sub", "aarch64.subs_")] {
        for (ext, check) in [("zext", unsigned), ("sext", signed)] {
            let out = run(LlvmToAarch64::new(), &ir(op, ext, check, "%z"));
            assert_eq!((count(&out, set), count(&out, "aarch64.b_cond")), (1, 1), "{op} {ext}: {out}");
            let out = run(LlvmToX86::new(), &ir(op, ext, check, "%z"));
            assert_eq!((count(&out, "x86.cmp_"), count(&out, "x86.jcc")), (0, 1), "{op} {ext}: {out}");
            let out = run(LlvmToAarch64::new(), &ir(op, ext, check, "%s"));
            assert!(!out.contains("aarch64.adds_"), "{op} {ext}: {out}");
        }
    }
}

/// 加、减常量查溢出选成 `add` / `sub` 带立即数，能过调度；反例：调度表里没登记的 op 报错
#[test]
fn overflow_with_constant_is_scheduled() {
    for (op, insn) in [("sadd", "x86.add_ri"), ("ssub", "x86.sub_ri")] {
        let ir = intrinsic(op, true).replace("(%a, %b) :", "(%a, %c) :").replace("  %s = ", "  %c = llvm.mlir.constant(5 : i32) : i32\n  %s = ");
        let out = pipeline(PassManager::new().add(LlvmToX86::new()).add(X86Sched::new()), &ir).unwrap();
        assert_eq!(count(&out, insn), 1, "{op}: {out}");
    }
    let ir = "module {\n  func.func @f(%x: f64) -> f64 {\n  %r = llvm.intr.sqrt(%x) : (f64) -> f64\n  func.return %r : f64\n  }\n}\n";
    let e = pipeline(PassManager::new().add(X86Sched::new()), ir).unwrap_err();
    assert!(e.to_string().contains("没有登记"), "{e}");
}
