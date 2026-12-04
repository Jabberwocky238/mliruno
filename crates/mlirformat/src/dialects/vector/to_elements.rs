#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.to_elements`: operation that decomposes a vector into all its scalar elements
///
/// This operation decomposes all the scalar elements from a vector. The
/// decomposed scalar elements are returned in row-major order. The number of
/// scalar results must match the number of elements in the input vector type.
/// All the result elements have the same result type, which must match the
/// element type of the input vector. Scalable vectors are not supported.
///
/// Examples:
///
/// ```mlir
/// // Decompose a 0-D vector.
/// %0 = vector.to_elements %v0 : vector<f32>
/// // %0 = %v0[0]
///
/// // Decompose a 1-D vector.
/// %0:2 = vector.to_elements %v1 : vector<2xf32>
/// // %0#0 = %v1[0]
/// // %0#1 = %v1[1]
///
/// // Decompose a 2-D.
/// %0:6 = vector.to_elements %v2 : vector<2x3xf32>
/// // %0#0 = %v2[0, 0]
/// // %0#1 = %v2[0, 1]
/// // %0#2 = %v2[0, 2]
/// // %0#3 = %v2[1, 0]
/// // %0#4 = %v2[1, 1]
/// // %0#5 = %v2[1, 2]
///
/// // Decompose a 3-D vector.
/// %0:6 = vector.to_elements %v3 : vector<3x1x2xf32>
/// // %0#0 = %v3[0, 0, 0]
/// // %0#1 = %v3[0, 0, 1]
/// // %0#2 = %v3[1, 0, 0]
/// // %0#3 = %v3[1, 0, 1]
/// // %0#4 = %v3[2, 0, 0]
/// // %0#5 = %v3[2, 0, 1]
/// ```
#[mlir::op(
    "vector.to_elements",
    format = "$source attr-dict `:` type($source)",
    results(elements),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::Vector]),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "elements" = Tp::Not(&Tp::Token)
    )
)]
pub struct ToElementsOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(el = source_ty)]
    pub elements: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept to_elements_accept_0 {
            input: r#"func.func @to_elements_1d(%arg0: vector<2xf32>) -> (f32, f32) {
  %0:2 = vector.to_elements %arg0 : vector<2xf32>
  return %0#0, %0#1 : f32, f32
}
"#,
            custom: r#"module {
  func.func @to_elements_1d(%arg0: vector<2xf32>) -> (f32, f32) {
    %0:2 = vector.to_elements %arg0 : vector<2xf32>
    return %0#0, %0#1 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> (f32, f32), sym_name = "to_elements_1d"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0:2 = "vector.to_elements"(%arg0) : (vector<2xf32>) -> (f32, f32)
    "func.return"(%0#0, %0#1) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_elements_accept_1 {
            input: r#"func.func @to_elements_dead_elements(%a: vector<4xf32>) -> (f32, f32) {
  %0:4 = vector.to_elements %a : vector<4xf32>
  return %0#1, %0#3 : f32, f32
}
"#,
            custom: r#"module {
  func.func @to_elements_dead_elements(%arg0: vector<4xf32>) -> (f32, f32) {
    %0:4 = vector.to_elements %arg0 : vector<4xf32>
    return %0#1, %0#3 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (f32, f32), sym_name = "to_elements_dead_elements"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0:4 = "vector.to_elements"(%arg0) : (vector<4xf32>) -> (f32, f32, f32, f32)
    "func.return"(%0#1, %0#3) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_elements_accept_2 {
            input: r#"func.func @negative_unroll_to_elements_1d(%arg0: vector<2xf32>) -> (f32, f32) {
  %0:2 = vector.to_elements %arg0 : vector<2xf32>
  return %0#0, %0#1 : f32, f32
}
"#,
            custom: r#"module {
  func.func @negative_unroll_to_elements_1d(%arg0: vector<2xf32>) -> (f32, f32) {
    %0:2 = vector.to_elements %arg0 : vector<2xf32>
    return %0#0, %0#1 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> (f32, f32), sym_name = "negative_unroll_to_elements_1d"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0:2 = "vector.to_elements"(%arg0) : (vector<2xf32>) -> (f32, f32)
    "func.return"(%0#0, %0#1) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
