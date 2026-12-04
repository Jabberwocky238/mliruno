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

#[mlircontext::dialect(
    "complex",
    ops = [
        ConjOp<'a>,
        CosOp<'a>,
        ExpOp<'a>,
        Expm1Op<'a>,
        LogOp<'a>,
        Log1pOp<'a>,
        NegOp<'a>,
        RsqrtOp<'a>,
        SignOp<'a>,
        SinOp<'a>,
        SqrtOp<'a>,
        TanOp<'a>,
        TanhOp<'a>,
        ReOp<'a>,
        ImOp<'a>,
        AbsOp<'a>,
        AngleOp<'a>,
        AddOp<'a>,
        SubOp<'a>,
        MulOp<'a>,
        DivOp<'a>,
        PowOp<'a>,
        Atan2Op<'a>,
        EqualOp<'a>,
        NotEqualOp<'a>,
        ConstantOp<'a>,
        CreateOp<'a>,
        BitcastOp<'a>,
        PowiOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
#[ops(materializer)]
pub enum ComplexDialect<'a> {}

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
        accept complex_dialect_cover_0 {
            input: r#"func.func @create_of_real_and_imag(%cplx: complex<f32>) -> complex<f32> {
  %real = complex.re %cplx : complex<f32>
  %imag = complex.im %cplx : complex<f32>
  %complex = complex.create %real, %imag : complex<f32>
  return %complex : complex<f32>
}

func.func @create_of_real_and_imag_different_operand(
    %cplx: complex<f32>, %cplx2 : complex<f32>) -> complex<f32> {
  %real = complex.re %cplx : complex<f32>
  %imag = complex.im %cplx2 : complex<f32>
  %complex = complex.create %real, %imag : complex<f32>
  return %complex: complex<f32>
}

func.func @real_of_const() -> f32 {
  %complex = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %1 = complex.re %complex : complex<f32>
  return %1 : f32
}

func.func @real_of_create_op() -> f32 {
  %real = arith.constant 1.0 : f32
  %imag = arith.constant 0.0 : f32
  %complex = complex.create %real, %imag : complex<f32>
  %1 = complex.re %complex : complex<f32>
  return %1 : f32
}

func.func @imag_of_const() -> f32 {
  %complex = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %1 = complex.im %complex : complex<f32>
  return %1 : f32
}

func.func @imag_of_create_op() -> f32 {
  %real = arith.constant 1.0 : f32
  %imag = arith.constant 0.0 : f32
  %complex = complex.create %real, %imag : complex<f32>
  %1 = complex.im %complex : complex<f32>
  return %1 : f32
}

func.func @complex_add_sub_lhs() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %complex2 = complex.constant [0.0 : f32, 2.0 : f32] : complex<f32>
  %sub = complex.sub %complex1, %complex2 : complex<f32>
  %add = complex.add %sub, %complex2 : complex<f32>
  return %add : complex<f32>
}

func.func @complex_add_sub_rhs() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %complex2 = complex.constant [0.0 : f32, 2.0 : f32] : complex<f32>
  %sub = complex.sub %complex1, %complex2 : complex<f32>
  %add = complex.add %complex2, %sub : complex<f32>
  return %add : complex<f32>
}

func.func @complex_neg_neg() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %neg1 = complex.neg %complex1 : complex<f32>
  %neg2 = complex.neg %neg1 : complex<f32>
  return %neg2 : complex<f32>
}

func.func @complex_log_exp() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %exp = complex.exp %complex1 : complex<f32>
  %log = complex.log %exp : complex<f32>
  return %log : complex<f32>
}

func.func @complex_exp_log() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %log = complex.log %complex1 : complex<f32>
  %exp = complex.exp %log : complex<f32>
  return %exp : complex<f32>
}

func.func @complex_conj_conj() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %conj1 = complex.conj %complex1 : complex<f32>
  %conj2 = complex.conj %conj1 : complex<f32>
  return %conj2 : complex<f32>
}

func.func @complex_add_zero() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %complex2 = complex.constant [0.0 : f32, 0.0 : f32] : complex<f32>
  %add = complex.add %complex1, %complex2 : complex<f32>
  return %add : complex<f32>
}

func.func @complex_sub_add_lhs() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %complex2 = complex.constant [0.0 : f32, 2.0 : f32] : complex<f32>
  %add = complex.add %complex1, %complex2 : complex<f32>
  %sub = complex.sub %add, %complex2 : complex<f32>
  return %sub : complex<f32>
}

func.func @complex_sub_zero() -> complex<f32> {
  %complex1 = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %complex2 = complex.constant [0.0 : f32, 0.0 : f32] : complex<f32>
  %sub = complex.sub %complex1, %complex2 : complex<f32>
  return %sub : complex<f32>
}

func.func @re_neg(%arg0: f32, %arg1: f32) -> f32 {
  %create = complex.create %arg0, %arg1: complex<f32>
  %neg = complex.neg %create : complex<f32>
  %re = complex.re %neg : complex<f32>
  return %re : f32
}

func.func @im_neg(%arg0: f32, %arg1: f32) -> f32 {
  %create = complex.create %arg0, %arg1: complex<f32>
  %neg = complex.neg %create : complex<f32>
  %im = complex.im %neg : complex<f32>
  return %im : f32
}

func.func @mul_one_f16(%arg0: f16, %arg1: f16) -> complex<f16> {
  %create = complex.create %arg0, %arg1: complex<f16>  
  %one = complex.constant [1.0 : f16, 0.0 : f16] : complex<f16>
  %mul = complex.mul %create, %one : complex<f16>
  return %mul : complex<f16>
}

func.func @mul_one_f32(%arg0: f32, %arg1: f32) -> complex<f32> {
  %create = complex.create %arg0, %arg1: complex<f32>  
  %one = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %mul = complex.mul %create, %one : complex<f32>
  return %mul : complex<f32>
}

func.func @mul_one_f64(%arg0: f64, %arg1: f64) -> complex<f64> {
  %create = complex.create %arg0, %arg1: complex<f64>  
  %one = complex.constant [1.0 : f64, 0.0 : f64] : complex<f64>
  %mul = complex.mul %create, %one : complex<f64>
  return %mul : complex<f64>
}

func.func @mul_one_f80(%arg0: f80, %arg1: f80) -> complex<f80> {
  %create = complex.create %arg0, %arg1: complex<f80>  
  %one = complex.constant [1.0 : f80, 0.0 : f80] : complex<f80>
  %mul = complex.mul %create, %one : complex<f80>
  return %mul : complex<f80>
}

func.func @mul_one_f128(%arg0: f128, %arg1: f128) -> complex<f128> {
  %create = complex.create %arg0, %arg1: complex<f128>  
  %one = complex.constant [1.0 : f128, 0.0 : f128] : complex<f128>
  %mul = complex.mul %create, %one : complex<f128>
  return %mul : complex<f128>
}

func.func @fold_between_complex(%arg0 : complex<f32>) -> complex<f32> {
  %0 = complex.bitcast %arg0 : complex<f32> to i64
  %1 = complex.bitcast %0 : i64 to complex<f32>
  func.return %1 : complex<f32>
}

func.func @fold_between_i64(%arg0 : i64) -> i64 {
  %0 = complex.bitcast %arg0 : i64 to complex<f32>
  %1 = complex.bitcast %0 : complex<f32> to i64
  func.return %1 : i64
}

func.func @canon_arith_bitcast(%arg0 : f64) -> i64 {
  %0 = complex.bitcast %arg0 : f64 to complex<f32>
  %1 = complex.bitcast %0 : complex<f32> to i64
  func.return %1 : i64
}


