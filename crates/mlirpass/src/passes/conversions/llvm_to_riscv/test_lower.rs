//! llvm → riscv 选指令的端到端用例：读 llvm 方言的模块，跑 [`LlvmToRiscv`]，核对打印出的 riscv 方言。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{builtin, func, llvm, riscv};
use mlirformat::Dialects;

use super::LlvmToRiscv;
use crate::analysis::Shared;
use crate::{Behaviors, Pass};

fn setup() -> (Context, Dialects) {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(llvm::LlvmDialect::all());
    d.add(riscv::Riscv::<riscv::Rv64>::default());
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn lower(src: &str) -> String {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).first_op().unwrap();
    let b = Behaviors::upstream(&ds);
    Shared::over(&mut ssa, &ds, &b, |rw| LlvmToRiscv::new().run(&crate::test_exec(), rw, top)).unwrap();
    ds.print((&crate::test_exec(), &ctx), &ssa, false)
}

/// 样例 1：入口参数进 a0–a2、`icmp` 合进条件跳转（下一块是真目标，取反成 `bge`）、`gep` 常量偏移与
/// `addressof` 的 `%pcrel_lo` 折进访存、调用约定的隐式读写、折掉后没人用的 `li` / `addi` 删掉
#[test]
fn branch_memory_call() {
    assert_eq!(lower(SAMPLE), WANT);
}

/// 样例 2：i32 / i8 运算、零扩展、无符号除、整数转浮点、浮点比较（无序取反）、浮点 select、switch、unreachable
#[test]
fn widths_float_switch() {
    assert_eq!(lower(SAMPLE2), WANT2);
}

/// 线程局部量走 Local Exec（相对 `tp`），不留按普通全局量取址的 `auipc`；普通全局量照旧
#[test]
fn thread_local_address() {
    let f = |global: &str, addr: &str| lower(&format!("module {{\nllvm.mlir.global internal {global} @t(7 : i32) : i32\nllvm.func @f() -> i32 {{\n%a = llvm.mlir.addressof @t : !llvm.ptr\n{addr}\nllvm.return %r : i32\n}}\n}}"));
    let tls = f("thread_local", "%p = \"llvm.intr.threadlocal.address\"(%a) : (!llvm.ptr) -> !llvm.ptr\n%r = llvm.load %p : !llvm.ptr -> i32");
    for want in ["riscv.lui tprel @t", ", tprel @t", "!riscv.x<4>"] {
        assert!(tls.contains(want), "没有 {want}：\n{tls}");
    }
    assert!(!tls.contains("auipc") && !tls.contains("llvm.intr"), "{tls}");
    let plain = f("", "%r = llvm.load %a : !llvm.ptr -> i32");
    assert!(plain.contains("auipc") && !plain.contains("tprel"), "{plain}");
}

/// 窄整数过调用边界：传出时按属性零扩展；收进来的重新符号扩展，对方保证（`signext`）的才省
#[test]
fn narrow_values_across_calls() {
    let module = |body: &str| lower(&format!("module {{\nllvm.func @g(i8) -> i8\n{body}\n}}"));
    let count = |text: &str, op: &str| text.matches(op).count();
    let call = |attr: &str| module(&format!("llvm.func @f(%a: i8 {{llvm.signext}}) -> (i8 {{llvm.signext}}) {{\n%r = llvm.call @g(%a) : (i8 {attr}) -> (i8 {attr})\nllvm.return %r : i8\n}}"));
    // 参数、返回值都已保证符号扩展：一条都不用
    let signed = call("{llvm.signext}");
    assert_eq!((count(&signed, "riscv.andi"), count(&signed, "riscv.srai")), (0, 0), "{signed}");
    // 零扩展传出（`andi 255`），收回来的 0x80 是 +128，要换成本地的符号扩展
    let zero = call("{llvm.zeroext}");
    assert_eq!((count(&zero, "[imm = 255]"), count(&zero, "riscv.srai")), (1, 1), "{zero}");
    // 没有属性：传出不管，收回来的高位不定
    let none = call("{}");
    assert_eq!((count(&none, "riscv.andi"), count(&none, "riscv.srai")), (0, 1), "{none}");
    // 参数、返回值：i8 零扩展的进来重新符号扩展、出去零扩展；i32 补 `sext.w`；i1 取最低位，零扩展的不用
    let ret = |ty: &str, attr: &str| module(&format!("llvm.func @f(%a: {ty} {attr}) -> ({ty} {attr}) {{\nllvm.return %a : {ty}\n}}"));
    let zero = ret("i8", "{llvm.zeroext}");
    assert_eq!((count(&zero, "riscv.srai"), count(&zero, "[imm = 255]")), (1, 1), "{zero}");
    assert_eq!(count(&ret("i32", "{}"), "riscv.addiw"), 1);
    assert_eq!(count(&ret("i32", "{llvm.signext}"), "riscv.addiw"), 0);
    assert_eq!(count(&ret("i1", "{}"), "riscv.andi"), 1);
    assert_eq!(count(&ret("i1", "{llvm.zeroext}"), "riscv.andi"), 0);
}

