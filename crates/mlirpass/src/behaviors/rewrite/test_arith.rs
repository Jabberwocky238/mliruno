//! arith 方言的改写规则：各规则跑 canonicalize，期望输出逐字取自 mlir-opt --canonicalize（LLVM 23.1.5）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{arith, func};
use mlirformat::{Dialect, Dialects};

use crate::{Behaviors, Canonicalize, PassCx, PassManager};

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
    a.register_op::<arith::AddUIExtended>();
    a.register_op::<arith::SubUIExtended>();
    a.register_op::<arith::MulSIExtended>();
    a.register_op::<arith::MulUIExtended>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::ExtUI>();
    a.register_op::<arith::TruncI>();
    a.register_op::<arith::SIToFP>();
    a.register_op::<arith::UIToFP>();
    a.register_op::<arith::CmpF>();
    a.register_op::<arith::IndexCast>();
    a.register_op::<arith::IndexCastUI>();
    a.register_op::<arith::Bitcast>();
    a.register_op::<arith::TruncF>();
    a.register_op::<arith::ShRSI>();
    a.register_op::<arith::ShRUI>();
    a.register_op::<arith::SubF>();
    a.register_op::<arith::MulF>();
    a.register_op::<arith::DivF>();
    a.register_op::<arith::NegF>();
    a.register_op::<arith::Select>();
    a.register_op::<arith::MaxSI>();
    a.register_op::<arith::MinSI>();
    a.register_op::<arith::MaxUI>();
    a.register_op::<arith::MinUI>();
    let mut d = Dialects::new();
    d.add(f);
    d.add(a);
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let b = Behaviors::upstream(&ds);
    PassManager::on("func.func").add(Canonicalize::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa).unwrap();
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), want);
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

