"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> (i1, i1, i1, i1, i1, i1, i1, i1, i1, i1), sym_name = "cmpi_const_right"}> ({
  ^bb0(%arg0: i64):
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.cmpi"(%0, %arg0) <{predicate = 0 : i64}> : (i64, i64) -> i1
    %2 = "arith.cmpi"(%0, %arg0) <{predicate = 3 : i64}> : (i64, i64) -> i1
    %3 = "arith.cmpi"(%0, %arg0) <{predicate = 5 : i64}> : (i64, i64) -> i1
    %4 = "arith.cmpi"(%0, %arg0) <{predicate = 7 : i64}> : (i64, i64) -> i1
    %5 = "arith.cmpi"(%0, %arg0) <{predicate = 9 : i64}> : (i64, i64) -> i1
    %6 = "arith.cmpi"(%0, %arg0) <{predicate = 1 : i64}> : (i64, i64) -> i1
    %7 = "arith.cmpi"(%0, %arg0) <{predicate = 2 : i64}> : (i64, i64) -> i1
    %8 = "arith.cmpi"(%0, %arg0) <{predicate = 4 : i64}> : (i64, i64) -> i1
    %9 = "arith.cmpi"(%0, %arg0) <{predicate = 6 : i64}> : (i64, i64) -> i1
    %10 = "arith.cmpi"(%0, %arg0) <{predicate = 8 : i64}> : (i64, i64) -> i1
    "func.return"(%1, %2, %3, %4, %5, %6, %7, %8, %9, %10) : (i1, i1, i1, i1, i1, i1, i1, i1, i1, i1) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "cmpOfExtSI"}> ({
  ^bb0(%arg1: i1):
    %3 = "arith.extsi"(%arg1) : (i1) -> i64
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "arith.cmpi"(%3, %4) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i1, sym_name = "cmpOfExtUI"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extui"(%arg0) : (i1) -> i64
    %1 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %2 = "arith.cmpi"(%0, %1) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "func.return"(%2) : (i1) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi1>) -> vector<4xi1>, sym_name = "cmpOfExtSIVector"}> ({
  ^bb0(%arg1: vector<4xi1>):
    %3 = "arith.extsi"(%arg1) : (vector<4xi1>) -> vector<4xi64>
    %4 = "arith.constant"() <{value = dense<0> : vector<4xi64>}> : () -> vector<4xi64>
    %5 = "arith.cmpi"(%3, %4) <{predicate = 1 : i64}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi1>
    "func.return"(%5) : (vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi1>) -> vector<4xi1>, sym_name = "cmpOfExtUIVector"}> ({
  ^bb0(%arg0: vector<4xi1>):
    %0 = "arith.extui"(%arg0) : (vector<4xi1>) -> vector<4xi64>
    %1 = "arith.constant"() <{value = dense<0> : vector<4xi64>}> : () -> vector<4xi64>
    %2 = "arith.cmpi"(%0, %1) <{predicate = 1 : i64}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi1>
    "func.return"(%2) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i64, sym_name = "extSIOfExtUI"}> ({
  ^bb0(%arg3: i1):
    %6 = "arith.extui"(%arg3) : (i1) -> i8
    %7 = "arith.extsi"(%6) : (i8) -> i64
    "func.return"(%7) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i64, sym_name = "extSIOfExtUI_nneg"}> ({
  ^bb0(%arg2: i1):
    %4 = "arith.extui"(%arg2) <{nonNeg}> : (i1) -> i8
    %5 = "arith.extsi"(%4) : (i8) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i64, sym_name = "extUIOfExtUI"}> ({
  ^bb0(%arg1: i1):
    %2 = "arith.extui"(%arg1) : (i1) -> i8
    %3 = "arith.extui"(%2) : (i8) -> i64
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i64, sym_name = "extSIOfExtSI"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.extsi"(%arg0) : (i1) -> i8
    %1 = "arith.extsi"(%0) : (i8) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8, i8) -> i1, sym_name = "cmpIExtSINE"}> ({
  ^bb0(%arg6: i8, %arg7: i8):
    %21 = "arith.extsi"(%arg6) : (i8) -> i64
    %22 = "arith.extsi"(%arg7) : (i8) -> i64
    %23 = "arith.cmpi"(%21, %22) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "func.return"(%23) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i1, sym_name = "cmpIExtSIEQ"}> ({
  ^bb0(%arg4: i8, %arg5: i8):
    %18 = "arith.extsi"(%arg4) : (i8) -> i64
    %19 = "arith.extsi"(%arg5) : (i8) -> i64
    %20 = "arith.cmpi"(%18, %19) <{predicate = 0 : i64}> : (i64, i64) -> i1
    "func.return"(%20) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i1, sym_name = "cmpIExtUINE"}> ({
  ^bb0(%arg2: i8, %arg3: i8):
    %15 = "arith.extui"(%arg2) : (i8) -> i64
    %16 = "arith.extui"(%arg3) : (i8) -> i64
    %17 = "arith.cmpi"(%15, %16) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "func.return"(%17) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i1, sym_name = "cmpIExtUIEQ"}> ({
  ^bb0(%arg0: i8, %arg1: i8):
    %12 = "arith.extui"(%arg0) : (i8) -> i64
    %13 = "arith.extui"(%arg1) : (i8) -> i64
    %14 = "arith.cmpi"(%12, %13) <{predicate = 0 : i64}> : (i64, i64) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "cmpIFoldEQ"}> ({
    %9 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %10 = "arith.constant"() <{value = dense<[1, 2, 4]> : vector<3xi32>}> : () -> vector<3xi32>
    %11 = "arith.cmpi"(%9, %10) <{predicate = 0 : i64}> : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%11) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "cmpIFoldNE"}> ({
    %6 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %7 = "arith.constant"() <{value = dense<[1, 2, 4]> : vector<3xi32>}> : () -> vector<3xi32>
    %8 = "arith.cmpi"(%6, %7) <{predicate = 1 : i64}> : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%8) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "cmpIFoldSGE"}> ({
    %3 = "arith.constant"() <{value = dense<2> : vector<3xi32>}> : () -> vector<3xi32>
    %4 = "arith.constant"() <{value = dense<[1, 2, 4]> : vector<3xi32>}> : () -> vector<3xi32>
    %5 = "arith.cmpi"(%3, %4) <{predicate = 5 : i64}> : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%5) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "cmpIFoldULT"}> ({
    %0 = "arith.constant"() <{value = dense<2> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "arith.constant"() <{value = dense<1> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "arith.cmpi"(%0, %1) <{predicate = 6 : i64}> : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%2) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "andOfExtSI"}> ({
  ^bb0(%arg16: i8, %arg17: i8):
    %24 = "arith.extsi"(%arg16) : (i8) -> i64
    %25 = "arith.extsi"(%arg17) : (i8) -> i64
    %26 = "arith.andi"(%24, %25) : (i64, i64) -> i64
    "func.return"(%26) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "andOfExtUI"}> ({
  ^bb0(%arg14: i8, %arg15: i8):
    %21 = "arith.extui"(%arg14) : (i8) -> i64
    %22 = "arith.extui"(%arg15) : (i8) -> i64
    %23 = "arith.andi"(%21, %22) : (i64, i64) -> i64
    "func.return"(%23) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "andOfExtUI_nneg_lhs"}> ({
  ^bb0(%arg12: i8, %arg13: i8):
    %18 = "arith.extui"(%arg12) <{nonNeg}> : (i8) -> i64
    %19 = "arith.extui"(%arg13) : (i8) -> i64
    %20 = "arith.andi"(%18, %19) : (i64, i64) -> i64
    "func.return"(%20) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "andOfExtUI_nneg_rhs"}> ({
  ^bb0(%arg10: i8, %arg11: i8):
    %15 = "arith.extui"(%arg10) : (i8) -> i64
    %16 = "arith.extui"(%arg11) <{nonNeg}> : (i8) -> i64
    %17 = "arith.andi"(%15, %16) : (i64, i64) -> i64
    "func.return"(%17) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "andOfExtUI_nneg_both"}> ({
  ^bb0(%arg8: i8, %arg9: i8):
    %12 = "arith.extui"(%arg8) <{nonNeg}> : (i8) -> i64
    %13 = "arith.extui"(%arg9) <{nonNeg}> : (i8) -> i64
    %14 = "arith.andi"(%12, %13) : (i64, i64) -> i64
    "func.return"(%14) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "orOfExtSI"}> ({
  ^bb0(%arg6: i8, %arg7: i8):
    %9 = "arith.extsi"(%arg6) : (i8) -> i64
    %10 = "arith.extsi"(%arg7) : (i8) -> i64
    %11 = "arith.ori"(%9, %10) : (i64, i64) -> i64
    "func.return"(%11) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "orOfExtUI"}> ({
  ^bb0(%arg4: i8, %arg5: i8):
    %6 = "arith.extui"(%arg4) : (i8) -> i64
    %7 = "arith.extui"(%arg5) : (i8) -> i64
    %8 = "arith.ori"(%6, %7) : (i64, i64) -> i64
    "func.return"(%8) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "orOfExtUI_nneg_both"}> ({
  ^bb0(%arg2: i8, %arg3: i8):
    %3 = "arith.extui"(%arg2) <{nonNeg}> : (i8) -> i64
    %4 = "arith.extui"(%arg3) <{nonNeg}> : (i8) -> i64
    %5 = "arith.ori"(%3, %4) : (i64, i64) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "orOfExtUI_nneg_mixed"}> ({
  ^bb0(%arg0: i8, %arg1: i8):
    %0 = "arith.extui"(%arg0) <{nonNeg}> : (i8) -> i64
    %1 = "arith.extui"(%arg1) : (i8) -> i64
    %2 = "arith.ori"(%0, %1) : (i64, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "andOfAndConstant"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.andi"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.andi"(%2, %1) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "andOfAndConstantIndex"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 12 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.andi"(%arg0, %0) : (index, index) -> index
    %3 = "arith.andi"(%2, %1) : (index, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32), sym_name = "andOfAndConstantMultiUse"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.andi"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.andi"(%2, %1) : (i32, i32) -> i32
    "func.return"(%2, %3) : (i32, i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32, i32), sym_name = "andOfAndConstantChain"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 14 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 13 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 11 : i32}> : () -> i32
    %3 = "arith.andi"(%arg0, %0) : (i32, i32) -> i32
    %4 = "arith.andi"(%3, %1) : (i32, i32) -> i32
    %5 = "arith.andi"(%4, %2) : (i32, i32) -> i32
    "func.return"(%3, %4, %5) : (i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "orOfOrConstant"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.ori"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.ori"(%2, %1) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "orOfOrConstantIndex"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 12 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.ori"(%arg0, %0) : (index, index) -> index
    %3 = "arith.ori"(%2, %1) : (index, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32), sym_name = "orOfOrConstantMultiUse"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.ori"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.ori"(%2, %1) : (i32, i32) -> i32
    "func.return"(%2, %3) : (i32, i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> index, sym_name = "indexCastOfSignExtend"}> ({
  ^bb0(%arg4: i8):
    %32 = "arith.extsi"(%arg4) : (i8) -> i16
    %33 = "arith.index_cast"(%32) : (i16) -> index
    "func.return"(%33) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> index, sym_name = "indexCastUIOfUnsignedExtend"}> ({
  ^bb0(%arg3: i8):
    %30 = "arith.extui"(%arg3) : (i8) -> i16
    %31 = "arith.index_castui"(%30) : (i16) -> index
    "func.return"(%31) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> index, sym_name = "indexCastUIOfUnsignedExtend_nneg_on_extui"}> ({
  ^bb0(%arg2: i8):
    %28 = "arith.extui"(%arg2) <{nonNeg}> : (i8) -> i16
    %29 = "arith.index_castui"(%28) : (i16) -> index
    "func.return"(%29) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> index, sym_name = "indexCastUIOfUnsignedExtend_nneg_on_castui"}> ({
  ^bb0(%arg1: i8):
    %26 = "arith.extui"(%arg1) : (i8) -> i16
    %27 = "arith.index_castui"(%26) <{nonNeg}> : (i16) -> index
    "func.return"(%27) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "indexCastFold"}> ({
    %24 = "arith.constant"() <{value = -2 : i8}> : () -> i8
    %25 = "arith.index_cast"(%24) : (i8) -> index
    "func.return"(%25) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "indexCastFoldIndexToInt"}> ({
    %22 = "arith.constant"() <{value = 1 : index}> : () -> index
    %23 = "arith.index_cast"(%22) : (index) -> i32
    "func.return"(%23) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xindex>, sym_name = "indexCastFoldSplatVector"}> ({
    %20 = "arith.constant"() <{value = dense<42> : vector<3xi32>}> : () -> vector<3xi32>
    %21 = "arith.index_cast"(%20) : (vector<3xi32>) -> vector<3xindex>
    "func.return"(%21) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xindex>, sym_name = "indexCastFoldVector"}> ({
    %18 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %19 = "arith.index_cast"(%18) : (vector<3xi32>) -> vector<3xindex>
    "func.return"(%19) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "indexCastFoldSplatVectorIndexToInt"}> ({
    %16 = "arith.constant"() <{value = dense<42> : vector<3xindex>}> : () -> vector<3xindex>
    %17 = "arith.index_cast"(%16) : (vector<3xindex>) -> vector<3xi32>
    "func.return"(%17) : (vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "indexCastFoldVectorIndexToInt"}> ({
    %14 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xindex>}> : () -> vector<3xindex>
    %15 = "arith.index_cast"(%14) : (vector<3xindex>) -> vector<3xi32>
    "func.return"(%15) : (vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "indexCastUIFold"}> ({
    %12 = "arith.constant"() <{value = -2 : i8}> : () -> i8
    %13 = "arith.index_castui"(%12) : (i8) -> index
    "func.return"(%13) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xindex>, sym_name = "indexCastUIFoldSplatVector"}> ({
    %10 = "arith.constant"() <{value = dense<42> : vector<3xi32>}> : () -> vector<3xi32>
    %11 = "arith.index_castui"(%10) : (vector<3xi32>) -> vector<3xindex>
    "func.return"(%11) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xindex>, sym_name = "indexCastUIFoldVector"}> ({
    %8 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %9 = "arith.index_castui"(%8) : (vector<3xi32>) -> vector<3xindex>
    "func.return"(%9) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "indexCastUIFoldIndexToInt"}> ({
    %6 = "arith.constant"() <{value = 1 : index}> : () -> index
    %7 = "arith.index_castui"(%6) : (index) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "indexCastUIFoldSplatVectorIndexToInt"}> ({
    %4 = "arith.constant"() <{value = dense<42> : vector<3xindex>}> : () -> vector<3xindex>
    %5 = "arith.index_castui"(%4) : (vector<3xindex>) -> vector<3xi32>
    "func.return"(%5) : (vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "indexCastUIFoldVectorIndexToInt"}> ({
    %2 = "arith.constant"() <{value = dense<[1, 2, 3]> : vector<3xindex>}> : () -> vector<3xindex>
    %3 = "arith.index_castui"(%2) : (vector<3xindex>) -> vector<3xi32>
    "func.return"(%3) : (vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "indexCastOfIndexCast_lossless"}> ({
  ^bb0(%arg0: i64):
    %0 = "arith.index_cast"(%arg0) : (i64) -> index
    %1 = "arith.index_cast"(%0) : (index) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "indexCastOfIndexCast_lossy"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.index_cast"(%arg0) : (index) -> i8
    %1 = "arith.index_cast"(%0) : (i8) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> i64, sym_name = "indexCastUIOfIndexCastUI_lossless"}> ({
  ^bb0(%arg0: i64):
    %0 = "arith.index_castui"(%arg0) : (i64) -> index
    %1 = "arith.index_castui"(%0) : (index) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "indexCastUIOfIndexCastUI_lossy"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.index_castui"(%arg0) : (index) -> i8
    %1 = "arith.index_castui"(%0) : (i8) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> index, sym_name = "indexCastUIOfIndexCastUI_3way_lossy"}> ({
  ^bb0(%arg0: i64):
    %0 = "arith.index_castui"(%arg0) : (i64) -> index
    %1 = "arith.index_castui"(%0) : (index) -> i8
    %2 = "arith.index_castui"(%1) : (i8) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> index, sym_name = "indexCastOfIndexCast_3way_lossy"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.index_cast"(%arg0) : (i8) -> index
    %1 = "arith.index_cast"(%0) : (index) -> i64
    %2 = "arith.index_cast"(%1) : (i64) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> i8, sym_name = "indexCastOfIndexCast_i8_roundtrip"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.index_cast"(%arg0) : (i8) -> index
    %1 = "arith.index_cast"(%0) : (index) -> i8
    "func.return"(%1) : (i8) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi128>) -> vector<3xi128>, sym_name = "indexCastOfIndexCast_vector_lossy"}> ({
  ^bb0(%arg0: vector<3xi128>):
    %0 = "arith.index_cast"(%arg0) : (vector<3xi128>) -> vector<3xindex>
    %1 = "arith.index_cast"(%0) : (vector<3xindex>) -> vector<3xi128>
    "func.return"(%1) : (vector<3xi128>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i1, sym_name = "xorxor"}> ({
  ^bb0(%arg8: i1):
    %12 = "arith.constant"() <{value = true}> : () -> i1
    %13 = "arith.xori"(%arg8, %12) : (i1, i1) -> i1
    %14 = "arith.xori"(%13, %12) : (i1, i1) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "xorOfExtSI"}> ({
  ^bb0(%arg6: i8, %arg7: i8):
    %9 = "arith.extsi"(%arg6) : (i8) -> i64
    %10 = "arith.extsi"(%arg7) : (i8) -> i64
    %11 = "arith.xori"(%9, %10) : (i64, i64) -> i64
    "func.return"(%11) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "xorOfExtUI"}> ({
  ^bb0(%arg4: i8, %arg5: i8):
    %6 = "arith.extui"(%arg4) : (i8) -> i64
    %7 = "arith.extui"(%arg5) : (i8) -> i64
    %8 = "arith.xori"(%6, %7) : (i64, i64) -> i64
    "func.return"(%8) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "xorOfExtUI_nneg_both"}> ({
  ^bb0(%arg2: i8, %arg3: i8):
    %3 = "arith.extui"(%arg2) <{nonNeg}> : (i8) -> i64
    %4 = "arith.extui"(%arg3) <{nonNeg}> : (i8) -> i64
    %5 = "arith.xori"(%3, %4) : (i64, i64) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, i8) -> i64, sym_name = "xorOfExtUI_nneg_mixed"}> ({
  ^bb0(%arg0: i8, %arg1: i8):
    %0 = "arith.extui"(%arg0) <{nonNeg}> : (i8) -> i64
    %1 = "arith.extui"(%arg1) : (i8) -> i64
    %2 = "arith.xori"(%0, %1) : (i64, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "xorOfXorConstant"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.xori"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.xori"(%2, %1) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "xorOfXorConstantIndex"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 12 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.xori"(%arg0, %0) : (index, index) -> index
    %3 = "arith.xori"(%2, %1) : (index, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32), sym_name = "xorOfXorConstantMultiUse"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.xori"(%arg0, %0) : (i32, i32) -> i32
    %3 = "arith.xori"(%2, %1) : (i32, i32) -> i32
    "func.return"(%2, %3) : (i32, i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "bitcastSameType"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.bitcast"(%arg0) : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "bitcastConstantFPtoI"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.bitcast"(%0) : (f32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "bitcastConstantItoFP"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.bitcast"(%0) : (i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f16, sym_name = "bitcastConstantFPtoFP"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : bf16}> : () -> bf16
    %1 = "arith.bitcast"(%0) : (bf16) -> f16
    "func.return"(%1) : (f16) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<3xf32>, sym_name = "bitcastConstantVecFPtoI"}> ({
    %0 = "arith.constant"() <{value = dense<0> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "arith.bitcast"(%0) : (vector<3xi32>) -> vector<3xf32>
    "func.return"(%1) : (vector<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "bitcastConstantVecItoFP"}> ({
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<3xf32>}> : () -> vector<3xf32>
    %1 = "arith.bitcast"(%0) : (vector<3xf32>) -> vector<3xi32>
    "func.return"(%1) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<3xbf16>, sym_name = "bitcastConstantVecFPtoFP"}> ({
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<3xf16>}> : () -> vector<3xf16>
    %1 = "arith.bitcast"(%0) : (vector<3xf16>) -> vector<3xbf16>
    "func.return"(%1) : (vector<3xbf16>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitcastBackAndForth"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.bitcast"(%arg0) : (i32) -> f32
    %1 = "arith.bitcast"(%0) : (f32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i16) -> i16, sym_name = "bitcastOfBitcast"}> ({
  ^bb0(%arg0: i16):
    %0 = "arith.bitcast"(%arg0) : (i16) -> f16
    %1 = "arith.bitcast"(%0) : (f16) -> bf16
    %2 = "arith.bitcast"(%1) : (bf16) -> i16
    "func.return"(%2) : (i16) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "bitcastPoisonItoFP"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %1 = "arith.bitcast"(%0) : (i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "bitcastPoisonFPtoI"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %1 = "arith.bitcast"(%0) : (f32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i16) -> f16, sym_name = "bitcastChain"}> ({
  ^bb0(%arg0: i16):
    %0 = "arith.bitcast"(%arg0) : (i16) -> bf16
    %1 = "arith.bitcast"(%0) : (bf16) -> f16
    "func.return"(%1) : (f16) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_maxsi"}> ({
  ^bb0(%arg1: i8):
    %7 = "arith.constant"() <{value = 127 : i8}> : () -> i8
    %8 = "arith.constant"() <{value = -128 : i8}> : () -> i8
    %9 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %10 = "arith.maxsi"(%arg1, %arg1) : (i8, i8) -> i8
    %11 = "arith.maxsi"(%arg1, %7) : (i8, i8) -> i8
    %12 = "arith.maxsi"(%arg1, %8) : (i8, i8) -> i8
    %13 = "arith.maxsi"(%arg1, %9) : (i8, i8) -> i8
    "func.return"(%10, %11, %12, %13) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_maxsi2"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.constant"() <{value = 127 : i8}> : () -> i8
    %1 = "arith.constant"() <{value = -128 : i8}> : () -> i8
    %2 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %3 = "arith.maxsi"(%arg0, %arg0) : (i8, i8) -> i8
    %4 = "arith.maxsi"(%0, %arg0) : (i8, i8) -> i8
    %5 = "arith.maxsi"(%1, %arg0) : (i8, i8) -> i8
    %6 = "arith.maxsi"(%2, %arg0) : (i8, i8) -> i8
    "func.return"(%3, %4, %5, %6) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_maxui"}> ({
  ^bb0(%arg1: i8):
    %7 = "arith.constant"() <{value = -1 : i8}> : () -> i8
    %8 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %9 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %10 = "arith.maxui"(%arg1, %arg1) : (i8, i8) -> i8
    %11 = "arith.maxui"(%arg1, %7) : (i8, i8) -> i8
    %12 = "arith.maxui"(%arg1, %8) : (i8, i8) -> i8
    %13 = "arith.maxui"(%arg1, %9) : (i8, i8) -> i8
    "func.return"(%10, %11, %12, %13) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_maxui2"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.constant"() <{value = -1 : i8}> : () -> i8
    %1 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %2 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %3 = "arith.maxui"(%arg0, %arg0) : (i8, i8) -> i8
    %4 = "arith.maxui"(%0, %arg0) : (i8, i8) -> i8
    %5 = "arith.maxui"(%1, %arg0) : (i8, i8) -> i8
    %6 = "arith.maxui"(%2, %arg0) : (i8, i8) -> i8
    "func.return"(%3, %4, %5, %6) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_minsi"}> ({
  ^bb0(%arg1: i8):
    %7 = "arith.constant"() <{value = 127 : i8}> : () -> i8
    %8 = "arith.constant"() <{value = -128 : i8}> : () -> i8
    %9 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %10 = "arith.minsi"(%arg1, %arg1) : (i8, i8) -> i8
    %11 = "arith.minsi"(%arg1, %7) : (i8, i8) -> i8
    %12 = "arith.minsi"(%arg1, %8) : (i8, i8) -> i8
    %13 = "arith.minsi"(%arg1, %9) : (i8, i8) -> i8
    "func.return"(%10, %11, %12, %13) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_minsi2"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.constant"() <{value = 127 : i8}> : () -> i8
    %1 = "arith.constant"() <{value = -128 : i8}> : () -> i8
    %2 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %3 = "arith.minsi"(%arg0, %arg0) : (i8, i8) -> i8
    %4 = "arith.minsi"(%0, %arg0) : (i8, i8) -> i8
    %5 = "arith.minsi"(%1, %arg0) : (i8, i8) -> i8
    %6 = "arith.minsi"(%2, %arg0) : (i8, i8) -> i8
    "func.return"(%3, %4, %5, %6) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_minui"}> ({
  ^bb0(%arg1: i8):
    %7 = "arith.constant"() <{value = -1 : i8}> : () -> i8
    %8 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %9 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %10 = "arith.minui"(%arg1, %arg1) : (i8, i8) -> i8
    %11 = "arith.minui"(%arg1, %7) : (i8, i8) -> i8
    %12 = "arith.minui"(%arg1, %8) : (i8, i8) -> i8
    %13 = "arith.minui"(%arg1, %9) : (i8, i8) -> i8
    "func.return"(%10, %11, %12, %13) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> (i8, i8, i8, i8), sym_name = "test_minui2"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.constant"() <{value = -1 : i8}> : () -> i8
    %1 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %2 = "arith.constant"() <{value = 42 : i8}> : () -> i8
    %3 = "arith.minui"(%arg0, %arg0) : (i8, i8) -> i8
    %4 = "arith.minui"(%0, %arg0) : (i8, i8) -> i8
    %5 = "arith.minui"(%1, %arg0) : (i8, i8) -> i8
    %6 = "arith.minui"(%2, %arg0) : (i8, i8) -> i8
    "func.return"(%3, %4, %5, %6) : (i8, i8, i8, i8) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32), sym_name = "test_minimumf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0x7F800000 : f32}> : () -> f32
    %2 = "arith.minimumf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %3 = "arith.minimumf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %4 = "arith.minimumf"(%1, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2, %3, %4) : (f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32), sym_name = "test_maximumf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0xFF800000 : f32}> : () -> f32
    %2 = "arith.maximumf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %3 = "arith.maximumf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %4 = "arith.maximumf"(%1, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2, %3, %4) : (f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32, f32), sym_name = "test_minnumf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0x7F800000 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 0x7FC00000 : f32}> : () -> f32
    %3 = "arith.minnumf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %4 = "arith.minnumf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %5 = "arith.minnumf"(%1, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %6 = "arith.minnumf"(%2, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5, %6) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32, f32), sym_name = "test_maxnumf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0xFF800000 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 0x7FC00000 : f32}> : () -> f32
    %3 = "arith.maxnumf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %4 = "arith.maxnumf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %5 = "arith.maxnumf"(%1, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %6 = "arith.maxnumf"(%2, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5, %6) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32, f32), sym_name = "test_addf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = -0.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %3 = "arith.addf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %4 = "arith.addf"(%arg0, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %5 = "arith.addf"(%1, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %6 = "arith.addf"(%2, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5, %6) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f16) -> (f16, f16, f16), sym_name = "test_subf"}> ({
  ^bb0(%arg3: f16):
    %6 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
    %7 = "arith.constant"() <{value = -0.000000e+00 : f16}> : () -> f16
    %8 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %9 = "arith.subf"(%arg3, %6) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    %10 = "arith.subf"(%arg3, %7) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    %11 = "arith.subf"(%6, %8) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    "func.return"(%9, %10, %11) : (f16, f16, f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16) -> f16, sym_name = "test_subf_negzero"}> ({
  ^bb0(%arg2: f16):
    %4 = "arith.constant"() <{value = -0.000000e+00 : f16}> : () -> f16
    %5 = "arith.subf"(%4, %arg2) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    "func.return"(%5) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16) -> f16, sym_name = "test_subf_poszero_no_negf"}> ({
  ^bb0(%arg1: f16):
    %2 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
    %3 = "arith.subf"(%2, %arg1) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    "func.return"(%3) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf32>, sym_name = "test_subf_negzero_splat"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "arith.constant"() <{value = dense<-0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.subf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32, f32), sym_name = "test_mulf"}> ({
  ^bb0(%arg3: f32):
    %7 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %8 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %9 = "arith.mulf"(%8, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %10 = "arith.mulf"(%arg3, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %11 = "arith.mulf"(%7, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %12 = "arith.mulf"(%8, %8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%9, %10, %11, %12) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "test_mulf1"}> ({
  ^bb0(%arg1: f32, %arg2: f32):
    %4 = "arith.negf"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %5 = "arith.negf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %6 = "arith.mulf"(%4, %5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (f32, f32), sym_name = "test_mulf2"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = -0.000000e+00 : f32}> : () -> f32
    %2 = "arith.mulf"(%0, %arg0) <{fastmath = #arith.fastmath<nnan,nsz>}> : (f32, f32) -> f32
    %3 = "arith.mulf"(%1, %arg0) <{fastmath = #arith.fastmath<nnan,nsz>}> : (f32, f32) -> f32
    "func.return"(%2, %3) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f64) -> (f64, f64), sym_name = "test_divf"}> ({
  ^bb0(%arg2: f64):
    %3 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %4 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %5 = "arith.divf"(%arg2, %3) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
    %6 = "arith.divf"(%3, %4) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
    "func.return"(%5, %6) : (f64, f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "test_divf1"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "arith.negf"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "arith.divf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32), sym_name = "test_addf_rounding_mode"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.00000012 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = -0.000000e+00 : f32}> : () -> f32
    %3 = "arith.addf"(%arg0, %2) <{fastmath = #arith.fastmath<none>, roundingmode = 0 : i32}> : (f32, f32) -> f32
    %4 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f32, f32) -> f32
    %5 = "arith.addf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5) : (f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32, f32), sym_name = "test_subf_rounding_mode"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.00000012 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "arith.subf"(%arg0, %2) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    %4 = "arith.subf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f32, f32) -> f32
    %5 = "arith.subf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    %6 = "arith.constant"() <{value = -0.000000e+00 : f32}> : () -> f32
    %7 = "arith.subf"(%6, %arg0) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5, %7) : (f32, f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32), sym_name = "test_mulf_rounding_mode"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.00000012 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %3 = "arith.mulf"(%arg0, %2) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f32, f32) -> f32
    %4 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f32, f32) -> f32
    %5 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5) : (f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (f32, f32, f32), sym_name = "test_divf_rounding_mode"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %3 = "arith.divf"(%arg0, %2) <{fastmath = #arith.fastmath<none>, roundingmode = 3 : i32}> : (f32, f32) -> f32
    %4 = "arith.divf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f32, f32) -> f32
    %5 = "arith.divf"(%0, %1) <{fastmath = #arith.fastmath<none>, roundingmode = 1 : i32}> : (f32, f32) -> f32
    "func.return"(%3, %4, %5) : (f32, f32, f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> index, sym_name = "fold_divui_of_muli_0"}> ({
  ^bb0(%arg10: index, %arg11: index):
    %10 = "arith.muli"(%arg10, %arg11) <{overflowFlags = #arith.overflow<nuw>}> : (index, index) -> index
    %11 = "arith.divui"(%10, %arg10) : (index, index) -> index
    "func.return"(%11) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "fold_divui_of_muli_1"}> ({
  ^bb0(%arg8: index, %arg9: index):
    %8 = "arith.muli"(%arg8, %arg9) <{overflowFlags = #arith.overflow<nuw>}> : (index, index) -> index
    %9 = "arith.divui"(%8, %arg9) : (index, index) -> index
    "func.return"(%9) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "fold_divsi_of_muli_0"}> ({
  ^bb0(%arg6: index, %arg7: index):
    %6 = "arith.muli"(%arg6, %arg7) <{overflowFlags = #arith.overflow<nsw>}> : (index, index) -> index
    %7 = "arith.divsi"(%6, %arg6) : (index, index) -> index
    "func.return"(%7) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "fold_divsi_of_muli_1"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %4 = "arith.muli"(%arg4, %arg5) <{overflowFlags = #arith.overflow<nsw>}> : (index, index) -> index
    %5 = "arith.divsi"(%4, %arg5) : (index, index) -> index
    "func.return"(%5) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "no_fold_divui_of_muli"}> ({
  ^bb0(%arg2: index, %arg3: index):
    %2 = "arith.muli"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %3 = "arith.divui"(%2, %arg2) : (index, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "no_fold_divsi_of_muli"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.muli"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %1 = "arith.divsi"(%0, %arg0) : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (i1, i1, i1, i1), sym_name = "test_cmpf"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 0x7FFFFFFF : f32}> : () -> f32
    %1 = "arith.cmpf"(%0, %arg0) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f32, f32) -> i1
    %2 = "arith.cmpf"(%arg0, %0) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f32, f32) -> i1
    %3 = "arith.cmpf"(%0, %arg0) <{fastmath = #arith.fastmath<none>, predicate = 9 : i64}> : (f32, f32) -> i1
    %4 = "arith.cmpf"(%arg0, %0) <{fastmath = #arith.fastmath<none>, predicate = 9 : i64}> : (f32, f32) -> i1
    "func.return"(%1, %2, %3, %4) : (i1, i1, i1, i1) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "constant_FPtoUI"}> ({
    %5 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %6 = "arith.fptoui"(%5) : (f32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "constant_FPtoUI_splat"}> ({
    %2 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %3 = "vector.broadcast"(%2) : (f32) -> vector<4xf32>
    %4 = "arith.fptoui"(%3) : (vector<4xf32>) -> vector<4xi32>
    "func.return"(%4) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "constant_FPtoUI_vector"}> ({
    %0 = "arith.constant"() <{value = dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.fptoui"(%0) : (vector<4xf32>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "invalid_constant_FPtoUI"}> ({
    %0 = "arith.constant"() <{value = -2.000000e+00 : f32}> : () -> f32
    %1 = "arith.fptoui"(%0) : (f32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "constant_FPtoSI"}> ({
    %5 = "arith.constant"() <{value = -2.000000e+00 : f32}> : () -> f32
    %6 = "arith.fptosi"(%5) : (f32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "constant_FPtoSI_splat"}> ({
    %2 = "arith.constant"() <{value = -2.000000e+00 : f32}> : () -> f32
    %3 = "vector.broadcast"(%2) : (f32) -> vector<4xf32>
    %4 = "arith.fptosi"(%3) : (vector<4xf32>) -> vector<4xi32>
    "func.return"(%4) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "constant_FPtoSI_vector"}> ({
    %0 = "arith.constant"() <{value = dense<[-1.000000e+00, -3.000000e+00, -5.000000e+00, -7.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.fptosi"(%0) : (vector<4xf32>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i8, sym_name = "invalid_constant_FPtoSI"}> ({
    %7 = "arith.constant"() <{value = 2.000000e+10 : f32}> : () -> f32
    %8 = "arith.fptosi"(%7) : (f32) -> i8
    "func.return"(%8) : (i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "constant_SItoFP"}> ({
    %5 = "arith.constant"() <{value = -2 : i32}> : () -> i32
    %6 = "arith.sitofp"(%5) : (i32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "constant_SItoFP_splat"}> ({
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "vector.broadcast"(%2) : (i32) -> vector<4xi32>
    %4 = "arith.sitofp"(%3) : (vector<4xi32>) -> vector<4xf32>
    "func.return"(%4) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "constant_SItoFP_vector"}> ({
    %0 = "arith.constant"() <{value = dense<[1, 3, 5, 7]> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.sitofp"(%0) : (vector<4xi32>) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "constant_UItoFP"}> ({
    %5 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %6 = "arith.uitofp"(%5) : (i32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "constant_UItoFP_splat"}> ({
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "vector.broadcast"(%2) : (i32) -> vector<4xi32>
    %4 = "arith.uitofp"(%3) : (vector<4xi32>) -> vector<4xf32>
    "func.return"(%4) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "constant_UItoFP_vector"}> ({
    %0 = "arith.constant"() <{value = dense<[1, 3, 5, 7]> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.uitofp"(%0) : (vector<4xi32>) -> vector<4xf32>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test1"}> ({
  ^bb0(%arg6: i32):
    %18 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %19 = "arith.uitofp"(%arg6) : (i32) -> f64
    %20 = "arith.cmpf"(%19, %18) <{fastmath = #arith.fastmath<none>, predicate = 5 : i64}> : (f64, f64) -> i1
    "func.return"(%20) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test2"}> ({
  ^bb0(%arg5: i32):
    %15 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %16 = "arith.uitofp"(%arg5) : (i32) -> f64
    %17 = "arith.cmpf"(%16, %15) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f64, f64) -> i1
    "func.return"(%17) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test3"}> ({
  ^bb0(%arg4: i32):
    %12 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %13 = "arith.uitofp"(%arg4) : (i32) -> f64
    %14 = "arith.cmpf"(%13, %12) <{fastmath = #arith.fastmath<none>, predicate = 3 : i64}> : (f64, f64) -> i1
    "func.return"(%14) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test4"}> ({
  ^bb0(%arg3: i32):
    %9 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %10 = "arith.uitofp"(%arg3) : (i32) -> f64
    %11 = "arith.cmpf"(%10, %9) <{fastmath = #arith.fastmath<none>, predicate = 2 : i64}> : (f64, f64) -> i1
    "func.return"(%11) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test5"}> ({
  ^bb0(%arg2: i32):
    %6 = "arith.constant"() <{value = -4.400000e+00 : f64}> : () -> f64
    %7 = "arith.uitofp"(%arg2) : (i32) -> f64
    %8 = "arith.cmpf"(%7, %6) <{fastmath = #arith.fastmath<none>, predicate = 2 : i64}> : (f64, f64) -> i1
    "func.return"(%8) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test6"}> ({
  ^bb0(%arg1: i32):
    %3 = "arith.constant"() <{value = -4.400000e+00 : f64}> : () -> f64
    %4 = "arith.uitofp"(%arg1) : (i32) -> f64
    %5 = "arith.cmpf"(%4, %3) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f64, f64) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i1, sym_name = "test7"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 3.200000e+00 : f64}> : () -> f64
    %1 = "arith.uitofp"(%arg0) : (i32) -> f64
    %2 = "arith.cmpf"(%1, %0) <{fastmath = #arith.fastmath<none>, predicate = 3 : i64}> : (f64, f64) -> i1
    "func.return"(%2) : (i1) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> i64, sym_name = "foldShl"}> ({
    %39 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %40 = "arith.constant"() <{value = 32 : i64}> : () -> i64
    %41 = "arith.shli"(%39, %40) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%41) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShl"}> ({
    %36 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %37 = "arith.constant"() <{value = 132 : i64}> : () -> i64
    %38 = "arith.shli"(%36, %37) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%38) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShl2"}> ({
    %33 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %34 = "arith.constant"() <{value = -32 : i64}> : () -> i64
    %35 = "arith.shli"(%33, %34) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%35) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShl3"}> ({
    %30 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %31 = "arith.constant"() <{value = 64 : i64}> : () -> i64
    %32 = "arith.shli"(%30, %31) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%32) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "foldShru"}> ({
    %27 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %28 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %29 = "arith.shrui"(%27, %28) : (i64, i64) -> i64
    "func.return"(%29) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "foldShru2"}> ({
    %24 = "arith.constant"() <{value = -2 : i64}> : () -> i64
    %25 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %26 = "arith.shrui"(%24, %25) : (i64, i64) -> i64
    "func.return"(%26) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShru"}> ({
    %21 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %22 = "arith.constant"() <{value = 132 : i64}> : () -> i64
    %23 = "arith.shrui"(%21, %22) : (i64, i64) -> i64
    "func.return"(%23) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShru2"}> ({
    %18 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %19 = "arith.constant"() <{value = -32 : i64}> : () -> i64
    %20 = "arith.shrui"(%18, %19) : (i64, i64) -> i64
    "func.return"(%20) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShru3"}> ({
    %15 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %16 = "arith.constant"() <{value = 64 : i64}> : () -> i64
    %17 = "arith.shrui"(%15, %16) : (i64, i64) -> i64
    "func.return"(%17) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "foldShrs"}> ({
    %12 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %13 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %14 = "arith.shrsi"(%12, %13) : (i64, i64) -> i64
    "func.return"(%14) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "foldShrs2"}> ({
    %9 = "arith.constant"() <{value = -2 : i64}> : () -> i64
    %10 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %11 = "arith.shrsi"(%9, %10) : (i64, i64) -> i64
    "func.return"(%11) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShrs"}> ({
    %6 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %7 = "arith.constant"() <{value = 132 : i64}> : () -> i64
    %8 = "arith.shrsi"(%6, %7) : (i64, i64) -> i64
    "func.return"(%8) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShrs2"}> ({
    %3 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = -32 : i64}> : () -> i64
    %5 = "arith.shrsi"(%3, %4) : (i64, i64) -> i64
    "func.return"(%5) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "nofoldShrs3"}> ({
    %0 = "arith.constant"() <{value = 8 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 64 : i64}> : () -> i64
    %2 = "arith.shrsi"(%0, %1) : (i64, i64) -> i64
    "func.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "test_negf"}> ({
    %2 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %3 = "arith.negf"(%2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "test_negf1"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "arith.negf"(%0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "test_flush_denormals_const"}> ({
    %0 = "arith.constant"() <{value = 9.999940e-41 : f32}> : () -> f32
    %1 = "arith.flush_denormals"(%0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "test_flush_denormals_idempotent"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.flush_denormals"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "arith.flush_denormals"(%0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "test_remui"}> ({
    %0 = "arith.constant"() <{value = dense<9> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.constant"() <{value = dense<[1, 3, 5, 7]> : vector<4xi32>}> : () -> vector<4xi32>
    %2 = "arith.remui"(%0, %1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%2) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> vector<4xi32>, sym_name = "test_remui_1"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "arith.constant"() <{value = dense<1> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.remui"(%arg0, %0) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> vector<4xi32>, sym_name = "test_remsi"}> ({
    %0 = "arith.constant"() <{value = dense<9> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.constant"() <{value = dense<[1, 3, 5, 7]> : vector<4xi32>}> : () -> vector<4xi32>
    %2 = "arith.remsi"(%0, %1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%2) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> vector<4xi32>, sym_name = "test_remsi_1"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "arith.constant"() <{value = dense<1> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "arith.remsi"(%arg0, %0) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "test_remf"}> ({
    %8 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %9 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %10 = "arith.remf"(%8, %9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%10) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (f32, f32), sym_name = "test_remf2"}> ({
    %3 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = -2.000000e+00 : f32}> : () -> f32
    %5 = "arith.constant"() <{value = -3.000000e+00 : f32}> : () -> f32
    %6 = "arith.remf"(%3, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %7 = "arith.remf"(%5, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%6, %7) : (f32, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4xf32>, sym_name = "test_remf_vec"}> ({
    %0 = "arith.constant"() <{value = dense<[1.000000e+00, 2.000000e+00, -3.000000e+00, 4.000000e+00]> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.constant"() <{value = dense<2.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %2 = "arith.remf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%2) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "test_andi_not_fold_rhs"}> ({
  ^bb0(%arg1: index):
    %3 = "arith.constant"() <{value = -1 : index}> : () -> index
    %4 = "arith.xori"(%arg1, %3) : (index, index) -> index
    %5 = "arith.andi"(%arg1, %4) : (index, index) -> index
    "func.return"(%5) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> index, sym_name = "test_andi_not_fold_lhs"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = -1 : index}> : () -> index
    %1 = "arith.xori"(%arg0, %0) : (index, index) -> index
    %2 = "arith.andi"(%1, %arg0) : (index, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "test_andi_not_fold_rhs_vec"}> ({
  ^bb0(%arg1: vector<2xi32>):
    %3 = "arith.constant"() <{value = dense<-1> : vector<2xi32>}> : () -> vector<2xi32>
    %4 = "arith.xori"(%arg1, %3) : (vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    %5 = "arith.andi"(%arg1, %4) : (vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    "func.return"(%5) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "test_andi_not_fold_lhs_vec"}> ({
  ^bb0(%arg0: vector<2xi32>):
    %0 = "arith.constant"() <{value = dense<-1> : vector<2xi32>}> : () -> vector<2xi32>
    %1 = "arith.xori"(%arg0, %0) : (vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    %2 = "arith.andi"(%1, %arg0) : (vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    "func.return"(%2) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "xorxor0"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.xori"(%0, %arg1) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "xorxor1"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.xori"(%arg1, %arg0) : (i32, i32) -> i32
    %1 = "arith.xori"(%0, %arg1) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "xorxor2"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.xori"(%arg1, %0) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "xorxor3"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.xori"(%arg1, %arg0) : (i32, i32) -> i32
    %1 = "arith.xori"(%arg1, %0) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "andand0"}> ({
  ^bb0(%arg6: i32, %arg7: i32):
    %6 = "arith.andi"(%arg6, %arg7) : (i32, i32) -> i32
    %7 = "arith.andi"(%arg6, %6) : (i32, i32) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "andand1"}> ({
  ^bb0(%arg4: i32, %arg5: i32):
    %4 = "arith.andi"(%arg4, %arg5) : (i32, i32) -> i32
    %5 = "arith.andi"(%4, %arg4) : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "andand2"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %2 = "arith.andi"(%arg2, %arg3) : (i32, i32) -> i32
    %3 = "arith.andi"(%arg3, %2) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "andand3"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "arith.andi"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "arith.andi"(%0, %arg1) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (i64) -> i32, sym_name = "truncIShrSIToTrunciShrUI"}> ({
  ^bb0(%arg28: i64):
    %107 = "arith.constant"() <{value = 32 : i64}> : () -> i64
    %108 = "arith.shrsi"(%arg28, %107) : (i64, i64) -> i64
    %109 = "arith.trunci"(%108) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
    "func.return"(%109) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i32, sym_name = "truncIShrSIExactToTrunciShrUIExact"}> ({
  ^bb0(%arg27: i64):
    %104 = "arith.constant"() <{value = 32 : i64}> : () -> i64
    %105 = "arith.shrsi"(%arg27, %104) <{isExact}> : (i64, i64) -> i64
    %106 = "arith.trunci"(%105) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
    "func.return"(%106) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i32, sym_name = "truncIShrSIToTrunciShrUIBadShiftAmt1"}> ({
  ^bb0(%arg26: i64):
    %101 = "arith.constant"() <{value = 33 : i64}> : () -> i64
    %102 = "arith.shrsi"(%arg26, %101) : (i64, i64) -> i64
    %103 = "arith.trunci"(%102) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
    "func.return"(%103) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i32, sym_name = "truncIShrSIToTrunciShrUIBadShiftAmt2"}> ({
  ^bb0(%arg25: i64):
    %98 = "arith.constant"() <{value = 31 : i64}> : () -> i64
    %99 = "arith.shrsi"(%arg25, %98) : (i64, i64) -> i64
    %100 = "arith.trunci"(%99) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
    "func.return"(%100) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "foldShli0"}> ({
  ^bb0(%arg24: i64):
    %96 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %97 = "arith.shli"(%arg24, %96) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%97) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "foldShrui0"}> ({
  ^bb0(%arg23: i64):
    %94 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %95 = "arith.shrui"(%arg23, %94) : (i64, i64) -> i64
    "func.return"(%95) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "foldShrsi0"}> ({
  ^bb0(%arg22: i64):
    %92 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %93 = "arith.shrsi"(%arg22, %92) : (i64, i64) -> i64
    "func.return"(%93) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i1, sym_name = "foldOrXor1"}> ({
  ^bb0(%arg21: i1):
    %89 = "arith.constant"() <{value = true}> : () -> i1
    %90 = "arith.xori"(%arg21, %89) : (i1, i1) -> i1
    %91 = "arith.ori"(%arg21, %90) : (i1, i1) -> i1
    "func.return"(%91) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i1, sym_name = "foldOrXor2"}> ({
  ^bb0(%arg20: i1):
    %86 = "arith.constant"() <{value = true}> : () -> i1
    %87 = "arith.xori"(%86, %arg20) : (i1, i1) -> i1
    %88 = "arith.ori"(%arg20, %87) : (i1, i1) -> i1
    "func.return"(%88) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i1, sym_name = "foldOrXor3"}> ({
  ^bb0(%arg19: i1):
    %83 = "arith.constant"() <{value = true}> : () -> i1
    %84 = "arith.xori"(%arg19, %83) : (i1, i1) -> i1
    %85 = "arith.ori"(%84, %arg19) : (i1, i1) -> i1
    "func.return"(%85) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> i1, sym_name = "foldOrXor4"}> ({
  ^bb0(%arg18: i1):
    %80 = "arith.constant"() <{value = true}> : () -> i1
    %81 = "arith.xori"(%80, %arg18) : (i1, i1) -> i1
    %82 = "arith.ori"(%81, %arg18) : (i1, i1) -> i1
    "func.return"(%82) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "foldOrXor5"}> ({
  ^bb0(%arg17: i32):
    %77 = "arith.constant"() <{value = -1 : i32}> : () -> i32
    %78 = "arith.xori"(%arg17, %77) : (i32, i32) -> i32
    %79 = "arith.ori"(%arg17, %78) : (i32, i32) -> i32
    "func.return"(%79) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> index, sym_name = "foldOrXor6"}> ({
  ^bb0(%arg16: index):
    %74 = "arith.constant"() <{value = -1 : index}> : () -> index
    %75 = "arith.xori"(%arg16, %74) : (index, index) -> index
    %76 = "arith.ori"(%arg16, %75) : (index, index) -> index
    "func.return"(%76) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32) -> (i32, i32, i32, i32), sym_name = "selectOfPoison"}> ({
  ^bb0(%arg14: i1, %arg15: i32):
    %67 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %68 = "arith.select"(%arg14, %67, %arg15) : (i1, i32, i32) -> i32
    %69 = "arith.select"(%arg14, %arg15, %67) : (i1, i32, i32) -> i32
    %70 = "arith.constant"() <{value = true}> : () -> i1
    %71 = "arith.constant"() <{value = false}> : () -> i1
    %72 = "arith.select"(%70, %67, %arg15) : (i1, i32, i32) -> i32
    %73 = "arith.select"(%71, %67, %arg15) : (i1, i32, i32) -> i32
    "func.return"(%68, %69, %72, %73) : (i32, i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "addi_poison1"}> ({
  ^bb0(%arg13: i32):
    %65 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %66 = "arith.addi"(%65, %arg13) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%66) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "addi_poison2"}> ({
  ^bb0(%arg12: i32):
    %63 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %64 = "arith.addi"(%arg12, %63) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%64) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "addf_poison1"}> ({
  ^bb0(%arg11: f32):
    %61 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %62 = "arith.addf"(%61, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%62) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "addf_poison2"}> ({
  ^bb0(%arg10: f32):
    %59 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %60 = "arith.addf"(%arg10, %59) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%60) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f32, sym_name = "negf_poison"}> ({
    %57 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    %58 = "arith.negf"(%57) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%58) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "extsi_poison"}> ({
    %55 = "ub.poison"() <{value = #ub.poison}> : () -> i32
    %56 = "arith.extsi"(%55) : (i32) -> i64
    "func.return"(%56) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<i16>, sym_name = "unsignedExtendConstantResource"}> ({
    %53 = "arith.constant"() <{value = dense_resource<blob1> : tensor<i8>}> : () -> tensor<i8>
    %54 = "arith.extui"(%53) : (tensor<i8>) -> tensor<i16>
    "func.return"(%54) : (tensor<i16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (bf16) -> bf16, sym_name = "sequences_fastmath_contract"}> ({
  ^bb0(%arg9: bf16):
    %47 = "arith.extf"(%arg9) <{fastmath = #arith.fastmath<contract>}> : (bf16) -> f32
    %48 = "math.absf"(%47) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %49 = "arith.truncf"(%48) <{fastmath = #arith.fastmath<contract>}> : (f32) -> bf16
    %50 = "arith.extf"(%49) <{fastmath = #arith.fastmath<contract>}> : (bf16) -> f32
    %51 = "math.sin"(%50) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %52 = "arith.truncf"(%51) <{fastmath = #arith.fastmath<contract>}> : (f32) -> bf16
    "func.return"(%52) : (bf16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (bf16) -> bf16, sym_name = "sequences_no_fastmath"}> ({
  ^bb0(%arg8: bf16):
    %41 = "arith.extf"(%arg8) : (bf16) -> f32
    %42 = "math.absf"(%41) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %43 = "arith.truncf"(%42) : (f32) -> bf16
    %44 = "arith.extf"(%43) : (bf16) -> f32
    %45 = "math.sin"(%44) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %46 = "arith.truncf"(%45) : (f32) -> bf16
    "func.return"(%46) : (bf16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "eliminate_cast_to_f16"}> ({
  ^bb0(%arg7: f32):
    %39 = "arith.truncf"(%arg7) <{fastmath = #arith.fastmath<contract>}> : (f32) -> f16
    %40 = "arith.extf"(%39) <{fastmath = #arith.fastmath<contract>}> : (f16) -> f32
    "func.return"(%40) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "eliminate_cast_to_bf16"}> ({
  ^bb0(%arg6: f32):
    %37 = "arith.truncf"(%arg6) <{fastmath = #arith.fastmath<contract>}> : (f32) -> bf16
    %38 = "arith.extf"(%37) <{fastmath = #arith.fastmath<contract>}> : (bf16) -> f32
    "func.return"(%38) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32x32x32xbf16>) -> vector<32x32x32xbf16>, sym_name = "bf16_sin_vector"}> ({
  ^bb0(%arg5: vector<32x32x32xbf16>):
    %31 = "arith.extf"(%arg5) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %32 = "math.absf"(%31) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %33 = "arith.truncf"(%32) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %34 = "arith.extf"(%33) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %35 = "math.sin"(%34) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %36 = "arith.truncf"(%35) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    "func.return"(%36) : (vector<32x32x32xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32x32x32xf16>) -> vector<32x32x32xf16>, sym_name = "f16_sin_vector"}> ({
  ^bb0(%arg4: vector<32x32x32xf16>):
    %25 = "arith.extf"(%arg4) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf16>) -> vector<32x32x32xf32>
    %26 = "math.absf"(%25) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %27 = "arith.truncf"(%26) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf16>
    %28 = "arith.extf"(%27) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf16>) -> vector<32x32x32xf32>
    %29 = "math.sin"(%28) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %30 = "arith.truncf"(%29) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf16>
    "func.return"(%30) : (vector<32x32x32xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32x32x32xbf16>) -> vector<32x32x32xbf16>, sym_name = "bf16_branch_vector"}> ({
  ^bb0(%arg3: vector<32x32x32xbf16>):
    %13 = "arith.extf"(%arg3) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %14 = "math.absf"(%13) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %15 = "arith.truncf"(%14) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %16 = "arith.extf"(%15) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %17 = "math.sin"(%16) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %18 = "arith.truncf"(%17) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %19 = "arith.extf"(%18) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %20 = "math.cos"(%16) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %21 = "arith.truncf"(%20) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %22 = "arith.extf"(%21) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %23 = "arith.addf"(%19, %22) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>, vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %24 = "arith.truncf"(%23) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    "func.return"(%24) : (vector<32x32x32xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32x32x32xbf16>, vector<32x32x32xbf16>, vector<32x32x32xbf16>) -> vector<32x32x32xbf16>, sym_name = "bf16_fma"}> ({
  ^bb0(%arg0: vector<32x32x32xbf16>, %arg1: vector<32x32x32xbf16>, %arg2: vector<32x32x32xbf16>):
    %2 = "arith.extf"(%arg0) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %3 = "math.absf"(%2) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %4 = "arith.truncf"(%3) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %5 = "arith.extf"(%4) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %6 = "math.sin"(%5) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %7 = "arith.truncf"(%6) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    %8 = "arith.extf"(%7) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %9 = "math.fma"(%7, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xbf16>, vector<32x32x32xbf16>, vector<32x32x32xbf16>) -> vector<32x32x32xbf16>
    %10 = "arith.extf"(%9) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xbf16>) -> vector<32x32x32xf32>
    %11 = "arith.addf"(%10, %8) <{fastmath = #arith.fastmath<none>}> : (vector<32x32x32xf32>, vector<32x32x32xf32>) -> vector<32x32x32xf32>
    %12 = "arith.truncf"(%11) <{fastmath = #arith.fastmath<contract>}> : (vector<32x32x32xf32>) -> vector<32x32x32xbf16>
    "func.return"(%12) : (vector<32x32x32xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "unreachable"}> ({
    "func.return"() : () -> ()
  ^bb1:  // pred: ^bb1
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.addi"(%1, %0) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "cf.br"()[^bb1] : () -> ()
  }) : () -> ()
}) : () -> ()

{-#
  dialect_resources: {
    builtin: {
      blob1: "0x08000000010000000000000002000000000000000300000000000000"
    }
  }
#-}
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xi32>) -> tensor<?xi1>, sym_name = "cmpi_dynamic_shape_no_fold"}> ({
  ^bb0(%arg0: tensor<?xi32>):
    %0 = "arith.cmpi"(%arg0, %arg0) <{predicate = 0 : i64}> : (tensor<?xi32>, tensor<?xi32>) -> tensor<?xi1>
    "func.return"(%0) : (tensor<?xi1>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f4E2M1FN, sym_name = "truncf_inf_to_finite_only_no_fold"}> ({
    %0 = "arith.constant"() <{value = 0x7F800000 : f32}> : () -> f32
    %1 = "arith.truncf"(%0) : (f32) -> f4E2M1FN
    "func.return"(%1) : (f4E2M1FN) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f4E2M1FN, sym_name = "truncf_neg_inf_to_finite_only_no_fold"}> ({
    %0 = "arith.constant"() <{value = 0xFF800000 : f32}> : () -> f32
    %1 = "arith.truncf"(%0) : (f32) -> f4E2M1FN
    "func.return"(%1) : (f4E2M1FN) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> f8E5M2, sym_name = "convertf_fold_f8"}> ({
    %0 = "arith.constant"() <{value = 2.000000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %1 = "arith.convertf"(%0) : (f8E4M3FN) -> f8E5M2
    "func.return"(%1) : (f8E5M2) -> ()
  }) : () -> ()
}) : () -> ()