/// 样例：全局变量、外部声明、带分支 / 访存 / 调用的函数（mlir-opt --mlir-print-op-generic 的输出）
const SAMPLE: &str = r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "g", unnamed_addr = 0 : i64, value = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i64)>, linkage = #llvm.linkage<external>, sym_name = "ext", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i64, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i32, %arg2: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 5 : i64}> : () -> i64
    %1 = "llvm.add"(%arg0, %0) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %2 = "llvm.sext"(%arg1) : (i32) -> i64
    %3 = "llvm.mul"(%1, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %4 = "llvm.icmp"(%3, %arg0) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%4, %3)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (i1, i64) -> ()
  ^bb1:  // pred: ^bb0
    %5 = "llvm.getelementptr"(%arg2) <{elem_type = i64, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 1>}> : (!llvm.ptr) -> !llvm.ptr
    %6 = "llvm.load"(%5) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %7 = "llvm.call"(%6) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @ext, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> i64
    "llvm.br"(%7)[^bb2] : (i64) -> ()
  ^bb2(%8: i64):  // 2 preds: ^bb0, ^bb1
    %9 = "llvm.mlir.addressof"() <{global_name = @g}> : () -> !llvm.ptr
    "llvm.store"(%8, %9) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
    "llvm.return"(%8) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#;

const WANT: &str = r#"module {
  llvm.mlir.global internal @g(0 : i64) {addr_space = 0 : i32} : i64
  func.func @f(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.x<12>, %arg3: !riscv.x<1>, %arg4: !riscv.x<0>) {
    %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.addiw %arg1 [imm = 0] : !riscv.x<11> -> !riscv.x
    %2 = riscv.addi %arg2 [imm = 0] : !riscv.x<12> -> !riscv.x
    %3 = riscv.addi %0 [imm = 5] : !riscv.x -> !riscv.x
    %4 = riscv.mul %3, %1 : !riscv.x, !riscv.x -> !riscv.x
    riscv.bcond %4, %0 [cond = 5] ^bb2(%4), ^bb1 : !riscv.x, !riscv.x, !riscv.x -> ()
  ^bb1:  // pred: ^bb0
    %5 = riscv.ld %2 [offset = 8] : !riscv.x -> !riscv.x
    %6 = riscv.addi %5 [imm = 0] : !riscv.x -> !riscv.x<10>
    %7:2 = riscv.call @ext implicit(%6) : !riscv.x<10> -> !riscv.x<1>, !riscv.x<10>
    %8 = riscv.addi %7#1 [imm = 0] : !riscv.x<10> -> !riscv.x
    riscv.fallthrough ^bb2(%8) : !riscv.x -> ()
  ^bb2(%9: !riscv.x):  // 2 preds: ^bb0, ^bb1
    %10 = riscv.auipc @g : -> !riscv.x
    riscv.sd %9, %10, pcrel_lo(%10) : !riscv.x, !riscv.x, !riscv.x -> ()
    %11 = riscv.addi %9 [imm = 0] : !riscv.x -> !riscv.x<10>
    riscv.jr %arg3 implicit(%11) [offset = 0] : !riscv.x<1>, !riscv.x<10> -> ()
  }
}
"#;

