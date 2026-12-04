#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.transpose`: vector transpose operation
///
/// Takes a n-D vector and returns the transposed n-D vector defined by
/// the permutation of ranks in the n-sized integer array attribute (in case
/// of 0-D vectors the array attribute must be empty).
///
/// In the operation
///
/// ```mlir
/// %1 = vector.transpose %0, [i_1, .., i_n]
///   : vector<d_1 x .. x d_n x f32>
///   to vector<d_trans[0] x .. x d_trans[n-1] x f32>
/// ```
///
/// the `permutation` array [i_1, .., i_n] must be a permutation of [0, .., n-1].
///
/// Example:
///
/// ```mlir
/// %1 = vector.transpose %0, [1, 0] : vector<2x3xf32> to vector<3x2xf32>
///
///  [ [a, b, c],       [ [a, d],
///    [d, e, f] ]  ->    [b, e],
///                       [c, f] ]
/// ```
#[mlir::op(
    "vector.transpose",
    format = "$vector `,` $permutation attr-dict `:` type($vector) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("permutation" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct TransposeOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[attr(dense = "i64")]
    pub permutation: Attribute<'a>,
    pub vector_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transpose_accept_0 {
            input: r#"func.func @transpose_0d(%arg0: vector<f32>) -> vector<f32> {
  %0 = vector.transpose %arg0, [] : vector<f32> to vector<f32>
  return %0 : vector<f32>
}
"#,
            custom: r#"module {
  func.func @transpose_0d(%arg0: vector<f32>) -> vector<f32> {
    %0 = vector.transpose %arg0, [] : vector<f32> to vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> vector<f32>, sym_name = "transpose_0d"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64>}> : (vector<f32>) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_1 {
            input: r#"func.func @transpose_1D_identity(%arg : vector<4xf32>) -> vector<4xf32> {
  %0 = vector.transpose %arg, [0] : vector<4xf32> to vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @transpose_1D_identity(%arg0: vector<4xf32>) -> vector<4xf32> {
    %0 = vector.transpose %arg0, [0] : vector<4xf32> to vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "transpose_1D_identity"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 0>}> : (vector<4xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_2 {
            input: r#"func.func @transpose(%arg0 : vector<2x3xi32>) -> (vector<3x2xi32>) {
  %0 = vector.transpose %arg0, [1, 0] : vector<2x3xi32> to vector<3x2xi32>
  return %0 : vector<3x2xi32>
}
"#,
            custom: r#"module {
  func.func @transpose(%arg0: vector<2x3xi32>) -> vector<3x2xi32> {
    %0 = vector.transpose %arg0, [1, 0] : vector<2x3xi32> to vector<3x2xi32>
    return %0 : vector<3x2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x3xi32>) -> vector<3x2xi32>, sym_name = "transpose"}> ({
  ^bb0(%arg0: vector<2x3xi32>):
    %0 = "vector.transpose"(%arg0) <{permutation = array<i64: 1, 0>}> : (vector<2x3xi32>) -> vector<3x2xi32>
    "func.return"(%0) : (vector<3x2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
