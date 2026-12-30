//! 区域化简：各用例跑 canonicalize（不带改写规则），期望输出逐字取自
//! `mlir-opt --canonicalize="enable-patterns=none region-simplify=<级别>"`（LLVM 23.1.5）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{arith, cf, func};
use mlirformat::{Dialect, Dialects};

use crate::{Canonicalize, PassCx, PassManager, RegionSimplify, RuleTable};

fn setup() -> (Context, Dialects) {
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::CmpI>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut d = Dialects::new();
    d.add(f);
    d.add(a);
    d.add(c);
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn check(level: RegionSimplify, src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let c = Canonicalize::with_rules(RuleTable::new()).region_simplify(level);
    PassManager::on("func.func").add(c).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &crate::Behaviors::upstream(&ds))), &mut ssa).unwrap();
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), want);
}

#[test]
fn unreachable_normal() {
    check(
        RegionSimplify::Normal,
        "func.func @f(%arg0: i32, %arg1: i1) -> i32 {
  cf.br ^bb1(%arg0 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb3
  return %0 : i32
^bb2(%1: i32):  // pred: ^bb3
  %2 = arith.addi %3, %1 : i32
  cf.br ^bb3(%2 : i32)
^bb3(%3: i32):  // pred: ^bb2
  %4 = arith.muli %3, %3 : i32
  cf.cond_br %arg1, ^bb2(%4 : i32), ^bb1(%4 : i32)
}
",
        "func.func @f(%arg0: i32, %arg1: i1) -> i32 {
  cf.br ^bb1(%arg0 : i32)
^bb1(%0: i32):  // pred: ^bb0
  return %0 : i32
}
",
    );
}

#[test]
fn unreachable_aggressive() {
    check(
        RegionSimplify::Aggressive,
        "func.func @f(%arg0: i32, %arg1: i1) -> i32 {
  cf.br ^bb1(%arg0 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb3
  return %0 : i32
^bb2(%1: i32):  // pred: ^bb3
  %2 = arith.addi %3, %1 : i32
  cf.br ^bb3(%2 : i32)
^bb3(%3: i32):  // pred: ^bb2
  %4 = arith.muli %3, %3 : i32
  cf.cond_br %arg1, ^bb2(%4 : i32), ^bb1(%4 : i32)
}
",
        "func.func @f(%arg0: i32, %arg1: i1) -> i32 {
  cf.br ^bb1
^bb1:  // pred: ^bb0
  return %arg0 : i32
}
",
    );
}

#[test]
fn dce_normal() {
    check(
        RegionSimplify::Normal,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%arg0, %arg0 : i32, i32)
^bb1(%0: i32, %1: i32):  // 2 preds: ^bb0, ^bb1
  %2 = arith.addi %1, %0 : i32
  %3 = arith.addi %0, %c1_i32 : i32
  %4 = arith.cmpi slt, %3, %arg1 : i32
  cf.cond_br %4, ^bb1(%3, %2 : i32, i32), ^bb2(%3, %2 : i32, i32)
^bb2(%5: i32, %6: i32):  // pred: ^bb1
  return %5 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%arg0 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb1
  %1 = arith.addi %0, %c1_i32 : i32
  %2 = arith.cmpi slt, %1, %arg1 : i32
  cf.cond_br %2, ^bb1(%1 : i32), ^bb2(%1 : i32)
^bb2(%3: i32):  // pred: ^bb1
  return %3 : i32
}
",
    );
}

#[test]
fn dce_aggressive() {
    check(
        RegionSimplify::Aggressive,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%arg0, %arg0 : i32, i32)
^bb1(%0: i32, %1: i32):  // 2 preds: ^bb0, ^bb1
  %2 = arith.addi %1, %0 : i32
  %3 = arith.addi %0, %c1_i32 : i32
  %4 = arith.cmpi slt, %3, %arg1 : i32
  cf.cond_br %4, ^bb1(%3, %2 : i32, i32), ^bb2(%3, %2 : i32, i32)
^bb2(%5: i32, %6: i32):  // pred: ^bb1
  return %5 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%arg0 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb1
  %1 = arith.addi %0, %c1_i32 : i32
  %2 = arith.cmpi slt, %1, %arg1 : i32
  cf.cond_br %2, ^bb1(%1 : i32), ^bb2
^bb2:  // pred: ^bb1
  return %1 : i32
}
",
    );
}

