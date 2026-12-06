//! arith 方言的折叠：各 op 跑 canonicalize，期望输出逐字取自 mlir-opt --canonicalize（LLVM 23.1.5）。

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
    a.register_op::<arith::DivSI>();
    a.register_op::<arith::DivUI>();
    a.register_op::<arith::CeilDivSI>();
    a.register_op::<arith::CeilDivUI>();
    a.register_op::<arith::FloorDivSI>();
    a.register_op::<arith::RemSI>();
    a.register_op::<arith::RemUI>();
    a.register_op::<arith::AndI>();
    a.register_op::<arith::OrI>();
    a.register_op::<arith::XOrI>();
    a.register_op::<arith::ShLI>();
    a.register_op::<arith::ShRSI>();
    a.register_op::<arith::ShRUI>();
    a.register_op::<arith::MaxSI>();
    a.register_op::<arith::MaxUI>();
    a.register_op::<arith::MinSI>();
    a.register_op::<arith::MinUI>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Select>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::ExtUI>();
    a.register_op::<arith::TruncI>();
    a.register_op::<arith::IndexCast>();
    a.register_op::<arith::IndexCastUI>();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::AddF>();
    a.register_op::<arith::SubF>();
    a.register_op::<arith::MulF>();
    a.register_op::<arith::DivF>();
    a.register_op::<arith::RemF>();
    a.register_op::<arith::NegF>();
    a.register_op::<arith::MaxNumF>();
    a.register_op::<arith::MinNumF>();
    a.register_op::<arith::MaximumF>();
    a.register_op::<arith::MinimumF>();
    a.register_op::<arith::CmpF>();
    a.register_op::<arith::SIToFP>();
    a.register_op::<arith::UIToFP>();
    a.register_op::<arith::FPToSI>();
    a.register_op::<arith::FPToUI>();
    a.register_op::<arith::ExtF>();
    a.register_op::<arith::TruncF>();
    a.register_op::<arith::Bitcast>();
    let mut d = Dialects::new();
    d.add(f);
    d.add(a);
    let mut ctx = Context::new();
    d.declare_traits(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut ssa = parse(&ds, &ctx, src, &moremath::ThreadSingle).unwrap();
    PassManager::on("func.func").add(Canonicalize::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
    assert_eq!(print(&ds, &ctx, &ssa, false, &moremath::ThreadSingle), want);
}

#[test]
fn add_sub_mul() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  %c7_i32 = arith.constant 7 : i32
  %c9_i32 = arith.constant 9 : i32
  %0 = arith.subi %arg0, %arg1 : i32
  %1 = arith.addi %0, %arg1 : i32
  %2 = arith.addi %arg0, %arg1 : i32
  %3 = arith.subi %2, %arg0 : i32
  %4 = arith.muli %c7_i32, %c9_i32 : i32
  %5 = arith.muli %arg0, %c0_i32 : i32
  %6 = arith.subi %c7_i32, %c9_i32 : i32
  %7 = arith.muli %c1_i32, %arg1 : i32
  return %1, %3, %4, %5, %6, %7 : i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32) -> (i32, i32, i32, i32, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %c63_i32 = arith.constant 63 : i32
  %c-2_i32 = arith.constant -2 : i32
  return %arg0, %arg1, %c63_i32, %c0_i32, %c-2_i32, %arg1 : i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn div_rem() {
    check(
        "func.func @f(%arg0: i32) -> (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) {
  %c1_i32 = arith.constant 1 : i32
  %c0_i32 = arith.constant 0 : i32
  %c-7_i32 = arith.constant -7 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.divsi %c-7_i32, %c2_i32 : i32
  %1 = arith.divui %c-7_i32, %c2_i32 : i32
  %2 = arith.ceildivsi %c-7_i32, %c2_i32 : i32
  %3 = arith.ceildivui %c-7_i32, %c2_i32 : i32
  %4 = arith.floordivsi %c-7_i32, %c2_i32 : i32
  %5 = arith.remsi %c-7_i32, %c2_i32 : i32
  %6 = arith.remui %c-7_i32, %c2_i32 : i32
  %7 = arith.divsi %arg0, %c1_i32 : i32
  %8 = arith.remui %arg0, %c1_i32 : i32
  %9 = arith.divui %arg0, %c0_i32 : i32
  return %0, %1, %2, %3, %4, %5, %6, %7, %8, %9 : i32, i32, i32, i32, i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32) -> (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %c-3_i32 = arith.constant -3 : i32
  %c2147483644_i32 = arith.constant 2147483644 : i32
  %c2147483645_i32 = arith.constant 2147483645 : i32
  %c-4_i32 = arith.constant -4 : i32
  %c-1_i32 = arith.constant -1 : i32
  %c1_i32 = arith.constant 1 : i32
  %0 = arith.divui %arg0, %c0_i32 : i32
  return %c-3_i32, %c2147483644_i32, %c-3_i32, %c2147483645_i32, %c-4_i32, %c-1_i32, %c1_i32, %arg0, %c0_i32, %0 : i32, i32, i32, i32, i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn div_overflow() {
    check(
        "func.func @f() -> (i8, i8) {
  %c-128_i8 = arith.constant -128 : i8
  %c-1_i8 = arith.constant -1 : i8
  %0 = arith.divsi %c-128_i8, %c-1_i8 : i8
  %1 = arith.floordivsi %c-128_i8, %c-1_i8 : i8
  return %0, %1 : i8, i8
}
",
        "func.func @f() -> (i8, i8) {
  %c-128_i8 = arith.constant -128 : i8
  %c-1_i8 = arith.constant -1 : i8
  %0 = arith.divsi %c-128_i8, %c-1_i8 : i8
  %1 = arith.floordivsi %c-128_i8, %c-1_i8 : i8
  return %0, %1 : i8, i8
}
",
    );
}

#[test]
fn bitwise() {
    check(
        "func.func @f(%arg0: i16, %arg1: i16) -> (i16, i16, i16, i16, i16, i16, i16, i16) {
  %c0_i16 = arith.constant 0 : i16
  %c-1_i16 = arith.constant -1 : i16
  %c12_i16 = arith.constant 12 : i16
  %c10_i16 = arith.constant 10 : i16
  %0 = arith.andi %arg0, %c0_i16 : i16
  %1 = arith.andi %arg0, %c-1_i16 : i16
  %2 = arith.ori %arg0, %c-1_i16 : i16
  %3 = arith.xori %arg0, %arg0 : i16
  %4 = arith.xori %arg0, %arg1 : i16
  %5 = arith.xori %4, %arg1 : i16
  %6 = arith.andi %c12_i16, %c10_i16 : i16
  %7 = arith.xori %c12_i16, %c10_i16 : i16
  return %0, %1, %2, %3, %5, %6, %7, %4 : i16, i16, i16, i16, i16, i16, i16, i16
}
",
        "func.func @f(%arg0: i16, %arg1: i16) -> (i16, i16, i16, i16, i16, i16, i16, i16) {
  %c6_i16 = arith.constant 6 : i16
  %c8_i16 = arith.constant 8 : i16
  %c0_i16 = arith.constant 0 : i16
  %c-1_i16 = arith.constant -1 : i16
  %0 = arith.xori %arg0, %arg1 : i16
  return %c0_i16, %arg0, %c-1_i16, %c0_i16, %arg0, %c8_i16, %c6_i16, %0 : i16, i16, i16, i16, i16, i16, i16, i16
}
",
    );
}

