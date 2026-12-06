module {
  func.func @cmpi_const_right(%arg0: i64) -> (i1, i1, i1, i1, i1, i1, i1, i1, i1, i1) {
    %c1_i64 = arith.constant 1 : i64
    %0 = arith.cmpi eq, %c1_i64, %arg0 : i64
    %1 = arith.cmpi sle, %c1_i64, %arg0 : i64
    %2 = arith.cmpi sge, %c1_i64, %arg0 : i64
    %3 = arith.cmpi ule, %c1_i64, %arg0 : i64
    %4 = arith.cmpi uge, %c1_i64, %arg0 : i64
    %5 = arith.cmpi ne, %c1_i64, %arg0 : i64
    %6 = arith.cmpi slt, %c1_i64, %arg0 : i64
    %7 = arith.cmpi sgt, %c1_i64, %arg0 : i64
    %8 = arith.cmpi ult, %c1_i64, %arg0 : i64
    %9 = arith.cmpi ugt, %c1_i64, %arg0 : i64
    return %0, %1, %2, %3, %4, %5, %6, %7, %8, %9 : i1, i1, i1, i1, i1, i1, i1, i1, i1, i1
  }
}

// -----
module {
  func.func @cmpOfExtSI(%arg0: i1) -> i1 {
    %0 = arith.extsi %arg0 : i1 to i64
    %c0_i64 = arith.constant 0 : i64
    %1 = arith.cmpi ne, %0, %c0_i64 : i64
    return %1 : i1
  }
  func.func @cmpOfExtUI(%arg0: i1) -> i1 {
    %0 = arith.extui %arg0 : i1 to i64
    %c0_i64 = arith.constant 0 : i64
    %1 = arith.cmpi ne, %0, %c0_i64 : i64
    return %1 : i1
  }
}

// -----
module {
  func.func @cmpOfExtSIVector(%arg0: vector<4xi1>) -> vector<4xi1> {
    %0 = arith.extsi %arg0 : vector<4xi1> to vector<4xi64>
    %cst = arith.constant dense<0> : vector<4xi64>
    %1 = arith.cmpi ne, %0, %cst : vector<4xi64>
    return %1 : vector<4xi1>
  }
  func.func @cmpOfExtUIVector(%arg0: vector<4xi1>) -> vector<4xi1> {
    %0 = arith.extui %arg0 : vector<4xi1> to vector<4xi64>
    %cst = arith.constant dense<0> : vector<4xi64>
    %1 = arith.cmpi ne, %0, %cst : vector<4xi64>
    return %1 : vector<4xi1>
  }
}

// -----
module {
  func.func @extSIOfExtUI(%arg0: i1) -> i64 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.extsi %0 : i8 to i64
    return %1 : i64
  }
  func.func @extSIOfExtUI_nneg(%arg0: i1) -> i64 {
    %0 = arith.extui %arg0 nneg : i1 to i8
    %1 = arith.extsi %0 : i8 to i64
    return %1 : i64
  }
  func.func @extUIOfExtUI(%arg0: i1) -> i64 {
    %0 = arith.extui %arg0 : i1 to i8
    %1 = arith.extui %0 : i8 to i64
    return %1 : i64
  }
  func.func @extSIOfExtSI(%arg0: i1) -> i64 {
    %0 = arith.extsi %arg0 : i1 to i8
    %1 = arith.extsi %0 : i8 to i64
    return %1 : i64
  }
}

// -----
module {
  func.func @cmpIExtSINE(%arg0: i8, %arg1: i8) -> i1 {
    %0 = arith.extsi %arg0 : i8 to i64
    %1 = arith.extsi %arg1 : i8 to i64
    %2 = arith.cmpi ne, %0, %1 : i64
    return %2 : i1
  }
  func.func @cmpIExtSIEQ(%arg0: i8, %arg1: i8) -> i1 {
    %0 = arith.extsi %arg0 : i8 to i64
    %1 = arith.extsi %arg1 : i8 to i64
    %2 = arith.cmpi eq, %0, %1 : i64
    return %2 : i1
  }
  func.func @cmpIExtUINE(%arg0: i8, %arg1: i8) -> i1 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.cmpi ne, %0, %1 : i64
    return %2 : i1
  }
  func.func @cmpIExtUIEQ(%arg0: i8, %arg1: i8) -> i1 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.cmpi eq, %0, %1 : i64
    return %2 : i1
  }
  func.func @cmpIFoldEQ() -> vector<3xi1> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xi32>
    %cst_0 = arith.constant dense<[1, 2, 4]> : vector<3xi32>
    %0 = arith.cmpi eq, %cst, %cst_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
  func.func @cmpIFoldNE() -> vector<3xi1> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xi32>
    %cst_0 = arith.constant dense<[1, 2, 4]> : vector<3xi32>
    %0 = arith.cmpi ne, %cst, %cst_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
  func.func @cmpIFoldSGE() -> vector<3xi1> {
    %cst = arith.constant dense<2> : vector<3xi32>
    %cst_0 = arith.constant dense<[1, 2, 4]> : vector<3xi32>
    %0 = arith.cmpi sge, %cst, %cst_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
  func.func @cmpIFoldULT() -> vector<3xi1> {
    %cst = arith.constant dense<2> : vector<3xi32>
    %cst_0 = arith.constant dense<1> : vector<3xi32>
    %0 = arith.cmpi ult, %cst, %cst_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
}

// -----
module {
  func.func @andOfExtSI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extsi %arg0 : i8 to i64
    %1 = arith.extsi %arg1 : i8 to i64
    %2 = arith.andi %0, %1 : i64
    return %2 : i64
  }
  func.func @andOfExtUI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.andi %0, %1 : i64
    return %2 : i64
  }
  func.func @andOfExtUI_nneg_lhs(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.andi %0, %1 : i64
    return %2 : i64
  }
  func.func @andOfExtUI_nneg_rhs(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 nneg : i8 to i64
    %2 = arith.andi %0, %1 : i64
    return %2 : i64
  }
  func.func @andOfExtUI_nneg_both(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 nneg : i8 to i64
    %2 = arith.andi %0, %1 : i64
    return %2 : i64
  }
  func.func @orOfExtSI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extsi %arg0 : i8 to i64
    %1 = arith.extsi %arg1 : i8 to i64
    %2 = arith.ori %0, %1 : i64
    return %2 : i64
  }
  func.func @orOfExtUI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.ori %0, %1 : i64
    return %2 : i64
  }
  func.func @orOfExtUI_nneg_both(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 nneg : i8 to i64
    %2 = arith.ori %0, %1 : i64
    return %2 : i64
  }
  func.func @orOfExtUI_nneg_mixed(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.ori %0, %1 : i64
    return %2 : i64
  }
}

