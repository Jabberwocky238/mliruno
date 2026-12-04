#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.multi_reduction`: Multi-dimensional reduction operation
///
/// Reduces an n-D vector into an (n-k)-D vector (or a scalar when k == n)
/// using the given operation: `add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`
/// /`and`/`or`/`xor` for integers, and `add`/`mul`/`minnumf`/`maxnumf`/`minimumf`
/// /`maximumf` for floats.
/// Takes an initial accumulator operand.
///
/// Example:
///
/// ```mlir
/// %1 = vector.multi_reduction <add>, %0, %acc0 [1, 3] :
///   vector<4x8x16x32xf32> to vector<4x16xf32>
/// %2 = vector.multi_reduction <add>, %1, %acc1 [0, 1] :
///   vector<4x16xf32> to f32
/// ```
#[mlir::op(
    "vector.multi_reduction",
    format = "$kind `,` $source `,` $acc attr-dict $reduction_dims `:` type($source) `to` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "kind" = C::DialectCases(
            "vector.kind",
            Pick::OneOf(&[
                "add",
                "mul",
                "minui",
                "minsi",
                "minnumf",
                "maxui",
                "maxsi",
                "maxnumf",
                "and",
                "or",
                "xor",
                "maximumf",
                "minimumf"
            ])
        ),
        "reduction_dims" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    kinds(operands = [
        K::Vector,
        K::Any
    ]),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "acc" = Tp::Not(&Tp::Token),
        "dest" = Tp::Not(&Tp::Token)
    ),
    matches("all of {dest, acc} have same type" = Same(
        What::Type,
        &[
            "dest",
            "acc"
        ]
    ))
)]
pub struct MultiDimReductionOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest)]
    pub acc: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'a>,
    #[attr(dense = "i64")]
    pub reduction_dims: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept multi_reduction_accept_0 {
            input: r#"func.func @vector_multi_reduction_scalar(%v: vector<4x2xf32>, %acc: f32) -> f32 {
  %0 = vector.multi_reduction #vector.kind<add>, %v, %acc [0, 1] : vector<4x2xf32> to f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @vector_multi_reduction_scalar(%arg0: vector<4x2xf32>, %arg1: f32) -> f32 {
    %0 = vector.multi_reduction <add>, %arg0, %arg1 [0, 1] : vector<4x2xf32> to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4x2xf32>, f32) -> f32, sym_name = "vector_multi_reduction_scalar"}> ({
  ^bb0(%arg0: vector<4x2xf32>, %arg1: f32):
    %0 = "vector.multi_reduction"(%arg0, %arg1) <{kind = #vector.kind<add>, reduction_dims = array<i64: 0, 1>}> : (vector<4x2xf32>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept multi_reduction_accept_1 {
            input: r#"func.func @vector_multi_reduction(%arg0: vector<2x4xf32>, %acc: vector<2xf32>) -> vector<2xf32> {
    %0 = vector.multi_reduction <mul>, %arg0, %acc [1] : vector<2x4xf32> to vector<2xf32>
    return %0 : vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @vector_multi_reduction(%arg0: vector<2x4xf32>, %arg1: vector<2xf32>) -> vector<2xf32> {
    %0 = vector.multi_reduction <mul>, %arg0, %arg1 [1] : vector<2x4xf32> to vector<2xf32>
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x4xf32>, vector<2xf32>) -> vector<2xf32>, sym_name = "vector_multi_reduction"}> ({
  ^bb0(%arg0: vector<2x4xf32>, %arg1: vector<2xf32>):
    %0 = "vector.multi_reduction"(%arg0, %arg1) <{kind = #vector.kind<mul>, reduction_dims = array<i64: 1>}> : (vector<2x4xf32>, vector<2xf32>) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept multi_reduction_accept_2 {
            input: r#"func.func @vector_multi_reduction_unit_dimensions_single_elem(%source: vector<1x1x1xf32>, %acc: f32) -> f32 {
    %0 = vector.multi_reduction <mul>, %source, %acc [0,1,2] : vector<1x1x1xf32> to f32

    return %0 : f32
}
"#,
            custom: r#"module {
  func.func @vector_multi_reduction_unit_dimensions_single_elem(%arg0: vector<1x1x1xf32>, %arg1: f32) -> f32 {
    %0 = vector.multi_reduction <mul>, %arg0, %arg1 [0, 1, 2] : vector<1x1x1xf32> to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1x1x1xf32>, f32) -> f32, sym_name = "vector_multi_reduction_unit_dimensions_single_elem"}> ({
  ^bb0(%arg0: vector<1x1x1xf32>, %arg1: f32):
    %0 = "vector.multi_reduction"(%arg0, %arg1) <{kind = #vector.kind<mul>, reduction_dims = array<i64: 0, 1, 2>}> : (vector<1x1x1xf32>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
