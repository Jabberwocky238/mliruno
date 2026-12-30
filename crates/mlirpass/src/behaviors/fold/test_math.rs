//! math 方言的折叠：用例取自上游 `test/Dialect/Math/canonicalize.mlir`，期望输出逐字取自
//! mlir-opt --canonicalize（LLVM 23.1.5）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::Dialects;
use mlirformat::dialects::{arith, builtin, func, math, ub};

use crate::{Behaviors, Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(math::MathDialect::all());
    d.add(ub::UbDialect::all());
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
fn ceil_fold() {
    check(
        r#"module {
  func.func @ceil_fold() -> f32 {
    %cst = arith.constant 3.000000e-01 : f32
    %0 = math.ceil %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @ceil_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn ceil_fold2() {
    check(
        r#"module {
  func.func @ceil_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.ceil %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @ceil_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log2_fold() {
    check(
        r#"module {
  func.func @log2_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log2_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log2_fold2() {
    check(
        r#"module {
  func.func @log2_fold2() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log2_fold2() -> f32 {
    %cst = arith.constant 0xFF800000 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log2_nofold2() {
    check(
        r#"module {
  func.func @log2_nofold2() -> f32 {
    %cst = arith.constant -1.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log2_nofold2() -> f32 {
    %cst = arith.constant -1.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn log2_fold_64() {
    check(
        r#"module {
  func.func @log2_fold_64() -> f64 {
    %cst = arith.constant 4.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
}
"#,
        r#"module {
  func.func @log2_fold_64() -> f64 {
    %cst = arith.constant 2.000000e+00 : f64
    return %cst : f64
  }
}
"#,
    );
}

#[test]
fn log2_fold2_64() {
    check(
        r#"module {
  func.func @log2_fold2_64() -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
}
"#,
        r#"module {
  func.func @log2_fold2_64() -> f64 {
    %cst = arith.constant 0xFFF0000000000000 : f64
    return %cst : f64
  }
}
"#,
    );
}

#[test]
fn log2_nofold2_64() {
    check(
        r#"module {
  func.func @log2_nofold2_64() -> f64 {
    %cst = arith.constant -1.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
}
"#,
        r#"module {
  func.func @log2_nofold2_64() -> f64 {
    %cst = arith.constant -1.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
}
"#,
    );
}

#[test]
fn log2_fold_vec() {
    check(
        r#"module {
  func.func @log2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.log2 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @log2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 1.58496249, 2.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn powf_fold() {
    check(
        r#"module {
  func.func @powf_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.powf %cst, %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @powf_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn powf_fold_vec() {
    check(
        r#"module {
  func.func @powf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.powf %cst, %cst_0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @powf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 4.000000e+00, 9.000000e+00, 1.600000e+01]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn rsqrt_fold() {
    check(
        r#"module {
  func.func @rsqrt_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.rsqrt %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @rsqrt_fold() -> f32 {
    %cst = arith.constant 5.000000e-01 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn rsqrt_fold_vec() {
    check(
        r#"module {
  func.func @rsqrt_fold_vec() -> vector<2xf32> {
    %cst = arith.constant dense<[1.000000e+00, 4.000000e+00]> : vector<2xf32>
    %0 = math.rsqrt %cst : vector<2xf32>
    return %0 : vector<2xf32>
  }
}
"#,
        r#"module {
  func.func @rsqrt_fold_vec() -> vector<2xf32> {
    %cst = arith.constant dense<[1.000000e+00, 5.000000e-01]> : vector<2xf32>
    return %cst : vector<2xf32>
  }
}
"#,
    );
}

#[test]
fn rsqrt_poison() {
    check(
        r#"module {
  func.func @rsqrt_poison() -> f32 {
    %0 = ub.poison : f32
    %1 = math.rsqrt %0 : f32
    return %1 : f32
  }
}
"#,
        r#"module {
  func.func @rsqrt_poison() -> f32 {
    %0 = ub.poison : f32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn sqrt_fold() {
    check(
        r#"module {
  func.func @sqrt_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.sqrt %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @sqrt_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn sqrt_fold_vec() {
    check(
        r#"module {
  func.func @sqrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.sqrt %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @sqrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 1.41421354, 1.73205078, 2.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn abs_fold() {
    check(
        r#"module {
  func.func @abs_fold() -> f32 {
    %cst = arith.constant -4.000000e+00 : f32
    %0 = math.absf %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @abs_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn copysign_fold() {
    check(
        r#"module {
  func.func @copysign_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %cst_0 = arith.constant -9.000000e+00 : f32
    %0 = math.copysign %cst, %cst_0 : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @copysign_fold() -> f32 {
    %cst = arith.constant -4.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn ctlz_fold1() {
    check(
        r#"module {
  func.func @ctlz_fold1() -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = math.ctlz %c1_i32 : i32
    return %0 : i32
  }
}
"#,
        r#"module {
  func.func @ctlz_fold1() -> i32 {
    %c31_i32 = arith.constant 31 : i32
    return %c31_i32 : i32
  }
}
"#,
    );
}

#[test]
fn ctlz_fold2() {
    check(
        r#"module {
  func.func @ctlz_fold2() -> i8 {
    %c1_i8 = arith.constant 1 : i8
    %0 = math.ctlz %c1_i8 : i8
    return %0 : i8
  }
}
"#,
        r#"module {
  func.func @ctlz_fold2() -> i8 {
    %c7_i8 = arith.constant 7 : i8
    return %c7_i8 : i8
  }
}
"#,
    );
}

#[test]
fn cttz_fold() {
    check(
        r#"module {
  func.func @cttz_fold() -> i32 {
    %c256_i32 = arith.constant 256 : i32
    %0 = math.cttz %c256_i32 : i32
    return %0 : i32
  }
}
"#,
        r#"module {
  func.func @cttz_fold() -> i32 {
    %c8_i32 = arith.constant 8 : i32
    return %c8_i32 : i32
  }
}
"#,
    );
}

#[test]
fn ctpop_fold() {
    check(
        r#"module {
  func.func @ctpop_fold() -> i32 {
    %c-16776961_i32 = arith.constant -16776961 : i32
    %0 = math.ctpop %c-16776961_i32 : i32
    return %0 : i32
  }
}
"#,
        r#"module {
  func.func @ctpop_fold() -> i32 {
    %c16_i32 = arith.constant 16 : i32
    return %c16_i32 : i32
  }
}
"#,
    );
}

#[test]
fn log10_fold() {
    check(
        r#"module {
  func.func @log10_fold() -> f32 {
    %cst = arith.constant 1.000000e+02 : f32
    %0 = math.log10 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log10_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log10_fold_vec() {
    check(
        r#"module {
  func.func @log10_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 1.000000e+01, 1.000000e+02, 2.000000e+02]> : vector<4xf32>
    %0 = math.log10 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @log10_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 2.000000e+00, 2.301030e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn log1p_fold() {
    check(
        r#"module {
  func.func @log1p_fold() -> f32 {
    %cst = arith.constant 1.700000e+01 : f32
    %0 = math.log1p %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log1p_fold() -> f32 {
    %cst = arith.constant 2.8903718 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log1p_fold_vec() {
    check(
        r#"module {
  func.func @log1p_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[3.000000e+00, 5.000000e+00, 7.000000e+00, 1.100000e+01]> : vector<4xf32>
    %0 = math.log1p %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @log1p_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.38629436, 1.79175949, 2.07944155, 2.48490667]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn log_fold() {
    check(
        r#"module {
  func.func @log_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.log %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @log_fold() -> f32 {
    %cst = arith.constant 0.693147182 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn log_fold_vec() {
    check(
        r#"module {
  func.func @log_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.log %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @log_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.693147182, 1.09861231, 1.38629436]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn exp_fold() {
    check(
        r#"module {
  func.func @exp_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.exp %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @exp_fold() -> f32 {
    %cst = arith.constant 7.3890562 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn exp_fold_vec() {
    check(
        r#"module {
  func.func @exp_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.exp %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @exp_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[2.71828175, 7.3890562, 20.085537, 54.5981483]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn exp2_fold() {
    check(
        r#"module {
  func.func @exp2_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.exp2 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @exp2_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn exp2_fold_vec() {
    check(
        r#"module {
  func.func @exp2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.exp2 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @exp2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[2.000000e+00, 4.000000e+00, 8.000000e+00, 1.600000e+01]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn expm1_fold() {
    check(
        r#"module {
  func.func @expm1_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.expm1 %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @expm1_fold() -> f32 {
    %cst = arith.constant 6.3890562 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn expm1_fold_vec() {
    check(
        r#"module {
  func.func @expm1_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.expm1 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @expm1_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.71828187, 0.000000e+00, 1.71828187]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn tan_fold() {
    check(
        r#"module {
  func.func @tan_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.tan %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @tan_fold() -> f32 {
    %cst = arith.constant 1.55740774 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn tan_fold_vec() {
    check(
        r#"module {
  func.func @tan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.tan %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @tan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.55740774, 0.000000e+00, 1.55740774]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn tanh_fold() {
    check(
        r#"module {
  func.func @tanh_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.tanh %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @tanh_fold() -> f32 {
    %cst = arith.constant 0.761594176 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn tanh_fold_vec() {
    check(
        r#"module {
  func.func @tanh_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.tanh %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @tanh_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.761594176, 0.000000e+00, 0.761594176]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn atan_fold() {
    check(
        r#"module {
  func.func @atan_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.atan %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @atan_fold() -> f32 {
    %cst = arith.constant 0.785398185 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn atan_fold_vec() {
    check(
        r#"module {
  func.func @atan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.atan %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @atan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.785398185, 0.000000e+00, 0.785398185]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn atan2_fold() {
    check(
        r#"module {
  func.func @atan2_fold() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %0 = math.atan2 %cst, %cst_0 : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @atan2_fold() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn atan2_fold_vec() {
    check(
        r#"module {
  func.func @atan2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.000000e+00, 1.000000e+00, 1.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<[1.000000e+00, 1.000000e+00, 2.000000e+00, 2.000000e+00]> : vector<4xf32>
    %0 = math.atan2 %cst, %cst_0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @atan2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.000000e+00, 0.463647604, 0.463647604]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn cos_fold() {
    check(
        r#"module {
  func.func @cos_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.cos %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @cos_fold() -> f32 {
    %cst = arith.constant 0.540302277 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn cos_fold_vec() {
    check(
        r#"module {
  func.func @cos_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.cos %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @cos_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 0.540302277, 1.000000e+00, 0.540302277]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn roundeven_fold() {
    check(
        r#"module {
  func.func @roundeven_fold() -> f32 {
    %cst = arith.constant 1.500000e+00 : f32
    %0 = math.roundeven %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @roundeven_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn roundeven_fold_vec() {
    check(
        r#"module {
  func.func @roundeven_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.roundeven %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @roundeven_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, -0.000000e+00, 2.000000e+00, -2.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn round_fold() {
    check(
        r#"module {
  func.func @round_fold() -> f32 {
    %cst = arith.constant 1.500000e+00 : f32
    %0 = math.round %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @round_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn round_fold_vec() {
    check(
        r#"module {
  func.func @round_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.round %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @round_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, -1.000000e+00, 2.000000e+00, -2.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn floor_fold() {
    check(
        r#"module {
  func.func @floor_fold() -> f32 {
    %cst = arith.constant 3.000000e-01 : f32
    %0 = math.floor %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @floor_fold() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn floor_fold2() {
    check(
        r#"module {
  func.func @floor_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.floor %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @floor_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn trunc_fold() {
    check(
        r#"module {
  func.func @trunc_fold() -> f32 {
    %cst = arith.constant 1.100000e+00 : f32
    %0 = math.trunc %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @trunc_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn trunc_fold_vec() {
    check(
        r#"module {
  func.func @trunc_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.trunc %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @trunc_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, -0.000000e+00, 1.000000e+00, -1.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn sin_fold() {
    check(
        r#"module {
  func.func @sin_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.sin %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @sin_fold() -> f32 {
    %cst = arith.constant 0.841470957 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn sin_fold_vec() {
    check(
        r#"module {
  func.func @sin_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.sin %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @sin_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.841470957, 0.000000e+00, 0.841470957]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn erf_fold() {
    check(
        r#"module {
  func.func @erf_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.erf %cst : f32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @erf_fold() -> f32 {
    %cst = arith.constant 0.842700779 : f32
    return %cst : f32
  }
}
"#,
    );
}

#[test]
fn erf_fold_vec() {
    check(
        r#"module {
  func.func @erf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.erf %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @erf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.842700779, 0.000000e+00, 0.842700779]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn abs_poison() {
    check(
        r#"module {
  func.func @abs_poison() -> f32 {
    %0 = ub.poison : f32
    %1 = math.absf %0 : f32
    return %1 : f32
  }
}
"#,
        r#"module {
  func.func @abs_poison() -> f32 {
    %0 = ub.poison : f32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn isfinite_fold() {
    check(
        r#"module {
  func.func @isfinite_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isfinite %cst : f32
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @isfinite_fold() -> i1 {
    %true = arith.constant true
    return %true : i1
  }
}
"#,
    );
}

#[test]
fn isfinite_fold_vec() {
    check(
        r#"module {
  func.func @isfinite_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isfinite %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
}
"#,
        r#"module {
  func.func @isfinite_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<true> : vector<4xi1>
    return %cst : vector<4xi1>
  }
}
"#,
    );
}

#[test]
fn isinf_fold() {
    check(
        r#"module {
  func.func @isinf_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isinf %cst : f32
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @isinf_fold() -> i1 {
    %false = arith.constant false
    return %false : i1
  }
}
"#,
    );
}

#[test]
fn isinf_fold_vec() {
    check(
        r#"module {
  func.func @isinf_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isinf %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
}
"#,
        r#"module {
  func.func @isinf_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<false> : vector<4xi1>
    return %cst : vector<4xi1>
  }
}
"#,
    );
}

#[test]
fn isnan_fold() {
    check(
        r#"module {
  func.func @isnan_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isnan %cst : f32
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @isnan_fold() -> i1 {
    %false = arith.constant false
    return %false : i1
  }
}
"#,
    );
}

#[test]
fn isnan_fold_vec() {
    check(
        r#"module {
  func.func @isnan_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isnan %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
}
"#,
        r#"module {
  func.func @isnan_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<false> : vector<4xi1>
    return %cst : vector<4xi1>
  }
}
"#,
    );
}

#[test]
fn isnormal_fold() {
    check(
        r#"module {
  func.func @isnormal_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isnormal %cst : f32
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @isnormal_fold() -> i1 {
    %true = arith.constant true
    return %true : i1
  }
}
"#,
    );
}

#[test]
fn isnormal_fold_vec() {
    check(
        r#"module {
  func.func @isnormal_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isnormal %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
}
"#,
        r#"module {
  func.func @isnormal_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<true> : vector<4xi1>
    return %cst : vector<4xi1>
  }
}
"#,
    );
}

#[test]
fn ipowi_i1_const_pos_exp() {
    check(
        r#"module {
  func.func @ipowi_i1_const_pos_exp() -> i1 {
    %true = arith.constant true
    %false = arith.constant false
    %0 = math.ipowi %true, %false : i1
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @ipowi_i1_const_pos_exp() -> i1 {
    %true = arith.constant true
    %false = arith.constant false
    %0 = math.ipowi %true, %false : i1
    return %0 : i1
  }
}
"#,
    );
}

#[test]
fn ipowi_i1_const_neg_exp() {
    check(
        r#"module {
  func.func @ipowi_i1_const_neg_exp() -> i1 {
    %true = arith.constant true
    %true_0 = arith.constant true
    %0 = math.ipowi %true, %true_0 : i1
    return %0 : i1
  }
}
"#,
        r#"module {
  func.func @ipowi_i1_const_neg_exp() -> i1 {
    %true = arith.constant true
    %0 = math.ipowi %true, %true : i1
    return %0 : i1
  }
}
"#,
    );
}

#[test]
fn fpowi_fold() {
    check(
        r#"module {
  func.func @fpowi_fold() -> (f64, f32) {
    %cst = arith.constant 2.000000e+00 : f64
    %cst_0 = arith.constant 2.000000e+00 : f32
    %c2_i32 = arith.constant 2 : i32
    %0 = math.fpowi %cst, %c2_i32 : f64, i32
    %1 = math.fpowi %cst_0, %c2_i32 : f32, i32
    return %0, %1 : f64, f32
  }
}
"#,
        r#"module {
  func.func @fpowi_fold() -> (f64, f32) {
    %cst = arith.constant 4.000000e+00 : f64
    %cst_0 = arith.constant 4.000000e+00 : f32
    return %cst, %cst_0 : f64, f32
  }
}
"#,
    );
}

#[test]
fn fpowi_fold_vec() {
    check(
        r#"module {
  func.func @fpowi_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<[2, 4, 2, 2]> : vector<4xi32>
    %0 = math.fpowi %cst, %cst_0 : vector<4xf32>, vector<4xi32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @fpowi_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 1.600000e+01, 9.000000e+00, 1.600000e+01]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn fpowi_fold_failed() {
    check(
        r#"module {
  func.func @fpowi_fold_failed() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %c16777217_i32 = arith.constant 16777217 : i32
    %0 = math.fpowi %cst, %c16777217_i32 : f32, i32
    return %0 : f32
  }
}
"#,
        r#"module {
  func.func @fpowi_fold_failed() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %c16777217_i32 = arith.constant 16777217 : i32
    %0 = math.fpowi %cst, %c16777217_i32 : f32, i32
    return %0 : f32
  }
}
"#,
    );
}

#[test]
fn sincos_fold_f32() {
    check(
        r#"module {
  func.func @sincos_fold_f32() -> (f32, f32) {
    %cst = arith.constant 1.000000e+00 : f32
    %sin, %cos = math.sincos %cst : f32
    return %sin, %cos : f32, f32
  }
}
"#,
        r#"module {
  func.func @sincos_fold_f32() -> (f32, f32) {
    %cst = arith.constant 0.841470957 : f32
    %cst_0 = arith.constant 0.540302277 : f32
    return %cst, %cst_0 : f32, f32
  }
}
"#,
    );
}

#[test]
fn sincos_fold_f64() {
    check(
        r#"module {
  func.func @sincos_fold_f64() -> (f64, f64) {
    %cst = arith.constant 1.000000e+00 : f64
    %sin, %cos = math.sincos %cst : f64
    return %sin, %cos : f64, f64
  }
}
"#,
        r#"module {
  func.func @sincos_fold_f64() -> (f64, f64) {
    %cst = arith.constant 0.8414709848078965 : f64
    %cst_0 = arith.constant 0.54030230586813977 : f64
    return %cst, %cst_0 : f64, f64
  }
}
"#,
    );
}

#[test]
fn sincos_fold_vec() {
    check(
        r#"module {
  func.func @sincos_fold_vec() -> (vector<4xf32>, vector<4xf32>) {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %sin, %cos = math.sincos %cst : vector<4xf32>
    return %sin, %cos : vector<4xf32>, vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @sincos_fold_vec() -> (vector<4xf32>, vector<4xf32>) {
    %cst = arith.constant dense<[0.000000e+00, 0.841470957, 0.000000e+00, 0.841470957]> : vector<4xf32>
    %cst_0 = arith.constant dense<[1.000000e+00, 0.540302277, 1.000000e+00, 0.540302277]> : vector<4xf32>
    return %cst, %cst_0 : vector<4xf32>, vector<4xf32>
  }
}
"#,
    );
}

#[test]
fn cbrt_fold() {
    check(
        r#"module {
  func.func @cbrt_fold() -> (f64, f32) {
    %cst = arith.constant 8.000000e+00 : f64
    %cst_0 = arith.constant -8.000000e+00 : f32
    %0 = math.cbrt %cst : f64
    %1 = math.cbrt %cst_0 : f32
    return %0, %1 : f64, f32
  }
}
"#,
        r#"module {
  func.func @cbrt_fold() -> (f64, f32) {
    %cst = arith.constant 2.000000e+00 : f64
    %cst_0 = arith.constant -2.000000e+00 : f32
    return %cst, %cst_0 : f64, f32
  }
}
"#,
    );
}

#[test]
fn cbrt_fold_vec() {
    check(
        r#"module {
  func.func @cbrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[-1.000000e+00, 0.000000e+00, 1.000000e+00, 8.000000e+00]> : vector<4xf32>
    %0 = math.cbrt %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}
"#,
        r#"module {
  func.func @cbrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[-1.000000e+00, 0.000000e+00, 1.000000e+00, 2.000000e+00]> : vector<4xf32>
    return %cst : vector<4xf32>
  }
}
"#,
    );
}