#[test]
fn extended() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32) {
  %c1_i32 = arith.constant 1 : i32
  %sum, %overflow = arith.addui_extended %arg0, %arg1 : i32, i1
  %diff, %borrow = arith.subui_extended %arg0, %arg1 : i32, i1
  %low, %high = arith.mulsi_extended %arg0, %arg1 : i32
  %low_0, %high_1 = arith.mulsi_extended %arg0, %c1_i32 : i32
  %low_2, %high_3 = arith.mului_extended %arg0, %arg1 : i32
  return %sum, %diff, %low, %low_0, %high_1, %low_2 : i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %0 = arith.addi %arg0, %arg1 : i32
  %1 = arith.subi %arg0, %arg1 : i32
  %2 = arith.muli %arg0, %arg1 : i32
  %3 = arith.cmpi slt, %arg0, %c0_i32 : i32
  %4 = arith.extsi %3 : i1 to i32
  %5 = arith.muli %arg0, %arg1 : i32
  return %0, %1, %2, %arg0, %4, %5 : i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn bitwise_ext() {
    check(
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: i16) -> (i32, i32, i32, i32, i32, i32, i32) {
  %0 = arith.extui %arg0 nneg : i8 to i32
  %1 = arith.extui %arg1 : i8 to i32
  %2 = arith.andi %0, %1 : i32
  %3 = arith.ori %0, %1 : i32
  %4 = arith.xori %0, %1 : i32
  %5 = arith.extsi %arg0 : i8 to i32
  %6 = arith.extsi %arg1 : i8 to i32
  %7 = arith.andi %5, %6 : i32
  %8 = arith.ori %5, %6 : i32
  %9 = arith.xori %5, %6 : i32
  %10 = arith.extsi %arg2 : i16 to i32
  %11 = arith.andi %5, %10 : i32
  return %2, %3, %4, %7, %8, %9, %11 : i32, i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: i16) -> (i32, i32, i32, i32, i32, i32, i32) {
  %0 = arith.andi %arg0, %arg1 : i8
  %1 = arith.extui %0 nneg : i8 to i32
  %2 = arith.ori %arg0, %arg1 : i8
  %3 = arith.extui %2 : i8 to i32
  %4 = arith.xori %arg0, %arg1 : i8
  %5 = arith.extui %4 : i8 to i32
  %6 = arith.extsi %arg0 : i8 to i32
  %7 = arith.andi %arg0, %arg1 : i8
  %8 = arith.extsi %7 : i8 to i32
  %9 = arith.ori %arg0, %arg1 : i8
  %10 = arith.extsi %9 : i8 to i32
  %11 = arith.xori %arg0, %arg1 : i8
  %12 = arith.extsi %11 : i8 to i32
  %13 = arith.extsi %arg2 : i16 to i32
  %14 = arith.andi %6, %13 : i32
  return %1, %3, %5, %8, %10, %12, %14 : i32, i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn cast_chains() {
    check(
        "func.func @f(%arg0: i8, %arg1: i32, %arg2: i64) -> (i64, i16, i16, f32, f32, f32, index, index, i32, f32, i16) {
  %0 = arith.extui %arg0 : i8 to i16
  %1 = arith.extsi %0 : i16 to i64
  %2 = arith.extsi %arg0 : i8 to i32
  %3 = arith.trunci %2 : i32 to i16
  %4 = arith.extui %arg0 nneg : i8 to i32
  %5 = arith.trunci %4 : i32 to i16
  %6 = arith.sitofp %2 : i32 to f32
  %7 = arith.extui %arg0 : i8 to i32
  %8 = arith.sitofp %7 : i32 to f32
  %9 = arith.uitofp %4 : i32 to f32
  %10 = arith.index_cast %2 : i32 to index
  %11 = arith.index_castui %4 : i32 to index
  %12 = arith.bitcast %arg1 : i32 to f32
  %13 = arith.bitcast %12 : f32 to i32
  %14 = arith.sitofp %arg1 : i32 to f64
  %15 = arith.truncf %14 : f64 to f32
  %c32_i64 = arith.constant 32 : i64
  %16 = arith.shrsi %arg2, %c32_i64 : i64
  %17 = arith.trunci %16 : i64 to i32
  %c48_i64 = arith.constant 48 : i64
  %18 = arith.shrsi %arg2, %c48_i64 : i64
  %19 = arith.trunci %18 : i64 to i16
  return %1, %3, %5, %6, %8, %9, %10, %11, %13, %15, %19 : i64, i16, i16, f32, f32, f32, index, index, i32, f32, i16
}
",
        "func.func @f(%arg0: i8, %arg1: i32, %arg2: i64) -> (i64, i16, i16, f32, f32, f32, index, index, i32, f32, i16) {
  %c48_i64 = arith.constant 48 : i64
  %0 = arith.extui %arg0 : i8 to i64
  %1 = arith.extsi %arg0 : i8 to i16
  %2 = arith.extui %arg0 nneg : i8 to i16
  %3 = arith.sitofp %arg0 : i8 to f32
  %4 = arith.uitofp %arg0 : i8 to f32
  %5 = arith.uitofp %arg0 nneg : i8 to f32
  %6 = arith.index_cast %arg0 : i8 to index
  %7 = arith.index_castui %arg0 nneg : i8 to index
  %8 = arith.sitofp %arg1 : i32 to f32
  %9 = arith.shrui %arg2, %c48_i64 : i64
  %10 = arith.trunci %9 : i64 to i16
  return %0, %1, %2, %3, %4, %5, %6, %7, %arg1, %8, %10 : i64, i16, i16, f32, f32, f32, index, index, i32, f32, i16
}
",
    );
}

#[test]
fn cmp_float() {
    check(
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: f32, %arg3: f32) -> (i1, i1, i1, f32, f32, f32) {
  %0 = arith.extsi %arg0 : i8 to i32
  %1 = arith.extsi %arg1 : i8 to i32
  %2 = arith.cmpi eq, %0, %1 : i32
  %3 = arith.cmpi slt, %0, %1 : i32
  %4 = arith.extui %arg0 : i8 to i32
  %5 = arith.extui %arg1 : i8 to i32
  %6 = arith.cmpi ne, %4, %5 : i32
  %cst = arith.constant -0.000000e+00 : f32
  %7 = arith.subf %cst, %arg2 fastmath<nnan> : f32
  %8 = arith.negf %arg2 : f32
  %9 = arith.negf %arg3 : f32
  %10 = arith.mulf %8, %9 : f32
  %11 = arith.divf %8, %9 : f32
  return %2, %3, %6, %7, %10, %11 : i1, i1, i1, f32, f32, f32
}
",
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: f32, %arg3: f32) -> (i1, i1, i1, f32, f32, f32) {
  %0 = arith.extsi %arg0 : i8 to i32
  %1 = arith.extsi %arg1 : i8 to i32
  %2 = arith.cmpi eq, %arg0, %arg1 : i8
  %3 = arith.cmpi slt, %0, %1 : i32
  %4 = arith.cmpi ne, %arg0, %arg1 : i8
  %5 = arith.negf %arg2 fastmath<nnan> : f32
  %6 = arith.mulf %arg2, %arg3 : f32
  %7 = arith.divf %arg2, %arg3 : f32
  return %2, %3, %4, %5, %6, %7 : i1, i1, i1, f32, f32, f32
}
",
    );
}