func.func @double_bitcast(%arg0 : f64) -> complex<f32> {
  %0 = arith.bitcast %arg0 : f64 to i64
  %1 = complex.bitcast %0 : i64 to complex<f32>
  func.return %1 : complex<f32>
}

func.func @double_reverse_bitcast(%arg0 : complex<f32>) -> f64 {
  %0 = complex.bitcast %arg0 : complex<f32> to i64
  %1 = arith.bitcast %0 : i64 to f64
  func.return %1 : f64
}

func.func @div_one_f16() -> complex<f16> {
  %one = complex.constant [1.0 : f16, 2.0 : f16] : complex<f16>
  %two = complex.constant [1.0 : f16, 0.0 : f16] : complex<f16>
  %div = complex.div %one, %two : complex<f16>
  return %div : complex<f16>
}

func.func @div_one_f32() -> complex<f32> {
  %one = complex.constant [1.0 : f32, 2.0 : f32] : complex<f32>
  %two = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %div = complex.div %one, %two : complex<f32>
  return %div : complex<f32>
}

func.func @div_one_f64() -> complex<f64> {
  %one = complex.constant [1.0 : f64, 2.0 : f64] : complex<f64>
  %two = complex.constant [1.0 : f64, 0.0 : f64] : complex<f64>
  %div = complex.div %one, %two : complex<f64>
  return %div : complex<f64>
}

func.func @div_one_f80() -> complex<f80> {
  %one = complex.constant [1.0 : f80, 2.0 : f80] : complex<f80>
  %two = complex.constant [1.0 : f80, 0.0 : f80] : complex<f80>
  %div = complex.div %one, %two : complex<f80>
  return %div : complex<f80>
}

func.func @div_one_f128() -> complex<f128> {
  %one = complex.constant [1.0 : f128, 2.0 : f128] : complex<f128>
  %two = complex.constant [1.0 : f128, 0.0 : f128] : complex<f128>
  %div = complex.div %one, %two : complex<f128>
  return %div : complex<f128>
}

func.func @div_op_with_rhs_has_nan_real() -> complex<f32> {
  %a = complex.constant [0x7fffffff : f32, 1.0 : f32]: complex<f32>
  %b = complex.constant [1.0: f32, 0.0 : f32]: complex<f32>
  %div = complex.div %a, %b : complex<f32>
  return %div : complex<f32>
}

func.func @div_op_with_rhs_has_nan_imag() -> complex<f32> {
  %a = complex.constant [1.0 : f32, 0x7fffffff : f32]: complex<f32>
  %b = complex.constant [1.0: f32, 0.0 : f32]: complex<f32>
  %div = complex.div %a, %b : complex<f32>
  return %div : complex<f32>
}

func.func @div_op_with_rhs_has_nan_real_imag() -> complex<f32> {
  %a = complex.constant [0x7fffffff : f32, 0x7fffffff : f32]: complex<f32>
  %b = complex.constant [1.0: f32, 0.0 : f32]: complex<f32>
  %div = complex.div %a, %b : complex<f32>
  return %div : complex<f32>
}

func.func @div_op_non_constant_lhs_with_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
  %a = complex.create %arg0, %arg1 : complex<f32>
  %b = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %div = complex.div %a, %b fastmath<nnan> : complex<f32>
  return %div: complex<f32>
}