// -----
module {
  func.func @andOfAndConstant(%arg0: i32) -> i32 {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.andi %arg0, %c12_i32 : i32
    %1 = arith.andi %0, %c10_i32 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @andOfAndConstantIndex(%arg0: index) -> index {
    %c12 = arith.constant 12 : index
    %c10 = arith.constant 10 : index
    %0 = arith.andi %arg0, %c12 : index
    %1 = arith.andi %0, %c10 : index
    return %1 : index
  }
}

// -----
module {
  func.func @andOfAndConstantMultiUse(%arg0: i32) -> (i32, i32) {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.andi %arg0, %c12_i32 : i32
    %1 = arith.andi %0, %c10_i32 : i32
    return %0, %1 : i32, i32
  }
}

// -----
module {
  func.func @andOfAndConstantChain(%arg0: i32) -> (i32, i32, i32) {
    %c14_i32 = arith.constant 14 : i32
    %c13_i32 = arith.constant 13 : i32
    %c11_i32 = arith.constant 11 : i32
    %0 = arith.andi %arg0, %c14_i32 : i32
    %1 = arith.andi %0, %c13_i32 : i32
    %2 = arith.andi %1, %c11_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
}

// -----
module {
  func.func @orOfOrConstant(%arg0: i32) -> i32 {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.ori %arg0, %c12_i32 : i32
    %1 = arith.ori %0, %c10_i32 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @orOfOrConstantIndex(%arg0: index) -> index {
    %c12 = arith.constant 12 : index
    %c10 = arith.constant 10 : index
    %0 = arith.ori %arg0, %c12 : index
    %1 = arith.ori %0, %c10 : index
    return %1 : index
  }
}

// -----
module {
  func.func @orOfOrConstantMultiUse(%arg0: i32) -> (i32, i32) {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.ori %arg0, %c12_i32 : i32
    %1 = arith.ori %0, %c10_i32 : i32
    return %0, %1 : i32, i32
  }
}

// -----
module {
  func.func @indexCastOfSignExtend(%arg0: i8) -> index {
    %0 = arith.extsi %arg0 : i8 to i16
    %1 = arith.index_cast %0 : i16 to index
    return %1 : index
  }
  func.func @indexCastUIOfUnsignedExtend(%arg0: i8) -> index {
    %0 = arith.extui %arg0 : i8 to i16
    %1 = arith.index_castui %0 : i16 to index
    return %1 : index
  }
  func.func @indexCastUIOfUnsignedExtend_nneg_on_extui(%arg0: i8) -> index {
    %0 = arith.extui %arg0 nneg : i8 to i16
    %1 = arith.index_castui %0 : i16 to index
    return %1 : index
  }
  func.func @indexCastUIOfUnsignedExtend_nneg_on_castui(%arg0: i8) -> index {
    %0 = arith.extui %arg0 : i8 to i16
    %1 = arith.index_castui %0 nneg : i16 to index
    return %1 : index
  }
  func.func @indexCastFold() -> index {
    %c-2_i8 = arith.constant -2 : i8
    %0 = arith.index_cast %c-2_i8 : i8 to index
    return %0 : index
  }
  func.func @indexCastFoldIndexToInt() -> i32 {
    %c1 = arith.constant 1 : index
    %0 = arith.index_cast %c1 : index to i32
    return %0 : i32
  }
  func.func @indexCastFoldSplatVector() -> vector<3xindex> {
    %cst = arith.constant dense<42> : vector<3xi32>
    %0 = arith.index_cast %cst : vector<3xi32> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @indexCastFoldVector() -> vector<3xindex> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xi32>
    %0 = arith.index_cast %cst : vector<3xi32> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @indexCastFoldSplatVectorIndexToInt() -> vector<3xi32> {
    %cst = arith.constant dense<42> : vector<3xindex>
    %0 = arith.index_cast %cst : vector<3xindex> to vector<3xi32>
    return %0 : vector<3xi32>
  }
  func.func @indexCastFoldVectorIndexToInt() -> vector<3xi32> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xindex>
    %0 = arith.index_cast %cst : vector<3xindex> to vector<3xi32>
    return %0 : vector<3xi32>
  }
  func.func @indexCastUIFold() -> index {
    %c-2_i8 = arith.constant -2 : i8
    %0 = arith.index_castui %c-2_i8 : i8 to index
    return %0 : index
  }
  func.func @indexCastUIFoldSplatVector() -> vector<3xindex> {
    %cst = arith.constant dense<42> : vector<3xi32>
    %0 = arith.index_castui %cst : vector<3xi32> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @indexCastUIFoldVector() -> vector<3xindex> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xi32>
    %0 = arith.index_castui %cst : vector<3xi32> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @indexCastUIFoldIndexToInt() -> i32 {
    %c1 = arith.constant 1 : index
    %0 = arith.index_castui %c1 : index to i32
    return %0 : i32
  }
  func.func @indexCastUIFoldSplatVectorIndexToInt() -> vector<3xi32> {
    %cst = arith.constant dense<42> : vector<3xindex>
    %0 = arith.index_castui %cst : vector<3xindex> to vector<3xi32>
    return %0 : vector<3xi32>
  }
  func.func @indexCastUIFoldVectorIndexToInt() -> vector<3xi32> {
    %cst = arith.constant dense<[1, 2, 3]> : vector<3xindex>
    %0 = arith.index_castui %cst : vector<3xindex> to vector<3xi32>
    return %0 : vector<3xi32>
  }
  func.func @indexCastOfIndexCast_lossless(%arg0: i64) -> i64 {
    %0 = arith.index_cast %arg0 : i64 to index
    %1 = arith.index_cast %0 : index to i64
    return %1 : i64
  }
}

// -----
module {
  func.func @indexCastOfIndexCast_lossy(%arg0: index) -> index {
    %0 = arith.index_cast %arg0 : index to i8
    %1 = arith.index_cast %0 : i8 to index
    return %1 : index
  }
}

// -----
module {
  func.func @indexCastUIOfIndexCastUI_lossless(%arg0: i64) -> i64 {
    %0 = arith.index_castui %arg0 : i64 to index
    %1 = arith.index_castui %0 : index to i64
    return %1 : i64
  }
}

// -----
module {
  func.func @indexCastUIOfIndexCastUI_lossy(%arg0: index) -> index {
    %0 = arith.index_castui %arg0 : index to i8
    %1 = arith.index_castui %0 : i8 to index
    return %1 : index
  }
}

// -----
module {
  func.func @indexCastUIOfIndexCastUI_3way_lossy(%arg0: i64) -> index {
    %0 = arith.index_castui %arg0 : i64 to index
    %1 = arith.index_castui %0 : index to i8
    %2 = arith.index_castui %1 : i8 to index
    return %2 : index
  }
}

// -----
module {
  func.func @indexCastOfIndexCast_3way_lossy(%arg0: i8) -> index {
    %0 = arith.index_cast %arg0 : i8 to index
    %1 = arith.index_cast %0 : index to i64
    %2 = arith.index_cast %1 : i64 to index
    return %2 : index
  }
}

// -----
module {
  func.func @indexCastOfIndexCast_i8_roundtrip(%arg0: i8) -> i8 {
    %0 = arith.index_cast %arg0 : i8 to index
    %1 = arith.index_cast %0 : index to i8
    return %1 : i8
  }
}

// -----
module {
  func.func @indexCastOfIndexCast_vector_lossy(%arg0: vector<3xi128>) -> vector<3xi128> {
    %0 = arith.index_cast %arg0 : vector<3xi128> to vector<3xindex>
    %1 = arith.index_cast %0 : vector<3xindex> to vector<3xi128>
    return %1 : vector<3xi128>
  }
}

// -----
module {
  func.func @xorxor(%arg0: i1) -> i1 {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    %1 = arith.xori %0, %true : i1
    return %1 : i1
  }
  func.func @xorOfExtSI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extsi %arg0 : i8 to i64
    %1 = arith.extsi %arg1 : i8 to i64
    %2 = arith.xori %0, %1 : i64
    return %2 : i64
  }
  func.func @xorOfExtUI(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.xori %0, %1 : i64
    return %2 : i64
  }
  func.func @xorOfExtUI_nneg_both(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 nneg : i8 to i64
    %2 = arith.xori %0, %1 : i64
    return %2 : i64
  }
  func.func @xorOfExtUI_nneg_mixed(%arg0: i8, %arg1: i8) -> i64 {
    %0 = arith.extui %arg0 nneg : i8 to i64
    %1 = arith.extui %arg1 : i8 to i64
    %2 = arith.xori %0, %1 : i64
    return %2 : i64
  }
}

// -----
module {
  func.func @xorOfXorConstant(%arg0: i32) -> i32 {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.xori %arg0, %c12_i32 : i32
    %1 = arith.xori %0, %c10_i32 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @xorOfXorConstantIndex(%arg0: index) -> index {
    %c12 = arith.constant 12 : index
    %c10 = arith.constant 10 : index
    %0 = arith.xori %arg0, %c12 : index
    %1 = arith.xori %0, %c10 : index
    return %1 : index
  }
}

// -----
module {
  func.func @xorOfXorConstantMultiUse(%arg0: i32) -> (i32, i32) {
    %c12_i32 = arith.constant 12 : i32
    %c10_i32 = arith.constant 10 : i32
    %0 = arith.xori %arg0, %c12_i32 : i32
    %1 = arith.xori %0, %c10_i32 : i32
    return %0, %1 : i32, i32
  }
}

// -----
module {
  func.func @bitcastSameType(%arg0: f32) -> f32 {
    %0 = arith.bitcast %arg0 : f32 to f32
    return %0 : f32
  }
}

// -----
module {
  func.func @bitcastConstantFPtoI() -> i32 {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = arith.bitcast %cst : f32 to i32
    return %0 : i32
  }
}

// -----
module {
  func.func @bitcastConstantItoFP() -> f32 {
    %c0_i32 = arith.constant 0 : i32
    %0 = arith.bitcast %c0_i32 : i32 to f32
    return %0 : f32
  }
}

// -----
module {
  func.func @bitcastConstantFPtoFP() -> f16 {
    %cst = arith.constant 0.000000e+00 : bf16
    %0 = arith.bitcast %cst : bf16 to f16
    return %0 : f16
  }
}

// -----
module {
  func.func @bitcastConstantVecFPtoI() -> vector<3xf32> {
    %cst = arith.constant dense<0> : vector<3xi32>
    %0 = arith.bitcast %cst : vector<3xi32> to vector<3xf32>
    return %0 : vector<3xf32>
  }
}

// -----
module {
  func.func @bitcastConstantVecItoFP() -> vector<3xi32> {
    %cst = arith.constant dense<0.000000e+00> : vector<3xf32>
    %0 = arith.bitcast %cst : vector<3xf32> to vector<3xi32>
    return %0 : vector<3xi32>
  }
}

// -----
module {
  func.func @bitcastConstantVecFPtoFP() -> vector<3xbf16> {
    %cst = arith.constant dense<0.000000e+00> : vector<3xf16>
    %0 = arith.bitcast %cst : vector<3xf16> to vector<3xbf16>
    return %0 : vector<3xbf16>
  }
}

// -----
module {
  func.func @bitcastBackAndForth(%arg0: i32) -> i32 {
    %0 = arith.bitcast %arg0 : i32 to f32
    %1 = arith.bitcast %0 : f32 to i32
    return %1 : i32
  }
}

// -----
module {
  func.func @bitcastOfBitcast(%arg0: i16) -> i16 {
    %0 = arith.bitcast %arg0 : i16 to f16
    %1 = arith.bitcast %0 : f16 to bf16
    %2 = arith.bitcast %1 : bf16 to i16
    return %2 : i16
  }
}

// -----
module {
  func.func @bitcastPoisonItoFP() -> f32 {
    %0 = ub.poison : i32
    %1 = arith.bitcast %0 : i32 to f32
    return %1 : f32
  }
}

// -----
module {
  func.func @bitcastPoisonFPtoI() -> i32 {
    %0 = ub.poison : f32
    %1 = arith.bitcast %0 : f32 to i32
    return %1 : i32
  }
}

// -----
module {
  func.func @bitcastChain(%arg0: i16) -> f16 {
    %0 = arith.bitcast %arg0 : i16 to bf16
    %1 = arith.bitcast %0 : bf16 to f16
    return %1 : f16
  }
}

// -----
module {
  func.func @test_maxsi(%arg0: i8) -> (i8, i8, i8, i8) {
    %c127_i8 = arith.constant 127 : i8
    %c-128_i8 = arith.constant -128 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.maxsi %arg0, %arg0 : i8
    %1 = arith.maxsi %arg0, %c127_i8 : i8
    %2 = arith.maxsi %arg0, %c-128_i8 : i8
    %3 = arith.maxsi %arg0, %c42_i8 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
  func.func @test_maxsi2(%arg0: i8) -> (i8, i8, i8, i8) {
    %c127_i8 = arith.constant 127 : i8
    %c-128_i8 = arith.constant -128 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.maxsi %arg0, %arg0 : i8
    %1 = arith.maxsi %c127_i8, %arg0 : i8
    %2 = arith.maxsi %c-128_i8, %arg0 : i8
    %3 = arith.maxsi %c42_i8, %arg0 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
}

// -----
module {
  func.func @test_maxui(%arg0: i8) -> (i8, i8, i8, i8) {
    %c-1_i8 = arith.constant -1 : i8
    %c0_i8 = arith.constant 0 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.maxui %arg0, %arg0 : i8
    %1 = arith.maxui %arg0, %c-1_i8 : i8
    %2 = arith.maxui %arg0, %c0_i8 : i8
    %3 = arith.maxui %arg0, %c42_i8 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
  func.func @test_maxui2(%arg0: i8) -> (i8, i8, i8, i8) {
    %c-1_i8 = arith.constant -1 : i8
    %c0_i8 = arith.constant 0 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.maxui %arg0, %arg0 : i8
    %1 = arith.maxui %c-1_i8, %arg0 : i8
    %2 = arith.maxui %c0_i8, %arg0 : i8
    %3 = arith.maxui %c42_i8, %arg0 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
}

// -----
module {
  func.func @test_minsi(%arg0: i8) -> (i8, i8, i8, i8) {
    %c127_i8 = arith.constant 127 : i8
    %c-128_i8 = arith.constant -128 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.minsi %arg0, %arg0 : i8
    %1 = arith.minsi %arg0, %c127_i8 : i8
    %2 = arith.minsi %arg0, %c-128_i8 : i8
    %3 = arith.minsi %arg0, %c42_i8 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
  func.func @test_minsi2(%arg0: i8) -> (i8, i8, i8, i8) {
    %c127_i8 = arith.constant 127 : i8
    %c-128_i8 = arith.constant -128 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.minsi %arg0, %arg0 : i8
    %1 = arith.minsi %c127_i8, %arg0 : i8
    %2 = arith.minsi %c-128_i8, %arg0 : i8
    %3 = arith.minsi %c42_i8, %arg0 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
}

// -----
module {
  func.func @test_minui(%arg0: i8) -> (i8, i8, i8, i8) {
    %c-1_i8 = arith.constant -1 : i8
    %c0_i8 = arith.constant 0 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.minui %arg0, %arg0 : i8
    %1 = arith.minui %arg0, %c-1_i8 : i8
    %2 = arith.minui %arg0, %c0_i8 : i8
    %3 = arith.minui %arg0, %c42_i8 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
  func.func @test_minui2(%arg0: i8) -> (i8, i8, i8, i8) {
    %c-1_i8 = arith.constant -1 : i8
    %c0_i8 = arith.constant 0 : i8
    %c42_i8 = arith.constant 42 : i8
    %0 = arith.minui %arg0, %arg0 : i8
    %1 = arith.minui %c-1_i8, %arg0 : i8
    %2 = arith.minui %c0_i8, %arg0 : i8
    %3 = arith.minui %c42_i8, %arg0 : i8
    return %0, %1, %2, %3 : i8, i8, i8, i8
  }
}

// -----
module {
  func.func @test_minimumf(%arg0: f32) -> (f32, f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 0x7F800000 : f32
    %0 = arith.minimumf %cst, %arg0 : f32
    %1 = arith.minimumf %arg0, %arg0 : f32
    %2 = arith.minimumf %cst_0, %arg0 : f32
    return %0, %1, %2 : f32, f32, f32
  }
}

// -----
module {
  func.func @test_maximumf(%arg0: f32) -> (f32, f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 0xFF800000 : f32
    %0 = arith.maximumf %cst, %arg0 : f32
    %1 = arith.maximumf %arg0, %arg0 : f32
    %2 = arith.maximumf %cst_0, %arg0 : f32
    return %0, %1, %2 : f32, f32, f32
  }
}

// -----
module {
  func.func @test_minnumf(%arg0: f32) -> (f32, f32, f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 0x7F800000 : f32
    %cst_1 = arith.constant 0x7FC00000 : f32
    %0 = arith.minnumf %cst, %arg0 : f32
    %1 = arith.minnumf %arg0, %arg0 : f32
    %2 = arith.minnumf %cst_0, %arg0 : f32
    %3 = arith.minnumf %cst_1, %arg0 : f32
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
}

// -----
module {
  func.func @test_maxnumf(%arg0: f32) -> (f32, f32, f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 0xFF800000 : f32
    %cst_1 = arith.constant 0x7FC00000 : f32
    %0 = arith.maxnumf %cst, %arg0 : f32
    %1 = arith.maxnumf %arg0, %arg0 : f32
    %2 = arith.maxnumf %cst_0, %arg0 : f32
    %3 = arith.maxnumf %cst_1, %arg0 : f32
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
}

// -----
module {
  func.func @test_addf(%arg0: f32) -> (f32, f32, f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant -0.000000e+00 : f32
    %cst_1 = arith.constant 1.000000e+00 : f32
    %0 = arith.addf %cst, %arg0 : f32
    %1 = arith.addf %arg0, %cst_0 : f32
    %2 = arith.addf %cst_0, %arg0 : f32
    %3 = arith.addf %cst_1, %cst_1 : f32
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
}

// -----
module {
  func.func @test_subf(%arg0: f16) -> (f16, f16, f16) {
    %cst = arith.constant 0.000000e+00 : f16
    %cst_0 = arith.constant -0.000000e+00 : f16
    %cst_1 = arith.constant 1.000000e+00 : f16
    %0 = arith.subf %arg0, %cst : f16
    %1 = arith.subf %arg0, %cst_0 : f16
    %2 = arith.subf %cst, %cst_1 : f16
    return %0, %1, %2 : f16, f16, f16
  }
  func.func @test_subf_negzero(%arg0: f16) -> f16 {
    %cst = arith.constant -0.000000e+00 : f16
    %0 = arith.subf %cst, %arg0 : f16
    return %0 : f16
  }
  func.func @test_subf_poszero_no_negf(%arg0: f16) -> f16 {
    %cst = arith.constant 0.000000e+00 : f16
    %0 = arith.subf %cst, %arg0 : f16
    return %0 : f16
  }
  func.func @test_subf_negzero_splat(%arg0: vector<4xf32>) -> vector<4xf32> {
    %cst = arith.constant dense<-0.000000e+00> : vector<4xf32>
    %0 = arith.subf %cst, %arg0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @test_mulf(%arg0: f32) -> (f32, f32, f32, f32) {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 2.000000e+00 : f32
    %0 = arith.mulf %cst_0, %arg0 : f32
    %1 = arith.mulf %arg0, %cst : f32
    %2 = arith.mulf %cst, %arg0 : f32
    %3 = arith.mulf %cst_0, %cst_0 : f32
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
  func.func @test_mulf1(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    %1 = arith.negf %arg1 : f32
    %2 = arith.mulf %0, %1 : f32
    return %2 : f32
  }
  func.func @test_mulf2(%arg0: f32) -> (f32, f32) {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant -0.000000e+00 : f32
    %0 = arith.mulf %cst, %arg0 fastmath<nnan,nsz> : f32
    %1 = arith.mulf %cst_0, %arg0 fastmath<nnan,nsz> : f32
    return %0, %1 : f32, f32
  }
}

// -----
module {
  func.func @test_divf(%arg0: f64) -> (f64, f64) {
    %cst = arith.constant 1.000000e+00 : f64
    %cst_0 = arith.constant 2.000000e+00 : f64
    %0 = arith.divf %arg0, %cst : f64
    %1 = arith.divf %cst, %cst_0 : f64
    return %0, %1 : f64, f64
  }
  func.func @test_divf1(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    %1 = arith.negf %arg1 : f32
    %2 = arith.divf %0, %1 : f32
    return %2 : f32
  }
}

// -----
module {
  func.func @test_addf_rounding_mode(%arg0: f32) -> (f32, f32, f32) {
    %cst = arith.constant 1.00000012 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %cst_1 = arith.constant -0.000000e+00 : f32
    %0 = arith.addf %arg0, %cst_1 to_nearest_even : f32
    %1 = arith.addf %cst, %cst_0 upward : f32
    %2 = arith.addf %cst, %cst_0 downward : f32
    return %0, %1, %2 : f32, f32, f32
  }
}

// -----
module {
  func.func @test_subf_rounding_mode(%arg0: f32) -> (f32, f32, f32, f32) {
    %cst = arith.constant 1.00000012 : f32
    %cst_0 = arith.constant -1.000000e+00 : f32
    %cst_1 = arith.constant 0.000000e+00 : f32
    %0 = arith.subf %arg0, %cst_1 downward : f32
    %1 = arith.subf %cst, %cst_0 upward : f32
    %2 = arith.subf %cst, %cst_0 downward : f32
    %cst_2 = arith.constant -0.000000e+00 : f32
    %3 = arith.subf %cst_2, %arg0 downward : f32
    return %0, %1, %2, %3 : f32, f32, f32, f32
  }
}

// -----
module {
  func.func @test_mulf_rounding_mode(%arg0: f32) -> (f32, f32, f32) {
    %cst = arith.constant 1.00000012 : f32
    %cst_0 = arith.constant 3.000000e+00 : f32
    %cst_1 = arith.constant 1.000000e+00 : f32
    %0 = arith.mulf %arg0, %cst_1 upward : f32
    %1 = arith.mulf %cst, %cst_0 upward : f32
    %2 = arith.mulf %cst, %cst_0 downward : f32
    return %0, %1, %2 : f32, f32, f32
  }
}

// -----
module {
  func.func @test_divf_rounding_mode(%arg0: f32) -> (f32, f32, f32) {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 3.000000e+00 : f32
    %cst_1 = arith.constant 1.000000e+00 : f32
    %0 = arith.divf %arg0, %cst_1 toward_zero : f32
    %1 = arith.divf %cst, %cst_0 upward : f32
    %2 = arith.divf %cst, %cst_0 downward : f32
    return %0, %1, %2 : f32, f32, f32
  }
}

// -----
module {
  func.func @fold_divui_of_muli_0(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 overflow<nuw> : index
    %1 = arith.divui %0, %arg0 : index
    return %1 : index
  }
  func.func @fold_divui_of_muli_1(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 overflow<nuw> : index
    %1 = arith.divui %0, %arg1 : index
    return %1 : index
  }
  func.func @fold_divsi_of_muli_0(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 overflow<nsw> : index
    %1 = arith.divsi %0, %arg0 : index
    return %1 : index
  }
  func.func @fold_divsi_of_muli_1(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 overflow<nsw> : index
    %1 = arith.divsi %0, %arg1 : index
    return %1 : index
  }
  func.func @no_fold_divui_of_muli(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 : index
    %1 = arith.divui %0, %arg0 : index
    return %1 : index
  }
  func.func @no_fold_divsi_of_muli(%arg0: index, %arg1: index) -> index {
    %0 = arith.muli %arg0, %arg1 : index
    %1 = arith.divsi %0, %arg0 : index
    return %1 : index
  }
}

// -----
module {
  func.func @test_cmpf(%arg0: f32) -> (i1, i1, i1, i1) {
    %cst = arith.constant 0x7FFFFFFF : f32
    %0 = arith.cmpf olt, %cst, %arg0 : f32
    %1 = arith.cmpf olt, %arg0, %cst : f32
    %2 = arith.cmpf ugt, %cst, %arg0 : f32
    %3 = arith.cmpf ugt, %arg0, %cst : f32
    return %0, %1, %2, %3 : i1, i1, i1, i1
  }
}

// -----
module {
  func.func @constant_FPtoUI() -> i32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = arith.fptoui %cst : f32 to i32
    return %0 : i32
  }
  func.func @constant_FPtoUI_splat() -> vector<4xi32> {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = vector.broadcast %cst : f32 to vector<4xf32>
    %1 = arith.fptoui %0 : vector<4xf32> to vector<4xi32>
    return %1 : vector<4xi32>
  }
  func.func @constant_FPtoUI_vector() -> vector<4xi32> {
    %cst = arith.constant dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf32>
    %0 = arith.fptoui %cst : vector<4xf32> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @invalid_constant_FPtoUI() -> i32 {
    %cst = arith.constant -2.000000e+00 : f32
    %0 = arith.fptoui %cst : f32 to i32
    return %0 : i32
  }
}

// -----
module {
  func.func @constant_FPtoSI() -> i32 {
    %cst = arith.constant -2.000000e+00 : f32
    %0 = arith.fptosi %cst : f32 to i32
    return %0 : i32
  }
  func.func @constant_FPtoSI_splat() -> vector<4xi32> {
    %cst = arith.constant -2.000000e+00 : f32
    %0 = vector.broadcast %cst : f32 to vector<4xf32>
    %1 = arith.fptosi %0 : vector<4xf32> to vector<4xi32>
    return %1 : vector<4xi32>
  }
  func.func @constant_FPtoSI_vector() -> vector<4xi32> {
    %cst = arith.constant dense<[-1.000000e+00, -3.000000e+00, -5.000000e+00, -7.000000e+00]> : vector<4xf32>
    %0 = arith.fptosi %cst : vector<4xf32> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @invalid_constant_FPtoSI() -> i8 {
    %cst = arith.constant 2.000000e+10 : f32
    %0 = arith.fptosi %cst : f32 to i8
    return %0 : i8
  }
  func.func @constant_SItoFP() -> f32 {
    %c-2_i32 = arith.constant -2 : i32
    %0 = arith.sitofp %c-2_i32 : i32 to f32
    return %0 : f32
  }
  func.func @constant_SItoFP_splat() -> vector<4xf32> {
    %c2_i32 = arith.constant 2 : i32
    %0 = vector.broadcast %c2_i32 : i32 to vector<4xi32>
    %1 = arith.sitofp %0 : vector<4xi32> to vector<4xf32>
    return %1 : vector<4xf32>
  }
  func.func @constant_SItoFP_vector() -> vector<4xf32> {
    %cst = arith.constant dense<[1, 3, 5, 7]> : vector<4xi32>
    %0 = arith.sitofp %cst : vector<4xi32> to vector<4xf32>
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @constant_UItoFP() -> f32 {
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.uitofp %c2_i32 : i32 to f32
    return %0 : f32
  }
  func.func @constant_UItoFP_splat() -> vector<4xf32> {
    %c2_i32 = arith.constant 2 : i32
    %0 = vector.broadcast %c2_i32 : i32 to vector<4xi32>
    %1 = arith.uitofp %0 : vector<4xi32> to vector<4xf32>
    return %1 : vector<4xf32>
  }
  func.func @constant_UItoFP_vector() -> vector<4xf32> {
    %cst = arith.constant dense<[1, 3, 5, 7]> : vector<4xi32>
    %0 = arith.uitofp %cst : vector<4xi32> to vector<4xf32>
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @test1(%arg0: i32) -> i1 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf ole, %0, %cst : f64
    return %1 : i1
  }
  func.func @test2(%arg0: i32) -> i1 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf olt, %0, %cst : f64
    return %1 : i1
  }
  func.func @test3(%arg0: i32) -> i1 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf oge, %0, %cst : f64
    return %1 : i1
  }
  func.func @test4(%arg0: i32) -> i1 {
    %cst = arith.constant 0.000000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf ogt, %0, %cst : f64
    return %1 : i1
  }
  func.func @test5(%arg0: i32) -> i1 {
    %cst = arith.constant -4.400000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf ogt, %0, %cst : f64
    return %1 : i1
  }
  func.func @test6(%arg0: i32) -> i1 {
    %cst = arith.constant -4.400000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf olt, %0, %cst : f64
    return %1 : i1
  }
  func.func @test7(%arg0: i32) -> i1 {
    %cst = arith.constant 3.200000e+00 : f64
    %0 = arith.uitofp %arg0 : i32 to f64
    %1 = arith.cmpf oge, %0, %cst : f64
    return %1 : i1
  }
}

// -----
module {
  func.func @foldShl() -> i64 {
    %c1_i64 = arith.constant 1 : i64
    %c32_i64 = arith.constant 32 : i64
    %0 = arith.shli %c1_i64, %c32_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShl() -> i64 {
    %c1_i64 = arith.constant 1 : i64
    %c132_i64 = arith.constant 132 : i64
    %0 = arith.shli %c1_i64, %c132_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShl2() -> i64 {
    %c1_i64 = arith.constant 1 : i64
    %c-32_i64 = arith.constant -32 : i64
    %0 = arith.shli %c1_i64, %c-32_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShl3() -> i64 {
    %c1_i64 = arith.constant 1 : i64
    %c64_i64 = arith.constant 64 : i64
    %0 = arith.shli %c1_i64, %c64_i64 : i64
    return %0 : i64
  }
  func.func @foldShru() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c2_i64 = arith.constant 2 : i64
    %0 = arith.shrui %c8_i64, %c2_i64 : i64
    return %0 : i64
  }
  func.func @foldShru2() -> i64 {
    %c-2_i64 = arith.constant -2 : i64
    %c1_i64 = arith.constant 1 : i64
    %0 = arith.shrui %c-2_i64, %c1_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShru() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c132_i64 = arith.constant 132 : i64
    %0 = arith.shrui %c8_i64, %c132_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShru2() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c-32_i64 = arith.constant -32 : i64
    %0 = arith.shrui %c8_i64, %c-32_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShru3() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c64_i64 = arith.constant 64 : i64
    %0 = arith.shrui %c8_i64, %c64_i64 : i64
    return %0 : i64
  }
  func.func @foldShrs() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c2_i64 = arith.constant 2 : i64
    %0 = arith.shrsi %c8_i64, %c2_i64 : i64
    return %0 : i64
  }
  func.func @foldShrs2() -> i64 {
    %c-2_i64 = arith.constant -2 : i64
    %c1_i64 = arith.constant 1 : i64
    %0 = arith.shrsi %c-2_i64, %c1_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShrs() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c132_i64 = arith.constant 132 : i64
    %0 = arith.shrsi %c8_i64, %c132_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShrs2() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c-32_i64 = arith.constant -32 : i64
    %0 = arith.shrsi %c8_i64, %c-32_i64 : i64
    return %0 : i64
  }
  func.func @nofoldShrs3() -> i64 {
    %c8_i64 = arith.constant 8 : i64
    %c64_i64 = arith.constant 64 : i64
    %0 = arith.shrsi %c8_i64, %c64_i64 : i64
    return %0 : i64
  }
}

// -----
module {
  func.func @test_negf() -> f32 {
    %cst = arith.constant 2.000000e+00 : f32
    %0 = arith.negf %cst : f32
    return %0 : f32
  }
  func.func @test_negf1(%arg0: f32) -> f32 {
    %0 = arith.negf %arg0 : f32
    %1 = arith.negf %0 : f32
    return %1 : f32
  }
}

// -----
module {
  func.func @test_flush_denormals_const() -> f32 {
    %cst = arith.constant 9.999940e-41 : f32
    %0 = arith.flush_denormals %cst : f32
    return %0 : f32
  }
}

// -----
module {
  func.func @test_flush_denormals_idempotent(%arg0: f32) -> f32 {
    %0 = arith.flush_denormals %arg0 : f32
    %1 = arith.flush_denormals %0 : f32
    return %1 : f32
  }
}

// -----
module {
  func.func @test_remui() -> vector<4xi32> {
    %cst = arith.constant dense<9> : vector<4xi32>
    %cst_0 = arith.constant dense<[1, 3, 5, 7]> : vector<4xi32>
    %0 = arith.remui %cst, %cst_0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @test_remui_1(%arg0: vector<4xi32>) -> vector<4xi32> {
    %cst = arith.constant dense<1> : vector<4xi32>
    %0 = arith.remui %arg0, %cst : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @test_remsi() -> vector<4xi32> {
    %cst = arith.constant dense<9> : vector<4xi32>
    %cst_0 = arith.constant dense<[1, 3, 5, 7]> : vector<4xi32>
    %0 = arith.remsi %cst, %cst_0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @test_remsi_1(%arg0: vector<4xi32>) -> vector<4xi32> {
    %cst = arith.constant dense<1> : vector<4xi32>
    %0 = arith.remsi %arg0, %cst : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

// -----
module {
  func.func @test_remf() -> f32 {
    %cst = arith.constant 3.000000e+00 : f32
    %cst_0 = arith.constant 2.000000e+00 : f32
    %0 = arith.remf %cst, %cst_0 : f32
    return %0 : f32
  }
  func.func @test_remf2() -> (f32, f32) {
    %cst = arith.constant 3.000000e+00 : f32
    %cst_0 = arith.constant -2.000000e+00 : f32
    %cst_1 = arith.constant -3.000000e+00 : f32
    %0 = arith.remf %cst, %cst_0 : f32
    %1 = arith.remf %cst_1, %cst_0 : f32
    return %0, %1 : f32, f32
  }
  func.func @test_remf_vec() -> vector<4xf32> {
    %cst = arith.constant dense<[1.000000e+00, 2.000000e+00, -3.000000e+00, 4.000000e+00]> : vector<4xf32>
    %cst_0 = arith.constant dense<2.000000e+00> : vector<4xf32>
    %0 = arith.remf %cst, %cst_0 : vector<4xf32>
    return %0 : vector<4xf32>
  }
}

// -----
module {
  func.func @test_andi_not_fold_rhs(%arg0: index) -> index {
    %c-1 = arith.constant -1 : index
    %0 = arith.xori %arg0, %c-1 : index
    %1 = arith.andi %arg0, %0 : index
    return %1 : index
  }
  func.func @test_andi_not_fold_lhs(%arg0: index) -> index {
    %c-1 = arith.constant -1 : index
    %0 = arith.xori %arg0, %c-1 : index
    %1 = arith.andi %0, %arg0 : index
    return %1 : index
  }
}

// -----
module {
  func.func @test_andi_not_fold_rhs_vec(%arg0: vector<2xi32>) -> vector<2xi32> {
    %cst = arith.constant dense<-1> : vector<2xi32>
    %0 = arith.xori %arg0, %cst : vector<2xi32>
    %1 = arith.andi %arg0, %0 : vector<2xi32>
    return %1 : vector<2xi32>
  }
  func.func @test_andi_not_fold_lhs_vec(%arg0: vector<2xi32>) -> vector<2xi32> {
    %cst = arith.constant dense<-1> : vector<2xi32>
    %0 = arith.xori %arg0, %cst : vector<2xi32>
    %1 = arith.andi %0, %arg0 : vector<2xi32>
    return %1 : vector<2xi32>
  }
}

// -----
module {
  func.func @xorxor0(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.xori %arg0, %arg1 : i32
    %1 = arith.xori %0, %arg1 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @xorxor1(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.xori %arg1, %arg0 : i32
    %1 = arith.xori %0, %arg1 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @xorxor2(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.xori %arg0, %arg1 : i32
    %1 = arith.xori %arg1, %0 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @xorxor3(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.xori %arg1, %arg0 : i32
    %1 = arith.xori %arg1, %0 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @andand0(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.andi %arg0, %arg1 : i32
    %1 = arith.andi %arg0, %0 : i32
    return %1 : i32
  }
  func.func @andand1(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.andi %arg0, %arg1 : i32
    %1 = arith.andi %0, %arg0 : i32
    return %1 : i32
  }
  func.func @andand2(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.andi %arg0, %arg1 : i32
    %1 = arith.andi %arg1, %0 : i32
    return %1 : i32
  }
  func.func @andand3(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.andi %arg0, %arg1 : i32
    %1 = arith.andi %0, %arg1 : i32
    return %1 : i32
  }
}

// -----
module {
  func.func @truncIShrSIToTrunciShrUI(%arg0: i64) -> i32 {
    %c32_i64 = arith.constant 32 : i64
    %0 = arith.shrsi %arg0, %c32_i64 : i64
    %1 = arith.trunci %0 : i64 to i32
    return %1 : i32
  }
  func.func @truncIShrSIExactToTrunciShrUIExact(%arg0: i64) -> i32 {
    %c32_i64 = arith.constant 32 : i64
    %0 = arith.shrsi %arg0, %c32_i64 exact : i64
    %1 = arith.trunci %0 : i64 to i32
    return %1 : i32
  }
  func.func @truncIShrSIToTrunciShrUIBadShiftAmt1(%arg0: i64) -> i32 {
    %c33_i64 = arith.constant 33 : i64
    %0 = arith.shrsi %arg0, %c33_i64 : i64
    %1 = arith.trunci %0 : i64 to i32
    return %1 : i32
  }
  func.func @truncIShrSIToTrunciShrUIBadShiftAmt2(%arg0: i64) -> i32 {
    %c31_i64 = arith.constant 31 : i64
    %0 = arith.shrsi %arg0, %c31_i64 : i64
    %1 = arith.trunci %0 : i64 to i32
    return %1 : i32
  }
  func.func @foldShli0(%arg0: i64) -> i64 {
    %c0_i64 = arith.constant 0 : i64
    %0 = arith.shli %arg0, %c0_i64 : i64
    return %0 : i64
  }
  func.func @foldShrui0(%arg0: i64) -> i64 {
    %c0_i64 = arith.constant 0 : i64
    %0 = arith.shrui %arg0, %c0_i64 : i64
    return %0 : i64
  }
  func.func @foldShrsi0(%arg0: i64) -> i64 {
    %c0_i64 = arith.constant 0 : i64
    %0 = arith.shrsi %arg0, %c0_i64 : i64
    return %0 : i64
  }
  func.func @foldOrXor1(%arg0: i1) -> i1 {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    %1 = arith.ori %arg0, %0 : i1
    return %1 : i1
  }
  func.func @foldOrXor2(%arg0: i1) -> i1 {
    %true = arith.constant true
    %0 = arith.xori %true, %arg0 : i1
    %1 = arith.ori %arg0, %0 : i1
    return %1 : i1
  }
  func.func @foldOrXor3(%arg0: i1) -> i1 {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    %1 = arith.ori %0, %arg0 : i1
    return %1 : i1
  }
  func.func @foldOrXor4(%arg0: i1) -> i1 {
    %true = arith.constant true
    %0 = arith.xori %true, %arg0 : i1
    %1 = arith.ori %0, %arg0 : i1
    return %1 : i1
  }
  func.func @foldOrXor5(%arg0: i32) -> i32 {
    %c-1_i32 = arith.constant -1 : i32
    %0 = arith.xori %arg0, %c-1_i32 : i32
    %1 = arith.ori %arg0, %0 : i32
    return %1 : i32
  }
  func.func @foldOrXor6(%arg0: index) -> index {
    %c-1 = arith.constant -1 : index
    %0 = arith.xori %arg0, %c-1 : index
    %1 = arith.ori %arg0, %0 : index
    return %1 : index
  }
  func.func @selectOfPoison(%arg0: i1, %arg1: i32) -> (i32, i32, i32, i32) {
    %0 = ub.poison : i32
    %1 = arith.select %arg0, %0, %arg1 : i32
    %2 = arith.select %arg0, %arg1, %0 : i32
    %true = arith.constant true
    %false = arith.constant false
    %3 = arith.select %true, %0, %arg1 : i32
    %4 = arith.select %false, %0, %arg1 : i32
    return %1, %2, %3, %4 : i32, i32, i32, i32
  }
  func.func @addi_poison1(%arg0: i32) -> i32 {
    %0 = ub.poison : i32
    %1 = arith.addi %0, %arg0 : i32
    return %1 : i32
  }
  func.func @addi_poison2(%arg0: i32) -> i32 {
    %0 = ub.poison : i32
    %1 = arith.addi %arg0, %0 : i32
    return %1 : i32
  }
  func.func @addf_poison1(%arg0: f32) -> f32 {
    %0 = ub.poison : f32
    %1 = arith.addf %0, %arg0 : f32
    return %1 : f32
  }
  func.func @addf_poison2(%arg0: f32) -> f32 {
    %0 = ub.poison : f32
    %1 = arith.addf %arg0, %0 : f32
    return %1 : f32
  }
  func.func @negf_poison() -> f32 {
    %0 = ub.poison : f32
    %1 = arith.negf %0 : f32
    return %1 : f32
  }
  func.func @extsi_poison() -> i64 {
    %0 = ub.poison : i32
    %1 = arith.extsi %0 : i32 to i64
    return %1 : i64
  }
  func.func @unsignedExtendConstantResource() -> tensor<i16> {
    %cst = arith.constant dense_resource<blob1> : tensor<i8>
    %0 = arith.extui %cst : tensor<i8> to tensor<i16>
    return %0 : tensor<i16>
  }
  func.func @sequences_fastmath_contract(%arg0: bf16) -> bf16 {
    %0 = arith.extf %arg0 fastmath<contract> : bf16 to f32
    %1 = math.absf %0 : f32
    %2 = arith.truncf %1 fastmath<contract> : f32 to bf16
    %3 = arith.extf %2 fastmath<contract> : bf16 to f32
    %4 = math.sin %3 : f32
    %5 = arith.truncf %4 fastmath<contract> : f32 to bf16
    return %5 : bf16
  }
  func.func @sequences_no_fastmath(%arg0: bf16) -> bf16 {
    %0 = arith.extf %arg0 : bf16 to f32
    %1 = math.absf %0 : f32
    %2 = arith.truncf %1 : f32 to bf16
    %3 = arith.extf %2 : bf16 to f32
    %4 = math.sin %3 : f32
    %5 = arith.truncf %4 : f32 to bf16
    return %5 : bf16
  }
  func.func @eliminate_cast_to_f16(%arg0: f32) -> f32 {
    %0 = arith.truncf %arg0 fastmath<contract> : f32 to f16
    %1 = arith.extf %0 fastmath<contract> : f16 to f32
    return %1 : f32
  }
  func.func @eliminate_cast_to_bf16(%arg0: f32) -> f32 {
    %0 = arith.truncf %arg0 fastmath<contract> : f32 to bf16
    %1 = arith.extf %0 fastmath<contract> : bf16 to f32
    return %1 : f32
  }
  func.func @bf16_sin_vector(%arg0: vector<32x32x32xbf16>) -> vector<32x32x32xbf16> {
    %0 = arith.extf %arg0 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %1 = math.absf %0 : vector<32x32x32xf32>
    %2 = arith.truncf %1 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %3 = arith.extf %2 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %4 = math.sin %3 : vector<32x32x32xf32>
    %5 = arith.truncf %4 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    return %5 : vector<32x32x32xbf16>
  }
  func.func @f16_sin_vector(%arg0: vector<32x32x32xf16>) -> vector<32x32x32xf16> {
    %0 = arith.extf %arg0 fastmath<contract> : vector<32x32x32xf16> to vector<32x32x32xf32>
    %1 = math.absf %0 : vector<32x32x32xf32>
    %2 = arith.truncf %1 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xf16>
    %3 = arith.extf %2 fastmath<contract> : vector<32x32x32xf16> to vector<32x32x32xf32>
    %4 = math.sin %3 : vector<32x32x32xf32>
    %5 = arith.truncf %4 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xf16>
    return %5 : vector<32x32x32xf16>
  }
  func.func @bf16_branch_vector(%arg0: vector<32x32x32xbf16>) -> vector<32x32x32xbf16> {
    %0 = arith.extf %arg0 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %1 = math.absf %0 : vector<32x32x32xf32>
    %2 = arith.truncf %1 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %3 = arith.extf %2 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %4 = math.sin %3 : vector<32x32x32xf32>
    %5 = arith.truncf %4 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %6 = arith.extf %5 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %7 = math.cos %3 : vector<32x32x32xf32>
    %8 = arith.truncf %7 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %9 = arith.extf %8 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %10 = arith.addf %6, %9 : vector<32x32x32xf32>
    %11 = arith.truncf %10 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    return %11 : vector<32x32x32xbf16>
  }
  func.func @bf16_fma(%arg0: vector<32x32x32xbf16>, %arg1: vector<32x32x32xbf16>, %arg2: vector<32x32x32xbf16>) -> vector<32x32x32xbf16> {
    %0 = arith.extf %arg0 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %1 = math.absf %0 : vector<32x32x32xf32>
    %2 = arith.truncf %1 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %3 = arith.extf %2 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %4 = math.sin %3 : vector<32x32x32xf32>
    %5 = arith.truncf %4 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    %6 = arith.extf %5 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %7 = math.fma %5, %arg1, %arg2 : vector<32x32x32xbf16>
    %8 = arith.extf %7 fastmath<contract> : vector<32x32x32xbf16> to vector<32x32x32xf32>
    %9 = arith.addf %8, %6 : vector<32x32x32xf32>
    %10 = arith.truncf %9 fastmath<contract> : vector<32x32x32xf32> to vector<32x32x32xbf16>
    return %10 : vector<32x32x32xbf16>
  }
  func.func @unreachable() {
    return
  ^bb1:  // pred: ^bb1
    %c1_i64 = arith.constant 1 : i64
    %0 = arith.addi %0, %c1_i64 : i64
    cf.br ^bb1
  }
}

{-#
  dialect_resources: {
    builtin: {
      blob1: "0x08000000010000000000000002000000000000000300000000000000"
    }
  }
#-}

// -----
module {
  func.func @cmpi_dynamic_shape_no_fold(%arg0: tensor<?xi32>) -> tensor<?xi1> {
    %0 = arith.cmpi eq, %arg0, %arg0 : tensor<?xi32>
    return %0 : tensor<?xi1>
  }
}

// -----
module {
  func.func @truncf_inf_to_finite_only_no_fold() -> f4E2M1FN {
    %cst = arith.constant 0x7F800000 : f32
    %0 = arith.truncf %cst : f32 to f4E2M1FN
    return %0 : f4E2M1FN
  }
}

// -----
module {
  func.func @truncf_neg_inf_to_finite_only_no_fold() -> f4E2M1FN {
    %cst = arith.constant 0xFF800000 : f32
    %0 = arith.truncf %cst : f32 to f4E2M1FN
    return %0 : f4E2M1FN
  }
}

// -----
module {
  func.func @convertf_fold_f8() -> f8E5M2 {
    %cst = arith.constant 2.000000e+00 : f8E4M3FN
    %0 = arith.convertf %cst : f8E4M3FN to f8E5M2
    return %0 : f8E5M2
  }
}

