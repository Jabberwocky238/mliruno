"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<32x32xf32>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<32x32xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.load_matrix"(%arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [2, 8], lane_data = [1, 1]>}> : (!xegpu.mem_desc<32x32xf32>, index, index) -> vector<2x8xf32>
      "xegpu.store_matrix"(%1, %arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [2, 8], lane_data = [1, 1]>}> : (vector<2x8xf32>, !xegpu.mem_desc<32x32xf32>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_store_matrix_1"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<32x32xf32>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<32x32xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = 1 : index}> : () -> index
      %2 = "xegpu.load_matrix"(%arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [4, 4], lane_data = [2, 1]>}> : (!xegpu.mem_desc<32x32xf32>, index, index) -> vector<8x4xf32>
      "xegpu.store_matrix"(%2, %arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [4, 4], lane_data = [2, 1]>}> : (vector<8x4xf32>, !xegpu.mem_desc<32x32xf32>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_store_matrix_2"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = 1 : index}> : () -> index
      %2 = "xegpu.load_matrix"(%arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}> : (!xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index) -> vector<16x2xf32>
      "xegpu.store_matrix"(%2, %arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}> : (vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_store_matrix_3"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "vector.step"() : () -> vector<16xindex>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 2]>}> : (vector<16xindex>) -> vector<16xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_step_slice"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "vector.step"() : () -> vector<1xindex>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 3]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 3]>}> : (vector<1xindex>) -> vector<1xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_step_slice_unit"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "vector.step"() : () -> vector<16xindex>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>}> : (vector<16xindex>) -> vector<16xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_step_slice_multi_dist"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = dense<1.000000e+00> : vector<16x1xf16>}> : () -> vector<16x1xf16>
      %1 = "xegpu.convert_layout"(%0) <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<16x1xf16>) -> vector<16x1xf16>
      "gpu.return"() : () -> ()
    }) {sym_name = "constant_wrap_around_dim"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = dense<2.000000e+00> : vector<8x2xf32>}> : () -> vector<8x2xf32>
      %1 = "arith.constant"() <{value = dense<3.000000e+00> : vector<8x2xf32>}> : () -> vector<8x2xf32>
      %2 = "vector.interleave"(%0, %1) : (vector<8x2xf32>, vector<8x2xf32>) -> vector<8x4xf32>
      %3 = "xegpu.convert_layout"(%2) <{input_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 2]>, target_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 2]>}> : (vector<8x4xf32>) -> vector<8x4xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_interleave"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = dense<3.000000e+00> : vector<8x4xf32>}> : () -> vector<8x4xf32>
      %1:2 = "vector.deinterleave"(%0) : (vector<8x4xf32>) -> (vector<8x2xf32>, vector<8x2xf32>)
      %2 = "xegpu.convert_layout"(%1#0) <{input_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 1]>}> : (vector<8x2xf32>) -> vector<8x2xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_deinterleave"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<8x8xf16>, !xegpu.mem_desc<8x8xf16>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<8x8xf16>, %arg1: !xegpu.mem_desc<8x8xf16>):
      %0 = "arith.constant"() <{value = dense<3.000000e+00> : vector<8x16xf8E4M3FN>}> : () -> vector<8x16xf8E4M3FN>
      %1 = "arith.constant"() <{value = dense<3.000000e+00> : vector<16x16xf8E4M3FN>}> : () -> vector<16x16xf8E4M3FN>
      %2 = "arith.constant"() <{value = dense<1.000000e+00> : vector<8x2xf8E8M0FNU>}> : () -> vector<8x2xf8E8M0FNU>
      %3 = "arith.constant"() <{value = dense<5.000000e-01> : vector<2x16xf8E8M0FNU>}> : () -> vector<2x16xf8E8M0FNU>
      %4 = "xegpu.dpas_mx"(%0, %1, %2, %3) <{layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, operandSegmentSizes = array<i32: 1, 1, 0, 1, 1>}> : (vector<8x16xf8E4M3FN>, vector<16x16xf8E4M3FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      %5 = "xegpu.convert_layout"(%4) <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<8x16xf32>) -> vector<8x16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "xegpu_dpas_mx"} : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = dense<1.000000e+00> : vector<8x64xf4E2M1FN>}> : () -> vector<8x64xf4E2M1FN>
      %1 = "arith.constant"() <{value = dense<1.000000e+00> : vector<64x16xf4E2M1FN>}> : () -> vector<64x16xf4E2M1FN>
      %2 = "arith.constant"() <{value = dense<1.000000e+00> : vector<2x16xf8E8M0FNU>}> : () -> vector<2x16xf8E8M0FNU>
      %3 = "arith.constant"() <{value = dense<1.000000e+00> : vector<16x4xf8E8M0FNU>}> : () -> vector<16x4xf8E8M0FNU>
      %4 = "xegpu.convert_layout"(%3) <{input_layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>}> : (vector<16x4xf8E8M0FNU>) -> vector<16x4xf8E8M0FNU>
      %5 = "vector.extract_strided_slice"(%4) <{offsets = [0, 0], sizes = [8, 2], strides = [1, 1]}> : (vector<16x4xf8E8M0FNU>) -> vector<8x2xf8E8M0FNU>
      %6 = "vector.extract_strided_slice"(%4) <{offsets = [8, 0], sizes = [8, 2], strides = [1, 1]}> : (vector<16x4xf8E8M0FNU>) -> vector<8x2xf8E8M0FNU>
      %7 = "xegpu.dpas_mx"(%0, %1, %5, %2) <{layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [8, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, operandSegmentSizes = array<i32: 1, 1, 0, 1, 1>}> : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      %8 = "xegpu.dpas_mx"(%0, %1, %6, %2) <{layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [8, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, operandSegmentSizes = array<i32: 1, 1, 0, 1, 1>}> : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout_partial_subgroup"} : () -> ()
  }) : () -> ()
}) : () -> ()
