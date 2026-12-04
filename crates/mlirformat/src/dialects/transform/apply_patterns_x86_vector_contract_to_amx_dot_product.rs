#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to lower a BF16/Int8 type vector.contract operation
/// to a BF16/Int8 AMX tiled dot-product.
#[mlir::op(
    "transform.apply_patterns.x86.vector_contract_to_amx_dot_product",
    format = "attr-dict"
)]
pub struct ApplyVectorContractToAMXDotProductPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_x86_vector_contract_to_amx_dot_product_accept_0 {
            input: r#"!vecA = vector<16x16x4xi8>
!vecB = vector<16x16x4xi8>
!vecC = vector<16x16xi32>
!memrefB = memref<16x32x4xi8>
!memrefC = memref<32x32xi32>
#map = affine_map<(d4, d1, d2, d3) -> (d1, d3, d4)>
#map1 = affine_map<(d4, d1, d2, d3) -> (d3, d2, d4)>
#map2 = affine_map<(d4, d1, d2, d3) -> (d1, d2)>
func.func @negative_no_memref_source_LHS(
  %arg0: !vecA, %arg1: !memrefB, %arg2: !memrefC) -> !memrefC
{
  %c0 = arith.constant 0 : index
  %0 = ub.poison : i8
  %32 = ub.poison : i32

  %2 = vector.transfer_read %arg1[%c0, %c0, %c0], %0 {in_bounds = [true, true, true]} :
        !memrefB, !vecB

  %3 = vector.transfer_read %arg2[%c0, %c0], %32 {in_bounds = [true, true]} : !memrefC, !vecC

  %4 = vector.contract {
    indexing_maps = [#map, #map1, #map2],
    iterator_types = ["reduction", "parallel", "parallel", "reduction"],
    kind = #vector.kind<add>}
    %arg0, %2, %3 : !vecA, !vecB into !vecC

  vector.transfer_write %4, %arg2[%c0, %c0] {in_bounds = [true, true]} : !vecC, !memrefC

  return %arg2 : !memrefC
}



module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.x86.vector_contract_to_amx_dot_product
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3) -> (d1, d3, d0)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2, d0)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d1, d2)>
module {
  func.func @negative_no_memref_source_LHS(%arg0: vector<16x16x4xi8>, %arg1: memref<16x32x4xi8>, %arg2: memref<32x32xi32>) -> memref<32x32xi32> {
    %c0 = arith.constant 0 : index
    %0 = ub.poison : i8
    %1 = ub.poison : i32
    %2 = vector.transfer_read %arg1[%c0, %c0, %c0], %0 {in_bounds = [true, true, true]} : memref<16x32x4xi8>, vector<16x16x4xi8>
    %3 = vector.transfer_read %arg2[%c0, %c0], %1 {in_bounds = [true, true]} : memref<32x32xi32>, vector<16x16xi32>
    %4 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["reduction", "parallel", "parallel", "reduction"], kind = #vector.kind<add>} %arg0, %2, %3 : vector<16x16x4xi8>, vector<16x16x4xi8> into vector<16x16xi32>
    vector.transfer_write %4, %arg2[%c0, %c0] {in_bounds = [true, true]} : vector<16x16xi32>, memref<32x32xi32>
    return %arg2 : memref<32x32xi32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.vector_contract_to_amx_dot_product
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d1, d3, d0)>
#map3 = affine_map<(d0, d1, d2, d3) -> (d3, d2, d0)>
#map4 = affine_map<(d0, d1, d2, d3) -> (d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<16x16x4xi8>, memref<16x32x4xi8>, memref<32x32xi32>) -> memref<32x32xi32>, sym_name = "negative_no_memref_source_LHS"}> ({
  ^bb0(%arg1: vector<16x16x4xi8>, %arg2: memref<16x32x4xi8>, %arg3: memref<32x32xi32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "ub.poison"() <{value = #ub.poison}> : () -> i8
    %3 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %4 = "vector.transfer_read"(%arg2, %1, %1, %1, %2) <{in_bounds = [true, true, true], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<16x32x4xi8>, index, index, index, i8) -> vector<16x16x4xi8>
    %5 = "vector.transfer_read"(%arg3, %1, %1, %3) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map1}> : (memref<32x32xi32>, index, index, i32) -> vector<16x16xi32>
    %6 = "vector.contract"(%arg1, %4, %5) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<reduction>, #vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<16x16x4xi8>, vector<16x16x4xi8>, vector<16x16xi32>) -> vector<16x16xi32>
    "vector.transfer_write"(%6, %arg3, %1, %1) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map1}> : (vector<16x16xi32>, memref<32x32xi32>, index, index) -> ()
    "func.return"(%arg3) : (memref<32x32xi32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.vector_contract_to_amx_dot_product"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
