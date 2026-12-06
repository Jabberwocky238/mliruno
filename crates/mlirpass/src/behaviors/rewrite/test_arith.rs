//! arith 方言的改写规则：各规则跑 canonicalize，期望输出逐字取自 mlir-opt --canonicalize（LLVM 23.1.5）。

use mlircontext::Context;
use mlirformat::dialects::{arith, func};
use mlirformat::{Dialect, Dialects, parse, print};
use moremath::ThreadSingle;

use crate::{Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::SubI>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::AndI>();
    a.register_op::<arith::OrI>();
    a.register_op::<arith::XOrI>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Constant>();
    let mut d = Dialects::new();
    d.add(f);
    d.add(a);
    let mut ctx = Context::new();
    d.declare_traits(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut ssa = parse(&ds, &ctx, src).unwrap();
    PassManager::on("func.func").add(Canonicalize::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
    assert_eq!(print(&ds, &ctx, &ssa, false), want);
}

#[test]
fn addi_chains() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32) {
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %c5_i32 = arith.constant 5 : i32
  %c-1_i32 = arith.constant -1 : i32
  %0 = arith.addi %arg0, %c1_i32 overflow<nsw, nuw> : i32
  %1 = arith.addi %0, %c2_i32 overflow<nsw> : i32
  %2 = arith.subi %arg0, %c5_i32 : i32
  %3 = arith.addi %2, %c2_i32 : i32
  %4 = arith.subi %c5_i32, %arg0 : i32
  %5 = arith.addi %4, %c1_i32 : i32
  %6 = arith.muli %arg1, %c-1_i32 : i32
  %7 = arith.addi %arg0, %6 : i32
  %8 = arith.muli %arg0, %c-1_i32 : i32
  %9 = arith.addi %8, %arg1 : i32
  return %1, %3, %5, %7, %9 : i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32) {
  %c6_i32 = arith.constant 6 : i32
  %c-3_i32 = arith.constant -3 : i32
  %c3_i32 = arith.constant 3 : i32
  %0 = arith.addi %arg0, %c3_i32 overflow<nsw> : i32
  %1 = arith.addi %arg0, %c-3_i32 : i32
  %2 = arith.subi %c6_i32, %arg0 : i32
  %3 = arith.subi %arg0, %arg1 : i32
  %4 = arith.subi %arg1, %arg0 : i32
  return %0, %1, %2, %3, %4 : i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn subi_chains() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32, i32) {
  %c3_i32 = arith.constant 3 : i32
  %c10_i32 = arith.constant 10 : i32
  %0 = arith.addi %arg0, %c3_i32 : i32
  %1 = arith.subi %0, %c10_i32 : i32
  %2 = arith.subi %c10_i32, %0 : i32
  %3 = arith.subi %arg0, %c3_i32 : i32
  %4 = arith.subi %3, %c10_i32 : i32
  %5 = arith.subi %c3_i32, %arg0 : i32
  %6 = arith.subi %5, %c10_i32 : i32
  %7 = arith.subi %c10_i32, %3 : i32
  %8 = arith.subi %c10_i32, %5 : i32
  %9 = arith.subi %arg0, %arg1 : i32
  %10 = arith.subi %9, %arg0 : i32
  return %1, %2, %4, %6, %7, %8, %10 : i32, i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %c13_i32 = arith.constant 13 : i32
  %c7_i32 = arith.constant 7 : i32
  %c-7_i32 = arith.constant -7 : i32
  %0 = arith.addi %arg0, %c-7_i32 : i32
  %1 = arith.subi %c7_i32, %arg0 : i32
  %2 = arith.subi %arg0, %c13_i32 : i32
  %3 = arith.subi %c-7_i32, %arg0 : i32
  %4 = arith.subi %c13_i32, %arg0 : i32
  %5 = arith.addi %arg0, %c7_i32 : i32
  %6 = arith.subi %c0_i32, %arg1 : i32
  return %0, %1, %2, %3, %4, %5, %6 : i32, i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn mul_bitwise() {
    check(
        "func.func @f(%arg0: i16) -> (i16, i16, i16, i16) {
  %c3_i16 = arith.constant 3 : i16
  %c5_i16 = arith.constant 5 : i16
  %c12_i16 = arith.constant 12 : i16
  %c10_i16 = arith.constant 10 : i16
  %0 = arith.muli %arg0, %c3_i16 overflow<nuw> : i16
  %1 = arith.muli %0, %c5_i16 overflow<nuw> : i16
  %2 = arith.andi %arg0, %c12_i16 : i16
  %3 = arith.andi %2, %c10_i16 : i16
  %4 = arith.ori %arg0, %c12_i16 : i16
  %5 = arith.ori %4, %c10_i16 : i16
  %6 = arith.xori %arg0, %c12_i16 : i16
  %7 = arith.xori %6, %c10_i16 : i16
  return %1, %3, %5, %7 : i16, i16, i16, i16
}
",
        "func.func @f(%arg0: i16) -> (i16, i16, i16, i16) {
  %c6_i16 = arith.constant 6 : i16
  %c14_i16 = arith.constant 14 : i16
  %c8_i16 = arith.constant 8 : i16
  %c15_i16 = arith.constant 15 : i16
  %0 = arith.muli %arg0, %c15_i16 overflow<nuw> : i16
  %1 = arith.andi %arg0, %c8_i16 : i16
  %2 = arith.ori %arg0, %c14_i16 : i16
  %3 = arith.xori %arg0, %c6_i16 : i16
  return %0, %1, %2, %3 : i16, i16, i16, i16
}
",
    );
}