#[test]
fn merge_normal() {
    check(
        RegionSimplify::Normal,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1, %arg3: i1) -> i32 {
  cf.cond_br %arg2, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %0 = arith.addi %arg0, %arg1 : i32
  cf.br ^bb3(%0 : i32)
^bb2:  // pred: ^bb0
  %1 = arith.addi %arg1, %arg1 : i32
  cf.br ^bb3(%1 : i32)
^bb3(%2: i32):  // 2 preds: ^bb1, ^bb2
  cf.cond_br %arg3, ^bb4(%2, %arg0 : i32, i32), ^bb5(%2, %arg0 : i32, i32)
^bb4(%3: i32, %4: i32):  // pred: ^bb3
  %5 = arith.muli %3, %4 : i32
  return %5 : i32
^bb5(%6: i32, %7: i32):  // pred: ^bb3
  %8 = arith.muli %6, %7 : i32
  return %8 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1, %arg3: i1) -> i32 {
  cf.cond_br %arg2, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %0 = arith.addi %arg0, %arg1 : i32
  cf.br ^bb3(%0 : i32)
^bb2:  // pred: ^bb0
  %1 = arith.addi %arg1, %arg1 : i32
  cf.br ^bb3(%1 : i32)
^bb3(%2: i32):  // 2 preds: ^bb1, ^bb2
  cf.cond_br %arg3, ^bb4(%2, %arg0 : i32, i32), ^bb5(%2, %arg0 : i32, i32)
^bb4(%3: i32, %4: i32):  // pred: ^bb3
  %5 = arith.muli %3, %4 : i32
  return %5 : i32
^bb5(%6: i32, %7: i32):  // pred: ^bb3
  %8 = arith.muli %6, %7 : i32
  return %8 : i32
}
",
    );
}

#[test]
fn merge_aggressive() {
    check(
        RegionSimplify::Aggressive,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1, %arg3: i1) -> i32 {
  cf.cond_br %arg2, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %0 = arith.addi %arg0, %arg1 : i32
  cf.br ^bb3(%0 : i32)
^bb2:  // pred: ^bb0
  %1 = arith.addi %arg1, %arg1 : i32
  cf.br ^bb3(%1 : i32)
^bb3(%2: i32):  // 2 preds: ^bb1, ^bb2
  cf.cond_br %arg3, ^bb4(%2, %arg0 : i32, i32), ^bb5(%2, %arg0 : i32, i32)
^bb4(%3: i32, %4: i32):  // pred: ^bb3
  %5 = arith.muli %3, %4 : i32
  return %5 : i32
^bb5(%6: i32, %7: i32):  // pred: ^bb3
  %8 = arith.muli %6, %7 : i32
  return %8 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1, %arg3: i1) -> i32 {
  cf.cond_br %arg2, ^bb1(%arg0 : i32), ^bb1(%arg1 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb0
  %1 = arith.addi %0, %arg1 : i32
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.cond_br %arg3, ^bb3, ^bb3
^bb3:  // 2 preds: ^bb2, ^bb2
  %2 = arith.muli %1, %arg0 : i32
  return %2 : i32
}
",
    );
}

#[test]
fn switch_normal() {
    check(
        RegionSimplify::Normal,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
  cf.switch %arg2 : i32, [
    default: ^bb1(%arg0, %arg1 : i32, i32),
    0: ^bb2(%arg1, %arg0 : i32, i32),
    5: ^bb3(%arg0, %arg0 : i32, i32)
  ]
^bb1(%0: i32, %1: i32):  // pred: ^bb0
  return %0 : i32
^bb2(%2: i32, %3: i32):  // pred: ^bb0
  return %2 : i32
^bb3(%4: i32, %5: i32):  // pred: ^bb0
  %6 = arith.addi %4, %5 : i32
  return %6 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
  cf.switch %arg2 : i32, [
    default: ^bb1(%arg0 : i32),
    0: ^bb2(%arg1 : i32),
    5: ^bb3(%arg0, %arg0 : i32, i32)
  ]
^bb1(%0: i32):  // pred: ^bb0
  return %0 : i32
^bb2(%1: i32):  // pred: ^bb0
  return %1 : i32
^bb3(%2: i32, %3: i32):  // pred: ^bb0
  %4 = arith.addi %2, %3 : i32
  return %4 : i32
}
",
    );
}

#[test]
fn switch_aggressive() {
    check(
        RegionSimplify::Aggressive,
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
  cf.switch %arg2 : i32, [
    default: ^bb1(%arg0, %arg1 : i32, i32),
    0: ^bb2(%arg1, %arg0 : i32, i32),
    5: ^bb3(%arg0, %arg0 : i32, i32)
  ]
^bb1(%0: i32, %1: i32):  // pred: ^bb0
  return %0 : i32
^bb2(%2: i32, %3: i32):  // pred: ^bb0
  return %2 : i32
^bb3(%4: i32, %5: i32):  // pred: ^bb0
  %6 = arith.addi %4, %5 : i32
  return %6 : i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
  cf.switch %arg2 : i32, [
    default: ^bb1(%arg0 : i32),
    0: ^bb1(%arg1 : i32),
    5: ^bb2
  ]
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb0
  return %0 : i32
^bb2:  // pred: ^bb0
  %1 = arith.addi %arg0, %arg0 : i32
  return %1 : i32
}
",
    );
}
