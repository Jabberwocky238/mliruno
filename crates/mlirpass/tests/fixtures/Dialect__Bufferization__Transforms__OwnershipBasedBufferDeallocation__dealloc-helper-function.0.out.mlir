module {
  func.func @test(%arg0: index, %arg1: index) -> (memref<5xf32>, memref<5xf32>) {
    %c3 = arith.constant 3 : index
    %c2 = arith.constant 2 : index
    %c0 = arith.constant 0 : index
    %false = arith.constant false
    %true = arith.constant true
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() : memref<5xf32>
    %alloc_0 = memref.alloc() : memref<5xf32>
    %0:4 = scf.for %arg2 = %arg0 to %arg1 step %c1 iter_args(%arg3 = %alloc, %arg4 = %alloc_0, %arg5 = %false, %arg6 = %false) -> (memref<5xf32>, memref<5xf32>, i1, i1) {
      %base_buffer_19, %offset_20, %sizes_21, %strides_22 = memref.extract_strided_metadata %arg3 : memref<5xf32> -> memref<f32>, index, index, index
      %base_buffer_23, %offset_24, %sizes_25, %strides_26 = memref.extract_strided_metadata %arg4 : memref<5xf32> -> memref<f32>, index, index, index
      %alloc_27 = memref.alloc() : memref<2xindex>
      %alloc_28 = memref.alloc() : memref<2xi1>
      %alloc_29 = memref.alloc() : memref<2xindex>
      %intptr_30 = memref.extract_aligned_pointer_as_index %base_buffer_19 : memref<f32> -> index
      memref.store %intptr_30, %alloc_27[%c0] : memref<2xindex>
      %intptr_31 = memref.extract_aligned_pointer_as_index %base_buffer_23 : memref<f32> -> index
      memref.store %intptr_31, %alloc_27[%c1] : memref<2xindex>
      memref.store %arg5, %alloc_28[%c0] : memref<2xi1>
      memref.store %arg6, %alloc_28[%c1] : memref<2xi1>
      %intptr_32 = memref.extract_aligned_pointer_as_index %arg4 : memref<5xf32> -> index
      memref.store %intptr_32, %alloc_29[%c0] : memref<2xindex>
      %intptr_33 = memref.extract_aligned_pointer_as_index %arg3 : memref<5xf32> -> index
      memref.store %intptr_33, %alloc_29[%c1] : memref<2xindex>
      %cast_34 = memref.cast %alloc_27 : memref<2xindex> to memref<?xindex>
      %cast_35 = memref.cast %alloc_28 : memref<2xi1> to memref<?xi1>
      %cast_36 = memref.cast %alloc_29 : memref<2xindex> to memref<?xindex>
      %alloc_37 = memref.alloc() : memref<2xi1>
      %alloc_38 = memref.alloc() : memref<2xi1>
      %cast_39 = memref.cast %alloc_37 : memref<2xi1> to memref<?xi1>
      %cast_40 = memref.cast %alloc_38 : memref<2xi1> to memref<?xi1>
      func.call @dealloc_helper(%cast_34, %cast_36, %cast_35, %cast_39, %cast_40) : (memref<?xindex>, memref<?xindex>, memref<?xi1>, memref<?xi1>, memref<?xi1>) -> ()
      %7 = memref.load %alloc_37[%c0] : memref<2xi1>
      scf.if %7 {
        memref.dealloc %base_buffer_19 : memref<f32>
      }
      %8 = memref.load %alloc_37[%c1] : memref<2xi1>
      scf.if %8 {
        memref.dealloc %base_buffer_23 : memref<f32>
      }
      %9 = memref.load %alloc_38[%c0] : memref<2xi1>
      %10 = memref.load %alloc_38[%c1] : memref<2xi1>
      memref.dealloc %alloc_27 : memref<2xindex>
      memref.dealloc %alloc_29 : memref<2xindex>
      memref.dealloc %alloc_28 : memref<2xi1>
      memref.dealloc %alloc_37 : memref<2xi1>
      memref.dealloc %alloc_38 : memref<2xi1>
      scf.yield %arg4, %arg3, %9, %10 : memref<5xf32>, memref<5xf32>, i1, i1
    }
    %1 = scf.if %0#2 -> (memref<5xf32>) {
      scf.yield %0#0 : memref<5xf32>
    } else {
      %7 = bufferization.clone %0#0 : memref<5xf32> to memref<5xf32>
      scf.yield %7 : memref<5xf32>
    }
    %2 = scf.if %0#3 -> (memref<5xf32>) {
      scf.yield %0#1 : memref<5xf32>
    } else {
      %7 = bufferization.clone %0#1 : memref<5xf32> to memref<5xf32>
      scf.yield %7 : memref<5xf32>
    }
    %base_buffer, %offset, %sizes, %strides = memref.extract_strided_metadata %0#0 : memref<5xf32> -> memref<f32>, index, index, index
    %base_buffer_1, %offset_2, %sizes_3, %strides_4 = memref.extract_strided_metadata %0#1 : memref<5xf32> -> memref<f32>, index, index, index
    %alloc_5 = memref.alloc() : memref<4xindex>
    %alloc_6 = memref.alloc() : memref<4xi1>
    %alloc_7 = memref.alloc() : memref<2xindex>
    %intptr = memref.extract_aligned_pointer_as_index %alloc : memref<5xf32> -> index
    memref.store %intptr, %alloc_5[%c0] : memref<4xindex>
    %intptr_8 = memref.extract_aligned_pointer_as_index %alloc_0 : memref<5xf32> -> index
    memref.store %intptr_8, %alloc_5[%c1] : memref<4xindex>
    %intptr_9 = memref.extract_aligned_pointer_as_index %base_buffer : memref<f32> -> index
    memref.store %intptr_9, %alloc_5[%c2] : memref<4xindex>
    %intptr_10 = memref.extract_aligned_pointer_as_index %base_buffer_1 : memref<f32> -> index
    memref.store %intptr_10, %alloc_5[%c3] : memref<4xindex>
    memref.store %true, %alloc_6[%c0] : memref<4xi1>
    memref.store %true, %alloc_6[%c1] : memref<4xi1>
    memref.store %0#2, %alloc_6[%c2] : memref<4xi1>
    memref.store %0#3, %alloc_6[%c3] : memref<4xi1>
    %intptr_11 = memref.extract_aligned_pointer_as_index %1 : memref<5xf32> -> index
    memref.store %intptr_11, %alloc_7[%c0] : memref<2xindex>
    %intptr_12 = memref.extract_aligned_pointer_as_index %2 : memref<5xf32> -> index
    memref.store %intptr_12, %alloc_7[%c1] : memref<2xindex>
    %cast = memref.cast %alloc_5 : memref<4xindex> to memref<?xindex>
    %cast_13 = memref.cast %alloc_6 : memref<4xi1> to memref<?xi1>
    %cast_14 = memref.cast %alloc_7 : memref<2xindex> to memref<?xindex>
    %alloc_15 = memref.alloc() : memref<4xi1>
    %alloc_16 = memref.alloc() : memref<2xi1>
    %cast_17 = memref.cast %alloc_15 : memref<4xi1> to memref<?xi1>
    %cast_18 = memref.cast %alloc_16 : memref<2xi1> to memref<?xi1>
    call @dealloc_helper(%cast, %cast_14, %cast_13, %cast_17, %cast_18) : (memref<?xindex>, memref<?xindex>, memref<?xi1>, memref<?xi1>, memref<?xi1>) -> ()
    %3 = memref.load %alloc_15[%c0] : memref<4xi1>
    scf.if %3 {
      memref.dealloc %alloc : memref<5xf32>
    }
    %4 = memref.load %alloc_15[%c1] : memref<4xi1>
    scf.if %4 {
      memref.dealloc %alloc_0 : memref<5xf32>
    }
    %5 = memref.load %alloc_15[%c2] : memref<4xi1>
    scf.if %5 {
      memref.dealloc %base_buffer : memref<f32>
    }
    %6 = memref.load %alloc_15[%c3] : memref<4xi1>
    scf.if %6 {
      memref.dealloc %base_buffer_1 : memref<f32>
    }
    memref.dealloc %alloc_5 : memref<4xindex>
    memref.dealloc %alloc_7 : memref<2xindex>
    memref.dealloc %alloc_6 : memref<4xi1>
    memref.dealloc %alloc_15 : memref<4xi1>
    memref.dealloc %alloc_16 : memref<2xi1>
    return %1, %2 : memref<5xf32>, memref<5xf32>
  }
  func.func private @dealloc_helper(%arg0: memref<?xindex>, %arg1: memref<?xindex>, %arg2: memref<?xi1>, %arg3: memref<?xi1>, %arg4: memref<?xi1>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %true = arith.constant true
    %false = arith.constant false
    %dim = memref.dim %arg0, %c0 : memref<?xindex>
    %dim_0 = memref.dim %arg1, %c0 : memref<?xindex>
    scf.for %arg5 = %c0 to %dim_0 step %c1 {
      memref.store %false, %arg4[%arg5] : memref<?xi1>
    }
    scf.for %arg5 = %c0 to %dim step %c1 {
      %0 = memref.load %arg0[%arg5] : memref<?xindex>
      %1 = memref.load %arg2[%arg5] : memref<?xi1>
      %2 = scf.for %arg6 = %c0 to %dim_0 step %c1 iter_args(%arg7 = %true) -> (i1) {
        %5 = memref.load %arg1[%arg6] : memref<?xindex>
        %6 = arith.cmpi eq, %5, %0 : index
        scf.if %6 {
          %9 = memref.load %arg4[%arg6] : memref<?xi1>
          %10 = arith.ori %9, %1 : i1
          memref.store %10, %arg4[%arg6] : memref<?xi1>
        }
        %7 = arith.cmpi ne, %5, %0 : index
        %8 = arith.andi %arg7, %7 : i1
        scf.yield %8 : i1
      }
      %3 = scf.for %arg6 = %c0 to %arg5 step %c1 iter_args(%arg7 = %2) -> (i1) {
        %5 = memref.load %arg0[%arg6] : memref<?xindex>
        %6 = arith.cmpi ne, %5, %0 : index
        %7 = arith.andi %arg7, %6 : i1
        scf.yield %7 : i1
      }
      %4 = arith.andi %3, %1 : i1
      memref.store %4, %arg3[%arg5] : memref<?xi1>
    }
    return
  }
}

