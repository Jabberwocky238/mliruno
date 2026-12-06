module {
  func.func @cond_branch_with_backedge(%arg0: vector<[4]xf32>) {
    %0 = arm_sme.get_tile : vector<[4]x[4]xf32>
    %1 = arm_sme.get_tile : vector<[4]x[4]xf32>
    %2 = arm_sme.get_tile : vector<[4]x[4]xf32>
    %3 = arm_sme.get_tile : vector<[4]x[4]xf32>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    cf.br ^bb1(%c0, %0 : index, vector<[4]x[4]xf32>)
  ^bb1(%4: index, %5: vector<[4]x[4]xf32>):  // 2 preds: ^bb0, ^bb2
    %6 = arith.cmpi slt, %4, %c10 : index
    cf.cond_br %6, ^bb2, ^bb3(%5, %1, %2, %3 : vector<[4]x[4]xf32>, vector<[4]x[4]xf32>, vector<[4]x[4]xf32>, vector<[4]x[4]xf32>)
  ^bb2:  // pred: ^bb1
    %7 = arm_sme.insert_tile_slice %arg0, %5[%4] : vector<[4]xf32> into vector<[4]x[4]xf32>
    %8 = arith.addi %4, %c1 : index
    cf.br ^bb1(%8, %7 : index, vector<[4]x[4]xf32>)
  ^bb3(%9: vector<[4]x[4]xf32>, %10: vector<[4]x[4]xf32>, %11: vector<[4]x[4]xf32>, %12: vector<[4]x[4]xf32>):  // pred: ^bb1
    return
  }
}