func.func @div_op_non_constant_lhs_without_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
  %a = complex.create %arg0, %arg1 : complex<f32>
  %b = complex.constant [1.0 : f32, 0.0 : f32] : complex<f32>
  %div = complex.div %a, %b : complex<f32>
  return %div: complex<f32>
}
"#,
            custom: r#"module {
  func.func @create_of_real_and_imag(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.re %arg0 : complex<f32>
    %1 = complex.im %arg0 : complex<f32>
    %2 = complex.create %0, %1 : complex<f32>
    return %2 : complex<f32>
  }
  func.func @create_of_real_and_imag_different_operand(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.re %arg0 : complex<f32>
    %1 = complex.im %arg1 : complex<f32>
    %2 = complex.create %0, %1 : complex<f32>
    return %2 : complex<f32>
  }
  func.func @real_of_const() -> f32 {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.re %cst : complex<f32>
    return %0 : f32
  }
  func.func @real_of_create_op() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 0.000000e+00 : f32
    %0 = complex.create %cst, %cst_0 : complex<f32>
    %1 = complex.re %0 : complex<f32>
    return %1 : f32
  }
  func.func @imag_of_const() -> f32 {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.im %cst : complex<f32>
    return %0 : f32
  }
  func.func @imag_of_create_op() -> f32 {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 0.000000e+00 : f32
    %0 = complex.create %cst, %cst_0 : complex<f32>
    %1 = complex.im %0 : complex<f32>
    return %1 : f32
  }
  func.func @complex_add_sub_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    %1 = complex.add %0, %cst_0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_add_sub_rhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    %1 = complex.add %cst_0, %0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_neg_neg() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.neg %cst : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_log_exp() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.exp %cst : complex<f32>
    %1 = complex.log %0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_exp_log() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.log %cst : complex<f32>
    %1 = complex.exp %0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_conj_conj() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.conj %cst : complex<f32>
    %1 = complex.conj %0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_add_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.add %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @complex_sub_add_lhs() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %0 = complex.add %cst, %cst_0 : complex<f32>
    %1 = complex.sub %0, %cst_0 : complex<f32>
    return %1 : complex<f32>
  }
  func.func @complex_sub_zero() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [0.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.sub %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @re_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    %2 = complex.re %1 : complex<f32>
    return %2 : f32
  }
  func.func @im_neg(%arg0: f32, %arg1: f32) -> f32 {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %1 = complex.neg %0 : complex<f32>
    %2 = complex.im %1 : complex<f32>
    return %2 : f32
  }
  func.func @mul_one_f16(%arg0: f16, %arg1: f16) -> complex<f16> {
    %0 = complex.create %arg0, %arg1 : complex<f16>
    %cst = complex.constant [1.000000e+00 : f16, 0.000000e+00 : f16] : complex<f16>
    %1 = complex.mul %0, %cst : complex<f16>
    return %1 : complex<f16>
  }
  func.func @mul_one_f32(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.mul %0, %cst : complex<f32>
    return %1 : complex<f32>
  }
  func.func @mul_one_f64(%arg0: f64, %arg1: f64) -> complex<f64> {
    %0 = complex.create %arg0, %arg1 : complex<f64>
    %cst = complex.constant [1.000000e+00, 0.000000e+00] : complex<f64>
    %1 = complex.mul %0, %cst : complex<f64>
    return %1 : complex<f64>
  }
  func.func @mul_one_f80(%arg0: f80, %arg1: f80) -> complex<f80> {
    %0 = complex.create %arg0, %arg1 : complex<f80>
    %cst = complex.constant [1.000000e+00 : f80, 0.000000e+00 : f80] : complex<f80>
    %1 = complex.mul %0, %cst : complex<f80>
    return %1 : complex<f80>
  }
  func.func @mul_one_f128(%arg0: f128, %arg1: f128) -> complex<f128> {
    %0 = complex.create %arg0, %arg1 : complex<f128>
    %cst = complex.constant [1.000000e+00 : f128, 0.000000e+00 : f128] : complex<f128>
    %1 = complex.mul %0, %cst : complex<f128>
    return %1 : complex<f128>
  }
  func.func @fold_between_complex(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.bitcast %arg0 : complex<f32> to i64
    %1 = complex.bitcast %0 : i64 to complex<f32>
    return %1 : complex<f32>
  }
  func.func @fold_between_i64(%arg0: i64) -> i64 {
    %0 = complex.bitcast %arg0 : i64 to complex<f32>
    %1 = complex.bitcast %0 : complex<f32> to i64
    return %1 : i64
  }
  func.func @canon_arith_bitcast(%arg0: f64) -> i64 {
    %0 = complex.bitcast %arg0 : f64 to complex<f32>
    %1 = complex.bitcast %0 : complex<f32> to i64
    return %1 : i64
  }
  func.func @double_bitcast(%arg0: f64) -> complex<f32> {
    %0 = arith.bitcast %arg0 : f64 to i64
    %1 = complex.bitcast %0 : i64 to complex<f32>
    return %1 : complex<f32>
  }
  func.func @double_reverse_bitcast(%arg0: complex<f32>) -> f64 {
    %0 = complex.bitcast %arg0 : complex<f32> to i64
    %1 = arith.bitcast %0 : i64 to f64
    return %1 : f64
  }
  func.func @div_one_f16() -> complex<f16> {
    %cst = complex.constant [1.000000e+00 : f16, 2.000000e+00 : f16] : complex<f16>
    %cst_0 = complex.constant [1.000000e+00 : f16, 0.000000e+00 : f16] : complex<f16>
    %0 = complex.div %cst, %cst_0 : complex<f16>
    return %0 : complex<f16>
  }
  func.func @div_one_f32() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 2.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @div_one_f64() -> complex<f64> {
    %cst = complex.constant [1.000000e+00, 2.000000e+00] : complex<f64>
    %cst_0 = complex.constant [1.000000e+00, 0.000000e+00] : complex<f64>
    %0 = complex.div %cst, %cst_0 : complex<f64>
    return %0 : complex<f64>
  }
  func.func @div_one_f80() -> complex<f80> {
    %cst = complex.constant [1.000000e+00 : f80, 2.000000e+00 : f80] : complex<f80>
    %cst_0 = complex.constant [1.000000e+00 : f80, 0.000000e+00 : f80] : complex<f80>
    %0 = complex.div %cst, %cst_0 : complex<f80>
    return %0 : complex<f80>
  }
  func.func @div_one_f128() -> complex<f128> {
    %cst = complex.constant [1.000000e+00 : f128, 2.000000e+00 : f128] : complex<f128>
    %cst_0 = complex.constant [1.000000e+00 : f128, 0.000000e+00 : f128] : complex<f128>
    %0 = complex.div %cst, %cst_0 : complex<f128>
    return %0 : complex<f128>
  }
  func.func @div_op_with_rhs_has_nan_real() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 1.000000e+00 : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @div_op_with_rhs_has_nan_imag() -> complex<f32> {
    %cst = complex.constant [1.000000e+00 : f32, 0x7FFFFFFF : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @div_op_with_rhs_has_nan_real_imag() -> complex<f32> {
    %cst = complex.constant [0x7FFFFFFF : f32, 0x7FFFFFFF : f32] : complex<f32>
    %cst_0 = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %0 = complex.div %cst, %cst_0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @div_op_non_constant_lhs_with_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.div %0, %cst fastmath<nnan> : complex<f32>
    return %1 : complex<f32>
  }
  func.func @div_op_non_constant_lhs_without_fast_math(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    %cst = complex.constant [1.000000e+00 : f32, 0.000000e+00 : f32] : complex<f32>
    %1 = complex.div %0, %cst : complex<f32>
    return %1 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "create_of_real_and_imag"}> ({
  ^bb0(%arg25: complex<f32>):
    %106 = "complex.re"(%arg25) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %107 = "complex.im"(%arg25) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %108 = "complex.create"(%106, %107) : (f32, f32) -> complex<f32>
    "func.return"(%108) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "create_of_real_and_imag_different_operand"}> ({
  ^bb0(%arg23: complex<f32>, %arg24: complex<f32>):
    %103 = "complex.re"(%arg23) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %104 = "complex.im"(%arg24) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %105 = "complex.create"(%103, %104) : (f32, f32) -> complex<f32>
    "func.return"(%105) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "real_of_const"}> ({
    %101 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %102 = "complex.re"(%101) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%102) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "real_of_create_op"}> ({
    %97 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %98 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %99 = "complex.create"(%97, %98) : (f32, f32) -> complex<f32>
    %100 = "complex.re"(%99) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%100) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "imag_of_const"}> ({
    %95 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %96 = "complex.im"(%95) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%96) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "imag_of_create_op"}> ({
    %91 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %92 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %93 = "complex.create"(%91, %92) : (f32, f32) -> complex<f32>
    %94 = "complex.im"(%93) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%94) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_add_sub_lhs"}> ({
    %87 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %88 = "complex.constant"() <{value = [0.000000e+00 : f32, 2.000000e+00 : f32]}> : () -> complex<f32>
    %89 = "complex.sub"(%87, %88) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %90 = "complex.add"(%89, %88) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%90) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_add_sub_rhs"}> ({
    %83 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %84 = "complex.constant"() <{value = [0.000000e+00 : f32, 2.000000e+00 : f32]}> : () -> complex<f32>
    %85 = "complex.sub"(%83, %84) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %86 = "complex.add"(%84, %85) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%86) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_neg_neg"}> ({
    %80 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %81 = "complex.neg"(%80) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %82 = "complex.neg"(%81) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%82) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_log_exp"}> ({
    %77 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %78 = "complex.exp"(%77) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %79 = "complex.log"(%78) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%79) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_exp_log"}> ({
    %74 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %75 = "complex.log"(%74) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %76 = "complex.exp"(%75) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%76) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_conj_conj"}> ({
    %71 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %72 = "complex.conj"(%71) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %73 = "complex.conj"(%72) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%73) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_add_zero"}> ({
    %68 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %69 = "complex.constant"() <{value = [0.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %70 = "complex.add"(%68, %69) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%70) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_sub_add_lhs"}> ({
    %64 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %65 = "complex.constant"() <{value = [0.000000e+00 : f32, 2.000000e+00 : f32]}> : () -> complex<f32>
    %66 = "complex.add"(%64, %65) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %67 = "complex.sub"(%66, %65) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%67) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "complex_sub_zero"}> ({
    %61 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %62 = "complex.constant"() <{value = [0.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %63 = "complex.sub"(%61, %62) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%63) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "re_neg"}> ({
  ^bb0(%arg21: f32, %arg22: f32):
    %58 = "complex.create"(%arg21, %arg22) : (f32, f32) -> complex<f32>
    %59 = "complex.neg"(%58) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %60 = "complex.re"(%59) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%60) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "im_neg"}> ({
  ^bb0(%arg19: f32, %arg20: f32):
    %55 = "complex.create"(%arg19, %arg20) : (f32, f32) -> complex<f32>
    %56 = "complex.neg"(%55) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %57 = "complex.im"(%56) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%57) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, f16) -> complex<f16>, sym_name = "mul_one_f16"}> ({
  ^bb0(%arg17: f16, %arg18: f16):
    %52 = "complex.create"(%arg17, %arg18) : (f16, f16) -> complex<f16>
    %53 = "complex.constant"() <{value = [1.000000e+00 : f16, 0.000000e+00 : f16]}> : () -> complex<f16>
    %54 = "complex.mul"(%52, %53) <{fastmath = #arith.fastmath<none>}> : (complex<f16>, complex<f16>) -> complex<f16>
    "func.return"(%54) : (complex<f16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> complex<f32>, sym_name = "mul_one_f32"}> ({
  ^bb0(%arg15: f32, %arg16: f32):
    %49 = "complex.create"(%arg15, %arg16) : (f32, f32) -> complex<f32>
    %50 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %51 = "complex.mul"(%49, %50) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%51) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64, f64) -> complex<f64>, sym_name = "mul_one_f64"}> ({
  ^bb0(%arg13: f64, %arg14: f64):
    %46 = "complex.create"(%arg13, %arg14) : (f64, f64) -> complex<f64>
    %47 = "complex.constant"() <{value = [1.000000e+00, 0.000000e+00]}> : () -> complex<f64>
    %48 = "complex.mul"(%46, %47) <{fastmath = #arith.fastmath<none>}> : (complex<f64>, complex<f64>) -> complex<f64>
    "func.return"(%48) : (complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f80, f80) -> complex<f80>, sym_name = "mul_one_f80"}> ({
  ^bb0(%arg11: f80, %arg12: f80):
    %43 = "complex.create"(%arg11, %arg12) : (f80, f80) -> complex<f80>
    %44 = "complex.constant"() <{value = [1.000000e+00 : f80, 0.000000e+00 : f80]}> : () -> complex<f80>
    %45 = "complex.mul"(%43, %44) <{fastmath = #arith.fastmath<none>}> : (complex<f80>, complex<f80>) -> complex<f80>
    "func.return"(%45) : (complex<f80>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f128, f128) -> complex<f128>, sym_name = "mul_one_f128"}> ({
  ^bb0(%arg9: f128, %arg10: f128):
    %40 = "complex.create"(%arg9, %arg10) : (f128, f128) -> complex<f128>
    %41 = "complex.constant"() <{value = [1.000000e+00 : f128, 0.000000e+00 : f128]}> : () -> complex<f128>
    %42 = "complex.mul"(%40, %41) <{fastmath = #arith.fastmath<none>}> : (complex<f128>, complex<f128>) -> complex<f128>
    "func.return"(%42) : (complex<f128>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "fold_between_complex"}> ({
  ^bb0(%arg8: complex<f32>):
    %38 = "complex.bitcast"(%arg8) : (complex<f32>) -> i64
    %39 = "complex.bitcast"(%38) : (i64) -> complex<f32>
    "func.return"(%39) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "fold_between_i64"}> ({
  ^bb0(%arg7: i64):
    %36 = "complex.bitcast"(%arg7) : (i64) -> complex<f32>
    %37 = "complex.bitcast"(%36) : (complex<f32>) -> i64
    "func.return"(%37) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> i64, sym_name = "canon_arith_bitcast"}> ({
  ^bb0(%arg6: f64):
    %34 = "complex.bitcast"(%arg6) : (f64) -> complex<f32>
    %35 = "complex.bitcast"(%34) : (complex<f32>) -> i64
    "func.return"(%35) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> complex<f32>, sym_name = "double_bitcast"}> ({
  ^bb0(%arg5: f64):
    %32 = "arith.bitcast"(%arg5) : (f64) -> i64
    %33 = "complex.bitcast"(%32) : (i64) -> complex<f32>
    "func.return"(%33) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> f64, sym_name = "double_reverse_bitcast"}> ({
  ^bb0(%arg4: complex<f32>):
    %30 = "complex.bitcast"(%arg4) : (complex<f32>) -> i64
    %31 = "arith.bitcast"(%30) : (i64) -> f64
    "func.return"(%31) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f16>, sym_name = "div_one_f16"}> ({
    %27 = "complex.constant"() <{value = [1.000000e+00 : f16, 2.000000e+00 : f16]}> : () -> complex<f16>
    %28 = "complex.constant"() <{value = [1.000000e+00 : f16, 0.000000e+00 : f16]}> : () -> complex<f16>
    %29 = "complex.div"(%27, %28) <{fastmath = #arith.fastmath<none>}> : (complex<f16>, complex<f16>) -> complex<f16>
    "func.return"(%29) : (complex<f16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "div_one_f32"}> ({
    %24 = "complex.constant"() <{value = [1.000000e+00 : f32, 2.000000e+00 : f32]}> : () -> complex<f32>
    %25 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %26 = "complex.div"(%24, %25) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%26) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f64>, sym_name = "div_one_f64"}> ({
    %21 = "complex.constant"() <{value = [1.000000e+00, 2.000000e+00]}> : () -> complex<f64>
    %22 = "complex.constant"() <{value = [1.000000e+00, 0.000000e+00]}> : () -> complex<f64>
    %23 = "complex.div"(%21, %22) <{fastmath = #arith.fastmath<none>}> : (complex<f64>, complex<f64>) -> complex<f64>
    "func.return"(%23) : (complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f80>, sym_name = "div_one_f80"}> ({
    %18 = "complex.constant"() <{value = [1.000000e+00 : f80, 2.000000e+00 : f80]}> : () -> complex<f80>
    %19 = "complex.constant"() <{value = [1.000000e+00 : f80, 0.000000e+00 : f80]}> : () -> complex<f80>
    %20 = "complex.div"(%18, %19) <{fastmath = #arith.fastmath<none>}> : (complex<f80>, complex<f80>) -> complex<f80>
    "func.return"(%20) : (complex<f80>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f128>, sym_name = "div_one_f128"}> ({
    %15 = "complex.constant"() <{value = [1.000000e+00 : f128, 2.000000e+00 : f128]}> : () -> complex<f128>
    %16 = "complex.constant"() <{value = [1.000000e+00 : f128, 0.000000e+00 : f128]}> : () -> complex<f128>
    %17 = "complex.div"(%15, %16) <{fastmath = #arith.fastmath<none>}> : (complex<f128>, complex<f128>) -> complex<f128>
    "func.return"(%17) : (complex<f128>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "div_op_with_rhs_has_nan_real"}> ({
    %12 = "complex.constant"() <{value = [0x7FFFFFFF : f32, 1.000000e+00 : f32]}> : () -> complex<f32>
    %13 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %14 = "complex.div"(%12, %13) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%14) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "div_op_with_rhs_has_nan_imag"}> ({
    %9 = "complex.constant"() <{value = [1.000000e+00 : f32, 0x7FFFFFFF : f32]}> : () -> complex<f32>
    %10 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %11 = "complex.div"(%9, %10) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%11) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> complex<f32>, sym_name = "div_op_with_rhs_has_nan_real_imag"}> ({
    %6 = "complex.constant"() <{value = [0x7FFFFFFF : f32, 0x7FFFFFFF : f32]}> : () -> complex<f32>
    %7 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %8 = "complex.div"(%6, %7) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%8) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> complex<f32>, sym_name = "div_op_non_constant_lhs_with_fast_math"}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %3 = "complex.create"(%arg2, %arg3) : (f32, f32) -> complex<f32>
    %4 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %5 = "complex.div"(%3, %4) <{fastmath = #arith.fastmath<nnan>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%5) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> complex<f32>, sym_name = "div_op_non_constant_lhs_without_fast_math"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "complex.create"(%arg0, %arg1) : (f32, f32) -> complex<f32>
    %1 = "complex.constant"() <{value = [1.000000e+00 : f32, 0.000000e+00 : f32]}> : () -> complex<f32>
    %2 = "complex.div"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%2) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept complex_dialect_cover_1 {
            input: r#"func.func @test_unary(%input: tensor<?xcomplex<f32>>,
                      %func: (complex<f32>) -> complex<f32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %size = tensor.dim %input, %c0: tensor<?xcomplex<f32>>

  scf.for %i = %c0 to %size step %c1 {
    %elem = tensor.extract %input[%i]: tensor<?xcomplex<f32>>

    %val = func.call_indirect %func(%elem) : (complex<f32>) -> complex<f32>
    %real = complex.re %val : complex<f32>
    %imag = complex.im %val: complex<f32>
    vector.print %real : f32
    vector.print %imag : f32
    scf.yield
  }
  func.return
}

func.func @sqrt(%arg: complex<f32>) -> complex<f32> {
  %sqrt = complex.sqrt %arg : complex<f32>
  func.return %sqrt : complex<f32>
}

func.func @tanh(%arg: complex<f32>) -> complex<f32> {
  %tanh = complex.tanh %arg : complex<f32>
  func.return %tanh : complex<f32>
}

func.func @rsqrt(%arg: complex<f32>) -> complex<f32> {
  %sqrt = complex.rsqrt %arg : complex<f32>
  func.return %sqrt : complex<f32>
}

func.func @conj(%arg: complex<f32>) -> complex<f32> {
  %conj = complex.conj %arg : complex<f32>
  func.return %conj : complex<f32>
}

func.func @exp(%arg: complex<f32>) -> complex<f32> {
  %exp = complex.exp %arg : complex<f32>
  func.return %exp : complex<f32>
}

// %input contains pairs of lhs, rhs, i.e. [lhs_0, rhs_0, lhs_1, rhs_1,...]
func.func @test_binary(%input: tensor<?xcomplex<f32>>,
                       %func: (complex<f32>, complex<f32>) -> complex<f32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c2 = arith.constant 2 : index
  %size = tensor.dim %input, %c0: tensor<?xcomplex<f32>>

  scf.for %i = %c0 to %size step %c2 {
    %lhs = tensor.extract %input[%i]: tensor<?xcomplex<f32>>
    %i_next = arith.addi %i, %c1 : index
    %rhs = tensor.extract %input[%i_next]: tensor<?xcomplex<f32>>

    %val = func.call_indirect %func(%lhs, %rhs)
      : (complex<f32>, complex<f32>) -> complex<f32>
    %real = complex.re %val : complex<f32>
    %imag = complex.im %val: complex<f32>
    vector.print %real : f32
    vector.print %imag : f32
    scf.yield
  }
  func.return
}

func.func @atan2(%lhs: complex<f32>, %rhs: complex<f32>) -> complex<f32> {
  %atan2 = complex.atan2 %lhs, %rhs : complex<f32>
  func.return %atan2 : complex<f32>
}

func.func @pow(%lhs: complex<f32>, %rhs: complex<f32>) -> complex<f32> {
  %pow = complex.pow %lhs, %rhs : complex<f32>
  func.return %pow : complex<f32>
}

func.func @test_element(%input: tensor<?xcomplex<f32>>,
                      %func: (complex<f32>) -> f32) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %size = tensor.dim %input, %c0: tensor<?xcomplex<f32>>

  scf.for %i = %c0 to %size step %c1 {
    %elem = tensor.extract %input[%i]: tensor<?xcomplex<f32>>

    %val = func.call_indirect %func(%elem) : (complex<f32>) -> f32
    vector.print %val : f32
    scf.yield
  }
  func.return
}

func.func @angle(%arg: complex<f32>) -> f32 {
  %angle = complex.angle %arg : complex<f32>
  func.return %angle : f32
}

func.func @test_element_f64(%input: tensor<?xcomplex<f64>>,
                      %func: (complex<f64>) -> f64) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %size = tensor.dim %input, %c0: tensor<?xcomplex<f64>>

  scf.for %i = %c0 to %size step %c1 {
    %elem = tensor.extract %input[%i]: tensor<?xcomplex<f64>>

    %val = func.call_indirect %func(%elem) : (complex<f64>) -> f64
    vector.print %val : f64
    scf.yield
  }
  func.return
}

func.func @abs(%arg: complex<f64>) -> f64 {
  %abs = complex.abs %arg : complex<f64>
  func.return %abs : f64
}

func.func @entry() {
  // complex.sqrt test
  %sqrt_test = arith.constant dense<[
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (0.0, 1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0)
  ]> : tensor<7xcomplex<f32>>
  %sqrt_test_cast = tensor.cast %sqrt_test
    :  tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>

  %sqrt_func = func.constant @sqrt : (complex<f32>) -> complex<f32>
  call @test_unary(%sqrt_test_cast, %sqrt_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()

  // complex.atan2 test
  %atan2_test = arith.constant dense<[
    (1.0, 2.0), (2.0, 1.0),
    (1.0, 1.0), (1.0, 0.0),
    (1.0, 1.0), (1.0, 1.0)
  ]> : tensor<6xcomplex<f32>>
  %atan2_test_cast = tensor.cast %atan2_test
    :  tensor<6xcomplex<f32>> to tensor<?xcomplex<f32>>

  %atan2_func = func.constant @atan2 : (complex<f32>, complex<f32>)
    -> complex<f32>
  call @test_binary(%atan2_test_cast, %atan2_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>)
    -> complex<f32>) -> ()

  // complex.pow test
  %pow_test = arith.constant dense<[
    (0.0, 0.0), (0.0, 0.0),
    (0.0, 0.0), (1.0, 0.0),
    (0.0, 0.0), (-1.0, 0.0),
    // Ignoring the sign of nan as that can't be tested in platform agnostic manner. See: #58531
    (1.0, 1.0), (1.0, 1.0)
  ]> : tensor<8xcomplex<f32>>
  %pow_test_cast = tensor.cast %pow_test
    :  tensor<8xcomplex<f32>> to tensor<?xcomplex<f32>>

  %pow_func = func.constant @pow : (complex<f32>, complex<f32>)
    -> complex<f32>
  call @test_binary(%pow_test_cast, %pow_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>)
    -> complex<f32>) -> ()

  // complex.tanh test
  %tanh_test = arith.constant dense<[
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (0.0, 1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0)
  ]> : tensor<7xcomplex<f32>>
  %tanh_test_cast = tensor.cast %tanh_test
    :  tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>

  %tanh_func = func.constant @tanh : (complex<f32>) -> complex<f32>
  call @test_unary(%tanh_test_cast, %tanh_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()

  // complex.rsqrt test
  %rsqrt_test = arith.constant dense<[
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (0.0, 1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0)
  ]> : tensor<7xcomplex<f32>>
  %rsqrt_test_cast = tensor.cast %rsqrt_test
    :  tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>

  %rsqrt_func = func.constant @rsqrt : (complex<f32>) -> complex<f32>
  call @test_unary(%rsqrt_test_cast, %rsqrt_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()

  // complex.conj test
  %conj_test = arith.constant dense<[
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (0.0, 1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0)
  ]> : tensor<7xcomplex<f32>>
  %conj_test_cast = tensor.cast %conj_test
    :  tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>

  %conj_func = func.constant @conj : (complex<f32>) -> complex<f32>
  call @test_unary(%conj_test_cast, %conj_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()

  // complex.angle test
  %angle_test = arith.constant dense<[
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (0.0, 1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0)
  ]> : tensor<7xcomplex<f32>>
  %angle_test_cast = tensor.cast %angle_test
    :  tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>

  %angle_func = func.constant @angle : (complex<f32>) -> f32
  call @test_element(%angle_test_cast, %angle_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> f32) -> ()

  // complex.abs test
  %abs_test = arith.constant dense<[
    (1.0, 1.0),
    (1.0e300, 1.0e300),
    (1.0e-300, 1.0e-300),
    (5.0, 0.0),
    (0.0, 6.0),
    (7.0, 8.0),
    (-1.0, -1.0),
    (-1.0e300, -1.0e300),
    (-1.0, 0.0),
    (0.0, -1.0)
  ]> : tensor<10xcomplex<f64>>
  %abs_test_cast = tensor.cast %abs_test
    :  tensor<10xcomplex<f64>> to tensor<?xcomplex<f64>>

  %abs_func = func.constant @abs : (complex<f64>) -> f64

  call @test_element_f64(%abs_test_cast, %abs_func)
    : (tensor<?xcomplex<f64>>, (complex<f64>) -> f64) -> ()

  // complex.exp test
  %exp_test = arith.constant dense<[
    (1.0, 2.0),

    // The first case to consider is overflow of exp(real_part). If computed
    // directly, this yields inf * 0 = NaN, which is incorrect.
    (500.0, 0.0),

    // In this case, the overflow of exp(real_part) is compensated when
    // sin(imag_part) is close to zero, yielding a finite imaginary part.
    (90.0238094, 5.900613e-39)
  ]> : tensor<3xcomplex<f32>>
  %exp_test_cast = tensor.cast %exp_test
    :  tensor<3xcomplex<f32>> to tensor<?xcomplex<f32>>

  %exp_func = func.constant @exp : (complex<f32>) -> complex<f32>
  call @test_unary(%exp_test_cast, %exp_func)
    : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()

  func.return
}
"#,
            custom: r#"module {
  func.func @test_unary(%arg0: tensor<?xcomplex<f32>>, %arg1: (complex<f32>) -> complex<f32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xcomplex<f32>>
    scf.for %arg2 = %c0 to %dim step %c1 {
      %extracted = tensor.extract %arg0[%arg2] : tensor<?xcomplex<f32>>
      %0 = func.call_indirect %arg1(%extracted) : (complex<f32>) -> complex<f32>
      %1 = complex.re %0 : complex<f32>
      %2 = complex.im %0 : complex<f32>
      vector.print %1 : f32
      vector.print %2 : f32
    }
    return
  }
  func.func @sqrt(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.sqrt %arg0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @tanh(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.tanh %arg0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @rsqrt(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.rsqrt %arg0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @conj(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.conj %arg0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @exp(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.exp %arg0 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @test_binary(%arg0: tensor<?xcomplex<f32>>, %arg1: (complex<f32>, complex<f32>) -> complex<f32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xcomplex<f32>>
    scf.for %arg2 = %c0 to %dim step %c2 {
      %extracted = tensor.extract %arg0[%arg2] : tensor<?xcomplex<f32>>
      %0 = arith.addi %arg2, %c1 : index
      %extracted_0 = tensor.extract %arg0[%0] : tensor<?xcomplex<f32>>
      %1 = func.call_indirect %arg1(%extracted, %extracted_0) : (complex<f32>, complex<f32>) -> complex<f32>
      %2 = complex.re %1 : complex<f32>
      %3 = complex.im %1 : complex<f32>
      vector.print %2 : f32
      vector.print %3 : f32
    }
    return
  }
  func.func @atan2(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.atan2 %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @pow(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.pow %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @test_element(%arg0: tensor<?xcomplex<f32>>, %arg1: (complex<f32>) -> f32) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xcomplex<f32>>
    scf.for %arg2 = %c0 to %dim step %c1 {
      %extracted = tensor.extract %arg0[%arg2] : tensor<?xcomplex<f32>>
      %0 = func.call_indirect %arg1(%extracted) : (complex<f32>) -> f32
      vector.print %0 : f32
    }
    return
  }
  func.func @angle(%arg0: complex<f32>) -> f32 {
    %0 = complex.angle %arg0 : complex<f32>
    return %0 : f32
  }
  func.func @test_element_f64(%arg0: tensor<?xcomplex<f64>>, %arg1: (complex<f64>) -> f64) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xcomplex<f64>>
    scf.for %arg2 = %c0 to %dim step %c1 {
      %extracted = tensor.extract %arg0[%arg2] : tensor<?xcomplex<f64>>
      %0 = func.call_indirect %arg1(%extracted) : (complex<f64>) -> f64
      vector.print %0 : f64
    }
    return
  }
  func.func @abs(%arg0: complex<f64>) -> f64 {
    %0 = complex.abs %arg0 : complex<f64>
    return %0 : f64
  }
  func.func @entry() {
    %cst = arith.constant dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>
    %cast = tensor.cast %cst : tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f = constant @sqrt : (complex<f32>) -> complex<f32>
    call @test_unary(%cast, %f) : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %cst_0 = arith.constant dense<[(1.000000e+00,2.000000e+00), (2.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<6xcomplex<f32>>
    %cast_1 = tensor.cast %cst_0 : tensor<6xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_2 = constant @atan2 : (complex<f32>, complex<f32>) -> complex<f32>
    call @test_binary(%cast_1, %f_2) : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>) -> complex<f32>) -> ()
    %cst_3 = arith.constant dense<[(0.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (1.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (-1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<8xcomplex<f32>>
    %cast_4 = tensor.cast %cst_3 : tensor<8xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_5 = constant @pow : (complex<f32>, complex<f32>) -> complex<f32>
    call @test_binary(%cast_4, %f_5) : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>) -> complex<f32>) -> ()
    %cst_6 = arith.constant dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>
    %cast_7 = tensor.cast %cst_6 : tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_8 = constant @tanh : (complex<f32>) -> complex<f32>
    call @test_unary(%cast_7, %f_8) : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %cst_9 = arith.constant dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>
    %cast_10 = tensor.cast %cst_9 : tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_11 = constant @rsqrt : (complex<f32>) -> complex<f32>
    call @test_unary(%cast_10, %f_11) : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %cst_12 = arith.constant dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>
    %cast_13 = tensor.cast %cst_12 : tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_14 = constant @conj : (complex<f32>) -> complex<f32>
    call @test_unary(%cast_13, %f_14) : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %cst_15 = arith.constant dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>
    %cast_16 = tensor.cast %cst_15 : tensor<7xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_17 = constant @angle : (complex<f32>) -> f32
    call @test_element(%cast_16, %f_17) : (tensor<?xcomplex<f32>>, (complex<f32>) -> f32) -> ()
    %cst_18 = arith.constant dense<[(1.000000e+00,1.000000e+00), (1.000000e+300,1.000000e+300), (1.000000e-300,1.000000e-300), (5.000000e+00,0.000000e+00), (0.000000e+00,6.000000e+00), (7.000000e+00,8.000000e+00), (-1.000000e+00,-1.000000e+00), (-1.000000e+300,-1.000000e+300), (-1.000000e+00,0.000000e+00), (0.000000e+00,-1.000000e+00)]> : tensor<10xcomplex<f64>>
    %cast_19 = tensor.cast %cst_18 : tensor<10xcomplex<f64>> to tensor<?xcomplex<f64>>
    %f_20 = constant @abs : (complex<f64>) -> f64
    call @test_element_f64(%cast_19, %f_20) : (tensor<?xcomplex<f64>>, (complex<f64>) -> f64) -> ()
    %cst_21 = arith.constant dense<[(1.000000e+00,2.000000e+00), (5.000000e+02,0.000000e+00), (90.0238113,5.9006128E-39)]> : tensor<3xcomplex<f32>>
    %cast_22 = tensor.cast %cst_21 : tensor<3xcomplex<f32>> to tensor<?xcomplex<f32>>
    %f_23 = constant @exp : (complex<f32>) -> complex<f32>
    call @test_unary(%cast_22, %f_23) : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> (), sym_name = "test_unary"}> ({
  ^bb0(%arg20: tensor<?xcomplex<f32>>, %arg21: (complex<f32>) -> complex<f32>):
    %56 = "arith.constant"() <{value = 0 : index}> : () -> index
    %57 = "arith.constant"() <{value = 1 : index}> : () -> index
    %58 = "tensor.dim"(%arg20, %56) : (tensor<?xcomplex<f32>>, index) -> index
    "scf.for"(%56, %58, %57) ({
    ^bb0(%arg22: index):
      %59 = "tensor.extract"(%arg20, %arg22) : (tensor<?xcomplex<f32>>, index) -> complex<f32>
      %60 = "func.call_indirect"(%arg21, %59) : ((complex<f32>) -> complex<f32>, complex<f32>) -> complex<f32>
      %61 = "complex.re"(%60) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
      %62 = "complex.im"(%60) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
      "vector.print"(%61) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "vector.print"(%62) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "sqrt"}> ({
  ^bb0(%arg19: complex<f32>):
    %55 = "complex.sqrt"(%arg19) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%55) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "tanh"}> ({
  ^bb0(%arg18: complex<f32>):
    %54 = "complex.tanh"(%arg18) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%54) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "rsqrt"}> ({
  ^bb0(%arg17: complex<f32>):
    %53 = "complex.rsqrt"(%arg17) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%53) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "conj"}> ({
  ^bb0(%arg16: complex<f32>):
    %52 = "complex.conj"(%arg16) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%52) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "exp"}> ({
  ^bb0(%arg15: complex<f32>):
    %51 = "complex.exp"(%arg15) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%51) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>) -> complex<f32>) -> (), sym_name = "test_binary"}> ({
  ^bb0(%arg12: tensor<?xcomplex<f32>>, %arg13: (complex<f32>, complex<f32>) -> complex<f32>):
    %41 = "arith.constant"() <{value = 0 : index}> : () -> index
    %42 = "arith.constant"() <{value = 1 : index}> : () -> index
    %43 = "arith.constant"() <{value = 2 : index}> : () -> index
    %44 = "tensor.dim"(%arg12, %41) : (tensor<?xcomplex<f32>>, index) -> index
    "scf.for"(%41, %44, %43) ({
    ^bb0(%arg14: index):
      %45 = "tensor.extract"(%arg12, %arg14) : (tensor<?xcomplex<f32>>, index) -> complex<f32>
      %46 = "arith.addi"(%arg14, %42) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %47 = "tensor.extract"(%arg12, %46) : (tensor<?xcomplex<f32>>, index) -> complex<f32>
      %48 = "func.call_indirect"(%arg13, %45, %47) : ((complex<f32>, complex<f32>) -> complex<f32>, complex<f32>, complex<f32>) -> complex<f32>
      %49 = "complex.re"(%48) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
      %50 = "complex.im"(%48) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
      "vector.print"(%49) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "vector.print"(%50) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "atan2"}> ({
  ^bb0(%arg10: complex<f32>, %arg11: complex<f32>):
    %40 = "complex.atan2"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%40) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "pow"}> ({
  ^bb0(%arg8: complex<f32>, %arg9: complex<f32>):
    %39 = "complex.pow"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%39) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xcomplex<f32>>, (complex<f32>) -> f32) -> (), sym_name = "test_element"}> ({
  ^bb0(%arg5: tensor<?xcomplex<f32>>, %arg6: (complex<f32>) -> f32):
    %34 = "arith.constant"() <{value = 0 : index}> : () -> index
    %35 = "arith.constant"() <{value = 1 : index}> : () -> index
    %36 = "tensor.dim"(%arg5, %34) : (tensor<?xcomplex<f32>>, index) -> index
    "scf.for"(%34, %36, %35) ({
    ^bb0(%arg7: index):
      %37 = "tensor.extract"(%arg5, %arg7) : (tensor<?xcomplex<f32>>, index) -> complex<f32>
      %38 = "func.call_indirect"(%arg6, %37) : ((complex<f32>) -> f32, complex<f32>) -> f32
      "vector.print"(%38) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "angle"}> ({
  ^bb0(%arg4: complex<f32>):
    %33 = "complex.angle"(%arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%33) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xcomplex<f64>>, (complex<f64>) -> f64) -> (), sym_name = "test_element_f64"}> ({
  ^bb0(%arg1: tensor<?xcomplex<f64>>, %arg2: (complex<f64>) -> f64):
    %28 = "arith.constant"() <{value = 0 : index}> : () -> index
    %29 = "arith.constant"() <{value = 1 : index}> : () -> index
    %30 = "tensor.dim"(%arg1, %28) : (tensor<?xcomplex<f64>>, index) -> index
    "scf.for"(%28, %30, %29) ({
    ^bb0(%arg3: index):
      %31 = "tensor.extract"(%arg1, %arg3) : (tensor<?xcomplex<f64>>, index) -> complex<f64>
      %32 = "func.call_indirect"(%arg2, %31) : ((complex<f64>) -> f64, complex<f64>) -> f64
      "vector.print"(%32) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f64>) -> f64, sym_name = "abs"}> ({
  ^bb0(%arg0: complex<f64>):
    %27 = "complex.abs"(%arg0) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> f64
    "func.return"(%27) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>}> : () -> tensor<7xcomplex<f32>>
    %1 = "tensor.cast"(%0) : (tensor<7xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %2 = "func.constant"() <{value = @sqrt}> : () -> ((complex<f32>) -> complex<f32>)
    "func.call"(%1, %2) <{callee = @test_unary}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %3 = "arith.constant"() <{value = dense<[(1.000000e+00,2.000000e+00), (2.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<6xcomplex<f32>>}> : () -> tensor<6xcomplex<f32>>
    %4 = "tensor.cast"(%3) : (tensor<6xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %5 = "func.constant"() <{value = @atan2}> : () -> ((complex<f32>, complex<f32>) -> complex<f32>)
    "func.call"(%4, %5) <{callee = @test_binary}> : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>) -> complex<f32>) -> ()
    %6 = "arith.constant"() <{value = dense<[(0.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (1.000000e+00,0.000000e+00), (0.000000e+00,0.000000e+00), (-1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<8xcomplex<f32>>}> : () -> tensor<8xcomplex<f32>>
    %7 = "tensor.cast"(%6) : (tensor<8xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %8 = "func.constant"() <{value = @pow}> : () -> ((complex<f32>, complex<f32>) -> complex<f32>)
    "func.call"(%7, %8) <{callee = @test_binary}> : (tensor<?xcomplex<f32>>, (complex<f32>, complex<f32>) -> complex<f32>) -> ()
    %9 = "arith.constant"() <{value = dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>}> : () -> tensor<7xcomplex<f32>>
    %10 = "tensor.cast"(%9) : (tensor<7xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %11 = "func.constant"() <{value = @tanh}> : () -> ((complex<f32>) -> complex<f32>)
    "func.call"(%10, %11) <{callee = @test_unary}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %12 = "arith.constant"() <{value = dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>}> : () -> tensor<7xcomplex<f32>>
    %13 = "tensor.cast"(%12) : (tensor<7xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %14 = "func.constant"() <{value = @rsqrt}> : () -> ((complex<f32>) -> complex<f32>)
    "func.call"(%13, %14) <{callee = @test_unary}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %15 = "arith.constant"() <{value = dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>}> : () -> tensor<7xcomplex<f32>>
    %16 = "tensor.cast"(%15) : (tensor<7xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %17 = "func.constant"() <{value = @conj}> : () -> ((complex<f32>) -> complex<f32>)
    "func.call"(%16, %17) <{callee = @test_unary}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    %18 = "arith.constant"() <{value = dense<[(-1.000000e+00,-1.000000e+00), (-1.000000e+00,1.000000e+00), (0.000000e+00,0.000000e+00), (0.000000e+00,1.000000e+00), (1.000000e+00,-1.000000e+00), (1.000000e+00,0.000000e+00), (1.000000e+00,1.000000e+00)]> : tensor<7xcomplex<f32>>}> : () -> tensor<7xcomplex<f32>>
    %19 = "tensor.cast"(%18) : (tensor<7xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %20 = "func.constant"() <{value = @angle}> : () -> ((complex<f32>) -> f32)
    "func.call"(%19, %20) <{callee = @test_element}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> f32) -> ()
    %21 = "arith.constant"() <{value = dense<[(1.000000e+00,1.000000e+00), (1.000000e+300,1.000000e+300), (1.000000e-300,1.000000e-300), (5.000000e+00,0.000000e+00), (0.000000e+00,6.000000e+00), (7.000000e+00,8.000000e+00), (-1.000000e+00,-1.000000e+00), (-1.000000e+300,-1.000000e+300), (-1.000000e+00,0.000000e+00), (0.000000e+00,-1.000000e+00)]> : tensor<10xcomplex<f64>>}> : () -> tensor<10xcomplex<f64>>
    %22 = "tensor.cast"(%21) : (tensor<10xcomplex<f64>>) -> tensor<?xcomplex<f64>>
    %23 = "func.constant"() <{value = @abs}> : () -> ((complex<f64>) -> f64)
    "func.call"(%22, %23) <{callee = @test_element_f64}> : (tensor<?xcomplex<f64>>, (complex<f64>) -> f64) -> ()
    %24 = "arith.constant"() <{value = dense<[(1.000000e+00,2.000000e+00), (5.000000e+02,0.000000e+00), (90.0238113,5.9006128E-39)]> : tensor<3xcomplex<f32>>}> : () -> tensor<3xcomplex<f32>>
    %25 = "tensor.cast"(%24) : (tensor<3xcomplex<f32>>) -> tensor<?xcomplex<f32>>
    %26 = "func.constant"() <{value = @exp}> : () -> ((complex<f32>) -> complex<f32>)
    "func.call"(%25, %26) <{callee = @test_unary}> : (tensor<?xcomplex<f32>>, (complex<f32>) -> complex<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept complex_dialect_cover_2 {
            input: r#"func.func @abs_caller(%f: complex<f32>, %d: complex<f64>) -> (f32, f64) {
  %rf = complex.abs %f : complex<f32>
  %rd = complex.abs %d : complex<f64>
  return %rf, %rd : f32, f64
}

func.func @cos_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %cf = complex.cos %f : complex<f32>
  %cd = complex.cos %d : complex<f64>
  return %cf, %cd : complex<f32>, complex<f64>
}

func.func @exp_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %ef = complex.exp %f : complex<f32>
  %ed = complex.exp %d : complex<f64>
  return %ef, %ed : complex<f32>, complex<f64>
}

func.func @log_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %lf = complex.log %f : complex<f32>
  %ld = complex.log %d : complex<f64>
  return %lf, %ld : complex<f32>, complex<f64>
}

func.func @pow_caller(%z: complex<f32>, %w: complex<f32>) -> complex<f32> {
  %r = complex.pow %z, %w : complex<f32>
  return %r : complex<f32>
}

func.func @powi_caller(%z: complex<f32>, %n: i32) -> complex<f32> {
  %r = complex.powi %z, %n : complex<f32>, i32
  return %r : complex<f32>
}

func.func @sin_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %sf2 = complex.sin %f : complex<f32>
  %sd2 = complex.sin %d : complex<f64>
  return %sf2, %sd2 : complex<f32>, complex<f64>
}

func.func @sqrt_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %sf = complex.sqrt %f : complex<f32>
  %sd = complex.sqrt %d : complex<f64>
  return %sf, %sd : complex<f32>, complex<f64>
}

func.func @tan_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %tf2 = complex.tan %f : complex<f32>
  %td2 = complex.tan %d : complex<f64>
  return %tf2, %td2 : complex<f32>, complex<f64>
}

func.func @tanh_caller(%f: complex<f32>, %d: complex<f64>) -> (complex<f32>, complex<f64>) {
  %tf = complex.tanh %f : complex<f32>
  %td = complex.tanh %d : complex<f64>
  return %tf, %td : complex<f32>, complex<f64>
}
"#,
            custom: r#"module {
  func.func @abs_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (f32, f64) {
    %0 = complex.abs %arg0 : complex<f32>
    %1 = complex.abs %arg1 : complex<f64>
    return %0, %1 : f32, f64
  }
  func.func @cos_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.cos %arg0 : complex<f32>
    %1 = complex.cos %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @exp_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.exp %arg0 : complex<f32>
    %1 = complex.exp %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @log_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.log %arg0 : complex<f32>
    %1 = complex.log %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @pow_caller(%arg0: complex<f32>, %arg1: complex<f32>) -> complex<f32> {
    %0 = complex.pow %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
  func.func @powi_caller(%arg0: complex<f32>, %arg1: i32) -> complex<f32> {
    %0 = complex.powi %arg0, %arg1 : complex<f32>, i32
    return %0 : complex<f32>
  }
  func.func @sin_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.sin %arg0 : complex<f32>
    %1 = complex.sin %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @sqrt_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.sqrt %arg0 : complex<f32>
    %1 = complex.sqrt %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @tan_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.tan %arg0 : complex<f32>
    %1 = complex.tan %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
  func.func @tanh_caller(%arg0: complex<f32>, %arg1: complex<f64>) -> (complex<f32>, complex<f64>) {
    %0 = complex.tanh %arg0 : complex<f32>
    %1 = complex.tanh %arg1 : complex<f64>
    return %0, %1 : complex<f32>, complex<f64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (f32, f64), sym_name = "abs_caller"}> ({
  ^bb0(%arg18: complex<f32>, %arg19: complex<f64>):
    %16 = "complex.abs"(%arg18) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %17 = "complex.abs"(%arg19) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> f64
    "func.return"(%16, %17) : (f32, f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "cos_caller"}> ({
  ^bb0(%arg16: complex<f32>, %arg17: complex<f64>):
    %14 = "complex.cos"(%arg16) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %15 = "complex.cos"(%arg17) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%14, %15) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "exp_caller"}> ({
  ^bb0(%arg14: complex<f32>, %arg15: complex<f64>):
    %12 = "complex.exp"(%arg14) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %13 = "complex.exp"(%arg15) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%12, %13) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "log_caller"}> ({
  ^bb0(%arg12: complex<f32>, %arg13: complex<f64>):
    %10 = "complex.log"(%arg12) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %11 = "complex.log"(%arg13) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%10, %11) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f32>) -> complex<f32>, sym_name = "pow_caller"}> ({
  ^bb0(%arg10: complex<f32>, %arg11: complex<f32>):
    %9 = "complex.pow"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    "func.return"(%9) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, i32) -> complex<f32>, sym_name = "powi_caller"}> ({
  ^bb0(%arg8: complex<f32>, %arg9: i32):
    %8 = "complex.powi"(%arg8, %arg9) : (complex<f32>, i32) -> complex<f32>
    "func.return"(%8) : (complex<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "sin_caller"}> ({
  ^bb0(%arg6: complex<f32>, %arg7: complex<f64>):
    %6 = "complex.sin"(%arg6) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %7 = "complex.sin"(%arg7) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%6, %7) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "sqrt_caller"}> ({
  ^bb0(%arg4: complex<f32>, %arg5: complex<f64>):
    %4 = "complex.sqrt"(%arg4) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %5 = "complex.sqrt"(%arg5) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%4, %5) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "tan_caller"}> ({
  ^bb0(%arg2: complex<f32>, %arg3: complex<f64>):
    %2 = "complex.tan"(%arg2) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %3 = "complex.tan"(%arg3) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%2, %3) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (complex<f32>, complex<f64>) -> (complex<f32>, complex<f64>), sym_name = "tanh_caller"}> ({
  ^bb0(%arg0: complex<f32>, %arg1: complex<f64>):
    %0 = "complex.tanh"(%arg0) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %1 = "complex.tanh"(%arg1) <{fastmath = #arith.fastmath<none>}> : (complex<f64>) -> complex<f64>
    "func.return"(%0, %1) : (complex<f32>, complex<f64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
