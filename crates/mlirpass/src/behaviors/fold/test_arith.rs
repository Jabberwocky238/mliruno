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