#[test]
fn shifts() {
    check(
        "func.func @f(%arg0: i8) -> (i8, i8, i8, i8, i8) {
  %c0_i8 = arith.constant 0 : i8
  %c3_i8 = arith.constant 3 : i8
  %c8_i8 = arith.constant 8 : i8
  %c-16_i8 = arith.constant -16 : i8
  %0 = arith.shli %arg0, %c0_i8 : i8
  %1 = arith.shli %c3_i8, %c3_i8 : i8
  %2 = arith.shrsi %c-16_i8, %c3_i8 : i8
  %3 = arith.shrui %c-16_i8, %c3_i8 : i8
  %4 = arith.shli %c3_i8, %c8_i8 : i8
  return %0, %1, %2, %3, %4 : i8, i8, i8, i8, i8
}
",
        "func.func @f(%arg0: i8) -> (i8, i8, i8, i8, i8) {
  %c3_i8 = arith.constant 3 : i8
  %c8_i8 = arith.constant 8 : i8
  %c24_i8 = arith.constant 24 : i8
  %c-2_i8 = arith.constant -2 : i8
  %c30_i8 = arith.constant 30 : i8
  %0 = arith.shli %c3_i8, %c8_i8 : i8
  return %arg0, %c24_i8, %c-2_i8, %c30_i8, %0 : i8, i8, i8, i8, i8
}
",
    );
}

