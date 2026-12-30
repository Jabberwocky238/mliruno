//! complex 方言的折叠与规范化规则：用例取自上游 `test/Dialect/Complex/canonicalize.mlir`，期望输出逐字取自
//! mlir-opt --canonicalize（LLVM 23.1.5）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{arith, builtin, complex, func};
use mlirformat::{Dialect, Dialects};

use crate::{Behaviors, Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::Bitcast>();
    a.register_op::<arith::NegF>();
    let mut c = complex::ComplexDialect::default();
    c.register_op::<complex::AddOp>();
    c.register_op::<complex::BitcastOp>();
    c.register_op::<complex::ConjOp>();
    c.register_op::<complex::ConstantOp>();
    c.register_op::<complex::CreateOp>();
    c.register_op::<complex::DivOp>();
    c.register_op::<complex::ExpOp>();
    c.register_op::<complex::ImOp>();
    c.register_op::<complex::LogOp>();
    c.register_op::<complex::MulOp>();
    c.register_op::<complex::NegOp>();
    c.register_op::<complex::ReOp>();
    c.register_op::<complex::SubOp>();
    let mut d = Dialects::new();
    d.add(b);
    d.add(f);
    d.add(a);
    d.add(c);
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let b = Behaviors::upstream(&ds);
    PassManager::on("builtin.module").add(Canonicalize::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa).unwrap();
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), want);
}

