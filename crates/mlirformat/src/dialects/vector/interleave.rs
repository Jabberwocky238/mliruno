#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.interleave`: constructs a vector by interleaving two input vectors
///
/// The interleave operation constructs a new vector by interleaving the
/// elements from the trailing (or final) dimension of two input vectors,
/// returning a new vector where the trailing dimension is twice the size.
///
/// Note that for the n-D case this differs from the interleaving possible with
/// `vector.shuffle`, which would only operate on the leading dimension.
///
/// Another key difference is this operation supports scalable vectors, though
/// currently a general LLVM lowering is limited to the case where only the
/// trailing dimension is scalable.
///
/// Example:
/// ```mlir
/// %a = arith.constant dense<[0, 1]> : vector<2xi32>
/// %b = arith.constant dense<[2, 3]> : vector<2xi32>
/// // The value of `%0` is `[0, 2, 1, 3]`.
/// %0 = vector.interleave %a, %b : vector<2xi32> -> vector<4xi32>
///
/// // Examples showing allowed input and result types.
/// %1 = vector.interleave %c, %d : vector<f16> -> vector<2xf16>
/// %2 = vector.interleave %e, %f : vector<6x3xf32> -> vector<6x6xf32>
/// %3 = vector.interleave %g, %h : vector<[4]xi32> -> vector<[8]xi32>
/// %4 = vector.interleave %i, %j : vector<2x4x[2]xf64> -> vector<2x4x[4]xf64>
/// ```
#[mlir::op(
    "vector.interleave",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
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
        "lhs" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "rhs" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {lhs, rhs} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs"
        ]
    ))
)]
pub struct InterleaveOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept interleave_accept_0 {
            input: r#"func.func @interleave_0d(%a: vector<i8>, %b: vector<i8>) -> vector<2xi8> {
  %0 = vector.interleave %a, %b : vector<i8> -> vector<2xi8>
  return %0 : vector<2xi8>
}
"#,
            custom: r#"module {
  func.func @interleave_0d(%arg0: vector<i8>, %arg1: vector<i8>) -> vector<2xi8> {
    %0 = vector.interleave %arg0, %arg1 : vector<i8> -> vector<2xi8>
    return %0 : vector<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<i8>, vector<i8>) -> vector<2xi8>, sym_name = "interleave_0d"}> ({
  ^bb0(%arg0: vector<i8>, %arg1: vector<i8>):
    %0 = "vector.interleave"(%arg0, %arg1) : (vector<i8>, vector<i8>) -> vector<2xi8>
    "func.return"(%0) : (vector<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept interleave_accept_1 {
            input: r#"func.func @interleave(%a: vector<2xf32>, %b: vector<2xf32>) -> vector<4xf32> {
  %0 = vector.interleave %a, %b : vector<2xf32> -> vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @interleave(%arg0: vector<2xf32>, %arg1: vector<2xf32>) -> vector<4xf32> {
    %0 = vector.interleave %arg0, %arg1 : vector<2xf32> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<2xf32>) -> vector<4xf32>, sym_name = "interleave"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<2xf32>):
    %0 = "vector.interleave"(%arg0, %arg1) : (vector<2xf32>, vector<2xf32>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept interleave_accept_2 {
            input: r#"func.func @interleave_size1(%a: vector<1xf32>, %b: vector<1xf32>) -> vector<2xf32> {
  %0 = vector.interleave %a, %b : vector<1xf32> -> vector<2xf32>
  return %0 : vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @interleave_size1(%arg0: vector<1xf32>, %arg1: vector<1xf32>) -> vector<2xf32> {
    %0 = vector.interleave %arg0, %arg1 : vector<1xf32> -> vector<2xf32>
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xf32>, vector<1xf32>) -> vector<2xf32>, sym_name = "interleave_size1"}> ({
  ^bb0(%arg0: vector<1xf32>, %arg1: vector<1xf32>):
    %0 = "vector.interleave"(%arg0, %arg1) : (vector<1xf32>, vector<1xf32>) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