#[test]
fn minmax() {
    check(
        "func.func @f(%arg0: i8) -> (i8, i8, i8, i8, i8, i8, i8, i8) {
  %c127_i8 = arith.constant 127 : i8
  %c-128_i8 = arith.constant -128 : i8
  %c0_i8 = arith.constant 0 : i8
  %c-1_i8 = arith.constant -1 : i8
  %0 = arith.maxsi %arg0, %c127_i8 : i8
  %1 = arith.maxsi %arg0, %c-128_i8 : i8
  %2 = arith.minsi %arg0, %c-128_i8 : i8
  %3 = arith.minui %arg0, %c0_i8 : i8
  %4 = arith.maxui %arg0, %c-1_i8 : i8
  %5 = arith.maxui %arg0, %c0_i8 : i8
  %6 = arith.maxsi %c-1_i8, %c0_i8 : i8
  %7 = arith.maxui %c-1_i8, %c0_i8 : i8
  return %0, %1, %2, %3, %4, %5, %6, %7 : i8, i8, i8, i8, i8, i8, i8, i8
}
",
        "func.func @f(%arg0: i8) -> (i8, i8, i8, i8, i8, i8, i8, i8) {
  %c127_i8 = arith.constant 127 : i8
  %c-128_i8 = arith.constant -128 : i8
  %c0_i8 = arith.constant 0 : i8
  %c-1_i8 = arith.constant -1 : i8
  return %c127_i8, %arg0, %c-128_i8, %c0_i8, %c-1_i8, %arg0, %c0_i8, %c-1_i8 : i8, i8, i8, i8, i8, i8, i8, i8
}
",
    );
}

#[test]
fn cmp_select() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> (i1, i1, i1, i1, i32, i32, i1) {
  %c-1_i32 = arith.constant -1 : i32
  %c1_i32 = arith.constant 1 : i32
  %true = arith.constant true
  %false = arith.constant false
  %0 = arith.cmpi slt, %c-1_i32, %c1_i32 : i32
  %1 = arith.cmpi ult, %c-1_i32, %c1_i32 : i32
  %2 = arith.cmpi sge, %arg0, %arg0 : i32
  %3 = arith.cmpi ne, %arg0, %arg0 : i32
  %4 = arith.select %arg2, %arg0, %arg0 : i32
  %5 = arith.select %true, %arg0, %arg1 : i32
  %6 = arith.select %arg2, %true, %false : i1
  return %0, %1, %2, %3, %4, %5, %6 : i1, i1, i1, i1, i32, i32, i1
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> (i1, i1, i1, i1, i32, i32, i1) {
  %true = arith.constant true
  %false = arith.constant false
  return %true, %false, %true, %false, %arg0, %arg0, %arg2 : i1, i1, i1, i1, i32, i32, i1
}
",
    );
}

#[test]
fn casts() {
    check(
        "func.func @f(%arg0: i8) -> (i32, i32, i8, index, index, i8) {
  %c-1_i8 = arith.constant -1 : i8
  %c300_i32 = arith.constant 300 : i32
  %0 = arith.extsi %c-1_i8 : i8 to i32
  %1 = arith.extui %c-1_i8 : i8 to i32
  %2 = arith.trunci %c300_i32 : i32 to i8
  %3 = arith.index_cast %c-1_i8 : i8 to index
  %4 = arith.index_castui %c-1_i8 : i8 to index
  %5 = arith.extsi %arg0 : i8 to i32
  %6 = arith.trunci %5 : i32 to i8
  return %0, %1, %2, %3, %4, %6 : i32, i32, i8, index, index, i8
}
",
        "func.func @f(%arg0: i8) -> (i32, i32, i8, index, index, i8) {
  %c-1_i32 = arith.constant -1 : i32
  %c255_i32 = arith.constant 255 : i32
  %c44_i8 = arith.constant 44 : i8
  %c-1 = arith.constant -1 : index
  %c255 = arith.constant 255 : index
  return %c-1_i32, %c255_i32, %c44_i8, %c-1, %c255, %arg0 : i32, i32, i8, index, index, i8
}
",
    );
}

