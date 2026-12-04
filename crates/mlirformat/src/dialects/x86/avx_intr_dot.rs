#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.intr.dot`: Dot
///
/// Computes the 4-way dot products of the lower and higher parts of the source
/// vectors and broadcasts the two results to the lower and higher elements of
/// the destination vector, respectively. Adding one element of the lower part
/// to one element of the higher part in the destination vector yields the full
/// dot product of the two source vectors.
///
/// Example:
///
/// ```mlir
/// %0 = x86.avx.intr.dot %a, %b : vector<8xf32>
/// %1 = vector.extract %0[%i0] : f32 from vector<8xf32>
/// %2 = vector.extract %0[%i4] : f32 from vector<8xf32>
/// %d = arith.addf %1, %2 : f32
/// ```
#[mlir::op(
    "x86.avx.intr.dot",
    format = "$a `,` $b attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType,
        X86IntrinsicOp
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ]),
        "b" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ]),
        "res" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ])
    )
)]
pub struct DotOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx_intr_dot_accept_0 {
            input: r#"func.func @entry() -> i32 {
  %i0 = arith.constant 0 : i32
  %c0 = arith.constant 0 : index
  %c4 = arith.constant 4 : index

  %a = arith.constant dense<[1.0,  2.0,  3.0,  4.0,  5.0,  6.0,  7.0,  8.0]> : vector<8xf32>
  %b = arith.constant dense<[9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]> : vector<8xf32>
  %r = x86.avx.intr.dot %a, %b : vector<8xf32>

  %1 = vector.extract %r[%c0] : f32 from vector<8xf32>
  %2 = vector.extract %r[%c4] : f32 from vector<8xf32>
  %d = arith.addf %1, %2 : f32

  vector.print %r : vector<8xf32>
  vector.print %d : f32

  return %i0 : i32
}
"#,
            custom: r#"module {
  func.func @entry() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c4 = arith.constant 4 : index
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00]> : vector<8xf32>
    %cst_0 = arith.constant dense<[9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01]> : vector<8xf32>
    %0 = x86.avx.intr.dot %cst, %cst_0 : vector<8xf32>
    %1 = vector.extract %0[%c0] : f32 from vector<8xf32>
    %2 = vector.extract %0[%c4] : f32 from vector<8xf32>
    %3 = arith.addf %1, %2 : f32
    vector.print %0 : vector<8xf32>
    vector.print %3 : f32
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00]> : vector<8xf32>}> : () -> vector<8xf32>
    %4 = "arith.constant"() <{value = dense<[9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01]> : vector<8xf32>}> : () -> vector<8xf32>
    %5 = "x86.avx.intr.dot"(%3, %4) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %6 = "vector.extract"(%5, %1) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xf32>, index) -> f32
    %7 = "vector.extract"(%5, %2) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xf32>, index) -> f32
    %8 = "arith.addf"(%6, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "vector.print"(%5) <{punctuation = #vector.punctuation<newline>}> : (vector<8xf32>) -> ()
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
