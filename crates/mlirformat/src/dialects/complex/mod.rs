use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod abs;
pub use abs::*;
mod add;
pub use add::*;
mod angle;
pub use angle::*;
mod atan2;
pub use atan2::*;
mod bitcast;
pub use bitcast::*;
mod conj;
pub use conj::*;
mod constant;
pub use constant::*;
mod cos;
pub use cos::*;
mod create;
pub use create::*;
mod div;
pub use div::*;
mod eq;
pub use eq::*;
mod exp;
pub use exp::*;
mod expm1;
pub use expm1::*;
mod im;
pub use im::*;
mod log;
pub use log::*;
mod log1p;
pub use log1p::*;
mod mul;
pub use mul::*;
mod neg;
pub use neg::*;
mod neq;
pub use neq::*;
mod pow;
pub use pow::*;
mod powi;
pub use powi::*;
mod re;
pub use re::*;
mod rsqrt;
pub use rsqrt::*;
mod sign;
pub use sign::*;
mod sin;
pub use sin::*;
mod sqrt;
pub use sqrt::*;
mod sub;
pub use sub::*;
mod tan;
pub use tan::*;
mod tanh;
pub use tanh::*;

#[mlir::dialect(
    "complex",
    ops = [ConjOp, CosOp, ExpOp, Expm1Op, LogOp, Log1pOp, NegOp, RsqrtOp, SignOp, SinOp, SqrtOp, TanOp, TanhOp, ReOp, ImOp, AbsOp, AngleOp, AddOp, SubOp, MulOp, DivOp, PowOp, Atan2Op, EqualOp, NotEqualOp, ConstantOp, CreateOp, BitcastOp, PowiOp],
    dependents = ["arith"],
    materializer
)]
pub struct ComplexDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept complex_combined_0 {
            input: r#"func.func @ops(%f: f32) {
  %cst_f64 = complex.constant [0.1, -1.0] : complex<f64>

  %cst_f32 = complex.constant [0.1 : f32, -1.0 : f32] : complex<f32>

  %cst_i1 = complex.constant [1 : i1, 0 : i1] : complex<i1>

  %complex = complex.create %f, %f : complex<f32>

  %real = complex.re %complex : complex<f32>

  %imag = complex.im %complex : complex<f32>

  %abs = complex.abs %complex : complex<f32>

  %sum = complex.add %complex, %complex : complex<f32>

  %cos = complex.cos %complex : complex<f32>

  %div = complex.div %complex, %complex : complex<f32>

  %eq = complex.eq %complex, %complex : complex<f32>

  %exp = complex.exp %complex : complex<f32>

  %expm1 = complex.expm1 %complex : complex<f32>

  %log = complex.log %complex : complex<f32>

  %log1p = complex.log1p %complex : complex<f32>

  %prod = complex.mul %complex, %complex : complex<f32>

  %neg = complex.neg %complex : complex<f32>

  %neq = complex.neq %complex, %complex : complex<f32>

  %sign = complex.sign %complex : complex<f32>

  %sin = complex.sin %complex : complex<f32>

  %diff = complex.sub %complex, %complex : complex<f32>

  %tanh = complex.tanh %complex : complex<f32>

  %pow = complex.pow %complex, %complex : complex<f32>

  %sqrt = complex.sqrt %complex : complex<f32>

  %rsqrt = complex.rsqrt %complex : complex<f32>

  %atan2 = complex.atan2 %complex, %complex : complex<f32>

  %tan = complex.tan %complex : complex<f32>

  %i64 = complex.bitcast %complex : complex<f32> to i64