#[test]
fn int_more() {
    check(
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> (i32, i32, i32, i32, i32, i32, i32) {
  %c-1_i32 = arith.constant -1 : i32
  %0 = arith.subi %arg0, %arg1 : i32
  %1 = arith.subi %arg0, %0 : i32
  %2 = arith.xori %arg0, %c-1_i32 : i32
  %3 = arith.andi %arg0, %2 : i32
  %4 = arith.ori %2, %arg0 : i32
  %5 = arith.andi %arg0, %arg1 : i32
  %6 = arith.andi %5, %arg1 : i32
  %7 = arith.muli %arg0, %arg1 overflow<nsw> : i32
  %8 = arith.divsi %7, %arg1 : i32
  %9 = arith.muli %arg0, %arg2 : i32
  %10 = arith.divui %9, %arg2 : i32
  return %1, %3, %4, %6, %8, %10, %5 : i32, i32, i32, i32, i32, i32, i32
}
",
        "func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) -> (i32, i32, i32, i32, i32, i32, i32) {
  %c-1_i32 = arith.constant -1 : i32
  %c0_i32 = arith.constant 0 : i32
  %0 = arith.andi %arg0, %arg1 : i32
  %1 = arith.muli %arg0, %arg2 : i32
  %2 = arith.divui %1, %arg2 : i32
  return %arg1, %c0_i32, %c-1_i32, %0, %arg0, %2, %0 : i32, i32, i32, i32, i32, i32, i32
}
",
    );
}

#[test]
fn in_place() {
    check(
        "func.func @f(%arg0: i8, %arg1: i32, %arg2: i64) -> (i64, i64, i8, i8, i1, i1) {
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.extsi %arg0 : i8 to i16
  %1 = arith.extsi %0 : i16 to i64
  %2 = arith.extui %arg0 : i8 to i16
  %3 = arith.extui %2 : i16 to i64
  %4 = arith.extsi %arg1 : i32 to i64
  %5 = arith.trunci %4 : i64 to i8
  %6 = arith.trunci %arg2 : i64 to i32
  %7 = arith.trunci %6 : i32 to i8
  %8 = arith.cmpi slt, %c5_i32, %arg1 : i32
  %9 = arith.cmpi uge, %c5_i32, %arg1 : i32
  return %1, %3, %5, %7, %8, %9 : i64, i64, i8, i8, i1, i1
}
",
        "func.func @f(%arg0: i8, %arg1: i32, %arg2: i64) -> (i64, i64, i8, i8, i1, i1) {
  %c5_i32 = arith.constant 5 : i32
  %0 = arith.extsi %arg0 : i8 to i64
  %1 = arith.extui %arg0 : i8 to i64
  %2 = arith.trunci %arg1 : i32 to i8
  %3 = arith.trunci %arg2 : i64 to i8
  %4 = arith.cmpi sgt, %arg1, %c5_i32 : i32
  %5 = arith.cmpi ule, %arg1, %c5_i32 : i32
  return %0, %1, %2, %3, %4, %5 : i64, i64, i8, i8, i1, i1
}
",
    );
}

#[test]
fn cmpi_i1() {
    check(
        "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> (i1, i1, i1, i32, i32) {
  %c0_i32 = arith.constant 0 : i32
  %false = arith.constant false
  %true = arith.constant true
  %0 = arith.extui %arg0 : i1 to i32
  %1 = arith.cmpi ne, %0, %c0_i32 : i32
  %2 = arith.cmpi ne, %arg0, %false : i1
  %3 = arith.cmpi eq, %arg0, %true : i1
  %4 = arith.cmpi eq, %arg1, %arg2 : i32
  %5 = arith.select %4, %arg1, %arg2 : i32
  %6 = arith.cmpi ne, %arg1, %arg2 : i32
  %7 = arith.select %6, %arg1, %arg2 : i32
  return %1, %2, %3, %5, %7 : i1, i1, i1, i32, i32
}
",
        "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> (i1, i1, i1, i32, i32) {
  return %arg0, %arg0, %arg0, %arg2, %arg1 : i1, i1, i1, i32, i32
}
",
    );
}

