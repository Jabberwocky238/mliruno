//! arith / index / cf / func → riscv 选指令的端到端用例：读模块，跑 [`ArithToRiscv`]，核对打印出的 riscv 方言。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::Dialects;
use mlirformat::dialects::{arith, builtin, cf, func, index, memref, riscv};

use super::ArithToRiscv;
use crate::analysis::Shared;
use crate::{Behaviors, Pass, PassRewriter};

fn setup(rv32: bool) -> (Context, Dialects) {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(index::IndexDialect::all());
    d.add(cf::CfDialect::all());
    d.add(memref::MemrefDialect::all());
    if rv32 {
        d.add(riscv::Riscv::<riscv::Rv32>::default());
    } else {
        d.add(riscv::Riscv::<riscv::Rv64>::default());
    }
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn lower(src: &str, rv32: bool) -> String {
    let (ctx, ds) = setup(rv32);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).first_op().unwrap();
    let b = Behaviors::upstream(&ds);
    let (exec, rw) = (&crate::test_exec(), &mut PassRewriter::new(&mut ssa, &ctx, &ds, Shared::new(&b)));
    if rv32 { ArithToRiscv::rv32().run(exec, rw, top) } else { ArithToRiscv::rv64().run(exec, rw, top) }.unwrap();
    let text = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    // 选出的 op 都在该 XLEN 的 riscv 方言里注册了：读得回来
    ds.parse((&crate::test_exec(), &ctx), &text).unwrap();
    text
}

/// 样例 1（RV64）：入口参数进 a0–a2、`cmpi` 合进条件跳转（下一块是真目标，取反成 `bge`）、`extsi` 不用指令、
/// 常量折进 `addi`、调用约定的隐式读写、`index_cast` 等宽不用指令
#[test]
fn rv64_branch_call() {
    assert_eq!(lower(SAMPLE, false), WANT);
}

/// 样例 2（RV32，ilp32d）：`ceildivsi` / `maxui` 展开、`maximumf` 的 NaN 处理与 `f64` 选择（RV32 拆块用分支选）、
/// `f64` 常量经 `fcvt.d.s`、`index` 为 32 位、`switch`、`assert`、两个返回值（`a0` + `fa0`）
#[test]
fn rv32_expand_float_switch() {
    assert_eq!(lower(SAMPLE2, true), WANT2);
}

/// 样例 3（RV64 / RV32）：memref 是元素 0 的地址；动态下标按步长×字节数移位相加、常量下标折进访存偏移；
/// `subview` 的动态偏移加进地址；带偏移的 strided 参数（MMIO 窗口）；`alloca` 进帧（`sp_in - 6`）；
/// `get_global` 为 `lla`；`extract_aligned_pointer_as_index` 减去偏移
#[test]
fn memref_rv64_rv32() {
    assert_eq!(lower(SAMPLE3, false), WANT3);
    assert_eq!(lower(SAMPLE3, true), WANT3_RV32);
}

/// 样例 3：memref（RV64 / RV32 同一份输入）
const SAMPLE3: &str = r#"module {
  memref.global "private" constant @tbl : memref<4xi32> = dense<[1, 2, 3, 4]>
  func.func @m(%p: memref<4x8xf32>, %mmio: memref<16xi32, strided<[1], offset: 4>>, %i: index, %j: index) -> f32 {
    %c1 = arith.constant 1 : index
    %c3 = arith.constant 3 : index
    %0 = memref.load %p[%i, %j] : memref<4x8xf32>
    %1 = memref.load %p[%c1, %c3] : memref<4x8xf32>
    %2 = arith.addf %0, %1 : f32
    %s = memref.subview %p[%i, 2] [2, 4] [1, 1] : memref<4x8xf32> to memref<2x4xf32, strided<[8, 1], offset: ?>>
    memref.store %2, %s[%c1, %c1] : memref<2x4xf32, strided<[8, 1], offset: ?>>
    %v = memref.load %mmio[%c3] : memref<16xi32, strided<[1], offset: 4>>
    memref.store %v, %mmio[%c1] : memref<16xi32, strided<[1], offset: 4>>
    %a = memref.alloca() : memref<3xi16>
    %t = arith.trunci %v : i32 to i16
    memref.store %t, %a[%i] : memref<3xi16>
    %g = memref.get_global @tbl : memref<4xi32>
    %x = memref.load %g[%j] : memref<4xi32>
    memref.store %x, %mmio[%i] : memref<16xi32, strided<[1], offset: 4>>
    %base = memref.extract_aligned_pointer_as_index %mmio : memref<16xi32, strided<[1], offset: 4>> -> index
    %bi = arith.index_cast %base : index to i32
    memref.store %bi, %mmio[%c3] : memref<16xi32, strided<[1], offset: 4>>
    return %2 : f32
  }
}
"#;

