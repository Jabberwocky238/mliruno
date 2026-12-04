use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod absf;
pub use absf::*;
mod absi;
pub use absi::*;
mod acos;
pub use acos::*;
mod acosh;
pub use acosh::*;
mod asin;
pub use asin::*;
mod asinh;
pub use asinh::*;
mod atan;
pub use atan::*;
mod atan2;
pub use atan2::*;
mod atanh;
pub use atanh::*;
mod cbrt;
pub use cbrt::*;
mod ceil;
pub use ceil::*;
mod clampf;
pub use clampf::*;
mod copysign;
pub use copysign::*;
mod cos;
pub use cos::*;
mod cosh;
pub use cosh::*;
mod ctlz;
pub use ctlz::*;
mod ctpop;
pub use ctpop::*;
mod cttz;
pub use cttz::*;
mod erf;
pub use erf::*;
mod erfc;
pub use erfc::*;
mod exp;
pub use exp::*;
mod exp2;
pub use exp2::*;
mod expm1;
pub use expm1::*;
mod floor;
pub use floor::*;
mod fma;
pub use fma::*;
mod fpowi;
pub use fpowi::*;
mod ipowi;
pub use ipowi::*;
mod isfinite;
pub use isfinite::*;
mod isinf;
pub use isinf::*;
mod isnan;
pub use isnan::*;
mod isnormal;
pub use isnormal::*;
mod log;
pub use log::*;
mod log10;
pub use log10::*;
mod log1p;
pub use log1p::*;
mod log2;
pub use log2::*;
mod powf;
pub use powf::*;
mod round;
pub use round::*;
mod roundeven;
pub use roundeven::*;
mod rsqrt;
pub use rsqrt::*;
mod sin;
pub use sin::*;
mod sincos;
pub use sincos::*;
mod sinh;
pub use sinh::*;
mod sqrt;
pub use sqrt::*;
mod tan;
pub use tan::*;
mod tanh;
pub use tanh::*;
mod trunc;
pub use trunc::*;

#[mlircontext::dialect(
    "math",
    ops = [
        AbsF<'a>,
        AcosOp<'a>,
        AcoshOp<'a>,
        AsinOp<'a>,
        AsinhOp<'a>,
        AtanOp<'a>,
        AtanhOp<'a>,
        CbrtOp<'a>,
        CeilOp<'a>,
        CosOp<'a>,
        CoshOp<'a>,
        ErfOp<'a>,
        ErfcOp<'a>,
        ExpOp<'a>,
        Exp2Op<'a>,
        ExpM1Op<'a>,
        FloorOp<'a>,
        LogOp<'a>,
        Log10Op<'a>,
        Log1pOp<'a>,
        Log2Op<'a>,
        RoundOp<'a>,
        RoundEvenOp<'a>,
        RsqrtOp<'a>,
        SinOp<'a>,
        SinhOp<'a>,
        SqrtOp<'a>,
        TanOp<'a>,
        TanhOp<'a>,
        TruncOp<'a>,
        Atan2Op<'a>,
        CopySignOp<'a>,
        PowFOp<'a>,
        AbsIOp<'a>,
        CountLeadingZerosOp<'a>,
        CountTrailingZerosOp<'a>,
        CtPopOp<'a>,
        IsFiniteOp<'a>,
        IsInfOp<'a>,
        IsNaNOp<'a>,
        IsNormalOp<'a>,
        IPowIOp<'a>,
        FPowIOp<'a>,
        FmaOp<'a>,
        SincosOp<'a>,
        ClampFOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(materializer)]