#[test]
fn vectors() {
    check(
        "func.func @f(%arg0: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>, vector<4xi32>, vector<4xi1>, vector<4xi32>, vector<4xi32>) {
  %cst = arith.constant dense<3> : vector<4xi32>
  %cst_0 = arith.constant dense<4> : vector<4xi32>
  %cst_1 = arith.constant dense<[1, 2, 3, 4]> : vector<4xi32>
  %cst_2 = arith.constant dense<0> : vector<4xi32>
  %0 = arith.addi %cst, %cst_0 : vector<4xi32>
  %1 = arith.muli %cst_1, %cst : vector<4xi32>
  %2 = arith.addi %arg0, %cst_2 : vector<4xi32>
  %3 = arith.cmpi slt, %cst_1, %cst : vector<4xi32>
  %4 = arith.select %3, %cst_1, %cst_0 : vector<4xi1>, vector<4xi32>
  %5 = arith.subi %arg0, %arg0 : vector<4xi32>
  return %0, %1, %2, %3, %4, %5 : vector<4xi32>, vector<4xi32>, vector<4xi32>, vector<4xi1>, vector<4xi32>, vector<4xi32>
}
",
        "func.func @f(%arg0: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>, vector<4xi32>, vector<4xi1>, vector<4xi32>, vector<4xi32>) {
  %cst = arith.constant dense<7> : vector<4xi32>
  %cst_0 = arith.constant dense<[3, 6, 9, 12]> : vector<4xi32>
  %cst_1 = arith.constant dense<[true, true, false, false]> : vector<4xi1>
  %cst_2 = arith.constant dense<[1, 2, 4, 4]> : vector<4xi32>
  %cst_3 = arith.constant dense<0> : vector<4xi32>
  return %cst, %cst_0, %arg0, %cst_1, %cst_2, %cst_3 : vector<4xi32>, vector<4xi32>, vector<4xi32>, vector<4xi1>, vector<4xi32>, vector<4xi32>
}
",
    );
}

#[test]
fn float_arith() {
    check(
        "func.func @f(%arg0: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32, f32, f32) {
  %cst = arith.constant 1.500000e+00 : f32
  %cst_0 = arith.constant 2.250000e+00 : f32
  %cst_1 = arith.constant 1.000000e+00 : f32
  %cst_2 = arith.constant -0.000000e+00 : f32
  %cst_3 = arith.constant 0.000000e+00 : f32
  %0 = arith.addf %cst, %cst_0 : f32
  %1 = arith.subf %cst, %cst_0 : f32
  %2 = arith.mulf %cst, %cst_0 : f32
  %3 = arith.divf %cst, %cst_0 : f32
  %4 = arith.remf %cst_0, %cst : f32
  %5 = arith.addf %arg0, %cst_2 : f32
  %6 = arith.subf %arg0, %cst_3 : f32
  %7 = arith.mulf %arg0, %cst_1 : f32
  %8 = arith.mulf %arg0, %cst_3 fastmath<nnan,nsz> : f32
  %9 = arith.negf %arg0 : f32
  %10 = arith.negf %9 : f32
  return %0, %1, %2, %3, %4, %5, %6, %7, %8, %10 : f32, f32, f32, f32, f32, f32, f32, f32, f32, f32
}
",
        "func.func @f(%arg0: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32, f32, f32) {
  %cst = arith.constant 0.000000e+00 : f32
  %cst_0 = arith.constant 3.750000e+00 : f32
  %cst_1 = arith.constant -7.500000e-01 : f32
  %cst_2 = arith.constant 3.375000e+00 : f32
  %cst_3 = arith.constant 0.666666686 : f32
  %cst_4 = arith.constant 7.500000e-01 : f32
  return %cst_0, %cst_1, %cst_2, %cst_3, %cst_4, %arg0, %arg0, %arg0, %cst, %arg0 : f32, f32, f32, f32, f32, f32, f32, f32, f32, f32
}
",
    );
}