/// 样例 1（RV64）
const SAMPLE: &str = r#"module {
  func.func @f(%a: i64, %b: i32, %c: index) -> i64 {
    %c5 = arith.constant 5 : i64
    %0 = arith.addi %a, %c5 : i64
    %1 = arith.extsi %b : i32 to i64
    %2 = arith.muli %0, %1 : i64
    %3 = arith.cmpi slt, %2, %a : i64
    cf.cond_br %3, ^bb1(%2 : i64), ^bb2(%a : i64)
  ^bb1(%x: i64):
    %4 = func.call @ext(%x) : (i64) -> i64
    %i = arith.index_cast %c : index to i64
    %5 = arith.addi %4, %i : i64
    cf.br ^bb2(%5 : i64)
  ^bb2(%y: i64):
    return %y : i64
  }
  func.func private @ext(i64) -> i64
}
"#;

/// 样例 2（RV32）
const SAMPLE2: &str = r#"module {
  func.func @g(%a: i32, %b: i8, %x: f64, %y: f64, %n: index) -> (i32, f64) {
    %0 = arith.ceildivsi %a, %a : i32
    %1 = arith.extui %b : i8 to i32
    %2 = arith.maxui %0, %1 : i32
    %3 = arith.maximumf %x, %y : f64
    %4 = arith.cmpf olt, %x, %y : f64
    %5 = arith.select %4, %3, %y : f64
    %c = arith.constant 2.5 : f64
    %6 = arith.addf %5, %c : f64
    %7 = index.add %n, %n
    %8 = index.casts %7 : index to i32
    %9 = arith.addi %2, %8 : i32
    cf.switch %9 : i32, [
      default: ^bb1,
      3: ^bb2
    ]
  ^bb1:
    return %9, %6 : i32, f64
  ^bb2:
    cf.assert %4, "x < y"
    return %a, %x : i32, f64
  }
}
"#;

const WANT: &str = r#"module {
  func.func @f(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.x<12>, %arg3: !riscv.x<1>, %arg4: !riscv.x<0>) {
    %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.addiw %arg1 [imm = 0] : !riscv.x<11> -> !riscv.x
    %2 = riscv.addi %arg2 [imm = 0] : !riscv.x<12> -> !riscv.x
    %3 = riscv.addi %0 [imm = 5] : !riscv.x -> !riscv.x
    %4 = riscv.mul %3, %1 : !riscv.x, !riscv.x -> !riscv.x
    riscv.bcond %4, %0 [cond = 5] ^bb2(%0), ^bb1(%4) : !riscv.x, !riscv.x, !riscv.x, !riscv.x -> ()
  ^bb1(%5: !riscv.x):  // pred: ^bb0
    %6 = riscv.addi %5 [imm = 0] : !riscv.x -> !riscv.x<10>
    %7:2 = riscv.call @ext implicit(%6) : !riscv.x<10> -> !riscv.x<1>, !riscv.x<10>
    %8 = riscv.addi %7#1 [imm = 0] : !riscv.x<10> -> !riscv.x
    %9 = riscv.add %8, %2 : !riscv.x, !riscv.x -> !riscv.x
    riscv.fallthrough ^bb2(%9) : !riscv.x -> ()
  ^bb2(%10: !riscv.x):  // 2 preds: ^bb0, ^bb1
    %11 = riscv.addi %10 [imm = 0] : !riscv.x -> !riscv.x<10>
    riscv.jr %arg3 implicit(%11) [offset = 0] : !riscv.x<1>, !riscv.x<10> -> ()
  }
}
"#;

