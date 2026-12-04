#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.fma`: vector fused multiply-add
///
/// Multiply-add expressions operate on n-D vectors and compute a fused
/// pointwise multiply-and-accumulate: `$result = $lhs * $rhs + $acc`.
/// All operands and result have the same vector type. The semantics
/// of the operation correspond to those of the `llvm.fma`
/// [intrinsic](https://llvm.org/docs/LangRef.html#int-fma). In the
/// particular case of lowering to LLVM, this is guaranteed to lower
/// to the `llvm.fma.*` intrinsic.
///
/// Example:
///
/// ```mlir
/// %3 = vector.fma %0, %1, %2: vector<8x16xf32>
/// ```
#[mlir::op(
    "vector.fma",
    format = "$lhs `,` $rhs `,` $acc attr-dict `:` type($lhs)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "lhs" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "rhs" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "acc" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::AnyFloat)
        ])
    ),
    matches("all of {lhs, rhs, acc, result} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "acc",
            "result"
        ]
    ))
)]
pub struct FMAOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[slot(result)]
    pub acc: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fma_accept_0 {
            input: r#"func.func @vector_fma_3d(%a: vector<3x2x2xf32>) -> vector<3x2x2xf32>{
  %0 = vector.fma %a, %a, %a : vector<3x2x2xf32>
  return %0 : vector<3x2x2xf32>
}
"#,
            custom: r#"module {
  func.func @vector_fma_3d(%arg0: vector<3x2x2xf32>) -> vector<3x2x2xf32> {
    %0 = vector.fma %arg0, %arg0, %arg0 : vector<3x2x2xf32>
    return %0 : vector<3x2x2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3x2x2xf32>) -> vector<3x2x2xf32>, sym_name = "vector_fma_3d"}> ({
  ^bb0(%arg0: vector<3x2x2xf32>):
    %0 = "vector.fma"(%arg0, %arg0, %arg0) : (vector<3x2x2xf32>, vector<3x2x2xf32>, vector<3x2x2xf32>) -> vector<3x2x2xf32>
    "func.return"(%0) : (vector<3x2x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fma_accept_1 {
            input: r#"func.func @fma(%a: vector<4xf32>, %b: vector<4xf32>, %c: vector<4xf32>) -> vector<4xf32> {
  %0 = vector.fma %a, %b, %c: vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @fma(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = vector.fma %arg0, %arg1, %arg2 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "fma"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>, %arg2: vector<4xf32>):
    %0 = "vector.fma"(%arg0, %arg1, %arg2) : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fma_accept_2 {
            input: r#"func.func @fma_size1_vector(%a: vector<1xf32>, %b: vector<1xf32>, %c: vector<1xf32>) -> vector<1xf32> {
  %0 = vector.fma %a, %b, %c: vector<1xf32>
  return %0 : vector<1xf32>
}
"#,
            custom: r#"module {
  func.func @fma_size1_vector(%arg0: vector<1xf32>, %arg1: vector<1xf32>, %arg2: vector<1xf32>) -> vector<1xf32> {
    %0 = vector.fma %arg0, %arg1, %arg2 : vector<1xf32>
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xf32>, vector<1xf32>, vector<1xf32>) -> vector<1xf32>, sym_name = "fma_size1_vector"}> ({
  ^bb0(%arg0: vector<1xf32>, %arg1: vector<1xf32>, %arg2: vector<1xf32>):
    %0 = "vector.fma"(%arg0, %arg1, %arg2) : (vector<1xf32>, vector<1xf32>, vector<1xf32>) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
