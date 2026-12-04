#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Target a Linalg op and rewrite it into packed LinalgOp form by trying to
/// infer whether a known suboperation is embedded
///
/// Different packing strategies are applied in order, when one applies
/// successfully, the transform returns:
///   1. Matmul packing: Try to infer a matmul operation embedded in the target op.
///      Specifically, this looks for 2 parallel dimensions that participate in
///      an outer-product and 1 reduction dimension.
///      These dimensions are referred as (m, n, k) to match canonical matmul
///      terminology.
///
/// ```text
///  The packed sizes for (m, n, k) are specified by `matmul_packed_sizes`
///  and the optional `matmul_padded_sizes_next_multiple_of`.
///  When an entry `matmul_packed_sizes[i]` is non-0, the corresponding
///  dimension is packed by `matmul_packed_sizes[i]`.
///  Otherwise, the dimension is merely padded to the next multiple of
///  `matmul_padded_sizes_next_multiple_of[i]`.
///
///  `matmul_padded_sizes_next_multiple_of` is optional and is expected to
///  either be empty or of size `3`, matching the size of `matmul_packed_sizes`.
///  For each individual element of `matmul_packed_sizes` and
///  `matmul_padded_sizes_next_multiple_of`, only one of them is allowed to
///  be non-zero.
///
///  The ordering of the packed dimensions (mm, nn, kk) is specified by the
///  `matmul_inner_dims_order` attribute.
/// ```
///
/// Packing occurs as follows:
///   1. Find the dimensions to pack according to the strategy.
///   2. The target is converted to linalg.generic form.
///   3. An interchange transform is applied to isolate the dimensions to pack as
///      the most minor indexing dimensions of the linalg.generic. The most minor
///      dimensions are themselves ordered according to `inner_dims_order`.
///   4. An elementwise traversal of `matmul_packed_sizes` and
///      `matmul_padded_sizes_next_multiple_of` is performed and for each
///      dimension `d`, either pack to `matmul_packed_sizes[d]` or pad to the
///      `matmul_padded_sizes_next_multiple_of[d]`.
///   5. Packing/padding is performed by the amounts determined in step 4. and
///      following `inner_dims_order`.
///
/// By normalizing the most minor dimensions to `inner_dims_order`, the transform
/// guarantees that packing immediately generates inner dimensions in a desirable
/// layout.
///
/// Outer dimension layout permutations are not controlled by this transform op
/// at the moment and can be obtained by composing with the pack_transpose
/// transformation.
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// It returns the list of packed Linalg ops or the original op when all available
/// packing strategies failed to apply.
#[mlir::op(
    "transform.structured.pack_greedily",
    format = "$target oilist(`matmul_packed_sizes` `=` custom<DynamicIndexList>($matmul_packed_sizes, $static_matmul_packed_sizes) (`matmul_padded_sizes_next_multiple_of` `=` $matmul_padded_sizes_next_multiple_of^)? `matmul_inner_dims_order` `=` $matmul_inner_dims_order) attr-dict `:` functional-type($target $matmul_packed_sizes, $packed_op)",
    results(packed_op)
)]
pub struct PackGreedilyOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(matmul_packed_sizes_ty)]
    pub matmul_packed_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}")]
    pub static_matmul_packed_sizes: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}")]
    pub matmul_padded_sizes_next_multiple_of: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}")]
    pub matmul_inner_dims_order: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub matmul_packed_sizes_ty: Vec<Type<'a>>,
    pub packed_op: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_pack_greedily_accept_0 {
            input: r#"!A = tensor<1023x255xf32>
!X = tensor<255xf32>
!Y = tensor<1023xf32>

func.func @matvec_fail(%A : !A, %x : !X, %y : !Y) -> !Y {
  %0 = linalg.matvec ins(%A, %x : !A, !X) outs(%y : !Y) -> !Y
  return %0 : !Y
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matvec"]} in %module_op
      : (!transform.any_op) -> !transform.op<"linalg.matvec">
    transform.structured.pack_greedily %matmul
        matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0]
      : (!transform.op<"linalg.matvec">) -> !transform.any_op
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matvec_fail(%arg0: tensor<1023x255xf32>, %arg1: tensor<255xf32>, %arg2: tensor<1023xf32>) -> tensor<1023xf32> {
    %0 = linalg.matvec ins(%arg0, %arg1 : tensor<1023x255xf32>, tensor<255xf32>) outs(%arg2 : tensor<1023xf32>) -> tensor<1023xf32>
    return %0 : tensor<1023xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matvec"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.matvec">
      %1 = transform.structured.pack_greedily %0 matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0] : (!transform.op<"linalg.matvec">) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>
#map2 = affine_map<(d0, d1) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>, sym_name = "matvec_fail"}> ({
  ^bb0(%arg1: tensor<1023x255xf32>, %arg2: tensor<255xf32>, %arg3: tensor<1023xf32>):
    %2 = "linalg.matvec"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>
    "func.return"(%2) : (tensor<1023xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matvec"]}> : (!transform.any_op) -> !transform.op<"linalg.matvec">
      %1 = "transform.structured.pack_greedily"(%0) <{matmul_inner_dims_order = array<i64: 1, 2, 0>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 32>}> : (!transform.op<"linalg.matvec">) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_pack_greedily_accept_1 {
            input: r#"!A_mk = tensor<1023x255xf32>
!B_kn = tensor<255x127xf32>
!C_mn = tensor<1023x127xf32>


func.func @matmul_mk_kn_mn(%A : !A_mk, %B : !B_kn, %C : !C_mn) -> !C_mn {
  %0 = linalg.matmul ins(%A, %B : !A_mk, !B_kn) outs(%C : !C_mn) -> !C_mn
  return %0 : !C_mn
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %module_op
      : (!transform.any_op) -> !transform.op<"linalg.matmul">
    transform.structured.pack_greedily %matmul
        matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0]
      : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matmul_mk_kn_mn(%arg0: tensor<1023x255xf32>, %arg1: tensor<255x127xf32>, %arg2: tensor<1023x127xf32>) -> tensor<1023x127xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<1023x255xf32>, tensor<255x127xf32>) outs(%arg2 : tensor<1023x127xf32>) -> tensor<1023x127xf32>
    return %0 : tensor<1023x127xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.matmul">
      %1 = transform.structured.pack_greedily %0 matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0] : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1023x255xf32>, tensor<255x127xf32>, tensor<1023x127xf32>) -> tensor<1023x127xf32>, sym_name = "matmul_mk_kn_mn"}> ({
  ^bb0(%arg1: tensor<1023x255xf32>, %arg2: tensor<255x127xf32>, %arg3: tensor<1023x127xf32>):
    %2 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<1023x255xf32>, tensor<255x127xf32>, tensor<1023x127xf32>) -> tensor<1023x127xf32>
    "func.return"(%2) : (tensor<1023x127xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.op<"linalg.matmul">
      %1 = "transform.structured.pack_greedily"(%0) <{matmul_inner_dims_order = array<i64: 1, 2, 0>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 32>}> : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_pack_greedily_accept_2 {
            input: r#"func.func @conv_2d_nchw_fchw(%arg0: tensor<?x47x16x16xf32>, %arg2: tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32> {
  %c0 = arith.constant dense<0.1> : tensor<16x47x3x3xf32>
  %0 = linalg.conv_2d_nchw_fchw
    {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64> }
     ins(%arg0, %c0: tensor<?x47x16x16xf32>, tensor<16x47x3x3xf32>)
    outs(%arg2: tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32>
  return %0 : tensor<?x16x14x14xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %conv = transform.structured.match ops{["linalg.conv_2d_nchw_fchw"]} in %module_op
      : (!transform.any_op) -> !transform.op<"linalg.conv_2d_nchw_fchw">
    transform.structured.pack_greedily %conv
        matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0]
      : (!transform.op<"linalg.conv_2d_nchw_fchw">) -> !transform.op<"linalg.generic">
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @conv_2d_nchw_fchw(%arg0: tensor<?x47x16x16xf32>, %arg1: tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32> {
    %cst = arith.constant dense<1.000000e-01> : tensor<16x47x3x3xf32>
    %0 = linalg.conv_2d_nchw_fchw {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %cst : tensor<?x47x16x16xf32>, tensor<16x47x3x3xf32>) outs(%arg1 : tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32>
    return %0 : tensor<?x16x14x14xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.conv_2d_nchw_fchw"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.conv_2d_nchw_fchw">
      %1 = transform.structured.pack_greedily %0 matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0] : (!transform.op<"linalg.conv_2d_nchw_fchw">) -> !transform.op<"linalg.generic">
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x47x16x16xf32>, tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32>, sym_name = "conv_2d_nchw_fchw"}> ({
  ^bb0(%arg1: tensor<?x47x16x16xf32>, %arg2: tensor<?x16x14x14xf32>):
    %2 = "arith.constant"() <{value = dense<1.000000e-01> : tensor<16x47x3x3xf32>}> : () -> tensor<16x47x3x3xf32>
    %3 = "linalg.conv_2d_nchw_fchw"(%arg1, %2, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %4 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg5, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<?x47x16x16xf32>, tensor<16x47x3x3xf32>, tensor<?x16x14x14xf32>) -> tensor<?x16x14x14xf32>
    "func.return"(%3) : (tensor<?x16x14x14xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.conv_2d_nchw_fchw"]}> : (!transform.any_op) -> !transform.op<"linalg.conv_2d_nchw_fchw">
      %1 = "transform.structured.pack_greedily"(%0) <{matmul_inner_dims_order = array<i64: 1, 2, 0>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 32>}> : (!transform.op<"linalg.conv_2d_nchw_fchw">) -> !transform.op<"linalg.generic">
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_pack_greedily_cover_0 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>
#map2 = affine_map<(d0, d1) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>, sym_name = "matvec_fail"}> ({
  ^bb0(%arg1: tensor<1023x255xf32>, %arg2: tensor<255xf32>, %arg3: tensor<1023xf32>):
    %2 = "linalg.matvec"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>
    "func.return"(%2) : (tensor<1023xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matvec"]}> : (!transform.any_op) -> !transform.op<"linalg.matvec">
      %1 = "transform.structured.pack_greedily"(%0, %arg0) <{matmul_inner_dims_order = array<i64: 1, 2, 0>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 32>}> : (!transform.op<"linalg.matvec">, !transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @matvec_fail(%arg0: tensor<1023x255xf32>, %arg1: tensor<255xf32>, %arg2: tensor<1023xf32>) -> tensor<1023xf32> {
    %0 = linalg.matvec ins(%arg0, %arg1 : tensor<1023x255xf32>, tensor<255xf32>) outs(%arg2 : tensor<1023xf32>) -> tensor<1023xf32>
    return %0 : tensor<1023xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matvec"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.matvec">
      %1 = transform.structured.pack_greedily %0 matmul_packed_sizes = [8, 16, 32] matmul_inner_dims_order = [1, 2, 0] : (!transform.op<"linalg.matvec">, !transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>
#map2 = affine_map<(d0, d1) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>, sym_name = "matvec_fail"}> ({
  ^bb0(%arg1: tensor<1023x255xf32>, %arg2: tensor<255xf32>, %arg3: tensor<1023xf32>):
    %2 = "linalg.matvec"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1023x255xf32>, tensor<255xf32>, tensor<1023xf32>) -> tensor<1023xf32>
    "func.return"(%2) : (tensor<1023xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matvec"]}> : (!transform.any_op) -> !transform.op<"linalg.matvec">
      %1 = "transform.structured.pack_greedily"(%0, %arg0) <{matmul_inner_dims_order = array<i64: 1, 2, 0>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 32>}> : (!transform.op<"linalg.matvec">, !transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
