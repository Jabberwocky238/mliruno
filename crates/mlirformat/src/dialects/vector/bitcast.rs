#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.bitcast`: bitcast casts between vectors
///
/// The bitcast operation casts between vectors of the same rank, the minor 1-D
/// vector size is casted to a vector with a different element type but same
/// bitwidth. In case of 0-D vectors, the bitwidth of element types must be
/// equal.
///
/// Example:
///
/// ```mlir
/// // Example casting to a smaller element type.
/// %1 = vector.bitcast %0 : vector<5x1x4x3xf32> to vector<5x1x4x6xi16>
///
/// // Example casting to a bigger element type.
/// %3 = vector.bitcast %2 : vector<10x12x8xi8> to vector<10x12x2xi32>
///
/// // Example casting to an element type of the same size.
/// %5 = vector.bitcast %4 : vector<5x1x4x3xf32> to vector<5x1x4x3xi32>
///
/// // Example casting of 0-D vectors.
/// %7 = vector.bitcast %6 : vector<f32> to vector<i32>
/// ```
#[mlir::op(
    "vector.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ])
    ),
    matches("all of {source, result} have same rank" = Same(
        What::Rank,
        &[
            "source",
            "result"
        ]
    ))
)]
pub struct BitCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcast_accept_0 {
            input: r#"func.func @bitcast_2d(%v: vector<8x4xf32>) -> vector<8x8xi16> {
  %0 = vector.bitcast %v : vector<8x4xf32> to vector<8x8xi16>
  return %0 : vector<8x8xi16>
}
"#,
            custom: r#"module {
  func.func @bitcast_2d(%arg0: vector<8x4xf32>) -> vector<8x8xi16> {
    %0 = vector.bitcast %arg0 : vector<8x4xf32> to vector<8x8xi16>
    return %0 : vector<8x8xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8x4xf32>) -> vector<8x8xi16>, sym_name = "bitcast_2d"}> ({
  ^bb0(%arg0: vector<8x4xf32>):
    %0 = "vector.bitcast"(%arg0) : (vector<8x4xf32>) -> vector<8x8xi16>
    "func.return"(%0) : (vector<8x8xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_1 {
            input: r#"func.func @bitcast_f32_to_i32_vector_0d(%arg0: vector<f32>) -> vector<i32> {
  %0 = vector.bitcast %arg0 : vector<f32> to vector<i32>
  return %0 : vector<i32>
}
"#,
            custom: r#"module {
  func.func @bitcast_f32_to_i32_vector_0d(%arg0: vector<f32>) -> vector<i32> {
    %0 = vector.bitcast %arg0 : vector<f32> to vector<i32>
    return %0 : vector<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> vector<i32>, sym_name = "bitcast_f32_to_i32_vector_0d"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "vector.bitcast"(%arg0) : (vector<f32>) -> vector<i32>
    "func.return"(%0) : (vector<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_2 {
            input: r#"func.func @bitcast_i8_to_i32(%input: vector<16xi8>) -> vector<4xi32> {
  %0 = vector.bitcast %input : vector<16xi8> to vector<4xi32>
  return %0: vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @bitcast_i8_to_i32(%arg0: vector<16xi8>) -> vector<4xi32> {
    %0 = vector.bitcast %arg0 : vector<16xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>) -> vector<4xi32>, sym_name = "bitcast_i8_to_i32"}> ({
  ^bb0(%arg0: vector<16xi8>):
    %0 = "vector.bitcast"(%arg0) : (vector<16xi8>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
