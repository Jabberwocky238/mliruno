module {
  func.func @arm_sme_tile_store_hor(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
    return
  }
}

// -----
module {
  func.func @arm_sme_tile_store_ver(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] layout<vertical> : memref<?x?xi32>, vector<[4]x[4]xi32>
    return
  }
}

// -----
module {
  func.func @arm_sme_tile_store_hor_with_mask(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %c3 = arith.constant 3 : index
    %0 = vector.create_mask %c3, %c2 : vector<[4]x[4]xi1>
    arm_sme.tile_store %arg0, %arg1[%c0, %c0], %0 : memref<?x?xi32>, vector<[4]x[4]xi32>
    return
  }
}