#[test]
fn selects() {
    check(
        "func.func @f(%arg0: i1, %arg1: i1, %arg2: i32, %arg3: i32, %arg4: i32) -> (i32, i32, i32, i1, i32, i32, i32, i32, i32, i32) {
  %true = arith.constant true
  %false = arith.constant false
  %c1_i32 = arith.constant 1 : i32
  %c0_i32 = arith.constant 0 : i32
  %0 = arith.select %arg0, %arg3, %arg4 : i32
  %1 = arith.select %arg0, %arg2, %0 : i32
  %2 = arith.select %arg0, %arg2, %arg3 : i32
  %3 = arith.select %arg0, %2, %arg4 : i32
  %4 = arith.xori %arg0, %true : i1
  %5 = arith.select %4, %arg2, %arg3 : i32
  %6 = arith.select %arg1, %false, %true : i1
  %7 = arith.cmpi slt, %arg2, %arg3 : i32
  %8 = arith.select %7, %arg2, %arg3 : i32
  %9 = arith.select %7, %arg3, %arg2 : i32
  %10 = arith.cmpi uge, %arg2, %arg3 : i32
  %11 = arith.select %10, %arg2, %arg3 : i32
  %12 = arith.select %10, %arg3, %arg2 : i32
  %13 = arith.select %arg1, %c1_i32, %c0_i32 : i32
  %14 = arith.select %arg1, %c0_i32, %c1_i32 : i32
  return %1, %3, %5, %6, %8, %9, %11, %12, %13, %14 : i32, i32, i32, i1, i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i1, %arg1: i1, %arg2: i32, %arg3: i32, %arg4: i32) -> (i32, i32, i32, i1, i32, i32, i32, i32, i32, i32) {
  %true = arith.constant true
  %0 = arith.select %arg0, %arg2, %arg4 : i32
  %1 = arith.select %arg0, %arg2, %arg4 : i32
  %2 = arith.select %arg0, %arg3, %arg2 : i32
  %3 = arith.xori %arg1, %true : i1
  %4 = arith.minsi %arg2, %arg3 : i32
  %5 = arith.maxsi %arg2, %arg3 : i32
  %6 = arith.maxui %arg2, %arg3 : i32
  %7 = arith.minui %arg2, %arg3 : i32
  %8 = arith.extui %arg1 : i1 to i32
  %9 = arith.xori %arg1, %true : i1
  %10 = arith.extui %9 : i1 to i32
  return %0, %1, %2, %3, %4, %5, %6, %7, %8, %10 : i32, i32, i32, i1, i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn cmpf_int_to_fp() {
    check(
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: i32, %arg3: i64) -> (i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1) {
  %0 = arith.sitofp %arg0 : i8 to f32
  %1 = arith.uitofp %arg1 : i8 to f32
  %cst = arith.constant 3.000000e+00 : f32
  %cst_0 = arith.constant 2.500000e+00 : f32
  %cst_1 = arith.constant -2.500000e+00 : f32
  %cst_2 = arith.constant 1.000000e+03 : f32
  %cst_3 = arith.constant -1.000000e+03 : f32
  %cst_4 = arith.constant -0.000000e+00 : f32
  %2 = arith.cmpf oeq, %0, %cst : f32
  %3 = arith.cmpf ult, %1, %cst_0 : f32
  %4 = arith.cmpf olt, %0, %cst_1 : f32
  %5 = arith.cmpf ogt, %0, %cst_2 : f32
  %6 = arith.cmpf une, %1, %cst_3 : f32
  %7 = arith.cmpf ord, %0, %cst : f32
  %8 = arith.cmpf uno, %1, %cst : f32
  %9 = arith.cmpf oge, %1, %cst_1 : f32
  %10 = arith.cmpf ole, %0, %cst_4 : f32
  %11 = arith.sitofp %arg2 : i32 to f32
  %12 = arith.cmpf olt, %11, %cst_2 : f32
  %cst_5 = arith.constant 1.000000e+08 : f32
  %13 = arith.cmpf olt, %11, %cst_5 : f32
  %14 = arith.uitofp %arg3 : i64 to f64
  %cst_6 = arith.constant 4.500000e+00 : f64
  %15 = arith.cmpf uge, %14, %cst_6 : f64
  %16 = arith.cmpf oge, %0, %cst_0 : f32
  return %2, %3, %4, %5, %6, %7, %8, %9, %10, %12, %13, %15, %16 : i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1
}
",
        "func.func @f(%arg0: i8, %arg1: i8, %arg2: i32, %arg3: i64) -> (i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1) {
  %c4_i64 = arith.constant 4 : i64
  %c1000_i32 = arith.constant 1000 : i32
  %c0_i8 = arith.constant 0 : i8
  %true = arith.constant true
  %false = arith.constant false
  %c-2_i8 = arith.constant -2 : i8
  %c2_i8 = arith.constant 2 : i8
  %cst = arith.constant 1.000000e+08 : f32
  %c3_i8 = arith.constant 3 : i8
  %0 = arith.cmpi eq, %arg0, %c3_i8 : i8
  %1 = arith.cmpi ule, %arg1, %c2_i8 : i8
  %2 = arith.cmpi slt, %arg0, %c-2_i8 : i8
  %3 = arith.cmpi sle, %arg0, %c0_i8 : i8
  %4 = arith.sitofp %arg2 : i32 to f32
  %5 = arith.cmpi slt, %arg2, %c1000_i32 : i32
  %6 = arith.cmpf olt, %4, %cst : f32
  %7 = arith.cmpi ugt, %arg3, %c4_i64 : i64
  %8 = arith.cmpi sgt, %arg0, %c2_i8 : i8
  return %0, %1, %2, %false, %true, %true, %false, %true, %3, %5, %6, %7, %8 : i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1, i1
}
",
    );
}