const WANT2: &str = r#"module {
  func.func @g(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.f<10>, %arg3: !riscv.f<11>, %arg4: !riscv.x<12>, %arg5: !riscv.x<0>, %arg6: !riscv.x<1>) {
    %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.slli_rv32 %arg1 [shamt = 24] : !riscv.x<11> -> !riscv.x
    %2 = riscv.srai_rv32 %1 [shamt = 24] : !riscv.x -> !riscv.x
    %3 = riscv.fsgnj_d %arg2, %arg2 : !riscv.f<10>, !riscv.f<10> -> !riscv.f
    %4 = riscv.fsgnj_d %arg3, %arg3 : !riscv.f<11>, !riscv.f<11> -> !riscv.f
    %5 = riscv.addi %arg4 [imm = 0] : !riscv.x<12> -> !riscv.x
    %6 = riscv.div %0, %0 : !riscv.x, !riscv.x -> !riscv.x
    %7 = riscv.rem %0, %0 : !riscv.x, !riscv.x -> !riscv.x
    %8 = riscv.xor %0, %0 : !riscv.x, !riscv.x -> !riscv.x
    %9 = riscv.slt %8, %arg5 : !riscv.x, !riscv.x<0> -> !riscv.x
    %10 = riscv.sltu %arg5, %7 : !riscv.x<0>, !riscv.x -> !riscv.x
    %11 = riscv.xori %9 [imm = 1] : !riscv.x -> !riscv.x
    %12 = riscv.and %10, %11 : !riscv.x, !riscv.x -> !riscv.x
    %13 = riscv.add %6, %12 : !riscv.x, !riscv.x -> !riscv.x
    %14 = riscv.andi %2 [imm = 255] : !riscv.x -> !riscv.x
    %15 = riscv.sltu %13, %14 : !riscv.x, !riscv.x -> !riscv.x
    riscv.bcond %15, %arg5 [cond = 1] ^bb2(%14), ^bb1 : !riscv.x, !riscv.x<0>, !riscv.x -> ()
  ^bb1:  // pred: ^bb0
    riscv.fallthrough ^bb2(%13) : !riscv.x -> ()
  ^bb2(%16: !riscv.x):  // 2 preds: ^bb0, ^bb1
    %17 = riscv.fmax_d %3, %4 : !riscv.f, !riscv.f -> !riscv.f
    %18 = riscv.feq_d %3, %3 : !riscv.f, !riscv.f -> !riscv.x
    %19 = riscv.feq_d %4, %4 : !riscv.f, !riscv.f -> !riscv.x
    %20 = riscv.fadd_d %3, %4 : !riscv.f, !riscv.f -> !riscv.f
    %21 = riscv.and %18, %19 : !riscv.x, !riscv.x -> !riscv.x
    riscv.bcond %21, %arg5 [cond = 1] ^bb4(%17), ^bb3 : !riscv.x, !riscv.x<0>, !riscv.f -> ()
  ^bb3:  // pred: ^bb2
    riscv.fallthrough ^bb4(%20) : !riscv.f -> ()
  ^bb4(%22: !riscv.f):  // 2 preds: ^bb2, ^bb3
    %23 = riscv.flt_d %3, %4 : !riscv.f, !riscv.f -> !riscv.x
    riscv.bcond %23, %arg5 [cond = 1] ^bb6(%22), ^bb5 : !riscv.x, !riscv.x<0>, !riscv.f -> ()
  ^bb5:  // pred: ^bb4
    riscv.fallthrough ^bb6(%4) : !riscv.f -> ()
  ^bb6(%24: !riscv.f):  // 2 preds: ^bb4, ^bb5
    %25 = riscv.lui [imm = 262656] : -> !riscv.x
    %26 = riscv.fmv_w_x %25 : !riscv.x -> !riscv.f
    %27 = riscv.fcvt_d_s %26 : !riscv.f -> !riscv.f
    %28 = riscv.fadd_d %24, %27 : !riscv.f, !riscv.f -> !riscv.f
    %29 = riscv.add %5, %5 : !riscv.x, !riscv.x -> !riscv.x
    %30 = riscv.add %16, %29 : !riscv.x, !riscv.x -> !riscv.x
    %31 = riscv.addi %arg5 [imm = 3] : !riscv.x<0> -> !riscv.x
    riscv.bcond %30, %31 [cond = 0] ^bb9, ^bb7 : !riscv.x, !riscv.x -> ()
  ^bb7:  // pred: ^bb6
    riscv.fallthrough ^bb8 : -> ()
  ^bb8:  // pred: ^bb7
    %32 = riscv.addi %30 [imm = 0] : !riscv.x -> !riscv.x<10>
    %33 = riscv.fsgnj_d %28, %28 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg6 implicit(%32, %33) [offset = 0] : !riscv.x<1>, !riscv.x<10>, !riscv.f<10> -> ()
  ^bb9:  // pred: ^bb6
    riscv.bcond %23, %arg5 [cond = 1] ^bb11, ^bb10 : !riscv.x, !riscv.x<0> -> ()
  ^bb10:  // pred: ^bb9
    riscv.ebreak : -> ()
  ^bb11:  // pred: ^bb9
    %34 = riscv.addi %0 [imm = 0] : !riscv.x -> !riscv.x<10>
    %35 = riscv.fsgnj_d %3, %3 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg6 implicit(%34, %35) [offset = 0] : !riscv.x<1>, !riscv.x<10>, !riscv.f<10> -> ()
  }
}
"#;

