module {
  module {
    func.func private @loop_with_realloc(%arg0: index, %arg1: index, %arg2: index, %arg3: i1, %arg4: index, %arg5: index) -> (memref<?xf32>, memref<?xf32>, i1, i1) {
      %c0 = arith.constant 0 : index
      %false = arith.constant false
      %true = arith.constant true
      %alloc = memref.alloc(%arg4) : memref<?xf32>
      %alloc_0 = memref.alloc(%arg4) : memref<?xf32>
      %0:4 = scf.for %arg6 = %arg0 to %arg1 step %arg2 iter_args(%arg7 = %alloc, %arg8 = %alloc_0, %arg9 = %false, %arg10 = %false) -> (memref<?xf32>, memref<?xf32>, i1, i1) {
        %dim = memref.dim %arg7, %c0 : memref<?xf32>
        %5 = arith.cmpi ult, %dim, %arg5 : index
        %6:2 = scf.if %5 -> (memref<?xf32>, i1) {
          %alloc_6 = memref.alloc(%arg5) : memref<?xf32>
          %subview = memref.subview %alloc_6[0] [%dim] [1] : memref<?xf32> to memref<?xf32, strided<[1]>>
          memref.copy %arg7, %subview : memref<?xf32> to memref<?xf32, strided<[1]>>
          scf.yield %alloc_6, %true : memref<?xf32>, i1
        } else {
          %reinterpret_cast = memref.reinterpret_cast %arg7 to offset: [0], sizes: [%arg5], strides: [1] : memref<?xf32> to memref<?xf32>
          scf.yield %reinterpret_cast, %false : memref<?xf32>, i1
        }
        %dim_1 = memref.dim %arg8, %c0 : memref<?xf32>
        %7 = arith.cmpi ult, %dim_1, %arg5 : index
        %8:2 = scf.if %7 -> (memref<?xf32>, i1) {
          %alloc_6 = memref.alloc(%arg5) : memref<?xf32>
          %subview = memref.subview %alloc_6[0] [%dim_1] [1] : memref<?xf32> to memref<?xf32, strided<[1]>>
          memref.copy %arg8, %subview : memref<?xf32> to memref<?xf32, strided<[1]>>
          scf.yield %alloc_6, %true : memref<?xf32>, i1
        } else {
          %reinterpret_cast = memref.reinterpret_cast %arg8 to offset: [0], sizes: [%arg5], strides: [1] : memref<?xf32> to memref<?xf32>
          scf.yield %reinterpret_cast, %false : memref<?xf32>, i1
        }
        %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %arg7 : memref<?xf32> -> memref<f32>, index, index, index
        %base_buffer_2, %offset_3, %sizes_4, %strides_5 = memref.extract_strided_metadata %arg8 : memref<?xf32> -> memref<f32>, index, index, index
        %9 = bufferization.dealloc (%base_buffer : memref<f32>) if (%arg9) retain (%6#0 : memref<?xf32>)
        %10 = bufferization.dealloc (%base_buffer_2 : memref<f32>) if (%arg10) retain (%8#0 : memref<?xf32>)
        %11 = arith.ori %10, %8#1 : i1
        %12 = arith.ori %9, %6#1 : i1
        scf.yield %6#0, %8#0, %12, %11 : memref<?xf32>, memref<?xf32>, i1, i1
      }
      %1 = bufferization.dealloc (%alloc : memref<?xf32>) if (%true) retain (%0#0 : memref<?xf32>)
      %2 = bufferization.dealloc (%alloc_0 : memref<?xf32>) if (%true) retain (%0#1 : memref<?xf32>)
      %3 = arith.ori %2, %0#3 : i1
      %4 = arith.ori %1, %0#2 : i1
      return %0#0, %0#1, %4, %3 : memref<?xf32>, memref<?xf32>, i1, i1
    }
  }
  module {
    func.func private @swapping_loop_with_realloc(%arg0: index, %arg1: index, %arg2: index, %arg3: i1, %arg4: index, %arg5: index) -> (memref<?xf32>, memref<?xf32>, i1, i1) {
      %c0 = arith.constant 0 : index
      %false = arith.constant false
      %true = arith.constant true
      %alloc = memref.alloc(%arg4) : memref<?xf32>
      %alloc_0 = memref.alloc(%arg4) : memref<?xf32>
      %0:4 = scf.for %arg6 = %arg0 to %arg1 step %arg2 iter_args(%arg7 = %alloc, %arg8 = %alloc_0, %arg9 = %false, %arg10 = %false) -> (memref<?xf32>, memref<?xf32>, i1, i1) {
        %dim = memref.dim %arg7, %c0 : memref<?xf32>
        %2 = arith.cmpi ult, %dim, %arg5 : index
        %3:2 = scf.if %2 -> (memref<?xf32>, i1) {
          %alloc_22 = memref.alloc(%arg5) : memref<?xf32>
          %subview = memref.subview %alloc_22[0] [%dim] [1] : memref<?xf32> to memref<?xf32, strided<[1]>>
          memref.copy %arg7, %subview : memref<?xf32> to memref<?xf32, strided<[1]>>
          scf.yield %alloc_22, %true : memref<?xf32>, i1
        } else {
          %reinterpret_cast = memref.reinterpret_cast %arg7 to offset: [0], sizes: [%arg5], strides: [1] : memref<?xf32> to memref<?xf32>
          scf.yield %reinterpret_cast, %false : memref<?xf32>, i1
        }
        %dim_5 = memref.dim %arg8, %c0 : memref<?xf32>
        %4 = arith.cmpi ult, %dim_5, %arg5 : index
        %5:2 = scf.if %4 -> (memref<?xf32>, i1) {
          %alloc_22 = memref.alloc(%arg5) : memref<?xf32>
          %subview = memref.subview %alloc_22[0] [%dim_5] [1] : memref<?xf32> to memref<?xf32, strided<[1]>>
          memref.copy %arg8, %subview : memref<?xf32> to memref<?xf32, strided<[1]>>
          scf.yield %alloc_22, %true : memref<?xf32>, i1
        } else {
          %reinterpret_cast = memref.reinterpret_cast %arg8 to offset: [0], sizes: [%arg5], strides: [1] : memref<?xf32> to memref<?xf32>
          scf.yield %reinterpret_cast, %false : memref<?xf32>, i1
        }
        %base_buffer_6, %offset_7, %sizes_8, %strides_9 = memref.extract_strided_metadata %arg7 : memref<?xf32> -> memref<f32>, index, index, index
        %base_buffer_10, %offset_11, %sizes_12, %strides_13 = memref.extract_strided_metadata %arg8 : memref<?xf32> -> memref<f32>, index, index, index
        %base_buffer_14, %offset_15, %sizes_16, %strides_17 = memref.extract_strided_metadata %3#0 : memref<?xf32> -> memref<f32>, index, index, index
        %base_buffer_18, %offset_19, %sizes_20, %strides_21 = memref.extract_strided_metadata %5#0 : memref<?xf32> -> memref<f32>, index, index, index
        %6:2 = bufferization.dealloc (%base_buffer_6, %base_buffer_10, %base_buffer_14, %base_buffer_18 : memref<f32>, memref<f32>, memref<f32>, memref<f32>) if (%arg9, %arg10, %3#1, %5#1) retain (%5#0, %3#0 : memref<?xf32>, memref<?xf32>)
        scf.yield %5#0, %3#0, %6#0, %6#1 : memref<?xf32>, memref<?xf32>, i1, i1
      }
      %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0#0 : memref<?xf32> -> memref<f32>, index, index, index
      %base_buffer_1, %offset_2, %sizes_3, %strides_4 = memref.extract_strided_metadata %0#1 : memref<?xf32> -> memref<f32>, index, index, index
      %1:2 = bufferization.dealloc (%alloc, %alloc_0, %base_buffer, %base_buffer_1 : memref<?xf32>, memref<?xf32>, memref<f32>, memref<f32>) if (%true, %true, %0#2, %0#3) retain (%0#0, %0#1 : memref<?xf32>, memref<?xf32>)
      return %0#0, %0#1, %1#0, %1#1 : memref<?xf32>, memref<?xf32>, i1, i1
    }
  }
}

