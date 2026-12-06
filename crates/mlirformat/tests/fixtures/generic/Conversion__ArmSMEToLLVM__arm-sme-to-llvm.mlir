"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[16]xi1>, memref<?x?xi8>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i8"}> ({
  ^bb0(%arg0: index, %arg1: vector<[16]xi1>, %arg2: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[16]x[16]xi8>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[16]x[16]xi8>, index, vector<[16]xi1>, memref<?x?xi8>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xi16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xi16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[4]xi1>, memref<?x?xi32>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i32"}> ({
  ^bb0(%arg0: index, %arg1: vector<[4]xi1>, %arg2: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xi32>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xi32>, index, vector<[4]xi1>, memref<?x?xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[2]xi1>, memref<?x?xi64>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i64"}> ({
  ^bb0(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xi64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xi64>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xi64>, index, vector<[2]xi1>, memref<?x?xi64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[1]xi1>, memref<?x?xi128>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i128"}> ({
  ^bb0(%arg0: index, %arg1: vector<[1]xi1>, %arg2: memref<?x?xi128>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[1]x[1]xi128>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[1]x[1]xi128>, index, vector<[1]xi1>, memref<?x?xi128>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xf16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_f16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xf16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xf16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xf16>, index, vector<[8]xi1>, memref<?x?xf16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xbf16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_bf16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xbf16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xbf16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xbf16>, index, vector<[8]xi1>, memref<?x?xbf16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[4]xi1>, memref<?x?xf32>) -> (), sym_name = "arm_sme_store_tile_slice_hor_f32"}> ({
  ^bb0(%arg0: index, %arg1: vector<[4]xi1>, %arg2: memref<?x?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xf32>, index, vector<[4]xi1>, memref<?x?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[2]xi1>, memref<?x?xf64>) -> (), sym_name = "arm_sme_store_tile_slice_hor_f64"}> ({
  ^bb0(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xf64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xf64>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xf64>, index, vector<[2]xi1>, memref<?x?xf64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[16]xi1>, memref<?x?xi8>) -> (), sym_name = "arm_sme_store_tile_slice_ver_i8"}> ({
  ^bb0(%arg0: index, %arg1: vector<[16]xi1>, %arg2: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[16]x[16]xi8>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[16]x[16]xi8>, index, vector<[16]xi1>, memref<?x?xi8>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xi16>) -> (), sym_name = "arm_sme_store_tile_slice_ver_i16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xi16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[4]xi1>, memref<?x?xi32>) -> (), sym_name = "arm_sme_store_tile_slice_ver_i32"}> ({
  ^bb0(%arg0: index, %arg1: vector<[4]xi1>, %arg2: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xi32>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[4]x[4]xi32>, index, vector<[4]xi1>, memref<?x?xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[2]xi1>, memref<?x?xi64>) -> (), sym_name = "arm_sme_store_tile_slice_ver_i64"}> ({
  ^bb0(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xi64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xi64>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[2]x[2]xi64>, index, vector<[2]xi1>, memref<?x?xi64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[1]xi1>, memref<?x?xi128>) -> (), sym_name = "arm_sme_store_tile_slice_ver_i128"}> ({
  ^bb0(%arg0: index, %arg1: vector<[1]xi1>, %arg2: memref<?x?xi128>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[1]x[1]xi128>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[1]x[1]xi128>, index, vector<[1]xi1>, memref<?x?xi128>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xf16>) -> (), sym_name = "arm_sme_store_tile_slice_ver_f16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xf16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xf16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[8]x[8]xf16>, index, vector<[8]xi1>, memref<?x?xf16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[8]xi1>, memref<?x?xbf16>) -> (), sym_name = "arm_sme_store_tile_slice_ver_bf16"}> ({
  ^bb0(%arg0: index, %arg1: vector<[8]xi1>, %arg2: memref<?x?xbf16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xbf16>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[8]x[8]xbf16>, index, vector<[8]xi1>, memref<?x?xbf16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[4]xi1>, memref<?x?xf32>) -> (), sym_name = "arm_sme_store_tile_slice_ver_f32"}> ({
  ^bb0(%arg0: index, %arg1: vector<[4]xi1>, %arg2: memref<?x?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[4]x[4]xf32>, index, vector<[4]xi1>, memref<?x?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[2]xi1>, memref<?x?xf64>) -> (), sym_name = "arm_sme_store_tile_slice_ver_f64"}> ({
  ^bb0(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xf64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xf64>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[2]x[2]xf64>, index, vector<[2]xi1>, memref<?x?xf64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[16]xi8>, sym_name = "arm_sme_extract_tile_slice_i8"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[16]x[16]xi8>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[16]x[16]xi8>, index) -> vector<[16]xi8>
    "func.return"(%1) : (vector<[16]xi8>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[8]xi16>, sym_name = "arm_sme_extract_tile_slice_i16"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xi16>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index) -> vector<[8]xi16>
    "func.return"(%1) : (vector<[8]xi16>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[4]xi32>, sym_name = "arm_sme_extract_tile_slice_i32"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xi32>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xi32>, index) -> vector<[4]xi32>
    "func.return"(%1) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[2]xi64>, sym_name = "arm_sme_extract_tile_slice_i64"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xi64>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xi64>, index) -> vector<[2]xi64>
    "func.return"(%1) : (vector<[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[1]xi128>, sym_name = "arm_sme_extract_tile_slice_i128"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[1]x[1]xi128>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[1]x[1]xi128>, index) -> vector<[1]xi128>
    "func.return"(%1) : (vector<[1]xi128>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[8]xf16>, sym_name = "arm_sme_extract_tile_slice_f16"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xf16>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xf16>, index) -> vector<[8]xf16>
    "func.return"(%1) : (vector<[8]xf16>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[8]xbf16>, sym_name = "arm_sme_extract_tile_slice_bf16"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xbf16>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xbf16>, index) -> vector<[8]xbf16>
    "func.return"(%1) : (vector<[8]xbf16>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[4]xf32>, sym_name = "arm_sme_extract_tile_slice_f32"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xf32>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xf32>, index) -> vector<[4]xf32>
    "func.return"(%1) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[2]xf64>, sym_name = "arm_sme_extract_tile_slice_f64"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xf64>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xf64>, index) -> vector<[2]xf64>
    "func.return"(%1) : (vector<[2]xf64>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[1]xi128>, sym_name = "arm_sme_extract_tile_slice_ver_i128"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[1]x[1]xi128>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<vertical>}> : (vector<[1]x[1]xi128>, index) -> vector<[1]xi128>
    "func.return"(%1) : (vector<[1]xi128>) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_bytes"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<byte>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_half_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<half>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<word>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()
// -----
"builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_double_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<double>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()
