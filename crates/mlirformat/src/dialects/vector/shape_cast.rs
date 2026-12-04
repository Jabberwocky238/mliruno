#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.shape_cast`: shape_cast casts between vector shapes
///
/// Casts to a vector with the same number of elements, element type, and
/// number of scalable dimensions.
///
/// It is currently assumed that this operation does not require moving data,
/// and that it will be folded away before lowering vector operations.
///
/// There is an exception to the folding expectation when targeting
/// llvm.intr.matrix operations. We need a type conversion back and forth from a
/// 2-D MLIR vector to a 1-D flattened LLVM vector.shape_cast lowering to LLVM
/// is supported in that particular case, for now.
///
/// Examples:
///
/// ```mlir
/// %1 = vector.shape_cast %0 : vector<4x3xf32> to vector<3x2x2xf32>
///
/// // with 2 scalable dimensions (number of which must be preserved).
/// %3 = vector.shape_cast %2 : vector<[2]x3x[4]xi8> to vector<3x[1]x[8]xi8>
/// ```
#[mlir::op(
    "vector.shape_cast",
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
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ShapeCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shape_cast_accept_0 {
            input: r#"func.func @shape_cast_2D(%v: vector<8x2xf32>) -> vector<4x4xf32> {
  %0 = vector.shape_cast %v : vector<8x2xf32> to vector<4x4xf32>
  return %0 : vector<4x4xf32>
}
"#,
            custom: r#"module {
  func.func @shape_cast_2D(%arg0: vector<8x2xf32>) -> vector<4x4xf32> {
    %0 = vector.shape_cast %arg0 : vector<8x2xf32> to vector<4x4xf32>
    return %0 : vector<4x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8x2xf32>) -> vector<4x4xf32>, sym_name = "shape_cast_2D"}> ({
  ^bb0(%arg0: vector<8x2xf32>):
    %0 = "vector.shape_cast"(%arg0) : (vector<8x2xf32>) -> vector<4x4xf32>
    "func.return"(%0) : (vector<4x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_cast_accept_1 {
            input: r#"func.func @shape_cast_size1_vector(%arg0 : vector<f32>) -> vector<1xf32> {
  %1 = vector.shape_cast %arg0 : vector<f32> to vector<1xf32>
  return %1 : vector<1xf32>
}
"#,
            custom: r#"module {
  func.func @shape_cast_size1_vector(%arg0: vector<f32>) -> vector<1xf32> {
    %0 = vector.shape_cast %arg0 : vector<f32> to vector<1xf32>
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> vector<1xf32>, sym_name = "shape_cast_size1_vector"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "vector.shape_cast"(%arg0) : (vector<f32>) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_cast_accept_2 {
            input: r#"func.func @shape_cast_1D(%v: vector<16xf32>) -> vector<2x2x4xf32> {
  %0 = vector.shape_cast %v : vector<16xf32> to vector<2x2x4xf32>
  return %0 : vector<2x2x4xf32>
}
"#,
            custom: r#"module {
  func.func @shape_cast_1D(%arg0: vector<16xf32>) -> vector<2x2x4xf32> {
    %0 = vector.shape_cast %arg0 : vector<16xf32> to vector<2x2x4xf32>
    return %0 : vector<2x2x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xf32>) -> vector<2x2x4xf32>, sym_name = "shape_cast_1D"}> ({
  ^bb0(%arg0: vector<16xf32>):
    %0 = "vector.shape_cast"(%arg0) : (vector<16xf32>) -> vector<2x2x4xf32>
    "func.return"(%0) : (vector<2x2x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