const WANT3: &str = r#"module {
  memref.global "private" constant @tbl : memref<4xi32> = dense<[1, 2, 3, 4]>
  func.func @m(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.x<12>, %arg3: !riscv.x<13>, %arg4: !riscv.x<2>, %arg5: !riscv.x<1>) {
    %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.addi %arg1 [imm = 0] : !riscv.x<11> -> !riscv.x
    %2 = riscv.addi %arg2 [imm = 0] : !riscv.x<12> -> !riscv.x
    %3 = riscv.addi %arg3 [imm = 0] : !riscv.x<13> -> !riscv.x
    %4 = riscv.slli %2 [shamt = 5] : !riscv.x -> !riscv.x
    %5 = riscv.add %0, %4 : !riscv.x, !riscv.x -> !riscv.x
    %6 = riscv.slli %3 [shamt = 2] : !riscv.x -> !riscv.x
    %7 = riscv.add %5, %6 : !riscv.x, !riscv.x -> !riscv.x
    %8 = riscv.flw %7 [offset = 0] : !riscv.x -> !riscv.f
    %9 = riscv.flw %0 [offset = 44] : !riscv.x -> !riscv.f
    %10 = riscv.fadd_s %8, %9 : !riscv.f, !riscv.f -> !riscv.f
    %11 = riscv.slli %2 [shamt = 5] : !riscv.x -> !riscv.x
    %12 = riscv.add %0, %11 : !riscv.x, !riscv.x -> !riscv.x
    %13 = riscv.addi %12 [imm = 8] : !riscv.x -> !riscv.x
    riscv.fsw %10, %13 [offset = 36] : !riscv.f, !riscv.x -> ()
    %14 = riscv.lw %1 [offset = 12] : !riscv.x -> !riscv.x
    riscv.sw %14, %1 [offset = 4] : !riscv.x, !riscv.x -> ()
    %15 = riscv.addi %arg4 [imm = -6] : !riscv.x<2> -> !riscv.x
    %16 = riscv.slli %14 [shamt = 48] : !riscv.x -> !riscv.x
    %17 = riscv.srai %16 [shamt = 48] : !riscv.x -> !riscv.x
    %18 = riscv.slli %2 [shamt = 1] : !riscv.x -> !riscv.x
    %19 = riscv.add %15, %18 : !riscv.x, !riscv.x -> !riscv.x
    riscv.sh %17, %19 [offset = 0] : !riscv.x, !riscv.x -> ()
    %20 = riscv.auipc @tbl : -> !riscv.x
    %21 = riscv.addi %20, pcrel_lo(%20) : !riscv.x, !riscv.x -> !riscv.x
    %22 = riscv.slli %3 [shamt = 2] : !riscv.x -> !riscv.x
    %23 = riscv.add %21, %22 : !riscv.x, !riscv.x -> !riscv.x
    %24 = riscv.lw %23 [offset = 0] : !riscv.x -> !riscv.x
    %25 = riscv.slli %2 [shamt = 2] : !riscv.x -> !riscv.x
    %26 = riscv.add %1, %25 : !riscv.x, !riscv.x -> !riscv.x
    riscv.sw %24, %26 [offset = 0] : !riscv.x, !riscv.x -> ()
    %27 = riscv.addi %1 [imm = -16] : !riscv.x -> !riscv.x
    %28 = riscv.addiw %27 [imm = 0] : !riscv.x -> !riscv.x
    riscv.sw %28, %1 [offset = 12] : !riscv.x, !riscv.x -> ()
    %29 = riscv.fsgnj_s %10, %10 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg5 implicit(%29) [offset = 0] : !riscv.x<1>, !riscv.f<10> -> ()
  }
}
"#;