/// 样例 2（mlir-opt --mlir-print-op-generic 的输出）
const SAMPLE2: &str = r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (i32, i8, f64, i32)>, linkage = #llvm.linkage<external>, sym_name = "g", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i8, %arg2: f64, %arg3: i32):
    %0 = "llvm.add"(%arg0, %arg0) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    %1 = "llvm.shl"(%arg1, %arg1) <{overflowFlags = 0 : i32}> : (i8, i8) -> i8
    %2 = "llvm.zext"(%1) : (i8) -> i32
    %3 = "llvm.udiv"(%0, %2) : (i32, i32) -> i32
    %4 = "llvm.sitofp"(%3) : (i32) -> f64
    %5 = "llvm.fmul"(%4, %arg2) <{fastmathFlags = #llvm.fastmath<none>}> : (f64, f64) -> f64
    %6 = "llvm.mlir.constant"() <{value = 1.500000e+00 : f64}> : () -> f64
    %7 = "llvm.fcmp"(%5, %6) <{fastmathFlags = #llvm.fastmath<none>, predicate = 11 : i64}> : (f64, f64) -> i1
    %8 = "llvm.select"(%7, %5, %6) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f64, f64) -> f64
    "llvm.switch"(%arg3, %8)[^bb3, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 1>, case_values = dense<[1, 7]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 1>}> : (i32, f64) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"(%arg2) : (f64) -> ()
  ^bb2(%9: f64):  // pred: ^bb0
    "llvm.return"(%9) : (f64) -> ()
  ^bb3:  // pred: ^bb0
    "llvm.unreachable"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#;

const WANT2: &str = r#"module {
  func.func @g(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.f<10>, %arg3: !riscv.x<12>, %arg4: !riscv.x<0>, %arg5: !riscv.x<1>) {
    %0 = riscv.addiw %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.slli %arg1 [shamt = 56] : !riscv.x<11> -> !riscv.x
    %2 = riscv.srai %1 [shamt = 56] : !riscv.x -> !riscv.x
    %3 = riscv.fsgnj_d %arg2, %arg2 : !riscv.f<10>, !riscv.f<10> -> !riscv.f
    %4 = riscv.addiw %arg3 [imm = 0] : !riscv.x<12> -> !riscv.x
    %5 = riscv.addw %0, %0 : !riscv.x, !riscv.x -> !riscv.x
    %6 = riscv.sll %2, %2 : !riscv.x, !riscv.x -> !riscv.x
    %7 = riscv.slli %6 [shamt = 56] : !riscv.x -> !riscv.x
    %8 = riscv.srai %7 [shamt = 56] : !riscv.x -> !riscv.x
    %9 = riscv.andi %8 [imm = 255] : !riscv.x -> !riscv.x
    %10 = riscv.divuw %5, %9 : !riscv.x, !riscv.x -> !riscv.x
    %11 = riscv.fcvt_d_w %10 : !riscv.x -> !riscv.f
    %12 = riscv.fmul_d %11, %3 : !riscv.f, !riscv.f -> !riscv.f
    %13 = riscv.addi %arg4 [imm = 2047] : !riscv.x<0> -> !riscv.x
    %14 = riscv.slli %13 [shamt = 51] : !riscv.x -> !riscv.x
    %15 = riscv.fmv_d_x %14 : !riscv.x -> !riscv.f
    %16 = riscv.fle_d %15, %12 : !riscv.f, !riscv.f -> !riscv.x
    %17 = riscv.xori %16 [imm = 1] : !riscv.x -> !riscv.x
    %18 = riscv.fmv_x_d %12 : !riscv.f -> !riscv.x
    %19 = riscv.fmv_x_d %15 : !riscv.f -> !riscv.x
    %20 = riscv.sub %arg4, %17 : !riscv.x<0>, !riscv.x -> !riscv.x
    %21 = riscv.xor %18, %19 : !riscv.x, !riscv.x -> !riscv.x
    %22 = riscv.and %21, %20 : !riscv.x, !riscv.x -> !riscv.x
    %23 = riscv.xor %19, %22 : !riscv.x, !riscv.x -> !riscv.x
    %24 = riscv.fmv_d_x %23 : !riscv.x -> !riscv.f
    %25 = riscv.addi %arg4 [imm = 1] : !riscv.x<0> -> !riscv.x
    riscv.bcond %4, %25 [cond = 0] ^bb3, ^bb1 : !riscv.x, !riscv.x -> ()
  ^bb1:  // pred: ^bb0
    %26 = riscv.addi %arg4 [imm = 7] : !riscv.x<0> -> !riscv.x
    riscv.bcond %4, %26 [cond = 0] ^bb4(%24), ^bb2 : !riscv.x, !riscv.x, !riscv.f -> ()
  ^bb2:  // pred: ^bb1
    riscv.j ^bb5 : -> ()
  ^bb3:  // pred: ^bb0
    %27 = riscv.fsgnj_d %3, %3 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg5 implicit(%27) [offset = 0] : !riscv.x<1>, !riscv.f<10> -> ()
  ^bb4(%28: !riscv.f):  // pred: ^bb1
    %29 = riscv.fsgnj_d %28, %28 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg5 implicit(%29) [offset = 0] : !riscv.x<1>, !riscv.f<10> -> ()
  ^bb5:  // pred: ^bb2
    riscv.ebreak : -> ()
  }
}
"#;
