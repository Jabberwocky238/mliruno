#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.matrix.multiply",
    format = "$lhs `,` $rhs attr-dict `:` `(` type($lhs) `,` type($rhs) `)` `->` type($res)",
    results(res),
    ods(
        "lhs_rows" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "lhs_columns" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rhs_columns" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    )
)]
pub struct MatrixMultiplyOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i32")]
    pub lhs_rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub lhs_columns: Attribute<'a>,
    #[attr(int = "i32")]
    pub rhs_columns: Attribute<'a>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_matrix_multiply_accept_0 {
            input: r#"func.func @entry() {
  %f0 = arith.constant 0.0: f64
  %f1 = arith.constant 1.0: f64
  %f2 = arith.constant 2.0: f64
  %f3 = arith.constant 3.0: f64
  %f4 = arith.constant 4.0: f64
  %f5 = arith.constant 5.0: f64
  %f6 = arith.constant 6.0: f64
  %f7 = arith.constant 7.0: f64

  %0 = vector.broadcast %f0 : f64 to vector<4xf64>
  %1 = vector.insert %f1, %0[1] : f64 into vector<4xf64>
  %2 = vector.insert %f2, %1[2] : f64 into vector<4xf64>
  %a = vector.insert %f3, %2[3] : f64 into vector<4xf64>
  %3 = vector.broadcast %f4 : f64 to vector<4xf64>
  %4 = vector.insert %f5, %3[1] : f64 into vector<4xf64>
  %5 = vector.insert %f6, %4[2] : f64 into vector<4xf64>
  %b = vector.insert %f7, %5[3] : f64 into vector<4xf64>

  vector.print %a : vector<4xf64>
  vector.print %b : vector<4xf64>

  %c = llvm.intr.matrix.multiply %a, %b
      { lhs_rows = 2: i32, lhs_columns = 2: i32 , rhs_columns = 2: i32 }
      : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>

  vector.print %c : vector<4xf64>

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %cst = arith.constant 0.000000e+00 : f64
    %cst_0 = arith.constant 1.000000e+00 : f64
    %cst_1 = arith.constant 2.000000e+00 : f64
    %cst_2 = arith.constant 3.000000e+00 : f64
    %cst_3 = arith.constant 4.000000e+00 : f64
    %cst_4 = arith.constant 5.000000e+00 : f64
    %cst_5 = arith.constant 6.000000e+00 : f64
    %cst_6 = arith.constant 7.000000e+00 : f64
    %0 = vector.broadcast %cst : f64 to vector<4xf64>
    %1 = vector.insert %cst_0, %0 [1] : f64 into vector<4xf64>
    %2 = vector.insert %cst_1, %1 [2] : f64 into vector<4xf64>
    %3 = vector.insert %cst_2, %2 [3] : f64 into vector<4xf64>
    %4 = vector.broadcast %cst_3 : f64 to vector<4xf64>
    %5 = vector.insert %cst_4, %4 [1] : f64 into vector<4xf64>
    %6 = vector.insert %cst_5, %5 [2] : f64 into vector<4xf64>
    %7 = vector.insert %cst_6, %6 [3] : f64 into vector<4xf64>
    vector.print %3 : vector<4xf64>
    vector.print %7 : vector<4xf64>
    %8 = llvm.intr.matrix.multiply %3, %7 {lhs_columns = 2 : i32, lhs_rows = 2 : i32, rhs_columns = 2 : i32} : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>
    vector.print %8 : vector<4xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %3 = "arith.constant"() <{value = 3.000000e+00 : f64}> : () -> f64
    %4 = "arith.constant"() <{value = 4.000000e+00 : f64}> : () -> f64
    %5 = "arith.constant"() <{value = 5.000000e+00 : f64}> : () -> f64
    %6 = "arith.constant"() <{value = 6.000000e+00 : f64}> : () -> f64
    %7 = "arith.constant"() <{value = 7.000000e+00 : f64}> : () -> f64
    %8 = "vector.broadcast"(%0) : (f64) -> vector<4xf64>
    %9 = "vector.insert"(%1, %8) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %10 = "vector.insert"(%2, %9) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %11 = "vector.insert"(%3, %10) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %12 = "vector.broadcast"(%4) : (f64) -> vector<4xf64>
    %13 = "vector.insert"(%5, %12) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %14 = "vector.insert"(%6, %13) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %15 = "vector.insert"(%7, %14) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    "vector.print"(%11) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    %16 = "llvm.intr.matrix.multiply"(%11, %15) <{lhs_columns = 2 : i32, lhs_rows = 2 : i32, rhs_columns = 2 : i32}> : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