const WANT3_RV32: &str = r#"module {
  memref.global "private" constant @tbl : memref<4xi32> = dense<[1, 2, 3, 4]>
  func.func @m(%arg0: !riscv.x<10>, %arg1: !riscv.x<11>, %arg2: !riscv.x<12>, %arg3: !riscv.x<13>, %arg4: !riscv.x<2>, %arg5: !riscv.x<1>) {
    %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
    %1 = riscv.addi %arg1 [imm = 0] : !riscv.x<11> -> !riscv.x
    %2 = riscv.addi %arg2 [imm = 0] : !riscv.x<12> -> !riscv.x
    %3 = riscv.addi %arg3 [imm = 0] : !riscv.x<13> -> !riscv.x
    %4 = riscv.slli_rv32 %2 [shamt = 5] : !riscv.x -> !riscv.x
    %5 = riscv.add %0, %4 : !riscv.x, !riscv.x -> !riscv.x
    %6 = riscv.slli_rv32 %3 [shamt = 2] : !riscv.x -> !riscv.x
    %7 = riscv.add %5, %6 : !riscv.x, !riscv.x -> !riscv.x
    %8 = riscv.flw %7 [offset = 0] : !riscv.x -> !riscv.f
    %9 = riscv.flw %0 [offset = 44] : !riscv.x -> !riscv.f
    %10 = riscv.fadd_s %8, %9 : !riscv.f, !riscv.f -> !riscv.f
    %11 = riscv.slli_rv32 %2 [shamt = 5] : !riscv.x -> !riscv.x
    %12 = riscv.add %0, %11 : !riscv.x, !riscv.x -> !riscv.x
    %13 = riscv.addi %12 [imm = 8] : !riscv.x -> !riscv.x
    riscv.fsw %10, %13 [offset = 36] : !riscv.f, !riscv.x -> ()
    %14 = riscv.lw %1 [offset = 12] : !riscv.x -> !riscv.x
    riscv.sw %14, %1 [offset = 4] : !riscv.x, !riscv.x -> ()
    %15 = riscv.addi %arg4 [imm = -6] : !riscv.x<2> -> !riscv.x
    %16 = riscv.slli_rv32 %14 [shamt = 16] : !riscv.x -> !riscv.x
    %17 = riscv.srai_rv32 %16 [shamt = 16] : !riscv.x -> !riscv.x
    %18 = riscv.slli_rv32 %2 [shamt = 1] : !riscv.x -> !riscv.x
    %19 = riscv.add %15, %18 : !riscv.x, !riscv.x -> !riscv.x
    riscv.sh %17, %19 [offset = 0] : !riscv.x, !riscv.x -> ()
    %20 = riscv.auipc @tbl : -> !riscv.x
    %21 = riscv.addi %20, pcrel_lo(%20) : !riscv.x, !riscv.x -> !riscv.x
    %22 = riscv.slli_rv32 %3 [shamt = 2] : !riscv.x -> !riscv.x
    %23 = riscv.add %21, %22 : !riscv.x, !riscv.x -> !riscv.x
    %24 = riscv.lw %23 [offset = 0] : !riscv.x -> !riscv.x
    %25 = riscv.slli_rv32 %2 [shamt = 2] : !riscv.x -> !riscv.x
    %26 = riscv.add %1, %25 : !riscv.x, !riscv.x -> !riscv.x
    riscv.sw %24, %26 [offset = 0] : !riscv.x, !riscv.x -> ()
    %27 = riscv.addi %1 [imm = -16] : !riscv.x -> !riscv.x
    riscv.sw %27, %1 [offset = 12] : !riscv.x, !riscv.x -> ()
    %28 = riscv.fsgnj_s %10, %10 : !riscv.f, !riscv.f -> !riscv.f<10>
    riscv.jr %arg5 implicit(%28) [offset = 0] : !riscv.x<1>, !riscv.f<10> -> ()
  }
}
"#;
