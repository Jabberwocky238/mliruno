module {
}

// -----
#map = affine_map<(d0) -> (d0 * 64)>
module {
  func.func @loop_dma_dependent(%arg0: memref<512x32xvector<8xf32>>) {
    %c256 = arith.constant 256 : index
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<64x4xvector<8xf32>, 2>
    %alloc_0 = memref.alloc() : memref<64x4xvector<8xf32>, 2>
    %alloc_1 = memref.alloc() : memref<64x4xvector<8xf32>, 2>
    %alloc_2 = memref.alloc() : memref<2xi32>
    %alloc_3 = memref.alloc() : memref<2xi32>
    %alloc_4 = memref.alloc() : memref<2xi32>
    affine.for %arg1 = 0 to 8 {
      %0 = affine.apply #map(%arg1)
      affine.dma_start %arg0[%0, %c0], %alloc_1[%c0, %c0], %alloc_4[%c0], %c256 : memref<512x32xvector<8xf32>>, memref<64x4xvector<8xf32>, 2>, memref<2xi32>
      affine.dma_wait %alloc_4[%c0], %c256 : memref<2xi32>
      affine.dma_start %alloc_1[%c0, %c0], %arg0[%0, %c0], %alloc_4[%c0], %c256 : memref<64x4xvector<8xf32>, 2>, memref<512x32xvector<8xf32>>, memref<2xi32>
      affine.dma_wait %alloc_4[%c0], %c256 : memref<2xi32>
    }
    memref.dealloc %alloc_4 : memref<2xi32>
    memref.dealloc %alloc_3 : memref<2xi32>
    memref.dealloc %alloc_2 : memref<2xi32>
    memref.dealloc %alloc_1 : memref<64x4xvector<8xf32>, 2>
    memref.dealloc %alloc_0 : memref<64x4xvector<8xf32>, 2>
    memref.dealloc %alloc : memref<64x4xvector<8xf32>, 2>
    return
  }
}

// -----
module {
  func.func @live_out_use(%arg0: memref<512x32xf32>) -> f32 {
    %c32 = arith.constant 32 : index
    %c512 = arith.constant 512 : index
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<32x32xf32, 2>
    %alloc_0 = memref.alloc() : memref<1xi32>
    affine.for %arg1 = 0 to 16 {
      affine.dma_start %arg0[%c0, %c0], %alloc[%c0, %c0], %alloc_0[%c0], %c512 : memref<512x32xf32>, memref<32x32xf32, 2>, memref<1xi32>
      affine.dma_wait %alloc_0[%c0], %c512 : memref<1xi32>
    }
    %0 = affine.load %alloc[%c0, %c0] : memref<32x32xf32, 2>
    memref.dealloc %alloc_0 : memref<1xi32>
    memref.dealloc %alloc : memref<32x32xf32, 2>
    return %0 : f32
  }
}

// -----
module {
  func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<1xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    affine.for %arg2 = 0 to 1 {
      affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
      affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
    }
    return
  }
}

