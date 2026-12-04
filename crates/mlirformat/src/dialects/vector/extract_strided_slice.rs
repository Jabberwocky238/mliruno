#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.extract_strided_slice`: extract_strided_slice operation
///
/// Takes an n-D vector, k-D `offsets` integer array attribute, a k-sized
/// `sizes` integer array attribute, a k-sized `strides` integer array
/// attribute and extracts the n-D subvector at the proper offset.
///
/// At the moment strides must contain only 1s.
///
/// Returns an n-D vector where the first k-D dimensions match the `sizes`
/// attribute. The returned subvector contains the elements starting at offset
/// `offsets` and ending at `offsets + sizes`.
///
/// Example:
///
/// ```mlir
/// %1 = vector.extract_strided_slice %0
///     {offsets = [0, 2], sizes = [2, 4], strides = [1, 1]}:
///   vector<4x8x16xf32> to vector<2x4x16xf32>
///
/// // TODO: Evolve to a range form syntax similar to:
/// %1 = vector.extract_strided_slice %0[0:2:1][2:4:1]
///   vector<4x8x16xf32> to vector<2x4x16xf32>
/// ```
///
/// TODO: Implement support for poison indices.
#[mlir::op(
    "vector.extract_strided_slice",
    format = "$source attr-dict `:` type($source) `to` qualified(type($result))",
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
    types("source" = Tp::And(&[
        Tp::Vector,
        Tp::Rank(
            Cmp::Ge,
            1
        ),
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct ExtractStridedSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub offsets: Attribute<'a>,
    pub sizes: Attribute<'a>,
    pub strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_strided_slice_accept_0 {
            input: r#"func.func @extract_strided_slice_1D(%input: vector<8xf16>) -> vector<4xf16> {
  %0 = vector.extract_strided_slice %input {offsets = [1], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
  return %0: vector<4xf16>
}
"#,
            custom: r#"module {
  func.func @extract_strided_slice_1D(%arg0: vector<8xf16>) -> vector<4xf16> {
    %0 = vector.extract_strided_slice %arg0 {offsets = [1], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
    return %0 : vector<4xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf16>) -> vector<4xf16>, sym_name = "extract_strided_slice_1D"}> ({
  ^bb0(%arg0: vector<8xf16>):
    %0 = "vector.extract_strided_slice"(%arg0) <{offsets = [1], sizes = [4], strides = [1]}> : (vector<8xf16>) -> vector<4xf16>
    "func.return"(%0) : (vector<4xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_strided_slice_accept_1 {
            input: r#"func.func @extract_strided_slice_f32_1d_from_1d(%arg0: vector<4xf32>) -> vector<2xf32> {
  %0 = vector.extract_strided_slice %arg0 {offsets = [2], sizes = [2], strides = [1]} : vector<4xf32> to vector<2xf32>
  return %0 : vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @extract_strided_slice_f32_1d_from_1d(%arg0: vector<4xf32>) -> vector<2xf32> {
    %0 = vector.extract_strided_slice %arg0 {offsets = [2], sizes = [2], strides = [1]} : vector<4xf32> to vector<2xf32>
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> vector<2xf32>, sym_name = "extract_strided_slice_f32_1d_from_1d"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "vector.extract_strided_slice"(%arg0) <{offsets = [2], sizes = [2], strides = [1]}> : (vector<4xf32>) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_strided_slice_accept_2 {
            input: r#"func.func @extract_strided_slice_2D(%input: vector<1x8xf16>) -> vector<1x4xf16> {
  %0 = vector.extract_strided_slice %input {offsets = [0, 1], sizes = [1, 4], strides = [1, 1]} : vector<1x8xf16> to vector<1x4xf16>
  return %0: vector<1x4xf16>
}
"#,
            custom: r#"module {
  func.func @extract_strided_slice_2D(%arg0: vector<1x8xf16>) -> vector<1x4xf16> {
    %0 = vector.extract_strided_slice %arg0 {offsets = [0, 1], sizes = [1, 4], strides = [1, 1]} : vector<1x8xf16> to vector<1x4xf16>
    return %0 : vector<1x4xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1x8xf16>) -> vector<1x4xf16>, sym_name = "extract_strided_slice_2D"}> ({
  ^bb0(%arg0: vector<1x8xf16>):
    %0 = "vector.extract_strided_slice"(%arg0) <{offsets = [0, 1], sizes = [1, 4], strides = [1, 1]}> : (vector<1x8xf16>) -> vector<1x4xf16>
    "func.return"(%0) : (vector<1x4xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
