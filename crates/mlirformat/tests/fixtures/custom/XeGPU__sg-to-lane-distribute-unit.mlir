module {
  gpu.module @xevm_module {
    gpu.func @load_store_matrix_1(%arg0: !xegpu.mem_desc<32x32xf32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.load_matrix %arg0[%c0, %c0] <{layout = #xegpu.layout<lane_layout = [2, 8], lane_data = [1, 1]>}>: !xegpu.mem_desc<32x32xf32>, index, index -> vector<2x8xf32>
      xegpu.store_matrix %0, %arg0[%c0, %c0] <{layout = #xegpu.layout<lane_layout = [2, 8], lane_data = [1, 1]>}>: vector<2x8xf32>, !xegpu.mem_desc<32x32xf32>, index, index
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @load_store_matrix_2(%arg0: !xegpu.mem_desc<32x32xf32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %0 = xegpu.load_matrix %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [4, 4], lane_data = [2, 1]>}>: !xegpu.mem_desc<32x32xf32>, index, index -> vector<8x4xf32>
      xegpu.store_matrix %0, %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [4, 4], lane_data = [2, 1]>}>: vector<8x4xf32>, !xegpu.mem_desc<32x32xf32>, index, index
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @load_store_matrix_3(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %0 = xegpu.load_matrix %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}>: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index -> vector<16x2xf32>
      xegpu.store_matrix %0, %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}>: vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @vector_step_slice() {
      %0 = vector.step : vector<16xindex>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 2]>}> : vector<16xindex>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @vector_step_slice_unit() {
      %0 = vector.step : vector<1xindex>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 3]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [1, 1, 1, 16], lane_data = [1, 1, 1, 1]>, dims = [0, 1, 3]>}> : vector<1xindex>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @vector_step_slice_multi_dist() {
      %0 = vector.step : vector<16xindex>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>, target_layout = #xegpu.slice<#xegpu.layout<lane_layout = [2, 4, 2], lane_data = [1, 2, 1]>, dims = [0, 2]>}> : vector<16xindex>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @constant_wrap_around_dim() {
      %cst = arith.constant dense<1.000000e+00> : vector<16x1xf16>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<16x1xf16>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @vector_interleave() {
      %cst = arith.constant dense<2.000000e+00> : vector<8x2xf32>
      %cst_0 = arith.constant dense<3.000000e+00> : vector<8x2xf32>
      %0 = vector.interleave %cst, %cst_0 : vector<8x2xf32> -> vector<8x4xf32>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 2]>, target_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 2]>}> : vector<8x4xf32>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @vector_deinterleave() {
      %cst = arith.constant dense<3.000000e+00> : vector<8x4xf32>
      %res1, %res2 = vector.deinterleave %cst : vector<8x4xf32> -> vector<8x2xf32>
      %0 = xegpu.convert_layout %res1 <{input_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [8, 2], lane_data = [1, 1]>}> : vector<8x2xf32>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @xegpu_dpas_mx(%arg0: !xegpu.mem_desc<8x8xf16>, %arg1: !xegpu.mem_desc<8x8xf16>) {
      %cst = arith.constant dense<3.000000e+00> : vector<8x16xf8E4M3FN>
      %cst_0 = arith.constant dense<3.000000e+00> : vector<16x16xf8E4M3FN>
      %cst_1 = arith.constant dense<1.000000e+00> : vector<8x2xf8E8M0FNU>
      %cst_2 = arith.constant dense<5.000000e-01> : vector<2x16xf8E8M0FNU>
      %0 = xegpu.dpas_mx %cst, %cst_0 scale_a = %cst_1 scale_b = %cst_2 {layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>} : (vector<8x16xf8E4M3FN>, vector<16x16xf8E4M3FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<8x16xf32>
      gpu.return
    }
  }
}

// -----
module {
  gpu.module @xevm_module {
    gpu.func @convert_layout_partial_subgroup() {
      %cst = arith.constant dense<1.000000e+00> : vector<8x64xf4E2M1FN>
      %cst_0 = arith.constant dense<1.000000e+00> : vector<64x16xf4E2M1FN>
      %cst_1 = arith.constant dense<1.000000e+00> : vector<2x16xf8E8M0FNU>
      %cst_2 = arith.constant dense<1.000000e+00> : vector<16x4xf8E8M0FNU>
      %0 = xegpu.convert_layout %cst_2 <{input_layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>}> : vector<16x4xf8E8M0FNU>
      %1 = vector.extract_strided_slice %0 {offsets = [0, 0], sizes = [8, 2], strides = [1, 1]} : vector<16x4xf8E8M0FNU> to vector<8x2xf8E8M0FNU>
      %2 = vector.extract_strided_slice %0 {offsets = [8, 0], sizes = [8, 2], strides = [1, 1]} : vector<16x4xf8E8M0FNU> to vector<8x2xf8E8M0FNU>
      %3 = xegpu.dpas_mx %cst, %cst_0 scale_a = %1 scale_b = %cst_1 {layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [8, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>} : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      %4 = xegpu.dpas_mx %cst, %cst_0 scale_a = %2 scale_b = %cst_1 {layout_a = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_a_scale = #xegpu.layout<lane_layout = [8, 1], lane_data = [1, 1]>, layout_b = #xegpu.layout<lane_layout = [1, 16], lane_data = [8, 1]>, layout_b_scale = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, layout_cd = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>} : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
      gpu.return
    }
  }
}