pub enum MathDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept math_combined_0 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>
} {


func.func @vector_2d(%arg0: vector<2x2xf32>) {
  %0 = math.atan %arg0 : vector<2x2xf32>
  %1 = math.cos %arg0 : vector<2x2xf32>
  %2 = math.exp %arg0 : vector<2x2xf32>
  %3 = math.absf %arg0 : vector<2x2xf32>
  %4 = math.ceil %arg0 : vector<2x2xf32>
  %5 = math.floor %arg0 : vector<2x2xf32>
  %6 = math.powf %arg0, %arg0 : vector<2x2xf32>
  return
}


func.func @tensor_1d(%arg0: tensor<2xf32>) {
  %0 = math.atan %arg0 : tensor<2xf32>
  %1 = math.cos %arg0 : tensor<2xf32>
  %2 = math.exp %arg0 : tensor<2xf32>
  %3 = math.absf %arg0 : tensor<2xf32>
  %4 = math.ceil %arg0 : tensor<2xf32>
  %5 = math.floor %arg0 : tensor<2xf32>
  %6 = math.powf %arg0, %arg0 : tensor<2xf32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} {
  func.func @vector_2d(%arg0: vector<2x2xf32>) {
    %0 = math.atan %arg0 : vector<2x2xf32>
    %1 = math.cos %arg0 : vector<2x2xf32>
    %2 = math.exp %arg0 : vector<2x2xf32>
    %3 = math.absf %arg0 : vector<2x2xf32>
    %4 = math.ceil %arg0 : vector<2x2xf32>
    %5 = math.floor %arg0 : vector<2x2xf32>
    %6 = math.powf %arg0, %arg0 : vector<2x2xf32>
    return
  }
  func.func @tensor_1d(%arg0: tensor<2xf32>) {
    %0 = math.atan %arg0 : tensor<2xf32>
    %1 = math.cos %arg0 : tensor<2xf32>
    %2 = math.exp %arg0 : tensor<2xf32>
    %3 = math.absf %arg0 : tensor<2xf32>
    %4 = math.ceil %arg0 : tensor<2xf32>
    %5 = math.floor %arg0 : tensor<2xf32>
    %6 = math.powf %arg0, %arg0 : tensor<2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x2xf32>) -> (), sym_name = "vector_2d"}> ({
  ^bb0(%arg1: vector<2x2xf32>):
    %7 = "math.atan"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %8 = "math.cos"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %9 = "math.exp"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %10 = "math.absf"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %11 = "math.ceil"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %12 = "math.floor"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %13 = "math.powf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>, vector<2x2xf32>) -> vector<2x2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xf32>) -> (), sym_name = "tensor_1d"}> ({
  ^bb0(%arg0: tensor<2xf32>):
    %0 = "math.atan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %1 = "math.cos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %3 = "math.absf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %4 = "math.ceil"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %5 = "math.floor"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %6 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept math_combined_1 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>
} {


func.func @vector_2d(%arg0: vector<2x2xf32>) {
  %0 = math.atan %arg0 : vector<2x2xf32>
  %1 = math.cos %arg0 : vector<2x2xf32>
  %2 = math.exp %arg0 : vector<2x2xf32>
  %3 = math.absf %arg0 : vector<2x2xf32>
  %4 = math.ceil %arg0 : vector<2x2xf32>
  %5 = math.floor %arg0 : vector<2x2xf32>
  %6 = math.powf %arg0, %arg0 : vector<2x2xf32>
  return
}


func.func @tensor_1d(%arg0: tensor<2xf32>) {
  %0 = math.atan %arg0 : tensor<2xf32>
  %1 = math.cos %arg0 : tensor<2xf32>
  %2 = math.exp %arg0 : tensor<2xf32>
  %3 = math.absf %arg0 : tensor<2xf32>
  %4 = math.ceil %arg0 : tensor<2xf32>
  %5 = math.floor %arg0 : tensor<2xf32>
  %6 = math.powf %arg0, %arg0 : tensor<2xf32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} {
  func.func @vector_2d(%arg0: vector<2x2xf32>) {
    %0 = math.atan %arg0 : vector<2x2xf32>
    %1 = math.cos %arg0 : vector<2x2xf32>
    %2 = math.exp %arg0 : vector<2x2xf32>
    %3 = math.absf %arg0 : vector<2x2xf32>
    %4 = math.ceil %arg0 : vector<2x2xf32>
    %5 = math.floor %arg0 : vector<2x2xf32>
    %6 = math.powf %arg0, %arg0 : vector<2x2xf32>
    return
  }
  func.func @tensor_1d(%arg0: tensor<2xf32>) {
    %0 = math.atan %arg0 : tensor<2xf32>
    %1 = math.cos %arg0 : tensor<2xf32>
    %2 = math.exp %arg0 : tensor<2xf32>
    %3 = math.absf %arg0 : tensor<2xf32>
    %4 = math.ceil %arg0 : tensor<2xf32>
    %5 = math.floor %arg0 : tensor<2xf32>
    %6 = math.powf %arg0, %arg0 : tensor<2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x2xf32>) -> (), sym_name = "vector_2d"}> ({
  ^bb0(%arg1: vector<2x2xf32>):
    %7 = "math.atan"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %8 = "math.cos"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %9 = "math.exp"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %10 = "math.absf"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %11 = "math.ceil"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %12 = "math.floor"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>) -> vector<2x2xf32>
    %13 = "math.powf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2x2xf32>, vector<2x2xf32>) -> vector<2x2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xf32>) -> (), sym_name = "tensor_1d"}> ({
  ^bb0(%arg0: tensor<2xf32>):
    %0 = "math.atan"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %1 = "math.cos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %3 = "math.absf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %4 = "math.ceil"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %5 = "math.floor"(%arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>) -> tensor<2xf32>
    %6 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept math_combined_2 {
            input: r#"func.func @full_example() {
  %neg14fp8 = arith.constant -1.4 : f8E4M3FN
  %abs = math.absf %neg14fp8 : f8E4M3FN

  %twof8E8M0FNU = arith.constant 2.0 : f8E8M0FNU
  %fourf8E8M0FNU = arith.constant 4.0 : f8E8M0FNU
  %eightf8E8M0FNU = arith.constant 8.0 : f8E8M0FNU
  %fma = math.fma %fourf8E8M0FNU, %twof8E8M0FNU, %eightf8E8M0FNU : f8E8M0FNU

  %isinf = math.isinf %neg14fp8 : f8E4M3FN
  %isnan = math.isnan %neg14fp8 : f8E4M3FN
  %isnormal = math.isnormal %neg14fp8 : f8E4M3FN
  %isfinite = math.isfinite %neg14fp8 : f8E4M3FN

  return
}
"#,
            custom: r#"module {
  func.func @full_example() {
    %cst = arith.constant -1.375000e+00 : f8E4M3FN
    %0 = math.absf %cst : f8E4M3FN
    %cst_0 = arith.constant 2.000000e+00 : f8E8M0FNU
    %cst_1 = arith.constant 4.000000e+00 : f8E8M0FNU
    %cst_2 = arith.constant 8.000000e+00 : f8E8M0FNU
    %1 = math.fma %cst_1, %cst_0, %cst_2 : f8E8M0FNU
    %2 = math.isinf %cst : f8E4M3FN
    %3 = math.isnan %cst : f8E4M3FN
    %4 = math.isnormal %cst : f8E4M3FN
    %5 = math.isfinite %cst : f8E4M3FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "full_example"}> ({
    %0 = "arith.constant"() <{value = -1.375000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %1 = "math.absf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    %2 = "arith.constant"() <{value = 2.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %3 = "arith.constant"() <{value = 4.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %4 = "arith.constant"() <{value = 8.000000e+00 : f8E8M0FNU}> : () -> f8E8M0FNU
    %5 = "math.fma"(%3, %2, %4) <{fastmath = #arith.fastmath<none>}> : (f8E8M0FNU, f8E8M0FNU, f8E8M0FNU) -> f8E8M0FNU
    %6 = "math.isinf"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %7 = "math.isnan"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %8 = "math.isnormal"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    %9 = "math.isfinite"(%0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept math_dialect_cover_0 {
            input: r#"module attributes { spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>> } {

func.func @float32_unary_scalar(%arg0: f32) {
  %0 = math.atan %arg0 : f32
  %1 = math.cos %arg0 : f32
  %2 = math.exp %arg0 : f32
  %3 = math.expm1 %arg0 : f32
  %4 = math.log %arg0 : f32
  %5 = math.log1p %arg0 : f32
  %6 = math.log2 %arg0 : f32
  %7 = math.log10 %arg0 : f32
  %exp2_scalar = math.exp2 %arg0 : f32
  %8 = math.roundeven %arg0 : f32
  %9 = math.rsqrt %arg0 : f32
  %10 = math.sqrt %arg0 : f32
  %11 = math.tanh %arg0 : f32
  %12 = math.sin %arg0 : f32
  %13 = math.absf %arg0 : f32
  %14 = math.ceil %arg0 : f32
  %15 = math.floor %arg0 : f32
  %16 = math.erf %arg0 : f32
  %erfc = math.erfc %arg0 : f32
  %17 = math.round %arg0 : f32
  %18 = math.tan %arg0 : f32
  %19 = math.asin %arg0 : f32
  %20 = math.acos %arg0 : f32
  %21 = math.sinh %arg0 : f32
  %22 = math.cosh %arg0 : f32
  %23 = math.asinh %arg0 : f32
  %24 = math.acosh %arg0 : f32
  %25 = math.atanh %arg0 : f32
  %26 = math.trunc %arg0 : f32
  %27 = math.cbrt %arg0 : f32
  return
}

func.func @float32_unary_vector(%arg0: vector<3xf32>) {
  %0 = math.atan %arg0 : vector<3xf32>
  %1 = math.cos %arg0 : vector<3xf32>
  %2 = math.exp %arg0 : vector<3xf32>
  %3 = math.expm1 %arg0 : vector<3xf32>
  %4 = math.log %arg0 : vector<3xf32>
  %5 = math.log1p %arg0 : vector<3xf32>
  %6 = math.log2 %arg0 : vector<3xf32>
  %7 = math.log10 %arg0 : vector<3xf32>
  %exp2_vec = math.exp2 %arg0 : vector<3xf32>
  %8 = math.roundeven %arg0 : vector<3xf32>
  %9 = math.rsqrt %arg0 : vector<3xf32>
  %10 = math.sqrt %arg0 : vector<3xf32>
  %11 = math.tanh %arg0 : vector<3xf32>
  %12 = math.sin %arg0 : vector<3xf32>
  %13 = math.tan %arg0 : vector<3xf32>
  %14 = math.asin %arg0 : vector<3xf32>
  %15 = math.acos %arg0 : vector<3xf32>
  %16 = math.sinh %arg0 : vector<3xf32>
  %17 = math.cosh %arg0 : vector<3xf32>
  %18 = math.asinh %arg0 : vector<3xf32>
  %19 = math.acosh %arg0 : vector<3xf32>
  %20 = math.atanh %arg0 : vector<3xf32>
  %21 = math.trunc %arg0 : vector<3xf32>
  return
}

func.func @float32_binary_scalar(%lhs: f32, %rhs: f32) {
  %0 = math.atan2 %lhs, %rhs : f32
  %1 = math.powf %lhs, %rhs : f32
  return
}

func.func @float32_binary_vector(%lhs: vector<4xf32>, %rhs: vector<4xf32>) {
  %0 = math.atan2 %lhs, %rhs : vector<4xf32>
  %1 = math.powf %lhs, %rhs : vector<4xf32>
  return
}

func.func @fpowi_scalar(%base: f32, %power: i32) -> f32 {
  %0 = math.fpowi %base, %power : f32, i32
  return %0 : f32
}

func.func @fpowi_vector(%base: vector<4xf32>, %power: vector<4xi32>) -> vector<4xf32> {
  %0 = math.fpowi %base, %power : vector<4xf32>, vector<4xi32>
  return %0 : vector<4xf32>
}

func.func @float32_ternary_scalar(%a: f32, %b: f32, %c: f32) {
  %0 = math.fma %a, %b, %c : f32
  return
}

func.func @float32_ternary_vector(%a: vector<4xf32>, %b: vector<4xf32>,
                            %c: vector<4xf32>) {
  %0 = math.fma %a, %b, %c : vector<4xf32>
  return
}

func.func @int_unary(%arg0: i32) {
  %0 = math.absi %arg0 : i32
  %1 = math.ctlz %arg0 : i32
  return
}

func.func @int_unary_vector(%arg0: vector<2xi32>) {
  %0 = math.ctlz %arg0 : vector<2xi32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>>} {
  func.func @float32_unary_scalar(%arg0: f32) {
    %0 = math.atan %arg0 : f32
    %1 = math.cos %arg0 : f32
    %2 = math.exp %arg0 : f32
    %3 = math.expm1 %arg0 : f32
    %4 = math.log %arg0 : f32
    %5 = math.log1p %arg0 : f32
    %6 = math.log2 %arg0 : f32
    %7 = math.log10 %arg0 : f32
    %8 = math.exp2 %arg0 : f32
    %9 = math.roundeven %arg0 : f32
    %10 = math.rsqrt %arg0 : f32
    %11 = math.sqrt %arg0 : f32
    %12 = math.tanh %arg0 : f32
    %13 = math.sin %arg0 : f32
    %14 = math.absf %arg0 : f32
    %15 = math.ceil %arg0 : f32
    %16 = math.floor %arg0 : f32
    %17 = math.erf %arg0 : f32
    %18 = math.erfc %arg0 : f32
    %19 = math.round %arg0 : f32
    %20 = math.tan %arg0 : f32
    %21 = math.asin %arg0 : f32
    %22 = math.acos %arg0 : f32
    %23 = math.sinh %arg0 : f32
    %24 = math.cosh %arg0 : f32
    %25 = math.asinh %arg0 : f32
    %26 = math.acosh %arg0 : f32
    %27 = math.atanh %arg0 : f32
    %28 = math.trunc %arg0 : f32
    %29 = math.cbrt %arg0 : f32
    return
  }
  func.func @float32_unary_vector(%arg0: vector<3xf32>) {
    %0 = math.atan %arg0 : vector<3xf32>
    %1 = math.cos %arg0 : vector<3xf32>
    %2 = math.exp %arg0 : vector<3xf32>
    %3 = math.expm1 %arg0 : vector<3xf32>
    %4 = math.log %arg0 : vector<3xf32>
    %5 = math.log1p %arg0 : vector<3xf32>
    %6 = math.log2 %arg0 : vector<3xf32>
    %7 = math.log10 %arg0 : vector<3xf32>
    %8 = math.exp2 %arg0 : vector<3xf32>
    %9 = math.roundeven %arg0 : vector<3xf32>
    %10 = math.rsqrt %arg0 : vector<3xf32>
    %11 = math.sqrt %arg0 : vector<3xf32>
    %12 = math.tanh %arg0 : vector<3xf32>
    %13 = math.sin %arg0 : vector<3xf32>
    %14 = math.tan %arg0 : vector<3xf32>
    %15 = math.asin %arg0 : vector<3xf32>
    %16 = math.acos %arg0 : vector<3xf32>
    %17 = math.sinh %arg0 : vector<3xf32>
    %18 = math.cosh %arg0 : vector<3xf32>
    %19 = math.asinh %arg0 : vector<3xf32>
    %20 = math.acosh %arg0 : vector<3xf32>
    %21 = math.atanh %arg0 : vector<3xf32>
    %22 = math.trunc %arg0 : vector<3xf32>
    return
  }
  func.func @float32_binary_scalar(%arg0: f32, %arg1: f32) {
    %0 = math.atan2 %arg0, %arg1 : f32
    %1 = math.powf %arg0, %arg1 : f32
    return
  }
  func.func @float32_binary_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) {
    %0 = math.atan2 %arg0, %arg1 : vector<4xf32>
    %1 = math.powf %arg0, %arg1 : vector<4xf32>
    return
  }
  func.func @fpowi_scalar(%arg0: f32, %arg1: i32) -> f32 {
    %0 = math.fpowi %arg0, %arg1 : f32, i32
    return %0 : f32
  }
  func.func @fpowi_vector(%arg0: vector<4xf32>, %arg1: vector<4xi32>) -> vector<4xf32> {
    %0 = math.fpowi %arg0, %arg1 : vector<4xf32>, vector<4xi32>
    return %0 : vector<4xf32>
  }
  func.func @float32_ternary_scalar(%arg0: f32, %arg1: f32, %arg2: f32) {
    %0 = math.fma %arg0, %arg1, %arg2 : f32
    return
  }
  func.func @float32_ternary_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) {
    %0 = math.fma %arg0, %arg1, %arg2 : vector<4xf32>
    return
  }
  func.func @int_unary(%arg0: i32) {
    %0 = math.absi %arg0 : i32
    %1 = math.ctlz %arg0 : i32
    return
  }
  func.func @int_unary_vector(%arg0: vector<2xi32>) {
    %0 = math.ctlz %arg0 : vector<2xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "float32_unary_scalar"}> ({
  ^bb0(%arg17: f32):
    %34 = "math.atan"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %35 = "math.cos"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %36 = "math.exp"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %37 = "math.expm1"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %38 = "math.log"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %39 = "math.log1p"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %40 = "math.log2"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %41 = "math.log10"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %42 = "math.exp2"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %43 = "math.roundeven"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %44 = "math.rsqrt"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %45 = "math.sqrt"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %46 = "math.tanh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %47 = "math.sin"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %48 = "math.absf"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %49 = "math.ceil"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %50 = "math.floor"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %51 = "math.erf"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %52 = "math.erfc"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %53 = "math.round"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %54 = "math.tan"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %55 = "math.asin"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %56 = "math.acos"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %57 = "math.sinh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %58 = "math.cosh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %59 = "math.asinh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %60 = "math.acosh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %61 = "math.atanh"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %62 = "math.trunc"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %63 = "math.cbrt"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "float32_unary_vector"}> ({
  ^bb0(%arg16: vector<3xf32>):
    %11 = "math.atan"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %12 = "math.cos"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %13 = "math.exp"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %14 = "math.expm1"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %15 = "math.log"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %16 = "math.log1p"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %17 = "math.log2"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %18 = "math.log10"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %19 = "math.exp2"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %20 = "math.roundeven"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %21 = "math.rsqrt"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %22 = "math.sqrt"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %23 = "math.tanh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %24 = "math.sin"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %25 = "math.tan"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %26 = "math.asin"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %27 = "math.acos"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %28 = "math.sinh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %29 = "math.cosh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %30 = "math.asinh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %31 = "math.acosh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %32 = "math.atanh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %33 = "math.trunc"(%arg16) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "float32_binary_scalar"}> ({
  ^bb0(%arg14: f32, %arg15: f32):
    %9 = "math.atan2"(%arg14, %arg15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %10 = "math.powf"(%arg14, %arg15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "float32_binary_vector"}> ({
  ^bb0(%arg12: vector<4xf32>, %arg13: vector<4xf32>):
    %7 = "math.atan2"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %8 = "math.powf"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "fpowi_scalar"}> ({
  ^bb0(%arg10: f32, %arg11: i32):
    %6 = "math.fpowi"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, i32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xi32>) -> vector<4xf32>, sym_name = "fpowi_vector"}> ({
  ^bb0(%arg8: vector<4xf32>, %arg9: vector<4xi32>):
    %5 = "math.fpowi"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xi32>) -> vector<4xf32>
    "func.return"(%5) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, f32) -> (), sym_name = "float32_ternary_scalar"}> ({
  ^bb0(%arg5: f32, %arg6: f32, %arg7: f32):
    %4 = "math.fma"(%arg5, %arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> (), sym_name = "float32_ternary_vector"}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: vector<4xf32>, %arg4: vector<4xf32>):
    %3 = "math.fma"(%arg2, %arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "int_unary"}> ({
  ^bb0(%arg1: i32):
    %1 = "math.absi"(%arg1) : (i32) -> i32
    %2 = "math.ctlz"(%arg1) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> (), sym_name = "int_unary_vector"}> ({
  ^bb0(%arg0: vector<2xi32>):
    %0 = "math.ctlz"(%arg0) : (vector<2xi32>) -> vector<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept math_dialect_cover_1 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>
} {

func.func @float32_unary_scalar(%arg0: f32) {
  %0 = math.atan %arg0 : f32
  %1 = math.cos %arg0 : f32
  %2 = math.exp %arg0 : f32
  %exp2 = math.exp2 %arg0 : f32
  %3 = math.expm1 %arg0 : f32
  %4 = math.log %arg0 : f32
  %5 = math.log1p %arg0 : f32
  %6 = math.log2 %arg0 : f32
  %7 = math.log10 %arg0 : f32
  %8 = math.roundeven %arg0 : f32
  %9 = math.rsqrt %arg0 : f32
  %10 = math.sqrt %arg0 : f32
  %11 = math.tanh %arg0 : f32
  %12 = math.sin %arg0 : f32
  %13 = math.absf %arg0 : f32
  %14 = math.ceil %arg0 : f32
  %15 = math.floor %arg0 : f32
  %16 = math.tan %arg0 : f32
  %17 = math.asin %arg0 : f32
  %18 = math.acos %arg0 : f32
  %19 = math.sinh %arg0 : f32
  %20 = math.cosh %arg0 : f32
  %21 = math.asinh %arg0 : f32
  %22 = math.acosh %arg0 : f32
  %23 = math.atanh %arg0 : f32
  %24 = math.trunc %arg0 : f32
  return
}

func.func @float32_unary_vector(%arg0: vector<3xf32>) {
  %0 = math.atan %arg0 : vector<3xf32>
  %1 = math.cos %arg0 : vector<3xf32>
  %2 = math.exp %arg0 : vector<3xf32>
  %exp2 = math.exp2 %arg0 : vector<3xf32>
  %3 = math.expm1 %arg0 : vector<3xf32>
  %4 = math.log %arg0 : vector<3xf32>
  %5 = math.log1p %arg0 : vector<3xf32>
  %6 = math.log2 %arg0 : vector<3xf32>
  %7 = math.log10 %arg0 : vector<3xf32>
  %8 = math.roundeven %arg0 : vector<3xf32>
  %9 = math.rsqrt %arg0 : vector<3xf32>
  %10 = math.sqrt %arg0 : vector<3xf32>
  %11 = math.tanh %arg0 : vector<3xf32>
  %12 = math.sin %arg0 : vector<3xf32>
  %13 = math.tan %arg0 : vector<3xf32>
  %14 = math.asin %arg0 : vector<3xf32>
  %15 = math.acos %arg0 : vector<3xf32>
  %16 = math.sinh %arg0 : vector<3xf32>
  %17 = math.cosh %arg0 : vector<3xf32>
  %18 = math.asinh %arg0 : vector<3xf32>
  %19 = math.acosh %arg0 : vector<3xf32>
  %20 = math.atanh %arg0 : vector<3xf32>
  %21 = math.trunc %arg0 : vector<3xf32>
  return
}

func.func @float32_ternary_scalar(%a: f32, %b: f32, %c: f32) {
  %0 = math.fma %a, %b, %c : f32
  return
}

func.func @float32_ternary_vector(%a: vector<4xf32>, %b: vector<4xf32>,
                            %c: vector<4xf32>) {
  %0 = math.fma %a, %b, %c : vector<4xf32>
  return
}

func.func @float32_binary_scalar(%lhs: f32, %rhs: f32) {
  %0 = math.atan2 %lhs, %rhs : f32
  return
}

func.func @float32_binary_vector(%lhs: vector<3xf32>, %rhs: vector<3xf32>) {
  %0 = math.atan2 %lhs, %rhs : vector<3xf32>
  return
}

func.func @float32_clamp_scalar(%value: f32, %min: f32, %max: f32) {
  %0 = math.clampf %value to [%min, %max] : f32
  return
}

func.func @float32_clamp_vector(%value: vector<4xf32>, %min: vector<4xf32>,
                                %max: vector<4xf32>) {
  %0 = math.clampf %value to [%min, %max] : vector<4xf32>
  return
}

func.func @int_unary(%arg0: i32) {
  %0 = math.absi %arg0 : i32
  return
}

func.func @ctlz_scalar(%val: i32) -> i32 {
  %0 = math.ctlz %val : i32
  return %0 : i32
}

func.func @ctlz_vector1(%val: vector<1xi32>) -> vector<1xi32> {
  %0 = math.ctlz %val : vector<1xi32>
  return %0 : vector<1xi32>
}

func.func @ctlz_vector2(%val: vector<2xi32>) -> vector<2xi32> {
  %0 = math.ctlz %val : vector<2xi32>
  return %0 : vector<2xi32>
}

func.func @cttz_scalar(%val: i32) -> i32 {
  %0 = math.cttz %val : i32
  return %0 : i32
}

func.func @cttz_vector(%val: vector<2xi32>) -> vector<2xi32> {
  %0 = math.cttz %val : vector<2xi32>
  return %0 : vector<2xi32>
}

// Dynamic exponent: exp(y * log(x)); yields NaN for x<0.
func.func @powf_scalar(%lhs: f32, %rhs: f32) -> f32 {
  %0 = math.powf %lhs, %rhs : f32
  return %0: f32
}

func.func @powf_vector(%lhs: vector<4xf32>, %rhs: vector<4xf32>) -> vector<4xf32> {
  %0 = math.powf %lhs, %rhs : vector<4xf32>
  return %0: vector<4xf32>
}

// Constant odd integer exponent: parity is known statically, so the lowering
// drops the runtime FToS/BitwiseAnd/IEqual/LogicalAnd parity computation.
func.func @powf_const_odd_int_exp(%lhs: f32) -> f32 {
  %c = arith.constant 3.0 : f32
  %0 = math.powf %lhs, %c : f32
  return %0: f32
}

// Constant even integer exponent: result is non-negative, no select needed.
func.func @powf_const_even_int_exp(%lhs: f32) -> f32 {
  %c = arith.constant 4.0 : f32
  %0 = math.powf %lhs, %c : f32
  return %0: f32
}

// Constant non-integer exponent: falls into the dynamic exp(y*log(x)) path.
func.func @powf_const_frac_exp(%lhs: f32) -> f32 {
  %c = arith.constant 2.5 : f32
  %0 = math.powf %lhs, %c : f32
  return %0: f32
}

// Splat constant odd integer-valued vector exponent: uniform odd parity.
func.func @powf_const_odd_int_exp_vector(%lhs: vector<4xf32>) -> vector<4xf32> {
  %c = arith.constant dense<3.0> : vector<4xf32>
  %0 = math.powf %lhs, %c : vector<4xf32>
  return %0: vector<4xf32>
}

// Mixed-parity constant integer-valued vector exponent: per-element odd-mask
// constant is materialized and AND-ed with lhs<0.
func.func @powf_const_mixed_int_exp_vector(%lhs: vector<4xf32>) -> vector<4xf32> {
  %c = arith.constant dense<[3.0, 2.0, 5.0, 4.0]> : vector<4xf32>
  %0 = math.powf %lhs, %c : vector<4xf32>
  return %0: vector<4xf32>
}

func.func @fpowi_scalar(%base: f32, %power: i32) -> f32 {
  %0 = math.fpowi %base, %power : f32, i32
  return %0 : f32
}

func.func @fpowi_vector(%base: vector<4xf32>, %power: vector<4xi32>) -> vector<4xf32> {
  %0 = math.fpowi %base, %power : vector<4xf32>, vector<4xi32>
  return %0 : vector<4xf32>
}

func.func @round_scalar(%x: f32) -> f32 {
  %0 = math.round %x : f32
  return %0: f32
}

func.func @round_vector(%x: vector<4xf32>) -> vector<4xf32> {
  %0 = math.round %x : vector<4xf32>
  return %0: vector<4xf32>
}

// Unit dimensional vectors are converted to scalars by inserting
// unrealized_conversion_cast's.
//
func.func @round_vector_unit_dim(%x: vector<1xf32>) -> vector<1xf32> {
  %0 = math.round %x : vector<1xf32>
  return %0: vector<1xf32>
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} {
  func.func @float32_unary_scalar(%arg0: f32) {
    %0 = math.atan %arg0 : f32
    %1 = math.cos %arg0 : f32
    %2 = math.exp %arg0 : f32
    %3 = math.exp2 %arg0 : f32
    %4 = math.expm1 %arg0 : f32
    %5 = math.log %arg0 : f32
    %6 = math.log1p %arg0 : f32
    %7 = math.log2 %arg0 : f32
    %8 = math.log10 %arg0 : f32
    %9 = math.roundeven %arg0 : f32
    %10 = math.rsqrt %arg0 : f32
    %11 = math.sqrt %arg0 : f32
    %12 = math.tanh %arg0 : f32
    %13 = math.sin %arg0 : f32
    %14 = math.absf %arg0 : f32
    %15 = math.ceil %arg0 : f32
    %16 = math.floor %arg0 : f32
    %17 = math.tan %arg0 : f32
    %18 = math.asin %arg0 : f32
    %19 = math.acos %arg0 : f32
    %20 = math.sinh %arg0 : f32
    %21 = math.cosh %arg0 : f32
    %22 = math.asinh %arg0 : f32
    %23 = math.acosh %arg0 : f32
    %24 = math.atanh %arg0 : f32
    %25 = math.trunc %arg0 : f32
    return
  }
  func.func @float32_unary_vector(%arg0: vector<3xf32>) {
    %0 = math.atan %arg0 : vector<3xf32>
    %1 = math.cos %arg0 : vector<3xf32>
    %2 = math.exp %arg0 : vector<3xf32>
    %3 = math.exp2 %arg0 : vector<3xf32>
    %4 = math.expm1 %arg0 : vector<3xf32>
    %5 = math.log %arg0 : vector<3xf32>
    %6 = math.log1p %arg0 : vector<3xf32>
    %7 = math.log2 %arg0 : vector<3xf32>
    %8 = math.log10 %arg0 : vector<3xf32>
    %9 = math.roundeven %arg0 : vector<3xf32>
    %10 = math.rsqrt %arg0 : vector<3xf32>
    %11 = math.sqrt %arg0 : vector<3xf32>
    %12 = math.tanh %arg0 : vector<3xf32>
    %13 = math.sin %arg0 : vector<3xf32>
    %14 = math.tan %arg0 : vector<3xf32>
    %15 = math.asin %arg0 : vector<3xf32>
    %16 = math.acos %arg0 : vector<3xf32>
    %17 = math.sinh %arg0 : vector<3xf32>
    %18 = math.cosh %arg0 : vector<3xf32>
    %19 = math.asinh %arg0 : vector<3xf32>
    %20 = math.acosh %arg0 : vector<3xf32>
    %21 = math.atanh %arg0 : vector<3xf32>
    %22 = math.trunc %arg0 : vector<3xf32>
    return
  }
  func.func @float32_ternary_scalar(%arg0: f32, %arg1: f32, %arg2: f32) {
    %0 = math.fma %arg0, %arg1, %arg2 : f32
    return
  }
  func.func @float32_ternary_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) {
    %0 = math.fma %arg0, %arg1, %arg2 : vector<4xf32>
    return
  }
  func.func @float32_binary_scalar(%arg0: f32, %arg1: f32) {
    %0 = math.atan2 %arg0, %arg1 : f32
    return
  }
  func.func @float32_binary_vector(%arg0: vector<3xf32>, %arg1: vector<3xf32>) {
    %0 = math.atan2 %arg0, %arg1 : vector<3xf32>
    return
  }
  func.func @float32_clamp_scalar(%arg0: f32, %arg1: f32, %arg2: f32) {
    %0 = math.clampf %arg0 to [%arg1, %arg2] : f32
    return
  }
  func.func @float32_clamp_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) {
    %0 = math.clampf %arg0 to [%arg1, %arg2] : vector<4xf32>
    return
  }
  func.func @int_unary(%arg0: i32) {
    %0 = math.absi %arg0 : i32
    return
  }
  func.func @ctlz_scalar(%arg0: i32) -> i32 {
    %0 = math.ctlz %arg0 : i32
    return %0 : i32
  }
  func.func @ctlz_vector1(%arg0: vector<1xi32>) -> vector<1xi32> {
    %0 = math.ctlz %arg0 : vector<1xi32>
    return %0 : vector<1xi32>
  }
  func.func @ctlz_vector2(%arg0: vector<2xi32>) -> vector<2xi32> {
    %0 = math.ctlz %arg0 : vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @cttz_scalar(%arg0: i32) -> i32 {
    %0 = math.cttz %arg0 : i32
    return %0 : i32
  }
  func.func @cttz_vector(%arg0: vector<2xi32>) -> vector<2xi32> {
    %0 = math.cttz %arg0 : vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @powf_scalar(%arg0: f32, %arg1: f32) -> f32 {
    %0 = math.powf %arg0, %arg1 : f32
    return %0 : f32
  }
  func.func @powf_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) -> vector<4xf32> {
    %0 = math.powf %arg0, %arg1 : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @powf_const_odd_int_exp(%arg0: f32) -> f32 {
    %cst = arith.constant 3.000000e+00 : f32
    %0 = math.powf %arg0, %cst : f32
    return %0 : f32
  }
  func.func @powf_const_even_int_exp(%arg0: f32) -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.powf %arg0, %cst : f32
    return %0 : f32
  }
  func.func @powf_const_frac_exp(%arg0: f32) -> f32 {
    %cst = arith.constant 2.500000e+00 : f32
    %0 = math.powf %arg0, %cst : f32
    return %0 : f32
  }
  func.func @powf_const_odd_int_exp_vector(%arg0: vector<4xf32>) -> vector<4xf32> {
    %cst = arith.constant dense<3.000000e+00> : vector<4xf32>
    %0 = math.powf %arg0, %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @powf_const_mixed_int_exp_vector(%arg0: vector<4xf32>) -> vector<4xf32> {
    %cst = arith.constant dense<[3.000000e+00, 2.000000e+00, 5.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.powf %arg0, %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @fpowi_scalar(%arg0: f32, %arg1: i32) -> f32 {
    %0 = math.fpowi %arg0, %arg1 : f32, i32
    return %0 : f32
  }
  func.func @fpowi_vector(%arg0: vector<4xf32>, %arg1: vector<4xi32>) -> vector<4xf32> {
    %0 = math.fpowi %arg0, %arg1 : vector<4xf32>, vector<4xi32>
    return %0 : vector<4xf32>
  }
  func.func @round_scalar(%arg0: f32) -> f32 {
    %0 = math.round %arg0 : f32
    return %0 : f32
  }
  func.func @round_vector(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = math.round %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @round_vector_unit_dim(%arg0: vector<1xf32>) -> vector<1xf32> {
    %0 = math.round %arg0 : vector<1xf32>
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "float32_unary_scalar"}> ({
  ^bb0(%arg39: f32):
    %52 = "math.atan"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %53 = "math.cos"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %54 = "math.exp"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %55 = "math.exp2"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %56 = "math.expm1"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %57 = "math.log"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %58 = "math.log1p"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %59 = "math.log2"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %60 = "math.log10"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %61 = "math.roundeven"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %62 = "math.rsqrt"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %63 = "math.sqrt"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %64 = "math.tanh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %65 = "math.sin"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %66 = "math.absf"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %67 = "math.ceil"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %68 = "math.floor"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %69 = "math.tan"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %70 = "math.asin"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %71 = "math.acos"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %72 = "math.sinh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %73 = "math.cosh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %74 = "math.asinh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %75 = "math.acosh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %76 = "math.atanh"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %77 = "math.trunc"(%arg39) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "float32_unary_vector"}> ({
  ^bb0(%arg38: vector<3xf32>):
    %29 = "math.atan"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %30 = "math.cos"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %31 = "math.exp"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %32 = "math.exp2"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %33 = "math.expm1"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %34 = "math.log"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %35 = "math.log1p"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %36 = "math.log2"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %37 = "math.log10"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %38 = "math.roundeven"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %39 = "math.rsqrt"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %40 = "math.sqrt"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %41 = "math.tanh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %42 = "math.sin"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %43 = "math.tan"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %44 = "math.asin"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %45 = "math.acos"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %46 = "math.sinh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %47 = "math.cosh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %48 = "math.asinh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %49 = "math.acosh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %50 = "math.atanh"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    %51 = "math.trunc"(%arg38) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, f32) -> (), sym_name = "float32_ternary_scalar"}> ({
  ^bb0(%arg35: f32, %arg36: f32, %arg37: f32):
    %28 = "math.fma"(%arg35, %arg36, %arg37) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> (), sym_name = "float32_ternary_vector"}> ({
  ^bb0(%arg32: vector<4xf32>, %arg33: vector<4xf32>, %arg34: vector<4xf32>):
    %27 = "math.fma"(%arg32, %arg33, %arg34) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "float32_binary_scalar"}> ({
  ^bb0(%arg30: f32, %arg31: f32):
    %26 = "math.atan2"(%arg30, %arg31) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>, vector<3xf32>) -> (), sym_name = "float32_binary_vector"}> ({
  ^bb0(%arg28: vector<3xf32>, %arg29: vector<3xf32>):
    %25 = "math.atan2"(%arg28, %arg29) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>, vector<3xf32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, f32) -> (), sym_name = "float32_clamp_scalar"}> ({
  ^bb0(%arg25: f32, %arg26: f32, %arg27: f32):
    %24 = "math.clampf"(%arg25, %arg26, %arg27) <{fastmath = #arith.fastmath<none>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> (), sym_name = "float32_clamp_vector"}> ({
  ^bb0(%arg22: vector<4xf32>, %arg23: vector<4xf32>, %arg24: vector<4xf32>):
    %23 = "math.clampf"(%arg22, %arg23, %arg24) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "int_unary"}> ({
  ^bb0(%arg21: i32):
    %22 = "math.absi"(%arg21) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "ctlz_scalar"}> ({
  ^bb0(%arg20: i32):
    %21 = "math.ctlz"(%arg20) : (i32) -> i32
    "func.return"(%21) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xi32>) -> vector<1xi32>, sym_name = "ctlz_vector1"}> ({
  ^bb0(%arg19: vector<1xi32>):
    %20 = "math.ctlz"(%arg19) : (vector<1xi32>) -> vector<1xi32>
    "func.return"(%20) : (vector<1xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "ctlz_vector2"}> ({
  ^bb0(%arg18: vector<2xi32>):
    %19 = "math.ctlz"(%arg18) : (vector<2xi32>) -> vector<2xi32>
    "func.return"(%19) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "cttz_scalar"}> ({
  ^bb0(%arg17: i32):
    %18 = "math.cttz"(%arg17) : (i32) -> i32
    "func.return"(%18) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "cttz_vector"}> ({
  ^bb0(%arg16: vector<2xi32>):
    %17 = "math.cttz"(%arg16) : (vector<2xi32>) -> vector<2xi32>
    "func.return"(%17) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "powf_scalar"}> ({
  ^bb0(%arg14: f32, %arg15: f32):
    %16 = "math.powf"(%arg14, %arg15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%16) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "powf_vector"}> ({
  ^bb0(%arg12: vector<4xf32>, %arg13: vector<4xf32>):
    %15 = "math.powf"(%arg12, %arg13) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%15) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "powf_const_odd_int_exp"}> ({
  ^bb0(%arg11: f32):
    %13 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %14 = "math.powf"(%arg11, %13) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%14) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "powf_const_even_int_exp"}> ({
  ^bb0(%arg10: f32):
    %11 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %12 = "math.powf"(%arg10, %11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%12) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "powf_const_frac_exp"}> ({
  ^bb0(%arg9: f32):
    %9 = "arith.constant"() <{value = 2.500000e+00 : f32}> : () -> f32
    %10 = "math.powf"(%arg9, %9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%10) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "powf_const_odd_int_exp_vector"}> ({
  ^bb0(%arg8: vector<4xf32>):
    %7 = "arith.constant"() <{value = dense<3.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %8 = "math.powf"(%arg8, %7) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%8) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "powf_const_mixed_int_exp_vector"}> ({
  ^bb0(%arg7: vector<4xf32>):
    %5 = "arith.constant"() <{value = dense<[3.000000e+00, 2.000000e+00, 5.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %6 = "math.powf"(%arg7, %5) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%6) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "fpowi_scalar"}> ({
  ^bb0(%arg5: f32, %arg6: i32):
    %4 = "math.fpowi"(%arg5, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, i32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4xi32>) -> vector<4xf32>, sym_name = "fpowi_vector"}> ({
  ^bb0(%arg3: vector<4xf32>, %arg4: vector<4xi32>):
    %3 = "math.fpowi"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xi32>) -> vector<4xf32>
    "func.return"(%3) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "round_scalar"}> ({
  ^bb0(%arg2: f32):
    %2 = "math.round"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "round_vector"}> ({
  ^bb0(%arg1: vector<4xf32>):
    %1 = "math.round"(%arg1) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>) -> vector<1xf32>, sym_name = "round_vector_unit_dim"}> ({
  ^bb0(%arg0: vector<1xf32>):
    %0 = "math.round"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<1xf32>) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept math_dialect_cover_2 {
            input: r#"func.func @ceil_fold() -> f32 {
  %c = arith.constant 0.3 : f32
  %r = math.ceil %c : f32
  return %r : f32
}

func.func @ceil_fold2() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.ceil %c : f32
  return %r : f32
}

func.func @log2_fold() -> f32 {
  %c = arith.constant 4.0 : f32
  %r = math.log2 %c : f32
  return %r : f32
}

func.func @log2_fold2() -> f32 {
  %c = arith.constant 0.0 : f32
  %r = math.log2 %c : f32
  return %r : f32
}

func.func @log2_nofold2() -> f32 {
  %c = arith.constant -1.0 : f32
  %r = math.log2 %c : f32
  return %r : f32
}

func.func @log2_fold_64() -> f64 {
  %c = arith.constant 4.0 : f64
  %r = math.log2 %c : f64
  return %r : f64
}

func.func @log2_fold2_64() -> f64 {
  %c = arith.constant 0.0 : f64
  %r = math.log2 %c : f64
  return %r : f64
}

func.func @log2_nofold2_64() -> f64 {
  %c = arith.constant -1.0 : f64
  %r = math.log2 %c : f64
  return %r : f64
}

func.func @log2_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %0 = math.log2 %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @powf_fold() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.powf %c, %c : f32
  return %r : f32
}

func.func @powf_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %v2 = arith.constant dense<[2.0, 2.0, 2.0, 2.0]> : vector<4xf32>
  %0 = math.powf %v1, %v2 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @rsqrt_fold() -> f32 {
  %c = arith.constant 4.0 : f32
  %r = math.rsqrt %c : f32
  return %r : f32
}

func.func @rsqrt_fold_vec() -> (vector<2xf32>) {
  %v1 = arith.constant dense<[1.0, 4.0]> : vector<2xf32>
  %0 = math.rsqrt %v1 : vector<2xf32>
  return %0 : vector<2xf32>
}

func.func @rsqrt_poison() -> f32 {
  %0 = ub.poison : f32
  %1 = math.rsqrt %0 : f32
  return %1 : f32
}

func.func @sqrt_fold() -> f32 {
  %c = arith.constant 4.0 : f32
  %r = math.sqrt %c : f32
  return %r : f32
}

func.func @sqrt_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %0 = math.sqrt %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @abs_fold() -> f32 {
  %c = arith.constant -4.0 : f32
  %r = math.absf %c : f32
  return %r : f32
}

func.func @copysign_fold() -> f32 {
  %c1 = arith.constant 4.0 : f32
  %c2 = arith.constant -9.0 : f32
  %r = math.copysign %c1, %c2 : f32
  return %r : f32
}

func.func @ctlz_fold1() -> i32 {
  %c = arith.constant 1 : i32
  %r = math.ctlz %c : i32
  return %r : i32
}

func.func @ctlz_fold2() -> i8 {
  %c = arith.constant 1 : i8
  %r = math.ctlz %c : i8
  return %r : i8
}

func.func @cttz_fold() -> i32 {
  %c = arith.constant 256 : i32
  %r = math.cttz %c : i32
  return %r : i32
}

func.func @ctpop_fold() -> i32 {
  %c = arith.constant 0xFF0000FF : i32
  %r = math.ctpop %c : i32
  return %r : i32
}

func.func @log10_fold() -> f32 {
  %c = arith.constant 100.0 : f32
  %r = math.log10 %c : f32
  return %r : f32
}

func.func @log10_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 10.0, 100.0, 200.0]> : vector<4xf32>
  %0 = math.log10 %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @log1p_fold() -> f32 {
  %c = arith.constant 17.0 : f32
  %r = math.log1p %c : f32
  return %r : f32
}

func.func @log1p_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[3.0, 5.0, 7.0, 11.0]> : vector<4xf32>
  %0 = math.log1p %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @log_fold() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.log %c : f32
  return %r : f32
}

func.func @log_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %0 = math.log %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @exp_fold() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.exp %c : f32
  return %r : f32
}

func.func @exp_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %0 = math.exp %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @exp2_fold() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.exp2 %c : f32
  return %r : f32
}

func.func @exp2_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[1.0, 2.0, 3.0, 4.0]> : vector<4xf32>
  %0 = math.exp2 %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @expm1_fold() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.expm1 %c : f32
  return %r : f32
}

func.func @expm1_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.expm1 %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}


func.func @tan_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.tan %c : f32
  return %r : f32
}

func.func @tan_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.tan %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @tanh_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.tanh %c : f32
  return %r : f32
}

func.func @tanh_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.tanh %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @atan_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.atan %c : f32
  return %r : f32
}

func.func @atan_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.atan %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @atan2_fold() -> f32 {
  %c1 = arith.constant 0.0 : f32
  %c2 = arith.constant 1.0 : f32
  %r = math.atan2 %c1, %c2 : f32
  return %r : f32
}

func.func @atan2_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 0.0, 1.0, 1.0]> : vector<4xf32>
  %v2 = arith.constant dense<[1.0, 1.0, 2.0, 2.0]> : vector<4xf32>
  %0 = math.atan2 %v1, %v2 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @cos_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.cos %c : f32
  return %r : f32
}

func.func @cos_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.cos %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @roundeven_fold() -> f32 {
  %c = arith.constant 1.5 : f32
  %r = math.roundeven %c : f32
  return %r : f32
}

func.func @roundeven_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.5, -0.5, 1.5, -1.5]> : vector<4xf32>
  %0 = math.roundeven %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @round_fold() -> f32 {
  %c = arith.constant 1.5 : f32
  %r = math.round %c : f32
  return %r : f32
}

func.func @round_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.5, -0.5, 1.5, -1.5]> : vector<4xf32>
  %0 = math.round %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @floor_fold() -> f32 {
  %c = arith.constant 0.3 : f32
  %r = math.floor %c : f32
  return %r : f32
}

func.func @floor_fold2() -> f32 {
  %c = arith.constant 2.0 : f32
  %r = math.floor %c : f32
  return %r : f32
}

func.func @trunc_fold() -> f32 {
  %c = arith.constant 1.1 : f32
  %r = math.trunc %c : f32
  return %r : f32
}

func.func @trunc_fold_vec() -> (vector<4xf32>) {
  %v = arith.constant dense<[0.5, -0.5, 1.5, -1.5]> : vector<4xf32>
  %0 = math.trunc %v : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @sin_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.sin %c : f32
  return %r : f32
}

func.func @sin_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.sin %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @erf_fold() -> f32 {
  %c = arith.constant 1.0 : f32
  %r = math.erf %c : f32
  return %r : f32
}

func.func @erf_fold_vec() -> (vector<4xf32>) {
  %v1 = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %0 = math.erf %v1 : vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @abs_poison() -> f32 {
  %0 = ub.poison : f32
  %1 = math.absf %0 : f32
  return %1 : f32
}

func.func @isfinite_fold() -> i1 {
  %c = arith.constant 2.0 : f32
  %r = math.isfinite %c : f32
  return %r : i1
}

func.func @isfinite_fold_vec() -> (vector<4xi1>) {
  %v1 = arith.constant dense<2.0> : vector<4xf32>
  %0 = math.isfinite %v1 : vector<4xf32>
  return %0 : vector<4xi1>
}

func.func @isinf_fold() -> i1 {
  %c = arith.constant 2.0 : f32
  %r = math.isinf %c : f32
  return %r : i1
}

func.func @isinf_fold_vec() -> (vector<4xi1>) {
  %v1 = arith.constant dense<2.0> : vector<4xf32>
  %0 = math.isinf %v1 : vector<4xf32>
  return %0 : vector<4xi1>
}

func.func @isnan_fold() -> i1 {
  %c = arith.constant 2.0 : f32
  %r = math.isnan %c : f32
  return %r : i1
}

func.func @isnan_fold_vec() -> (vector<4xi1>) {
  %v1 = arith.constant dense<2.0> : vector<4xf32>
  %0 = math.isnan %v1 : vector<4xf32>
  return %0 : vector<4xi1>
}

func.func @isnormal_fold() -> i1 {
  %c = arith.constant 2.0 : f32
  %r = math.isnormal %c : f32
  return %r : i1
}

func.func @isnormal_fold_vec() -> (vector<4xi1>) {
  %v1 = arith.constant dense<2.0> : vector<4xf32>
  %0 = math.isnormal %v1 : vector<4xf32>
  return %0 : vector<4xi1>
}

func.func @ipowi_i1_const_pos_exp() -> i1 {
  %b = arith.constant true    
  %e = arith.constant false   
  %r = math.ipowi %b, %e : i1
  return %r : i1
}

func.func @ipowi_i1_const_neg_exp() -> i1 {
  %b = arith.constant true    
  %e = arith.constant true    
  %r = math.ipowi %b, %e : i1
  return %r : i1
}

func.func @fpowi_fold() -> (f64, f32) {
  %cst = arith.constant 2.000000e+00 : f64
  %cst_0 = arith.constant 2.000000e+00 : f32
  %c2_i32 = arith.constant 2 : i32
  %0 = math.fpowi %cst, %c2_i32 : f64, i32
  %1 = math.fpowi %cst_0, %c2_i32 : f32, i32
  return %0, %1 : f64, f32
}

func.func @fpowi_fold_vec() -> vector<4xf32> {
  %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
  %cst_0 = arith.constant dense<[2, 4, 2, 2]> : vector<4xi32>
  %0 = math.fpowi %cst, %cst_0 : vector<4xf32>, vector<4xi32>
  return %0 : vector<4xf32>
}

// 16777217 is not exactly representable in f32.
func.func @fpowi_fold_failed() -> f32 {
  %cst = arith.constant 2.000000e+00 : f32
  %c16777217_i32 = arith.constant 16777217 : i32
  %0 = math.fpowi %cst, %c16777217_i32 : f32, i32
  return %0 : f32
}

func.func @sincos_fold_f32() -> (f32, f32) {
  %cst = arith.constant 1.000000e+00 : f32
  %sin, %cos = math.sincos %cst : f32
  return %sin, %cos : f32, f32
}

func.func @sincos_fold_f64() -> (f64, f64) {
  %cst = arith.constant 1.000000e+00 : f64
  %sin, %cos = math.sincos %cst : f64
  return %sin, %cos : f64, f64
}

func.func @sincos_fold_vec() -> (vector<4xf32>, vector<4xf32>) {
  %cst = arith.constant dense<[0.0, 1.0, 0.0, 1.0]> : vector<4xf32>
  %sin, %cos = math.sincos %cst : vector<4xf32>
  return %sin, %cos : vector<4xf32>, vector<4xf32>
}

func.func @cbrt_fold() -> (f64, f32) {
  %cst = arith.constant 8.000000e+00 : f64
  %cst_0 = arith.constant -8.000000e+00 : f32
  %0 = math.cbrt %cst : f64
  %1 = math.cbrt %cst_0 : f32
  return %0, %1 : f64, f32
}

func.func @cbrt_fold_vec() -> vector<4xf32> {
  %cst = arith.constant dense<[-1.0, 0.0, 1.0, 8.0]> : vector<4xf32>
  %0 = math.cbrt %cst : vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @ceil_fold() -> f32 {
    %cst = arith.constant 3.000000e-01 : f32
    %0 = math.ceil %cst : f32
    return %0 : f32
  }
  func.func @ceil_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.ceil %cst : f32
    return %0 : f32
  }
  func.func @log2_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
  func.func @log2_fold2() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
  func.func @log2_nofold2() -> f32 {
    %cst = arith.constant -1.000000e+00 : f32
    %0 = math.log2 %cst : f32
    return %0 : f32
  }
  func.func @log2_fold_64() -> f64 {
    %cst = arith.constant 4.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
  func.func @log2_fold2_64() -> f64 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
  func.func @log2_nofold2_64() -> f64 {
    %cst = arith.constant -1.000000e+00 : f64
    %0 = math.log2 %cst : f64
    return %0 : f64
  }
  func.func @log2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.log2 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @powf_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.powf %cst, %cst : f32
    return %0 : f32
  }
  func.func @powf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.powf %cst, %cst_0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @rsqrt_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.rsqrt %cst : f32
    return %0 : f32
  }
  func.func @rsqrt_fold_vec() -> vector<2xf32> {
    %cst = arith.constant dense<[1.000000e+00, 4.000000e+00]> : vector<2xf32>
    %0 = math.rsqrt %cst : vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @rsqrt_poison() -> f32 {
    %0 = ub.poison : f32
    %1 = math.rsqrt %0 : f32
    return %1 : f32
  }
  func.func @sqrt_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %0 = math.sqrt %cst : f32
    return %0 : f32
  }
  func.func @sqrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.sqrt %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @abs_fold() -> f32 {
    %cst = arith.constant -4.000000e+00 : f32
    %0 = math.absf %cst : f32
    return %0 : f32
  }
  func.func @copysign_fold() -> f32 {
    %cst = arith.constant 4.000000e+00 : f32
    %cst_0 = arith.constant -9.000000e+00 : f32
    %0 = math.copysign %cst, %cst_0 : f32
    return %0 : f32
  }
  func.func @ctlz_fold1() -> i32 {
    %c1_i32 = arith.constant 1 : i32
    %0 = math.ctlz %c1_i32 : i32
    return %0 : i32
  }
  func.func @ctlz_fold2() -> i8 {
    %c1_i8 = arith.constant 1 : i8
    %0 = math.ctlz %c1_i8 : i8
    return %0 : i8
  }
  func.func @cttz_fold() -> i32 {
    %c256_i32 = arith.constant 256 : i32
    %0 = math.cttz %c256_i32 : i32
    return %0 : i32
  }
  func.func @ctpop_fold() -> i32 {
    %c-16776961_i32 = arith.constant -16776961 : i32
    %0 = math.ctpop %c-16776961_i32 : i32
    return %0 : i32
  }
  func.func @log10_fold() -> f32 {
    %cst = arith.constant 1.000000e+02 : f32
    %0 = math.log10 %cst : f32
    return %0 : f32
  }
  func.func @log10_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 1.000000e+01, 1.000000e+02, 2.000000e+02]> : vector<4xf32>
    %0 = math.log10 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @log1p_fold() -> f32 {
    %cst = arith.constant 1.700000e+01 : f32
    %0 = math.log1p %cst : f32
    return %0 : f32
  }
  func.func @log1p_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[3.000000e+00, 5.000000e+00, 7.000000e+00, 1.100000e+01]> : vector<4xf32>
    %0 = math.log1p %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @log_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.log %cst : f32
    return %0 : f32
  }
  func.func @log_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.log %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @exp_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.exp %cst : f32
    return %0 : f32
  }
  func.func @exp_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.exp %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @exp2_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.exp2 %cst : f32
    return %0 : f32
  }
  func.func @exp2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %0 = math.exp2 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @expm1_fold() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.expm1 %cst : f32
    return %0 : f32
  }
  func.func @expm1_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.expm1 %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @tan_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.tan %cst : f32
    return %0 : f32
  }
  func.func @tan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.tan %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @tanh_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.tanh %cst : f32
    return %0 : f32
  }
  func.func @tanh_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.tanh %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @atan_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.atan %cst : f32
    return %0 : f32
  }
  func.func @atan_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.atan %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @atan2_fold() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %0 = math.atan2 %cst, %cst_0 : f32
    return %0 : f32
  }
  func.func @atan2_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 0.000000e+00, 1.000000e+00, 1.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<[1.000000e+00, 1.000000e+00, 2.000000e+00, 2.000000e+00]> : vector<4xf32>
    %0 = math.atan2 %cst, %cst_0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @cos_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.cos %cst : f32
    return %0 : f32
  }
  func.func @cos_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.cos %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @roundeven_fold() -> f32 {
    %cst = arith.constant 1.500000e+00 : f32
    %0 = math.roundeven %cst : f32
    return %0 : f32
  }
  func.func @roundeven_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.roundeven %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @round_fold() -> f32 {
    %cst = arith.constant 1.500000e+00 : f32
    %0 = math.round %cst : f32
    return %0 : f32
  }
  func.func @round_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.round %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @floor_fold() -> f32 {
    %cst = arith.constant 3.000000e-01 : f32
    %0 = math.floor %cst : f32
    return %0 : f32
  }
  func.func @floor_fold2() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.floor %cst : f32
    return %0 : f32
  }
  func.func @trunc_fold() -> f32 {
    %cst = arith.constant 1.100000e+00 : f32
    %0 = math.trunc %cst : f32
    return %0 : f32
  }
  func.func @trunc_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>
    %0 = math.trunc %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @sin_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.sin %cst : f32
    return %0 : f32
  }
  func.func @sin_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.sin %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @erf_fold() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %0 = math.erf %cst : f32
    return %0 : f32
  }
  func.func @erf_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %0 = math.erf %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @abs_poison() -> f32 {
    %0 = ub.poison : f32
    %1 = math.absf %0 : f32
    return %1 : f32
  }
  func.func @isfinite_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isfinite %cst : f32
    return %0 : i1
  }
  func.func @isfinite_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isfinite %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
  func.func @isinf_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isinf %cst : f32
    return %0 : i1
  }
  func.func @isinf_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isinf %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
  func.func @isnan_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isnan %cst : f32
    return %0 : i1
  }
  func.func @isnan_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isnan %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
  func.func @isnormal_fold() -> i1 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = math.isnormal %cst : f32
    return %0 : i1
  }
  func.func @isnormal_fold_vec() -> vector<4xi1> {
    %cst = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = math.isnormal %cst : vector<4xf32>
    return %0 : vector<4xi1>
  }
  func.func @ipowi_i1_const_pos_exp() -> i1 {
    %true = arith.constant true
    %false = arith.constant false
    %0 = math.ipowi %true, %false : i1
    return %0 : i1
  }
  func.func @ipowi_i1_const_neg_exp() -> i1 {
    %true = arith.constant true
    %true_0 = arith.constant true
    %0 = math.ipowi %true, %true_0 : i1
    return %0 : i1
  }
  func.func @fpowi_fold() -> (f64, f32) {
    %cst = arith.constant 2.000000e+00 : f64
    %cst_0 = arith.constant 2.000000e+00 : f32
    %c2_i32 = arith.constant 2 : i32
    %0 = math.fpowi %cst, %c2_i32 : f64, i32
    %1 = math.fpowi %cst_0, %c2_i32 : f32, i32
    return %0, %1 : f64, f32
  }
  func.func @fpowi_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<[2, 4, 2, 2]> : vector<4xi32>
    %0 = math.fpowi %cst, %cst_0 : vector<4xf32>, vector<4xi32>
    return %0 : vector<4xf32>
  }
  func.func @fpowi_fold_failed() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %c16777217_i32 = arith.constant 16777217 : i32
    %0 = math.fpowi %cst, %c16777217_i32 : f32, i32
    return %0 : f32
  }
  func.func @sincos_fold_f32() -> (f32, f32) {
    %cst = arith.constant 1.000000e+00 : f32
    %sin, %cos = math.sincos %cst : f32
    return %sin, %cos : f32, f32
  }
  func.func @sincos_fold_f64() -> (f64, f64) {
    %cst = arith.constant 1.000000e+00 : f64
    %sin, %cos = math.sincos %cst : f64
    return %sin, %cos : f64, f64
  }
  func.func @sincos_fold_vec() -> (vector<4xf32>, vector<4xf32>) {
    %cst = arith.constant dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>
    %sin, %cos = math.sincos %cst : vector<4xf32>
    return %sin, %cos : vector<4xf32>, vector<4xf32>
  }
  func.func @cbrt_fold() -> (f64, f32) {
    %cst = arith.constant 8.000000e+00 : f64
    %cst_0 = arith.constant -8.000000e+00 : f32
    %0 = math.cbrt %cst : f64
    %1 = math.cbrt %cst_0 : f32
    return %0, %1 : f64, f32
  }
  func.func @cbrt_fold_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[-1.000000e+00, 0.000000e+00, 1.000000e+00, 8.000000e+00]> : vector<4xf32>
    %0 = math.cbrt %cst : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "ceil_fold"}> ({
    %161 = "arith.constant"() <{value = 3.000000e-01 : f32}> : () -> f32
    %162 = "math.ceil"(%161) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%162) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "ceil_fold2"}> ({
    %159 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %160 = "math.ceil"(%159) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%160) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log2_fold"}> ({
    %157 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %158 = "math.log2"(%157) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%158) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log2_fold2"}> ({
    %155 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %156 = "math.log2"(%155) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%156) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log2_nofold2"}> ({
    %153 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
    %154 = "math.log2"(%153) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%154) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f64, sym_name = "log2_fold_64"}> ({
    %151 = "arith.constant"() <{value = 4.000000e+00 : f64}> : () -> f64
    %152 = "math.log2"(%151) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%152) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f64, sym_name = "log2_fold2_64"}> ({
    %149 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %150 = "math.log2"(%149) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%150) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f64, sym_name = "log2_nofold2_64"}> ({
    %147 = "arith.constant"() <{value = -1.000000e+00 : f64}> : () -> f64
    %148 = "math.log2"(%147) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%148) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "log2_fold_vec"}> ({
    %145 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %146 = "math.log2"(%145) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%146) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "powf_fold"}> ({
    %143 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %144 = "math.powf"(%143, %143) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%144) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "powf_fold_vec"}> ({
    %140 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %141 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %142 = "math.powf"(%140, %141) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%142) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "rsqrt_fold"}> ({
    %138 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %139 = "math.rsqrt"(%138) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%139) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<2xf32>, sym_name = "rsqrt_fold_vec"}> ({
    %136 = "arith.constant"() <{value = dense<[1.000000e+00, 4.000000e+00]> : vector<2xf32>}> : () -> vector<2xf32>
    %137 = "math.rsqrt"(%136) <{fastmath = #arith.fastmath<none>}> : (vector<2xf32>) -> vector<2xf32>
    "func.return"(%137) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "rsqrt_poison"}> ({
    %134 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %135 = "math.rsqrt"(%134) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%135) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "sqrt_fold"}> ({
    %132 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %133 = "math.sqrt"(%132) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%133) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "sqrt_fold_vec"}> ({
    %130 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %131 = "math.sqrt"(%130) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%131) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "abs_fold"}> ({
    %128 = "arith.constant"() <{value = -4.000000e+00 : f32}> : () -> f32
    %129 = "math.absf"(%128) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%129) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "copysign_fold"}> ({
    %125 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %126 = "arith.constant"() <{value = -9.000000e+00 : f32}> : () -> f32
    %127 = "math.copysign"(%125, %126) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%127) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "ctlz_fold1"}> ({
    %123 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %124 = "math.ctlz"(%123) : (i32) -> i32
    "func.return"(%124) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i8, sym_name = "ctlz_fold2"}> ({
    %121 = "arith.constant"() <{value = 1 : i8}> : () -> i8
    %122 = "math.ctlz"(%121) : (i8) -> i8
    "func.return"(%122) : (i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "cttz_fold"}> ({
    %119 = "arith.constant"() <{value = 256 : i32}> : () -> i32
    %120 = "math.cttz"(%119) : (i32) -> i32
    "func.return"(%120) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "ctpop_fold"}> ({
    %117 = "arith.constant"() <{value = -16776961 : i32}> : () -> i32
    %118 = "math.ctpop"(%117) : (i32) -> i32
    "func.return"(%118) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log10_fold"}> ({
    %115 = "arith.constant"() <{value = 1.000000e+02 : f32}> : () -> f32
    %116 = "math.log10"(%115) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%116) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "log10_fold_vec"}> ({
    %113 = "arith.constant"() <{value = dense<[1.000000e+00, 1.000000e+01, 1.000000e+02, 2.000000e+02]> : vector<4xf32>}> : () -> vector<4xf32>
    %114 = "math.log10"(%113) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%114) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log1p_fold"}> ({
    %111 = "arith.constant"() <{value = 1.700000e+01 : f32}> : () -> f32
    %112 = "math.log1p"(%111) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%112) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "log1p_fold_vec"}> ({
    %109 = "arith.constant"() <{value = dense<[3.000000e+00, 5.000000e+00, 7.000000e+00, 1.100000e+01]> : vector<4xf32>}> : () -> vector<4xf32>
    %110 = "math.log1p"(%109) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%110) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "log_fold"}> ({
    %107 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %108 = "math.log"(%107) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%108) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "log_fold_vec"}> ({
    %105 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %106 = "math.log"(%105) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%106) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "exp_fold"}> ({
    %103 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %104 = "math.exp"(%103) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%104) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "exp_fold_vec"}> ({
    %101 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %102 = "math.exp"(%101) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%102) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "exp2_fold"}> ({
    %99 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %100 = "math.exp2"(%99) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%100) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "exp2_fold_vec"}> ({
    %97 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %98 = "math.exp2"(%97) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%98) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "expm1_fold"}> ({
    %95 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %96 = "math.expm1"(%95) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%96) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "expm1_fold_vec"}> ({
    %93 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %94 = "math.expm1"(%93) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%94) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "tan_fold"}> ({
    %91 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %92 = "math.tan"(%91) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%92) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "tan_fold_vec"}> ({
    %89 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %90 = "math.tan"(%89) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%90) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "tanh_fold"}> ({
    %87 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %88 = "math.tanh"(%87) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%88) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "tanh_fold_vec"}> ({
    %85 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %86 = "math.tanh"(%85) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%86) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "atan_fold"}> ({
    %83 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %84 = "math.atan"(%83) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%84) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "atan_fold_vec"}> ({
    %81 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %82 = "math.atan"(%81) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%82) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "atan2_fold"}> ({
    %78 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %79 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %80 = "math.atan2"(%78, %79) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%80) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "atan2_fold_vec"}> ({
    %75 = "arith.constant"() <{value = dense<[0.000000e+00, 0.000000e+00, 1.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %76 = "arith.constant"() <{value = dense<[1.000000e+00, 1.000000e+00, 2.000000e+00, 2.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %77 = "math.atan2"(%75, %76) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%77) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "cos_fold"}> ({
    %73 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %74 = "math.cos"(%73) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%74) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "cos_fold_vec"}> ({
    %71 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %72 = "math.cos"(%71) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%72) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "roundeven_fold"}> ({
    %69 = "arith.constant"() <{value = 1.500000e+00 : f32}> : () -> f32
    %70 = "math.roundeven"(%69) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%70) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "roundeven_fold_vec"}> ({
    %67 = "arith.constant"() <{value = dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %68 = "math.roundeven"(%67) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%68) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "round_fold"}> ({
    %65 = "arith.constant"() <{value = 1.500000e+00 : f32}> : () -> f32
    %66 = "math.round"(%65) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%66) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "round_fold_vec"}> ({
    %63 = "arith.constant"() <{value = dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %64 = "math.round"(%63) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%64) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "floor_fold"}> ({
    %61 = "arith.constant"() <{value = 3.000000e-01 : f32}> : () -> f32
    %62 = "math.floor"(%61) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%62) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "floor_fold2"}> ({
    %59 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %60 = "math.floor"(%59) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%60) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "trunc_fold"}> ({
    %57 = "arith.constant"() <{value = 1.100000e+00 : f32}> : () -> f32
    %58 = "math.trunc"(%57) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%58) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "trunc_fold_vec"}> ({
    %55 = "arith.constant"() <{value = dense<[5.000000e-01, -5.000000e-01, 1.500000e+00, -1.500000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %56 = "math.trunc"(%55) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%56) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "sin_fold"}> ({
    %53 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %54 = "math.sin"(%53) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%54) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "sin_fold_vec"}> ({
    %51 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %52 = "math.sin"(%51) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%52) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "erf_fold"}> ({
    %49 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %50 = "math.erf"(%49) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%50) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "erf_fold_vec"}> ({
    %47 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %48 = "math.erf"(%47) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%48) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "abs_poison"}> ({
    %45 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %46 = "math.absf"(%45) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%46) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "isfinite_fold"}> ({
    %43 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %44 = "math.isfinite"(%43) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    "func.return"(%44) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi1>, sym_name = "isfinite_fold_vec"}> ({
    %41 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %42 = "math.isfinite"(%41) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    "func.return"(%42) : (vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "isinf_fold"}> ({
    %39 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %40 = "math.isinf"(%39) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    "func.return"(%40) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi1>, sym_name = "isinf_fold_vec"}> ({
    %37 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %38 = "math.isinf"(%37) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    "func.return"(%38) : (vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "isnan_fold"}> ({
    %35 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %36 = "math.isnan"(%35) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    "func.return"(%36) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi1>, sym_name = "isnan_fold_vec"}> ({
    %33 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %34 = "math.isnan"(%33) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    "func.return"(%34) : (vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "isnormal_fold"}> ({
    %31 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %32 = "math.isnormal"(%31) <{fastmath = #arith.fastmath<none>}> : (f32) -> i1
    "func.return"(%32) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi1>, sym_name = "isnormal_fold_vec"}> ({
    %29 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %30 = "math.isnormal"(%29) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xi1>
    "func.return"(%30) : (vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "ipowi_i1_const_pos_exp"}> ({
    %26 = "arith.constant"() <{value = true}> : () -> i1
    %27 = "arith.constant"() <{value = false}> : () -> i1
    %28 = "math.ipowi"(%26, %27) : (i1, i1) -> i1
    "func.return"(%28) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i1, sym_name = "ipowi_i1_const_neg_exp"}> ({
    %23 = "arith.constant"() <{value = true}> : () -> i1
    %24 = "arith.constant"() <{value = true}> : () -> i1
    %25 = "math.ipowi"(%23, %24) : (i1, i1) -> i1
    "func.return"(%25) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (f64, f32), sym_name = "fpowi_fold"}> ({
    %18 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %19 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %20 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %21 = "math.fpowi"(%18, %20) <{fastmath = #arith.fastmath<none>}> : (f64, i32) -> f64
    %22 = "math.fpowi"(%19, %20) <{fastmath = #arith.fastmath<none>}> : (f32, i32) -> f32
    "func.return"(%21, %22) : (f64, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "fpowi_fold_vec"}> ({
    %15 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %16 = "arith.constant"() <{value = dense<[2, 4, 2, 2]> : vector<4xi32>}> : () -> vector<4xi32>
    %17 = "math.fpowi"(%15, %16) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xi32>) -> vector<4xf32>
    "func.return"(%17) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "fpowi_fold_failed"}> ({
    %12 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %13 = "arith.constant"() <{value = 16777217 : i32}> : () -> i32
    %14 = "math.fpowi"(%12, %13) <{fastmath = #arith.fastmath<none>}> : (f32, i32) -> f32
    "func.return"(%14) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (f32, f32), sym_name = "sincos_fold_f32"}> ({
    %10 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %11:2 = "math.sincos"(%10) <{fastmath = #arith.fastmath<none>}> : (f32) -> (f32, f32)
    "func.return"(%11#0, %11#1) : (f32, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (f64, f64), sym_name = "sincos_fold_f64"}> ({
    %8 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %9:2 = "math.sincos"(%8) <{fastmath = #arith.fastmath<none>}> : (f64) -> (f64, f64)
    "func.return"(%9#0, %9#1) : (f64, f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (vector<4xf32>, vector<4xf32>), sym_name = "sincos_fold_vec"}> ({
    %6 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 0.000000e+00, 1.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %7:2 = "math.sincos"(%6) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> (vector<4xf32>, vector<4xf32>)
    "func.return"(%7#0, %7#1) : (vector<4xf32>, vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (f64, f32), sym_name = "cbrt_fold"}> ({
    %2 = "arith.constant"() <{value = 8.000000e+00 : f64}> : () -> f64
    %3 = "arith.constant"() <{value = -8.000000e+00 : f32}> : () -> f32
    %4 = "math.cbrt"(%2) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    %5 = "math.cbrt"(%3) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%4, %5) : (f64, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "cbrt_fold_vec"}> ({
    %0 = "arith.constant"() <{value = dense<[-1.000000e+00, 0.000000e+00, 1.000000e+00, 8.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "math.cbrt"(%0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept math_dialect_cover_3 {
            input: r#"#umap = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
func.func @unary_ops(%A: tensor<?x?x?xf32>, %Out: tensor<?x?x?xf32>) -> tensor<?x?x?xf32> {
  %0 = linalg.generic
    {indexing_maps = [#umap, #umap],
    iterator_types = ["parallel", "parallel","parallel"]}
    ins(%A : tensor<?x?x?xf32>)
    outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.exp %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %1 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%0 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %2 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%1 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.absf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %3 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%2 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.ceil %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %4 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%3 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.floor %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %5 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%4 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.negf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %cst_1 = arith.constant 1.0 : f32
  %6 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%5 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.divf %cst_1, %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %7 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%6 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.round %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %8 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%7 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.sqrt %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %9 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%8 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.rsqrt %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %10 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%9 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = arith.mulf %in, %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %11 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%10 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.tanh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %12 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%11 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.erf %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %13 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%12 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.sin %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %14 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%13 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.cos %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %15 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%14 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.tan %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %16 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%15 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.acos %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %17 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%16 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.acosh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %18 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%17 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.asin %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %19 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%18 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.asinh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %20 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%19 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.atan %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %21 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%20 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.atanh %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %22 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%21 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log10 %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %23 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%22 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log1p %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  %24 = linalg.generic
          {indexing_maps = [#umap, #umap], iterator_types = ["parallel", "parallel","parallel"]}
          ins(%23 : tensor<?x?x?xf32>) outs(%Out : tensor<?x?x?xf32>) {
  ^bb0(%in: f32, %out: f32):
    %v = math.log2 %in : f32
    linalg.yield %v : f32
  } -> tensor<?x?x?xf32>
  return %24 : tensor<?x?x?xf32>
}

// ALL-LABEL: unary_ops
// ALL-SAME: %[[A:.+]]: tensor<?x?x?xf32>, %[[OUT:.+]]: tensor<?x?x?xf32>) -> tensor<?x?x?xf32>

// NAMED-NOT: linalg.generic
// NAMED: %[[RES0:.+]] = linalg.exp
// NAMED-SAME: ins(%[[A]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES1:.+]] = linalg.log
// NAMED-SAME: ins(%[[RES0]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES2:.+]] = linalg.abs
// NAMED-SAME: ins(%[[RES1]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES3:.+]] = linalg.ceil
// NAMED-SAME: ins(%[[RES2]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES4:.+]] = linalg.floor
// NAMED-SAME: ins(%[[RES3]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES5:.+]] = linalg.negf
// NAMED-SAME: ins(%[[RES4]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES6:.+]] = linalg.reciprocal
// NAMED-SAME: ins(%[[RES5]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES7:.+]] = linalg.round
// NAMED-SAME: ins(%[[RES6]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES8:.+]] = linalg.sqrt
// NAMED-SAME: ins(%[[RES7]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES9:.+]] = linalg.rsqrt
// NAMED-SAME: ins(%[[RES8]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES10:.+]] = linalg.square
// NAMED-SAME: ins(%[[RES9]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES11:.+]] = linalg.tanh
// NAMED-SAME: ins(%[[RES10]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// NAMED: %[[RES12:.+]] = linalg.erf
// NAMED-SAME: ins(%[[RES11]] : tensor<?x?x?xf32>)
// NAMED-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>

// CATEGORY: %[[RES0:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<exp>
// CATEGORY-SAME: ins(%[[A]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES1:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log>
// CATEGORY-SAME: ins(%[[RES0]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES2:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<abs>
// CATEGORY-SAME: ins(%[[RES1]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES3:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<ceil>
// CATEGORY-SAME: ins(%[[RES2]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES4:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<floor>
// CATEGORY-SAME: ins(%[[RES3]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES5:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<negf>
// CATEGORY-SAME: ins(%[[RES4]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES6:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<reciprocal>
// CATEGORY-SAME: ins(%[[RES5]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES7:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<round>
// CATEGORY-SAME: ins(%[[RES6]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES8:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<sqrt>
// CATEGORY-SAME: ins(%[[RES7]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES9:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<rsqrt>
// CATEGORY-SAME: ins(%[[RES8]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES10:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<square>
// CATEGORY-SAME: ins(%[[RES9]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES11:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<tanh>
// CATEGORY-SAME: ins(%[[RES10]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES12:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<erf>
// CATEGORY-SAME: ins(%[[RES11]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES13:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<sin>
// CATEGORY-SAME: ins(%[[RES12]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES14:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<cos>
// CATEGORY-SAME: ins(%[[RES13]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES15:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<tan>
// CATEGORY-SAME: ins(%[[RES14]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES16:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<acos>
// CATEGORY-SAME: ins(%[[RES15]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES17:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<acosh>
// CATEGORY-SAME: ins(%[[RES16]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES18:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<asin>
// CATEGORY-SAME: ins(%[[RES17]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES19:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<asinh>
// CATEGORY-SAME: ins(%[[RES18]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES20:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<atan>
// CATEGORY-SAME: ins(%[[RES19]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES21:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<atanh>
// CATEGORY-SAME: ins(%[[RES20]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES22:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log10>
// CATEGORY-SAME: ins(%[[RES21]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES23:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log1p>
// CATEGORY-SAME: ins(%[[RES22]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
// CATEGORY: %[[RES24:.+]] = linalg.elementwise kind=#linalg.elementwise_kind<log2>
// CATEGORY-SAME: ins(%[[RES23]] : tensor<?x?x?xf32>)
// CATEGORY-SAME: outs(%[[OUT]] : tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
module {
  func.func @unary_ops(%arg0: tensor<?x?x?xf32>, %arg1: tensor<?x?x?xf32>) -> tensor<?x?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%arg0 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.exp %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%0 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%1 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.absf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %3 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%2 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.ceil %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %4 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%3 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.floor %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %5 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%4 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.negf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %6 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%5 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.divf %cst, %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %7 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%6 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.round %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %8 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%7 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.sqrt %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %9 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%8 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.rsqrt %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %10 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%9 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = arith.mulf %in, %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %11 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%10 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.tanh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %12 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%11 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.erf %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %13 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%12 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.sin %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %14 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%13 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.cos %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %15 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%14 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.tan %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %16 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%15 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.acos %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %17 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%16 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.acosh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %18 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%17 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.asin %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %19 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%18 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.asinh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %20 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%19 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.atan %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %21 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%20 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.atanh %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %22 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%21 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log10 %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %23 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%22 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log1p %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    %24 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel", "parallel"]} ins(%23 : tensor<?x?x?xf32>) outs(%arg1 : tensor<?x?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %25 = math.log2 %in : f32
      linalg.yield %25 : f32
    } -> tensor<?x?x?xf32>
    return %24 : tensor<?x?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>, sym_name = "unary_ops"}> ({
  ^bb0(%arg0: tensor<?x?x?xf32>, %arg1: tensor<?x?x?xf32>):
    %0 = "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg50: f32, %arg51: f32):
      %50 = "math.exp"(%arg50) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%50) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %1 = "linalg.generic"(%0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg48: f32, %arg49: f32):
      %49 = "math.log"(%arg48) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%49) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %2 = "linalg.generic"(%1, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg46: f32, %arg47: f32):
      %48 = "math.absf"(%arg46) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%48) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %3 = "linalg.generic"(%2, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg44: f32, %arg45: f32):
      %47 = "math.ceil"(%arg44) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%47) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %4 = "linalg.generic"(%3, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg42: f32, %arg43: f32):
      %46 = "math.floor"(%arg42) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%46) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %5 = "linalg.generic"(%4, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg40: f32, %arg41: f32):
      %45 = "arith.negf"(%arg40) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%45) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %6 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %7 = "linalg.generic"(%5, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg38: f32, %arg39: f32):
      %44 = "arith.divf"(%6, %arg38) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%44) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %8 = "linalg.generic"(%7, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg36: f32, %arg37: f32):
      %43 = "math.round"(%arg36) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%43) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %9 = "linalg.generic"(%8, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg34: f32, %arg35: f32):
      %42 = "math.sqrt"(%arg34) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%42) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %10 = "linalg.generic"(%9, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg32: f32, %arg33: f32):
      %41 = "math.rsqrt"(%arg32) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%41) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %11 = "linalg.generic"(%10, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg30: f32, %arg31: f32):
      %40 = "arith.mulf"(%arg30, %arg30) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%40) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %12 = "linalg.generic"(%11, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg28: f32, %arg29: f32):
      %39 = "math.tanh"(%arg28) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%39) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %13 = "linalg.generic"(%12, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      %38 = "math.erf"(%arg26) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%38) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %14 = "linalg.generic"(%13, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f32, %arg25: f32):
      %37 = "math.sin"(%arg24) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%37) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %15 = "linalg.generic"(%14, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg22: f32, %arg23: f32):
      %36 = "math.cos"(%arg22) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%36) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %16 = "linalg.generic"(%15, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      %35 = "math.tan"(%arg20) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%35) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %17 = "linalg.generic"(%16, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg18: f32, %arg19: f32):
      %34 = "math.acos"(%arg18) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%34) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %18 = "linalg.generic"(%17, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32):
      %33 = "math.acosh"(%arg16) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%33) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %19 = "linalg.generic"(%18, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg14: f32, %arg15: f32):
      %32 = "math.asin"(%arg14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%32) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %20 = "linalg.generic"(%19, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      %31 = "math.asinh"(%arg12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%31) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %21 = "linalg.generic"(%20, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32):
      %30 = "math.atan"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%30) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %22 = "linalg.generic"(%21, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      %29 = "math.atanh"(%arg8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%29) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %23 = "linalg.generic"(%22, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %28 = "math.log10"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%28) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %24 = "linalg.generic"(%23, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %27 = "math.log1p"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    %25 = "linalg.generic"(%24, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %26 = "math.log2"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%26) : (f32) -> ()
    }) : (tensor<?x?x?xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    "func.return"(%25) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
