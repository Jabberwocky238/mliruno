#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.rsqrt`: Rsqrt
#[mlir::op(
    "x86.avx.rsqrt",
    format = "$a attr-dict `:` type($a)",
    results(b),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType,
        X86IntrinsicOp
    ),
    effects(),
    kinds(
        operands = [K::Vector],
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
        ])
    )
)]
pub struct RsqrtOp<'a> {
    #[slot(b)]
    pub a: ValueId,
    pub b: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx_rsqrt_accept_0 {
            input: r#"func.func @entry() -> i32 {
  %i0 = arith.constant 0 : i32

  %v = arith.constant dense<[0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0]> : vector<8xf32>
  %r = x86.avx.rsqrt %v : vector<8xf32>
  vector.print %r : vector<8xf32>

  return %i0 : i32
}
"#,
            custom: r#"module {
  func.func @entry() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %cst = arith.constant dense<[1.250000e-01, 2.500000e-01, 5.000000e-01, 1.000000e+00, 2.000000e+00, 4.000000e+00, 8.000000e+00, 1.600000e+01]> : vector<8xf32>
    %0 = x86.avx.rsqrt %cst : vector<8xf32>
    vector.print %0 : vector<8xf32>
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = dense<[1.250000e-01, 2.500000e-01, 5.000000e-01, 1.000000e+00, 2.000000e+00, 4.000000e+00, 8.000000e+00, 1.600000e+01]> : vector<8xf32>}> : () -> vector<8xf32>
    %2 = "x86.avx.rsqrt"(%1) : (vector<8xf32>) -> vector<8xf32>
    "vector.print"(%2) <{punctuation = #vector.punctuation<newline>}> : (vector<8xf32>) -> ()
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
