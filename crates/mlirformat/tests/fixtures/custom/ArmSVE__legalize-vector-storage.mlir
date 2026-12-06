module {
}

// -----
module {
  func.func @store_and_reload_sve_predicate_nxv1i1(%arg0: vector<[1]xi1>) -> vector<[1]xi1> {
    %alloca = memref.alloca() : memref<vector<[1]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[1]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[1]xi1>>
    return %0 : vector<[1]xi1>
  }
}

// -----
module {
  func.func @store_and_reload_sve_predicate_nxv2i1(%arg0: vector<[2]xi1>) -> vector<[2]xi1> {
    %alloca = memref.alloca() : memref<vector<[2]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[2]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[2]xi1>>
    return %0 : vector<[2]xi1>
  }
}

// -----
module {
  func.func @store_and_reload_sve_predicate_nxv4i1(%arg0: vector<[4]xi1>) -> vector<[4]xi1> {
    %alloca = memref.alloca() : memref<vector<[4]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[4]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[4]xi1>>
    return %0 : vector<[4]xi1>
  }
}

// -----
module {
  func.func @store_and_reload_sve_predicate_nxv8i1(%arg0: vector<[8]xi1>) -> vector<[8]xi1> {
    %alloca = memref.alloca() : memref<vector<[8]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[8]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[8]xi1>>
    return %0 : vector<[8]xi1>
  }
}

// -----
module {
  func.func @store_and_reload_sve_predicate_nxv16i1(%arg0: vector<[16]xi1>) -> vector<[16]xi1> {
    %alloca = memref.alloca() : memref<vector<[16]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[16]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[16]xi1>>
    return %0 : vector<[16]xi1>
  }
}

// -----
module {
  func.func @store_and_reload_unsupported_type(%arg0: vector<[7]xi1>) -> vector<[7]xi1> {
    %alloca = memref.alloca() : memref<vector<[7]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<[7]xi1>>
    %0 = memref.load %alloca[] : memref<vector<[7]xi1>>
    return %0 : vector<[7]xi1>
  }
}

// -----
module {
  func.func @store_2d_mask_and_reload_slice(%arg0: vector<3x[8]xi1>) -> vector<[8]xi1> {
    %c0 = arith.constant 0 : index
    %alloca = memref.alloca() : memref<vector<3x[8]xi1>>
    memref.store %arg0, %alloca[] : memref<vector<3x[8]xi1>>
    %0 = vector.type_cast %alloca : memref<vector<3x[8]xi1>> to memref<3xvector<[8]xi1>>
    %1 = memref.load %0[%c0] : memref<3xvector<[8]xi1>>
    return %1 : vector<[8]xi1>
  }
}