#[test]
fn create_of_real_and_imag() {
    check(
        r#"module {
  func.func @create_of_real_and_imag(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.re %arg0 : complex<f32>
    %1 = complex.im %arg0 : complex<f32>
    %2 = complex.create %0, %1 : complex<f32>
    return %2 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @create_of_real_and_imag(%arg0: complex<f32>) -> complex<f32> {
    return %arg0 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn create_of_real_and_imag_different_operand() {
    check(
        r#"module {
  func.func @create_of_real_and_imag_different_operand(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.re %arg0 : complex<f32>
    %1 = complex.im %arg1 : complex<f32>
    %2 = complex.create %0, %1 : complex<f32>
    return %2 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @create_of_real_and_imag_different_operand(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.re %arg0 : complex<f32>
    %1 = complex.im %arg1 : complex<f32>
    %2 = complex.create %0, %1 : complex<f32>
    return %2 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn real_of_const() {
    check(
        r#"module {
  func.func @real_of_const() -> f32 {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.re %cst : complex<f32>
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @real_of_const() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn real_of_create_op() {
    check(
        r#"module {
  func.func @real_of_create_op() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 0.000000e+00 : f32
    %0 = complex.create %cst, %cst_0 : complex<f32>
    %1 = complex.re %0 : complex<f32>
    return %1 : f32
  }
}
"#,
        r#"module {
  func.func @real_of_create_op() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn imag_of_const() {
    check(
        r#"module {
  func.func @imag_of_const() -> f32 {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.im %cst : complex<f32>
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @imag_of_const() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn imag_of_create_op() {
    check(
        r#"module {
  func.func @imag_of_create_op() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 0.000000e+00 : f32
    %0 = complex.create %cst, %cst_0 : complex<f32>
    %1 = complex.im %0 : complex<f32>
    return %1 : f32
  }
}
"#,
        r#"module {
  func.func @imag_of_create_op() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn complex_add_sub_lhs() {
    check(
        r#"module {
  func.func @complex_add_sub_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    %1 = complex.add %0, %cst_0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_add_sub_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_add_sub_rhs() {
    check(
        r#"module {
  func.func @complex_add_sub_rhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    %1 = complex.add %cst_0, %0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_add_sub_rhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_neg_neg() {
    check(
        r#"module {
  func.func @complex_neg_neg() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.neg %cst : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_neg_neg() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_log_exp() {
    check(
        r#"module {
  func.func @complex_log_exp() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.exp %cst : complex<f32>
    %1 = complex.log %0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_log_exp() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_exp_log() {
    check(
        r#"module {
  func.func @complex_exp_log() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.log %cst : complex<f32>
    %1 = complex.exp %0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_exp_log() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_conj_conj() {
    check(
        r#"module {
  func.func @complex_conj_conj() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.conj %cst : complex<f32>
    %1 = complex.conj %0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_conj_conj() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_add_zero() {
    check(
        r#"module {
  func.func @complex_add_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.add %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_add_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_sub_add_lhs() {
    check(
        r#"module {
  func.func @complex_sub_add_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.add %cst, %cst_0 : complex<f32>
    %1 = complex.sub %0, %cst_0 : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_sub_add_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn complex_sub_zero() {
    check(
        r#"module {
  func.func @complex_sub_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @complex_sub_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn re_neg() {
    check(
        r#"module {
  func.func @re_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    %2 = complex.re %1 : complex<f32>
    return %2 : f32
  }
}
"#,
        r#"module {
  func.func @re_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn im_neg() {
    check(
        r#"module {
  func.func @im_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    %2 = complex.im %1 : complex<f32>
    return %2 : f32
  }
}
"#,
        r#"module {
  func.func @im_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.negf %arg1 : f32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn mul_one_f16() {
    check(
        r#"module {
  func.func @mul_one_f16(%arg0: f16, %arg1: f16) -> complex<f16> {
    %0 = complex.create %arg0, %arg1 : complex<f16>
    %cst = complex.constant [1.000000e+00 : f16, 0.000000e+00 : f16] : complex<f16>
    %1 = complex.mul %0, %cst : complex<f16>
    return %1 : complex<f16>
  }
}
"#,
        r#"module {
  func.func @mul_one_f16(%arg0: f16, %arg1: f16) -> complex<f16> {
    %0 = complex.create %arg0, %arg1 : complex<f16>
    return %0 : complex<f16>
  }
}
"#,
    );
}

#[test]
fn mul_one_f32() {
    check(
        r#"module {
  func.func @mul_one_f32(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.mul %0, %cst : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @mul_one_f32(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn mul_one_f64() {
    check(
        r#"module {
  func.func @mul_one_f64(%arg0: f64, %arg1: f64) -> complex<f64> {
    %0 = complex.create %arg0, %arg1 : complex<f64>
    %cst = complex.constant [1.000000e+00, 0.000000e+00] : complex<f64>
    %1 = complex.mul %0, %cst : complex<f64>
    return %1 : complex<f64>
  }
}
"#,
        r#"module {
  func.func @mul_one_f64(%arg0: f64, %arg1: f64) -> complex<f64> {
    %0 = complex.create %arg0, %arg1 : complex<f64>
    return %0 : complex<f64>
  }
}
"#,
    );
}

#[test]
fn mul_one_f80() {
    check(
        r#"module {
  func.func @mul_one_f80(%arg0: f80, %arg1: f80) -> complex<f80> {
    %0 = complex.create %arg0, %arg1 : complex<f80>
    %cst = complex.constant [1.000000e+00 : f80, 0.000000e+00 : f80] : complex<f80>
    %1 = complex.mul %0, %cst : complex<f80>
    return %1 : complex<f80>
  }
}
"#,
        r#"module {
  func.func @mul_one_f80(%arg0: f80, %arg1: f80) -> complex<f80> {
    %0 = complex.create %arg0, %arg1 : complex<f80>
    return %0 : complex<f80>
  }
}
"#,
    );
}

#[test]
fn mul_one_f128() {
    check(
        r#"module {
  func.func @mul_one_f128(%arg0: f128, %arg1: f128) -> complex<f128> {
    %0 = complex.create %arg0, %arg1 : complex<f128>
    %cst = complex.constant [1.000000e+00 : f128, 0.000000e+00 : f128] : complex<f128>
    %1 = complex.mul %0, %cst : complex<f128>
    return %1 : complex<f128>
  }
}
"#,
        r#"module {
  func.func @mul_one_f128(%arg0: f128, %arg1: f128) -> complex<f128> {
    %0 = complex.create %arg0, %arg1 : complex<f128>
    return %0 : complex<f128>
  }
}
"#,
    );
}

#[test]
fn fold_between_complex() {
    check(
        r#"module {
  func.func @fold_between_complex(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.bitcast %arg0 : complex<f32> to i64
    %1 = complex.bitcast %0 : i64 to complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @fold_between_complex(%arg0: complex<f32>) -> complex<f32> {
    return %arg0 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn fold_between_i64() {
    check(
        r#"module {
  func.func @fold_between_i64(%arg0: i64) -> i64 {
    %0 = complex.bitcast %arg0 : i64 to complex<f32>
    %1 = complex.bitcast %0 : complex<f32> to i64
    return %1 : i64
  }
}
"#,
        r#"module {
  func.func @fold_between_i64(%arg0: i64) -> i64 {
    return %arg0 : i64
  }
}
"#,
    );
}

#[test]
fn canon_arith_bitcast() {
    check(
        r#"module {
  func.func @canon_arith_bitcast(%arg0: f64) -> i64 {
    %0 = complex.bitcast %arg0 : f64 to complex<f32>
    %1 = complex.bitcast %0 : complex<f32> to i64
    return %1 : i64
  }
}
"#,
        r#"module {
  func.func @canon_arith_bitcast(%arg0: f64) -> i64 {
    %0 = arith.bitcast %arg0 : f64 to i64
    return %0 : i64
  }
}
"#,
    );
}

#[test]
fn double_bitcast() {
    check(
        r#"module {
  func.func @double_bitcast(%arg0: f64) -> complex<f32> {
    %0 = arith.bitcast %arg0 : f64 to i64
    %1 = complex.bitcast %0 : i64 to complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @double_bitcast(%arg0: f64) -> complex<f32> {
    %0 = complex.bitcast %arg0 : f64 to complex<f32>
    return %0 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn double_reverse_bitcast() {
    check(
        r#"module {
  func.func @double_reverse_bitcast(%arg0: complex<f32>) -> f64 {
    %0 = complex.bitcast %arg0 : complex<f32> to i64
    %1 = arith.bitcast %0 : i64 to f64
    return %1 : f64
  }
}
"#,
        r#"module {
  func.func @double_reverse_bitcast(%arg0: complex<f32>) -> f64 {
    %0 = complex.bitcast %arg0 : complex<f32> to f64
    return %0 : f64
  }
}
"#,
    );
}

#[test]
fn div_one_f16() {
    check(
        r#"module {
  func.func @div_one_f16() -> complex<f16> {
    %cst = complex.constant [1.000000e+00 : f16, 2.000000e+00 : f16] : complex<f16>
    %cst_0 = complex.constant [1.000000e+00 : f16, 0.000000e+00 : f16] : complex<f16>
    %0 = complex.div %cst, %cst_0 : complex<f16>
    return %0 : complex<f16>
  }
}
"#,
        r#"module {
  func.func @div_one_f16() -> complex<f16> {
    %cst = complex.constant [1.000000e+00 : f16, 2.000000e+00 : f16] : complex<f16>
    return %cst : complex<f16>
  }
}
"#,
    );
}

#[test]
fn div_one_f32() {
    check(
        r#"module {
  func.func @div_one_f32() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_one_f32() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn div_one_f64() {
    check(
        r#"module {
  func.func @div_one_f64() -> complex<f64> {
    %cst = complex.constant [1.000000e+00, 2.000000e+00] : complex<f64>
    %cst_0 = complex.constant [1.000000e+00, 0.000000e+00] : complex<f64>
    %0 = complex.div %cst, %cst_0 : complex<f64>
    return %0 : complex<f64>
  }
}
"#,
        r#"module {
  func.func @div_one_f64() -> complex<f64> {
    %cst = complex.constant [1.000000e+00, 2.000000e+00] : complex<f64>
    return %cst : complex<f64>
  }
}
"#,
    );
}

#[test]
fn div_one_f80() {
    check(
        r#"module {
  func.func @div_one_f80() -> complex<f80> {
    %cst = complex.constant [1.000000e+00 : f80, 2.000000e+00 : f80] : complex<f80>
    %cst_0 = complex.constant [1.000000e+00 : f80, 0.000000e+00 : f80] : complex<f80>
    %0 = complex.div %cst, %cst_0 : complex<f80>
    return %0 : complex<f80>
  }
}
"#,
        r#"module {
  func.func @div_one_f80() -> complex<f80> {
    %cst = complex.constant [1.000000e+00 : f80, 2.000000e+00 : f80] : complex<f80>
    return %cst : complex<f80>
  }
}
"#,
    );
}

#[test]
fn div_one_f128() {
    check(
        r#"module {
  func.func @div_one_f128() -> complex<f128> {
    %cst = complex.constant [1.000000e+00 : f128, 2.000000e+00 : f128] : complex<f128>
    %cst_0 = complex.constant [1.000000e+00 : f128, 0.000000e+00 : f128] : complex<f128>
    %0 = complex.div %cst, %cst_0 : complex<f128>
    return %0 : complex<f128>
  }
}
"#,
        r#"module {
  func.func @div_one_f128() -> complex<f128> {
    %cst = complex.constant [1.000000e+00 : f128, 2.000000e+00 : f128] : complex<f128>
    return %cst : complex<f128>
  }
}
"#,
    );
}

#[test]
fn div_op_with_rhs_has_nan_real() {
    check(
        r#"module {
  func.func @div_op_with_rhs_has_nan_real() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 1.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_op_with_rhs_has_nan_real() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 0x7FFFFFFF : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn div_op_with_rhs_has_nan_imag() {
    check(
        r#"module {
  func.func @div_op_with_rhs_has_nan_imag() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0x7FFFFFFF : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_op_with_rhs_has_nan_imag() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 0x7FFFFFFF : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn div_op_with_rhs_has_nan_real_imag() {
    check(
        r#"module {
  func.func @div_op_with_rhs_has_nan_real_imag() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 0x7FFFFFFF : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_op_with_rhs_has_nan_real_imag() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 0x7FFFFFFF : f32] : complex<f32>
    return %cst : complex<f32>
  }
}
"#,
    );
}

#[test]
fn div_op_non_constant_lhs_with_fast_math() {
    check(
        r#"module {
  func.func @div_op_non_constant_lhs_with_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.div %0, %cst fastmath<nnan> : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_op_non_constant_lhs_with_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
}
"#,
    );
}

#[test]
fn div_op_non_constant_lhs_without_fast_math() {
    check(
        r#"module {
  func.func @div_op_non_constant_lhs_without_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.div %0, %cst : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
        r#"module {
  func.func @div_op_non_constant_lhs_without_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %1 = complex.div %0, %cst : complex<f32>
    return %1 : complex<f32>
  }
}
"#,
    );
}