#[test]
fn not_cmpi() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32) -> (i1, i1, i1) {
  %true = arith.constant true
  %0 = arith.cmpi slt, %arg0, %arg1 : i32
  %1 = arith.xori %0, %true : i1
  %2 = arith.cmpi eq, %arg0, %arg1 : i32
  %3 = arith.xori %2, %true : i1
  %4 = arith.cmpi ule, %arg0, %arg1 : i32
  %5 = arith.xori %4, %true : i1
  return %1, %3, %5 : i1, i1, i1
}
",
        "func.func @f(%arg0: i32, %arg1: i32) -> (i1, i1, i1) {
  %0 = arith.cmpi sge, %arg0, %arg1 : i32
  %1 = arith.cmpi ne, %arg0, %arg1 : i32
  %2 = arith.cmpi ugt, %arg0, %arg1 : i32
  return %0, %1, %2 : i1, i1, i1
}
",
    );
}

#[test]
fn deep_chain() {
    check(
        "func.func @f(%arg0: i64) -> i64 {
  %c1_i64 = arith.constant 1 : i64
  %0 = arith.addi %arg0, %c1_i64 : i64
  %1 = arith.addi %0, %c1_i64 : i64
  %2 = arith.addi %1, %c1_i64 : i64
  %3 = arith.subi %2, %c1_i64 : i64
  %4 = arith.addi %c1_i64, %3 : i64
  %5 = arith.muli %4, %c1_i64 : i64
  return %5 : i64
}
",
        "func.func @f(%arg0: i64) -> i64 {
  %c3_i64 = arith.constant 3 : i64
  %0 = arith.addi %arg0, %c3_i64 : i64
  return %0 : i64
}
",
    );
}

#[test]
fn vector_sub() {
    check(
        "func.func @f(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi32> {
  %0 = arith.subi %arg0, %arg1 : vector<4xi32>
  %1 = arith.subi %0, %arg0 : vector<4xi32>
  return %1 : vector<4xi32>
}
",
        "func.func @f(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi32> {
  %cst = arith.constant dense<0> : vector<4xi32>
  %0 = arith.subi %cst, %arg1 : vector<4xi32>
  return %0 : vector<4xi32>
}
",
    );
}
