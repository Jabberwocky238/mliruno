#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.deinterleave`: constructs two vectors by deinterleaving an input vector
///
/// The deinterleave operation constructs two vectors from a single input
/// vector. The first result vector contains the elements from even indexes
/// of the input, and the second contains elements from odd indexes. This is
/// the inverse of a `vector.interleave` operation.
///
/// Each output's trailing dimension is half of the size of the input
/// vector's trailing dimension. This operation requires the input vector
/// to have a rank > 0 and an even number of elements in its trailing
/// dimension.
///
/// The operation supports scalable vectors.
///
/// Example:
/// ```mlir
/// %0, %1 = vector.deinterleave %a
///            : vector<8xi8> -> vector<4xi8>
/// %2, %3 = vector.deinterleave %b
///            : vector<2x8xi8> -> vector<2x4xi8>
/// %4, %5 = vector.deinterleave %c
///            : vector<2x8x4xi8> -> vector<2x8x2xi8>
/// %6, %7 = vector.deinterleave %d
///            : vector<[8]xf32> -> vector<[4]xf32>
/// %8, %9 = vector.deinterleave %e
///            : vector<2x[6]xf64> -> vector<2x[3]xf64>
/// %10, %11 = vector.deinterleave %f
///            : vector<2x4x[6]xf64> -> vector<2x4x[3]xf64>
/// ```
#[mlir::op(
    "vector.deinterleave",
    format = "$source attr-dict `:` type($source) `->` type($res1)",
    results(
        res1,
        res2
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [
            K::Vector,
            K::Vector
        ]
    ),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "res1" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "res2" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {res1, res2} have same type" = Same(
        What::Type,
        &[
            "res1",
            "res2"
        ]
    ))
)]
pub struct DeinterleaveOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub res1: Type<'a>,
    #[dtype(eq = res1)]
    pub res2: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept deinterleave_accept_0 {
            input: r#"func.func @deinterleave(%a: vector<4xf32>) -> (vector<2xf32>, vector<2xf32>) {
  %0, %1 = vector.deinterleave %a : vector<4xf32> -> vector<2xf32>
  return %0, %1 : vector<2xf32>, vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @deinterleave(%arg0: vector<4xf32>) -> (vector<2xf32>, vector<2xf32>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<4xf32> -> vector<2xf32>
    return %res1, %res2 : vector<2xf32>, vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (vector<2xf32>, vector<2xf32>), sym_name = "deinterleave"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0:2 = "vector.deinterleave"(%arg0) : (vector<4xf32>) -> (vector<2xf32>, vector<2xf32>)
    "func.return"(%0#0, %0#1) : (vector<2xf32>, vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept deinterleave_accept_1 {
            input: r#"func.func @deinterleave_scalar(%a: vector<2xf32>) -> (vector<1xf32>, vector<1xf32>) {
  %0, %1 = vector.deinterleave %a: vector<2xf32> -> vector<1xf32>
  return %0, %1 : vector<1xf32>, vector<1xf32>
}
"#,
            custom: r#"module {
  func.func @deinterleave_scalar(%arg0: vector<2xf32>) -> (vector<1xf32>, vector<1xf32>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<2xf32> -> vector<1xf32>
    return %res1, %res2 : vector<1xf32>, vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> (vector<1xf32>, vector<1xf32>), sym_name = "deinterleave_scalar"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0:2 = "vector.deinterleave"(%arg0) : (vector<2xf32>) -> (vector<1xf32>, vector<1xf32>)
    "func.return"(%0#0, %0#1) : (vector<1xf32>, vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept deinterleave_accept_2 {
            input: r#"func.func @deinterleave_1d(%arg: vector<4xi32>) -> (vector<2xi32>, vector<2xi32>) {
  %0, %1 = vector.deinterleave %arg : vector<4xi32> -> vector<2xi32>
  return %0, %1 : vector<2xi32>, vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @deinterleave_1d(%arg0: vector<4xi32>) -> (vector<2xi32>, vector<2xi32>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<4xi32> -> vector<2xi32>
    return %res1, %res2 : vector<2xi32>, vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> (vector<2xi32>, vector<2xi32>), sym_name = "deinterleave_1d"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0:2 = "vector.deinterleave"(%arg0) : (vector<4xi32>) -> (vector<2xi32>, vector<2xi32>)
    "func.return"(%0#0, %0#1) : (vector<2xi32>, vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