#[test]
fn float_inexact() {
    check(
        "func.func @f() -> (f32, f64, f16) {
  %cst = arith.constant 1.000000e-01 : f32
  %cst_0 = arith.constant 2.000000e-01 : f32
  %cst_1 = arith.constant 1.000000e+00 : f64
  %cst_2 = arith.constant 3.000000e+00 : f64
  %cst_3 = arith.constant 1.000000e+04 : f16
  %cst_4 = arith.constant 7.000000e+03 : f16
  %0 = arith.addf %cst, %cst_0 : f32
  %1 = arith.divf %cst_1, %cst_2 : f64
  %2 = arith.addf %cst_3, %cst_4 : f16
  return %0, %1, %2 : f32, f64, f16
}
",
        "func.func @f() -> (f32, f64, f16) {
  %cst = arith.constant 3.000000e-01 : f32
  %cst_0 = arith.constant 0.33333333333333331 : f64
  %cst_1 = arith.constant 1.699200e+04 : f16
  return %cst, %cst_0, %cst_1 : f32, f64, f16
}
",
    );
}

#[test]
fn float_minmax() {
    check(
        "func.func @f(%arg0: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
  %cst = arith.constant 1.000000e+00 : f32
  %cst_0 = arith.constant 2.000000e+00 : f32
  %cst_1 = arith.constant 0x7FC00000 : f32
  %cst_2 = arith.constant 0xFF800000 : f32
  %cst_3 = arith.constant 0.000000e+00 : f32
  %cst_4 = arith.constant -0.000000e+00 : f32
  %0 = arith.maxnumf %cst, %cst_0 : f32
  %1 = arith.minnumf %cst, %cst_1 : f32
  %2 = arith.maximumf %cst, %cst_1 : f32
  %3 = arith.maximumf %arg0, %cst_2 : f32
  %4 = arith.minimumf %cst_3, %cst_4 : f32
  %5 = arith.maxnumf %cst_4, %cst_3 : f32
  %6 = arith.maxnumf %arg0, %cst_1 : f32
  %7 = arith.minnumf %arg0, %arg0 : f32
  return %0, %1, %2, %3, %4, %5, %6, %7 : f32, f32, f32, f32, f32, f32, f32, f32
}
",
        "func.func @f(%arg0: f32) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
  %cst = arith.constant 1.000000e+00 : f32
  %cst_0 = arith.constant 2.000000e+00 : f32
  %cst_1 = arith.constant 0x7FC00000 : f32
  %cst_2 = arith.constant -0.000000e+00 : f32
  %cst_3 = arith.constant 0.000000e+00 : f32
  return %cst_0, %cst, %cst_1, %arg0, %cst_2, %cst_3, %arg0, %arg0 : f32, f32, f32, f32, f32, f32, f32, f32
}
",
    );
}

#[test]
fn cmpf() {
    check(
        "func.func @f(%arg0: f32) -> (i1, i1, i1, i1, i1, i1) {
  %cst = arith.constant 1.000000e+00 : f32
  %cst_0 = arith.constant 2.000000e+00 : f32
  %cst_1 = arith.constant 0x7FC00000 : f32
  %0 = arith.cmpf olt, %cst, %cst_0 : f32
  %1 = arith.cmpf oeq, %cst, %cst_0 : f32
  %2 = arith.cmpf uno, %cst, %cst_1 : f32
  %3 = arith.cmpf ord, %arg0, %cst_1 : f32
  %4 = arith.cmpf ult, %cst_1, %arg0 : f32
  %5 = arith.cmpf oge, %arg0, %cst : f32
  return %0, %1, %2, %3, %4, %5 : i1, i1, i1, i1, i1, i1
}
",
        "func.func @f(%arg0: f32) -> (i1, i1, i1, i1, i1, i1) {
  %cst = arith.constant 1.000000e+00 : f32
  %true = arith.constant true
  %false = arith.constant false
  %0 = arith.cmpf oge, %arg0, %cst : f32
  return %true, %false, %true, %false, %true, %0 : i1, i1, i1, i1, i1, i1
}
",
    );
}