  return
}
"#,
            custom: r#"module {
  func.func @ops(%arg0: f32) {
    %cst = complex.constant [1.000000e-01, -1.000000e+00] : complex<f64>
    %cst_0 = complex.constant [1.000000e-01 : f32, -1.000000e+00 : f32] : complex<f32>
    %cst_1 = complex.constant [true, false] : complex<i1>
    %0 = complex.create %arg0, %arg0 : complex<f32>
    %1 = complex.re %0 : complex<f32>
    %2 = complex.im %0 : complex<f32>
    %3 = complex.abs %0 : complex<f32>
    %4 = complex.add %0, %0 : complex<f32>
    %5 = complex.cos %0 : complex<f32>
    %6 = complex.div %0, %0 : complex<f32>
    %7 = complex.eq %0, %0 : complex<f32>
    %8 = complex.exp %0 : complex<f32>
    %9 = complex.expm1 %0 : complex<f32>
    %10 = complex.log %0 : complex<f32>
    %11 = complex.log1p %0 : complex<f32>
    %12 = complex.mul %0, %0 : complex<f32>
    %13 = complex.neg %0 : complex<f32>
    %14 = complex.neq %0, %0 : complex<f32>
    %15 = complex.sign %0 : complex<f32>
    %16 = complex.sin %0 : complex<f32>
    %17 = complex.sub %0, %0 : complex<f32>
    %18 = complex.tanh %0 : complex<f32>
    %19 = complex.pow %0, %0 : complex<f32>
    %20 = complex.sqrt %0 : complex<f32>
    %21 = complex.rsqrt %0 : complex<f32>
    %22 = complex.atan2 %0, %0 : complex<f32>
    %23 = complex.tan %0 : complex<f32>
    %24 = complex.bitcast %0 : complex<f32> to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "ops"}> ({
  ^bb0(%arg0: f32):
    %0 = "complex.constant"() <{value = [1.000000e-01, -1.000000e+00]}> : () -> complex<f64>
    %1 = "complex.constant"() <{value = [1.000000e-01 : f32, -1.000000e+00 : f32]}> : () -> complex<f32>
    %2 = "complex.constant"() <{value = [true, false]}> : () -> complex<i1>
    %3 = "complex.create"(%arg0, %arg0) : (f32, f32) -> complex<f32>
    %4 = "complex.re"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %5 = "complex.im"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %6 = "complex.abs"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %7 = "complex.add"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %8 = "complex.cos"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %9 = "complex.div"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %10 = "complex.eq"(%3, %3) : (complex<f32>, complex<f32>) -> i1
    %11 = "complex.exp"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %12 = "complex.expm1"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %13 = "complex.log"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %14 = "complex.log1p"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %15 = "complex.mul"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %16 = "complex.neg"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %17 = "complex.neq"(%3, %3) : (complex<f32>, complex<f32>) -> i1
    %18 = "complex.sign"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %19 = "complex.sin"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %20 = "complex.sub"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %21 = "complex.tanh"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %22 = "complex.pow"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %23 = "complex.sqrt"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %24 = "complex.rsqrt"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %25 = "complex.atan2"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %26 = "complex.tan"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %27 = "complex.bitcast"(%3) : (complex<f32>) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept complex_combined_1 {
            input: r#"func.func @complex_abs(%arg: complex<f32>) -> f32 {
  %abs = complex.abs %arg: complex<f32>
  return %abs : f32
}


func.func @complex_eq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %eq = complex.eq %lhs, %rhs: complex<f32>
  return %eq : i1
}

func.func @complex_neq(%lhs: complex<f32>, %rhs: complex<f32>) -> i1 {
  %neq = complex.neq %lhs, %rhs: complex<f32>
  return %neq : i1
}
"#,
            custom: r#"module {
  func.func @complex_abs(%arg0: complex<f32>) -> f32 {
    %0 = complex.abs %arg0 : complex<f32>
    return %0 : f32
  }
  func.func @complex_eq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.eq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
  func.func @complex_neq(%arg0: complex<f32>, %arg1: complex<f32>) -> i1 {
    %0 = complex.neq %arg0, %arg1 : complex<f32>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "complex_abs"}> ({
  ^bb0(%arg4: complex<f32>):
    %2 = "complex.abs"(%arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_eq"}> ({
  ^bb0(%arg2: complex<f32>, %arg3: complex<f32>):
    %1 = "complex.eq"(%arg2, %arg3) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> i1, sym_name = "complex_neq"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: complex<f32>):
    %0 = "complex.neq"(%arg0, %arg1) : (complex<f32>, complex<f32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept complex_combined_2 {
            input: r#"func.func @complex_div(%lhs: complex<f32>, %rhs: complex<f32>) -> complex<f32> {
  %div = complex.div %lhs, %rhs : complex<f32>
  return %div : complex<f32>
}






func.func @complex_mul(%lhs: complex<f32>, %rhs: complex<f32>) -> complex<f32> {
  %mul = complex.mul %lhs, %rhs : complex<f32>
  return %mul : complex<f32>
}



func.func @complex_abs(%arg: complex<f32>) -> f32 {
  %abs = complex.abs %arg: complex<f32>
  return %abs : f32
}
"#,
            custom: r#"module {
  func.func @complex_div(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.div %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @complex_mul(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.mul %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @complex_abs(%arg0: complex<f32>) -> f32 {
    %0 = complex.abs %arg0 : complex<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "complex_div"}> ({
  ^bb0(%arg3: complex<f32>, %arg4: complex<f32>):
    %2 = "complex.div"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%2) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "complex_mul"}> ({
  ^bb0(%arg1: complex<f32>, %arg2: complex<f32>):
    %1 = "complex.mul"(%arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%1) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "complex_abs"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.abs"(%arg0) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
