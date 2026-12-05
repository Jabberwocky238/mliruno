"builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (index, index, index, i1, index, index) -> (memref<?xf32>, memref<?xf32>, i1, i1), sym_name = "loop_with_realloc", sym_visibility = "private"}> ({
    ^bb0(%arg11: index, %arg12: index, %arg13: index, %arg14: i1, %arg15: index, %arg16: index):
      %26 = "arith.constant"() <{value = 0 : index}> : () -> index
      %27 = "arith.constant"() <{value = false}> : () -> i1
      %28 = "arith.constant"() <{value = true}> : () -> i1
      %29 = "memref.alloc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
      %30 = "memref.alloc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
      %31:4 = "scf.for"(%arg11, %arg12, %arg13, %29, %30, %27, %27) ({
      ^bb0(%arg17: index, %arg18: memref<?xf32>, %arg19: memref<?xf32>, %arg20: i1, %arg21: i1):
        %36 = "memref.dim"(%arg18, %26) : (memref<?xf32>, index) -> index
        %37 = "arith.cmpi"(%36, %arg16) <{predicate = 6 : i64}> : (index, index) -> i1
        %38:2 = "scf.if"(%37) ({
          %52 = "memref.alloc"(%arg16) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
          %53 = "memref.subview"(%52, %36) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32, strided<[1]>>
          "memref.copy"(%arg18, %53) : (memref<?xf32>, memref<?xf32, strided<[1]>>) -> ()
          "scf.yield"(%52, %28) : (memref<?xf32>, i1) -> ()
        }, {
          %51 = "memref.reinterpret_cast"(%arg18, %arg16) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32>
          "scf.yield"(%51, %27) : (memref<?xf32>, i1) -> ()
        }) : (i1) -> (memref<?xf32>, i1)
        %39 = "memref.dim"(%arg19, %26) : (memref<?xf32>, index) -> index
        %40 = "arith.cmpi"(%39, %arg16) <{predicate = 6 : i64}> : (index, index) -> i1
        %41:2 = "scf.if"(%40) ({
          %49 = "memref.alloc"(%arg16) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
          %50 = "memref.subview"(%49, %39) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32, strided<[1]>>
          "memref.copy"(%arg19, %50) : (memref<?xf32>, memref<?xf32, strided<[1]>>) -> ()
          "scf.yield"(%49, %28) : (memref<?xf32>, i1) -> ()
        }, {
          %48 = "memref.reinterpret_cast"(%arg19, %arg16) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32>
          "scf.yield"(%48, %27) : (memref<?xf32>, i1) -> ()
        }) : (i1) -> (memref<?xf32>, i1)
        %42:4 = "memref.extract_strided_metadata"(%arg18) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %43:4 = "memref.extract_strided_metadata"(%arg19) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %44 = "bufferization.dealloc"(%42#0, %arg20, %38#0) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<f32>, i1, memref<?xf32>) -> i1
        %45 = "bufferization.dealloc"(%43#0, %arg21, %41#0) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<f32>, i1, memref<?xf32>) -> i1
        %46 = "arith.ori"(%45, %41#1) : (i1, i1) -> i1
        %47 = "arith.ori"(%44, %38#1) : (i1, i1) -> i1
        "scf.yield"(%38#0, %41#0, %47, %46) : (memref<?xf32>, memref<?xf32>, i1, i1) -> ()
      }) : (index, index, index, memref<?xf32>, memref<?xf32>, i1, i1) -> (memref<?xf32>, memref<?xf32>, i1, i1)
      %32 = "bufferization.dealloc"(%29, %28, %31#0) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<?xf32>, i1, memref<?xf32>) -> i1
      %33 = "bufferization.dealloc"(%30, %28, %31#1) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<?xf32>, i1, memref<?xf32>) -> i1
      %34 = "arith.ori"(%33, %31#3) : (i1, i1) -> i1
      %35 = "arith.ori"(%32, %31#2) : (i1, i1) -> i1
      "func.return"(%31#0, %31#1, %35, %34) : (memref<?xf32>, memref<?xf32>, i1, i1) -> ()
    }) : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (index, index, index, i1, index, index) -> (memref<?xf32>, memref<?xf32>, i1, i1), sym_name = "swapping_loop_with_realloc", sym_visibility = "private"}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1, %arg4: index, %arg5: index):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = false}> : () -> i1
      %2 = "arith.constant"() <{value = true}> : () -> i1
      %3 = "memref.alloc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
      %4 = "memref.alloc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
      %5:4 = "scf.for"(%arg0, %arg1, %arg2, %3, %4, %1, %1) ({
      ^bb0(%arg6: index, %arg7: memref<?xf32>, %arg8: memref<?xf32>, %arg9: i1, %arg10: i1):
        %9 = "memref.dim"(%arg7, %0) : (memref<?xf32>, index) -> index
        %10 = "arith.cmpi"(%9, %arg5) <{predicate = 6 : i64}> : (index, index) -> i1
        %11:2 = "scf.if"(%10) ({
          %24 = "memref.alloc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
          %25 = "memref.subview"(%24, %9) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32, strided<[1]>>
          "memref.copy"(%arg7, %25) : (memref<?xf32>, memref<?xf32, strided<[1]>>) -> ()
          "scf.yield"(%24, %2) : (memref<?xf32>, i1) -> ()
        }, {
          %23 = "memref.reinterpret_cast"(%arg7, %arg5) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32>
          "scf.yield"(%23, %1) : (memref<?xf32>, i1) -> ()
        }) : (i1) -> (memref<?xf32>, i1)
        %12 = "memref.dim"(%arg8, %0) : (memref<?xf32>, index) -> index
        %13 = "arith.cmpi"(%12, %arg5) <{predicate = 6 : i64}> : (index, index) -> i1
        %14:2 = "scf.if"(%13) ({
          %21 = "memref.alloc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
          %22 = "memref.subview"(%21, %12) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32, strided<[1]>>
          "memref.copy"(%arg8, %22) : (memref<?xf32>, memref<?xf32, strided<[1]>>) -> ()
          "scf.yield"(%21, %2) : (memref<?xf32>, i1) -> ()
        }, {
          %20 = "memref.reinterpret_cast"(%arg8, %arg5) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<?xf32>, index) -> memref<?xf32>
          "scf.yield"(%20, %1) : (memref<?xf32>, i1) -> ()
        }) : (i1) -> (memref<?xf32>, i1)
        %15:4 = "memref.extract_strided_metadata"(%arg7) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %16:4 = "memref.extract_strided_metadata"(%arg8) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %17:4 = "memref.extract_strided_metadata"(%11#0) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %18:4 = "memref.extract_strided_metadata"(%14#0) : (memref<?xf32>) -> (memref<f32>, index, index, index)
        %19:2 = "bufferization.dealloc"(%15#0, %16#0, %17#0, %18#0, %arg9, %arg10, %11#1, %14#1, %14#0, %11#0) <{operandSegmentSizes = array<i32: 4, 4, 2>}> : (memref<f32>, memref<f32>, memref<f32>, memref<f32>, i1, i1, i1, i1, memref<?xf32>, memref<?xf32>) -> (i1, i1)
        "scf.yield"(%14#0, %11#0, %19#0, %19#1) : (memref<?xf32>, memref<?xf32>, i1, i1) -> ()
      }) : (index, index, index, memref<?xf32>, memref<?xf32>, i1, i1) -> (memref<?xf32>, memref<?xf32>, i1, i1)
      %6:4 = "memref.extract_strided_metadata"(%5#0) : (memref<?xf32>) -> (memref<f32>, index, index, index)
      %7:4 = "memref.extract_strided_metadata"(%5#1) : (memref<?xf32>) -> (memref<f32>, index, index, index)
      %8:2 = "bufferization.dealloc"(%3, %4, %6#0, %7#0, %2, %2, %5#2, %5#3, %5#0, %5#1) <{operandSegmentSizes = array<i32: 4, 4, 2>}> : (memref<?xf32>, memref<?xf32>, memref<f32>, memref<f32>, i1, i1, i1, i1, memref<?xf32>, memref<?xf32>) -> (i1, i1)
      "func.return"(%5#0, %5#1, %8#0, %8#1) : (memref<?xf32>, memref<?xf32>, i1, i1) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