#[test]
fn float_casts() {
    check(
        "func.func @f(%arg0: f16, %arg1: f64) -> (f32, f32, i32, i8, i32, f64, f32, f16, f16, f32, f32) {
  %c-7_i32 = arith.constant -7 : i32
  %c16777217_i32 = arith.constant 16777217 : i32
  %cst = arith.constant -2.750000e+00 : f32
  %cst_0 = arith.constant 3.000000e+02 : f32
  %cst_1 = arith.constant -1.500000e+00 : f32
  %cst_2 = arith.constant 5.000000e-01 : f64
  %cst_3 = arith.constant 1.000000e-01 : f64
  %0 = arith.sitofp %c-7_i32 : i32 to f32
  %1 = arith.uitofp %c16777217_i32 : i32 to f32
  %2 = arith.fptosi %cst : f32 to i32
  %3 = arith.fptosi %cst_0 : f32 to i8
  %4 = arith.fptoui %cst_1 : f32 to i32
  %5 = arith.extf %cst : f32 to f64
  %6 = arith.truncf %cst_2 : f64 to f32
  %7 = arith.truncf %cst_3 : f64 to f16
  %8 = arith.extf %arg0 : f16 to f32
  %9 = arith.truncf %8 : f32 to f16
  %10 = arith.extf %arg0 : f16 to f64
  %11 = arith.truncf %10 : f64 to f32
  %12 = arith.uitofp %c-7_i32 : i32 to f32
  return %0, %1, %2, %3, %4, %5, %6, %7, %9, %11, %12 : f32, f32, i32, i8, i32, f64, f32, f16, f16, f32, f32
}
",
        "func.func @f(%arg0: f16, %arg1: f64) -> (f32, f32, i32, i8, i32, f64, f32, f16, f16, f32, f32) {
  %cst = arith.constant 4.2949673E+9 : f32
  %cst_0 = arith.constant 5.000000e-01 : f32
  %cst_1 = arith.constant -2.750000e+00 : f64
  %cst_2 = arith.constant 3.000000e+02 : f32
  %cst_3 = arith.constant -1.500000e+00 : f32
  %cst_4 = arith.constant 1.000000e-01 : f64
  %cst_5 = arith.constant -7.000000e+00 : f32
  %cst_6 = arith.constant 0x4B800000 : f32
  %c-2_i32 = arith.constant -2 : i32
  %0 = arith.fptosi %cst_2 : f32 to i8
  %1 = arith.fptoui %cst_3 : f32 to i32
  %2 = arith.truncf %cst_4 : f64 to f16
  %3 = arith.extf %arg0 : f16 to f64
  %4 = arith.truncf %3 : f64 to f32
  return %cst_5, %cst_6, %c-2_i32, %0, %1, %cst_1, %cst_0, %2, %arg0, %4, %cst : f32, f32, i32, i8, i32, f64, f32, f16, f16, f32, f32
}
",
    );
}

#[test]
fn bitcast() {
    check(
        "func.func @f(%arg0: f32) -> (f32, i32, f32, i16) {
  %c1065353216_i32 = arith.constant 1065353216 : i32
  %cst = arith.constant -2.000000e+00 : f32
  %cst_0 = arith.constant 1.500000e+00 : f16
  %0 = arith.bitcast %c1065353216_i32 : i32 to f32
  %1 = arith.bitcast %cst : f32 to i32
  %2 = arith.bitcast %arg0 : f32 to i32
  %3 = arith.bitcast %2 : i32 to f32
  %4 = arith.bitcast %cst_0 : f16 to i16
  return %0, %1, %3, %4 : f32, i32, f32, i16
}
",
        "func.func @f(%arg0: f32) -> (f32, i32, f32, i16) {
  %cst = arith.constant 1.000000e+00 : f32
  %c-1073741824_i32 = arith.constant -1073741824 : i32
  %c15872_i16 = arith.constant 15872 : i16
  return %cst, %c-1073741824_i32, %arg0, %c15872_i16 : f32, i32, f32, i16
}
",
    );
}
