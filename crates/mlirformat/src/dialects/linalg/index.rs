#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.index`: linalg index operation
///
/// The `linalg.index` operation returns the iteration index of the immediately
/// enclosing linalg structured operation for the iteration dimension `dim`. The
/// `dim` attribute specifies the position of the accessed dimension in the
/// indexing map domain.
///
/// Example:
///
/// ```mlir
/// #map = affine_map<(i, j) -> (i, j)>
/// linalg.generic {indexing_maps = [#map, #map],
///                 iterator_types = ["parallel", "parallel"]}
///   outs(%I, %J : memref<?x?xindex>, memref<?x?xindex>) {
///   ^bb0(%arg0 : index, %arg1 : index):
///   // Access the outer iteration dimension i
///   %i = linalg.index 0 : index
///   // Access the inner iteration dimension j
///   %j = linalg.index 1 : index
///   linalg.yield %i, %j : index, index
/// }
/// ```
///
/// This may lower to IR resembling:
///
/// ```mlir
/// %0 = dim %I, %c0 : memref<?x?xindex>
/// %1 = dim %I, %c1 : memref<?x?xindex>
/// scf.for %i = %c0 to %0 step %c1 {
///   scf.for %j = %c0 to %1 step %c1 {
///     store %i, %I[%i, %j] : memref<?x?xindex>
///     store %j, %J[%i, %j] : memref<?x?xindex>
///   }
/// }
/// ```
#[mlir::op(
    "linalg.index",
    format = "$dim attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types("result" = Tp::Index)
)]
pub struct IndexOp<'a> {
    #[attr(int = "i64")]
    pub dim: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept index_accept_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>
func.func @vectorize_nd_tensor_extract_block_arg(%arg0: tensor<5x6xf32>, %arg1: tensor<5xindex>) -> tensor<5xf32> {
 %0 = tensor.empty() : tensor<5xf32>
 %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg1: tensor<5xindex>) outs(%0 : tensor<5xf32>) {
 ^bb0(%in: index, %out: f32):
   %2 = linalg.index 0 : index
   %extracted_0 = tensor.extract %arg0[%in, %2] : tensor<5x6xf32>
   linalg.yield %extracted_0 : f32
 } -> tensor<5xf32>
 return %1 : tensor<5xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @vectorize_nd_tensor_extract_block_arg(%arg0: tensor<5x6xf32>, %arg1: tensor<5xindex>) -> tensor<5xf32> {
    %0 = tensor.empty() : tensor<5xf32>
    %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg1 : tensor<5xindex>) outs(%0 : tensor<5xf32>) {
    ^bb0(%in: index, %out: f32):
      %2 = linalg.index 0 : index
      %extracted = tensor.extract %arg0[%in, %2] : tensor<5x6xf32>
      linalg.yield %extracted : f32
    } -> tensor<5xf32>
    return %1 : tensor<5xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x6xf32>, tensor<5xindex>) -> tensor<5xf32>, sym_name = "vectorize_nd_tensor_extract_block_arg"}> ({
  ^bb0(%arg0: tensor<5x6xf32>, %arg1: tensor<5xindex>):
    %0 = "tensor.empty"() : () -> tensor<5xf32>
    %1 = "linalg.generic"(%arg1, %0) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: index, %arg3: f32):
      %2 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %3 = "tensor.extract"(%arg0, %arg2, %2) : (tensor<5x6xf32>, index, index) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<5xindex>, tensor<5xf32>) -> tensor<5xf32>
    "func.return"(%1) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_accept_1 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
func.func @index_from_output_column_vector_gather_load(%src: tensor<8x128xf32>) -> tensor<8x1xf32> {
  %c0 = arith.constant 0 : index
  %0 = tensor.empty() : tensor<8x1xf32>
  %res = linalg.generic {
    indexing_maps = [#map],
    iterator_types = ["parallel", "parallel"]
  } outs(%0 : tensor<8x1xf32>) {
  ^bb0(%arg1: f32):
      %1 = linalg.index 0 : index
    %extracted = tensor.extract %src[%1, %c0] : tensor<8x128xf32>
      linalg.yield %extracted : f32
  } -> tensor<8x1xf32>
  return %res : tensor<8x1xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @index_from_output_column_vector_gather_load(%arg0: tensor<8x128xf32>) -> tensor<8x1xf32> {
    %c0 = arith.constant 0 : index
    %0 = tensor.empty() : tensor<8x1xf32>
    %1 = linalg.generic {indexing_maps = [#map], iterator_types = ["parallel", "parallel"]} outs(%0 : tensor<8x1xf32>) {
    ^bb0(%out: f32):
      %2 = linalg.index 0 : index
      %extracted = tensor.extract %arg0[%2, %c0] : tensor<8x128xf32>
      linalg.yield %extracted : f32
    } -> tensor<8x1xf32>
    return %1 : tensor<8x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x128xf32>) -> tensor<8x1xf32>, sym_name = "index_from_output_column_vector_gather_load"}> ({
  ^bb0(%arg0: tensor<8x128xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "tensor.empty"() : () -> tensor<8x1xf32>
    %2 = "linalg.generic"(%1) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f32):
      %3 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %4 = "tensor.extract"(%arg0, %3, %0) : (tensor<8x128xf32>, index, index) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<8x1xf32>) -> tensor<8x1xf32>
    "func.return"(%2) : (tensor<8x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_accept_2 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
func.func @index_from_output_column_vector_contiguous_load(%src: tensor<8x128xf32>) -> tensor<8x1xf32> {
  %c0 = arith.constant 0 : index
  %0 = tensor.empty() : tensor<8x1xf32>
  %res = linalg.generic {
    indexing_maps = [#map],
    iterator_types = ["parallel", "parallel"]
  } outs(%0 : tensor<8x1xf32>) {
  ^bb0(%arg1: f32):
      %1 = linalg.index 0 : index
    %extracted = tensor.extract %src[%c0, %1] : tensor<8x128xf32>
      linalg.yield %extracted : f32
  } -> tensor<8x1xf32>
  return %res : tensor<8x1xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @index_from_output_column_vector_contiguous_load(%arg0: tensor<8x128xf32>) -> tensor<8x1xf32> {
    %c0 = arith.constant 0 : index
    %0 = tensor.empty() : tensor<8x1xf32>
    %1 = linalg.generic {indexing_maps = [#map], iterator_types = ["parallel", "parallel"]} outs(%0 : tensor<8x1xf32>) {
    ^bb0(%out: f32):
      %2 = linalg.index 0 : index
      %extracted = tensor.extract %arg0[%c0, %2] : tensor<8x128xf32>
      linalg.yield %extracted : f32
    } -> tensor<8x1xf32>
    return %1 : tensor<8x1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x128xf32>) -> tensor<8x1xf32>, sym_name = "index_from_output_column_vector_contiguous_load"}> ({
  ^bb0(%arg0: tensor<8x128xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "tensor.empty"() : () -> tensor<8x1xf32>
    %2 = "linalg.generic"(%1) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f32):
      %3 = "linalg.index"() <{dim = 0 : i64}> : () -> index
      %4 = "tensor.extract"(%arg0, %0, %3) : (tensor<8x128xf32>, index, index) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<8x1xf32>) -> tensor<8x1xf32>
    "func.return"(%2) : (tensor<8x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
