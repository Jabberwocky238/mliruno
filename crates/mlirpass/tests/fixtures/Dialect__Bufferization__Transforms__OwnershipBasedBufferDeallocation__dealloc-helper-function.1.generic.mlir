"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (memref<5xf32>, memref<5xf32>), sym_name = "test"}> ({
  ^bb0(%arg11: index, %arg12: index):
    %20 = "arith.constant"() <{value = 3 : index}> : () -> index
    %21 = "arith.constant"() <{value = 2 : index}> : () -> index
    %22 = "arith.constant"() <{value = 0 : index}> : () -> index
    %23 = "arith.constant"() <{value = false}> : () -> i1
    %24 = "arith.constant"() <{value = true}> : () -> i1
    %25 = "arith.constant"() <{value = 1 : index}> : () -> index
    %26 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5xf32>
    %27 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5xf32>
    %28:4 = "scf.for"(%arg11, %arg12, %25, %26, %27, %23, %23) ({
    ^bb0(%arg13: index, %arg14: memref<5xf32>, %arg15: memref<5xf32>, %arg16: i1, %arg17: i1):
      %55:4 = "memref.extract_strided_metadata"(%arg14) : (memref<5xf32>) -> (memref<f32>, index, index, index)
      %56:4 = "memref.extract_strided_metadata"(%arg15) : (memref<5xf32>) -> (memref<f32>, index, index, index)
      %57 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xindex>
      %58 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi1>
      %59 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xindex>
      %60 = "memref.extract_aligned_pointer_as_index"(%55#0) : (memref<f32>) -> index
      "memref.store"(%60, %57, %22) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
      %61 = "memref.extract_aligned_pointer_as_index"(%56#0) : (memref<f32>) -> index
      "memref.store"(%61, %57, %25) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
      "memref.store"(%arg16, %58, %22) <{nontemporal = false}> : (i1, memref<2xi1>, index) -> ()
      "memref.store"(%arg17, %58, %25) <{nontemporal = false}> : (i1, memref<2xi1>, index) -> ()
      %62 = "memref.extract_aligned_pointer_as_index"(%arg15) : (memref<5xf32>) -> index
      "memref.store"(%62, %59, %22) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
      %63 = "memref.extract_aligned_pointer_as_index"(%arg14) : (memref<5xf32>) -> index
      "memref.store"(%63, %59, %25) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
      %64 = "memref.cast"(%57) : (memref<2xindex>) -> memref<?xindex>
      %65 = "memref.cast"(%58) : (memref<2xi1>) -> memref<?xi1>
      %66 = "memref.cast"(%59) : (memref<2xindex>) -> memref<?xindex>
      %67 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi1>
      %68 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi1>
      %69 = "memref.cast"(%67) : (memref<2xi1>) -> memref<?xi1>
      %70 = "memref.cast"(%68) : (memref<2xi1>) -> memref<?xi1>
      "func.call"(%64, %66, %65, %69, %70) <{callee = @dealloc_helper}> : (memref<?xindex>, memref<?xindex>, memref<?xi1>, memref<?xi1>, memref<?xi1>) -> ()
      %71 = "memref.load"(%67, %22) <{invariant = false, nontemporal = false}> : (memref<2xi1>, index) -> i1
      "scf.if"(%71) ({
        "memref.dealloc"(%55#0) : (memref<f32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %72 = "memref.load"(%67, %25) <{invariant = false, nontemporal = false}> : (memref<2xi1>, index) -> i1
      "scf.if"(%72) ({
        "memref.dealloc"(%56#0) : (memref<f32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %73 = "memref.load"(%68, %22) <{invariant = false, nontemporal = false}> : (memref<2xi1>, index) -> i1
      %74 = "memref.load"(%68, %25) <{invariant = false, nontemporal = false}> : (memref<2xi1>, index) -> i1
      "memref.dealloc"(%57) : (memref<2xindex>) -> ()
      "memref.dealloc"(%59) : (memref<2xindex>) -> ()
      "memref.dealloc"(%58) : (memref<2xi1>) -> ()
      "memref.dealloc"(%67) : (memref<2xi1>) -> ()
      "memref.dealloc"(%68) : (memref<2xi1>) -> ()
      "scf.yield"(%arg15, %arg14, %73, %74) : (memref<5xf32>, memref<5xf32>, i1, i1) -> ()
    }) : (index, index, index, memref<5xf32>, memref<5xf32>, i1, i1) -> (memref<5xf32>, memref<5xf32>, i1, i1)
    %29 = "scf.if"(%28#2) ({
      "scf.yield"(%28#0) : (memref<5xf32>) -> ()
    }, {
      %54 = "bufferization.clone"(%28#0) : (memref<5xf32>) -> memref<5xf32>
      "scf.yield"(%54) : (memref<5xf32>) -> ()
    }) : (i1) -> memref<5xf32>
    %30 = "scf.if"(%28#3) ({
      "scf.yield"(%28#1) : (memref<5xf32>) -> ()
    }, {
      %53 = "bufferization.clone"(%28#1) : (memref<5xf32>) -> memref<5xf32>
      "scf.yield"(%53) : (memref<5xf32>) -> ()
    }) : (i1) -> memref<5xf32>
    %31:4 = "memref.extract_strided_metadata"(%28#0) : (memref<5xf32>) -> (memref<f32>, index, index, index)
    %32:4 = "memref.extract_strided_metadata"(%28#1) : (memref<5xf32>) -> (memref<f32>, index, index, index)
    %33 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xindex>
    %34 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xi1>
    %35 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xindex>
    %36 = "memref.extract_aligned_pointer_as_index"(%26) : (memref<5xf32>) -> index
    "memref.store"(%36, %33, %22) <{nontemporal = false}> : (index, memref<4xindex>, index) -> ()
    %37 = "memref.extract_aligned_pointer_as_index"(%27) : (memref<5xf32>) -> index
    "memref.store"(%37, %33, %25) <{nontemporal = false}> : (index, memref<4xindex>, index) -> ()
    %38 = "memref.extract_aligned_pointer_as_index"(%31#0) : (memref<f32>) -> index
    "memref.store"(%38, %33, %21) <{nontemporal = false}> : (index, memref<4xindex>, index) -> ()
    %39 = "memref.extract_aligned_pointer_as_index"(%32#0) : (memref<f32>) -> index
    "memref.store"(%39, %33, %20) <{nontemporal = false}> : (index, memref<4xindex>, index) -> ()
    "memref.store"(%24, %34, %22) <{nontemporal = false}> : (i1, memref<4xi1>, index) -> ()
    "memref.store"(%24, %34, %25) <{nontemporal = false}> : (i1, memref<4xi1>, index) -> ()
    "memref.store"(%28#2, %34, %21) <{nontemporal = false}> : (i1, memref<4xi1>, index) -> ()
    "memref.store"(%28#3, %34, %20) <{nontemporal = false}> : (i1, memref<4xi1>, index) -> ()
    %40 = "memref.extract_aligned_pointer_as_index"(%29) : (memref<5xf32>) -> index
    "memref.store"(%40, %35, %22) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
    %41 = "memref.extract_aligned_pointer_as_index"(%30) : (memref<5xf32>) -> index
    "memref.store"(%41, %35, %25) <{nontemporal = false}> : (index, memref<2xindex>, index) -> ()
    %42 = "memref.cast"(%33) : (memref<4xindex>) -> memref<?xindex>
    %43 = "memref.cast"(%34) : (memref<4xi1>) -> memref<?xi1>
    %44 = "memref.cast"(%35) : (memref<2xindex>) -> memref<?xindex>
    %45 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xi1>
    %46 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi1>
    %47 = "memref.cast"(%45) : (memref<4xi1>) -> memref<?xi1>
    %48 = "memref.cast"(%46) : (memref<2xi1>) -> memref<?xi1>
    "func.call"(%42, %44, %43, %47, %48) <{callee = @dealloc_helper}> : (memref<?xindex>, memref<?xindex>, memref<?xi1>, memref<?xi1>, memref<?xi1>) -> ()
    %49 = "memref.load"(%45, %22) <{invariant = false, nontemporal = false}> : (memref<4xi1>, index) -> i1
    "scf.if"(%49) ({
      "memref.dealloc"(%26) : (memref<5xf32>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    %50 = "memref.load"(%45, %25) <{invariant = false, nontemporal = false}> : (memref<4xi1>, index) -> i1
    "scf.if"(%50) ({
      "memref.dealloc"(%27) : (memref<5xf32>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    %51 = "memref.load"(%45, %21) <{invariant = false, nontemporal = false}> : (memref<4xi1>, index) -> i1
    "scf.if"(%51) ({
      "memref.dealloc"(%31#0) : (memref<f32>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    %52 = "memref.load"(%45, %20) <{invariant = false, nontemporal = false}> : (memref<4xi1>, index) -> i1
    "scf.if"(%52) ({
      "memref.dealloc"(%32#0) : (memref<f32>) -> ()
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "memref.dealloc"(%33) : (memref<4xindex>) -> ()
    "memref.dealloc"(%35) : (memref<2xindex>) -> ()
    "memref.dealloc"(%34) : (memref<4xi1>) -> ()
    "memref.dealloc"(%45) : (memref<4xi1>) -> ()
    "memref.dealloc"(%46) : (memref<2xi1>) -> ()
    "func.return"(%29, %30) : (memref<5xf32>, memref<5xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xindex>, memref<?xindex>, memref<?xi1>, memref<?xi1>, memref<?xi1>) -> (), sym_name = "dealloc_helper", sym_visibility = "private"}> ({
  ^bb0(%arg0: memref<?xindex>, %arg1: memref<?xindex>, %arg2: memref<?xi1>, %arg3: memref<?xi1>, %arg4: memref<?xi1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = true}> : () -> i1
    %3 = "arith.constant"() <{value = false}> : () -> i1
    %4 = "memref.dim"(%arg0, %0) : (memref<?xindex>, index) -> index
    %5 = "memref.dim"(%arg1, %0) : (memref<?xindex>, index) -> index
    "scf.for"(%0, %5, %1) ({
    ^bb0(%arg10: index):
      "memref.store"(%3, %arg4, %arg10) <{nontemporal = false}> : (i1, memref<?xi1>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%0, %4, %1) ({
    ^bb0(%arg5: index):
      %6 = "memref.load"(%arg0, %arg5) <{invariant = false, nontemporal = false}> : (memref<?xindex>, index) -> index
      %7 = "memref.load"(%arg2, %arg5) <{invariant = false, nontemporal = false}> : (memref<?xi1>, index) -> i1
      %8 = "scf.for"(%0, %5, %1, %2) ({
      ^bb0(%arg8: index, %arg9: i1):
        %14 = "memref.load"(%arg1, %arg8) <{invariant = false, nontemporal = false}> : (memref<?xindex>, index) -> index
        %15 = "arith.cmpi"(%14, %6) <{predicate = 0 : i64}> : (index, index) -> i1
        "scf.if"(%15) ({
          %18 = "memref.load"(%arg4, %arg8) <{invariant = false, nontemporal = false}> : (memref<?xi1>, index) -> i1
          %19 = "arith.ori"(%18, %7) : (i1, i1) -> i1
          "memref.store"(%19, %arg4, %arg8) <{nontemporal = false}> : (i1, memref<?xi1>, index) -> ()
          "scf.yield"() : () -> ()
        }, {
        }) : (i1) -> ()
        %16 = "arith.cmpi"(%14, %6) <{predicate = 1 : i64}> : (index, index) -> i1
        %17 = "arith.andi"(%arg9, %16) : (i1, i1) -> i1
        "scf.yield"(%17) : (i1) -> ()
      }) : (index, index, index, i1) -> i1
      %9 = "scf.for"(%0, %arg5, %1, %8) ({
      ^bb0(%arg6: index, %arg7: i1):
        %11 = "memref.load"(%arg0, %arg6) <{invariant = false, nontemporal = false}> : (memref<?xindex>, index) -> index
        %12 = "arith.cmpi"(%11, %6) <{predicate = 1 : i64}> : (index, index) -> i1
        %13 = "arith.andi"(%arg7, %12) : (i1, i1) -> i1
        "scf.yield"(%13) : (i1) -> ()
      }) : (index, index, index, i1) -> i1
      %10 = "arith.andi"(%9, %7) : (i1, i1) -> i1
      "memref.store"(%10, %arg3, %arg5) <{nontemporal = false}> : (i1, memref<?xi1>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

