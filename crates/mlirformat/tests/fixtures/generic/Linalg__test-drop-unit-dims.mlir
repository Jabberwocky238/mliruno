#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1x42xf32>) -> tensor<1x1x42xf32>, sym_name = "drop_outermost_unit_dims"}> ({
  ^bb0(%arg0: tensor<1x1x42xf32>):
    %0 = "tensor.empty"() : () -> tensor<1x1x42xf32>
    %1 = "linalg.generic"(%arg0, %0) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg1: f32, %arg2: f32):
      %2 = "arith.addf"(%arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<1x1x42xf32>, tensor<1x1x42xf32>) -> tensor<1x1x42xf32>
    "func.return"(%1) : (tensor<1x1x42xf32>) -> ()
  }) : () -> ()
}) : () -> ()
