"builtin.module"() ({
^bb0:
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0 * 64)>
#map1 = affine_map<(d0) -> (d0, d0)>
#map2 = affine_map<(d0, d1) -> (d0, d1)>
#map3 = affine_map<(d0) -> (d0)>
#map4 = affine_map<() -> (0)>
#map5 = affine_map<() -> (8)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<512x32xvector<8xf32>>) -> (), sym_name = "loop_dma_dependent"}> ({
  ^bb0(%arg0: memref<512x32xvector<8xf32>>):
    %0 = "arith.constant"() <{value = 256 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x4xvector<8xf32>, 2>
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x4xvector<8xf32>, 2>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x4xvector<8xf32>, 2>
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %6 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %7 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    "affine.for"() <{lowerBoundMap = #map4, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map5}> ({
    ^bb0(%arg1: index):
      %8 = "affine.apply"(%arg1) <{map = #map}> : (index) -> index
      "affine.dma_start"(%arg0, %8, %1, %4, %1, %7, %1, %0) <{dst_map = #map1, src_map = #map2, tag_map = #map3}> : (memref<512x32xvector<8xf32>>, index, index, memref<64x4xvector<8xf32>, 2>, index, memref<2xi32>, index, index) -> ()
      "affine.dma_wait"(%7, %1, %0) <{tag_map = #map3}> : (memref<2xi32>, index, index) -> ()
      "affine.dma_start"(%4, %1, %arg0, %8, %1, %7, %1, %0) <{dst_map = #map2, src_map = #map1, tag_map = #map3}> : (memref<64x4xvector<8xf32>, 2>, index, memref<512x32xvector<8xf32>>, index, index, memref<2xi32>, index, index) -> ()
      "affine.dma_wait"(%7, %1, %0) <{tag_map = #map3}> : (memref<2xi32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "memref.dealloc"(%7) : (memref<2xi32>) -> ()
    "memref.dealloc"(%6) : (memref<2xi32>) -> ()
    "memref.dealloc"(%5) : (memref<2xi32>) -> ()
    "memref.dealloc"(%4) : (memref<64x4xvector<8xf32>, 2>) -> ()
    "memref.dealloc"(%3) : (memref<64x4xvector<8xf32>, 2>) -> ()
    "memref.dealloc"(%2) : (memref<64x4xvector<8xf32>, 2>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (16)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<512x32xf32>) -> f32, sym_name = "live_out_use"}> ({
  ^bb0(%arg0: memref<512x32xf32>):
    %0 = "arith.constant"() <{value = 32 : index}> : () -> index
    %1 = "arith.constant"() <{value = 512 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x32xf32, 2>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg1: index):
      "affine.dma_start"(%arg0, %2, %3, %2, %4, %2, %1) <{dst_map = #map, src_map = #map, tag_map = #map1}> : (memref<512x32xf32>, index, memref<32x32xf32, 2>, index, memref<1xi32>, index, index) -> ()
      "affine.dma_wait"(%4, %2, %1) <{tag_map = #map1}> : (memref<1xi32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    %5 = "affine.load"(%3, %2) <{map = #map}> : (memref<32x32xf32, 2>, index) -> f32
    "memref.dealloc"(%4) : (memref<1xi32>) -> ()
    "memref.dealloc"(%3) : (memref<32x32xf32, 2>) -> ()
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"(%1, %arg0, %2, %arg0, %1, %0, %0) <{dst_map = #map, src_map = #map1, tag_map = #map1}> : (memref<1xf32>, index, memref<100x100xf32, 2>, index, memref<1xf32>, index, index) -> ()
      "affine.dma_wait"(%1, %0, %0) <{tag_map = #map1}> : (memref<1xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
