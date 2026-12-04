//! The `arm_neon` dialect, as upstream's `ArmNeon.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod intr_bfmmla;
pub use intr_bfmmla::*;
mod intr_sdot;
pub use intr_sdot::*;
mod intr_smmla;
pub use intr_smmla::*;
mod intr_smull;
pub use intr_smull::*;
mod intr_ummla;
pub use intr_ummla::*;
mod intr_usmmla;
pub use intr_usmmla::*;
mod op_2d_sdot;
pub use op_2d_sdot::*;
mod _verify;
pub(crate) use _verify::ArmNeon as Rules;

/// The `arm_neon` dialect.
#[mlircontext::dialect(
    "arm_neon",
    ops = [
        BfmmlaOp<'a>,
        SMullOp<'a>,
        Sdot2dOp<'a>,
        SdotOp<'a>,
        SmmlaOp<'a>,
        UmmlaOp<'a>,
        UsmmlaOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum ArmNeonDialect<'a> {}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_neon_dialect_cover_0 {
            input: r#"func.func @arm_neon_sdot(%a: vector<2xi32>, %b: vector<8xi8>, %c: vector<8xi8>) -> vector<2xi32> {
  %0 = arm_neon.intr.sdot %a, %b, %c : vector<8xi8>, vector<8xi8> to vector<2xi32>
  return %0 : vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_sdot(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>) -> vector<2xi32> {
    %0 = arm_neon.intr.sdot %arg0, %arg1, %arg2 : vector<8xi8>, vector<8xi8> to vector<2xi32>
    return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi32>, vector<8xi8>, vector<8xi8>) -> vector<2xi32>, sym_name = "arm_neon_sdot"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>):
    %0 = "arm_neon.intr.sdot"(%arg0, %arg1, %arg2) : (vector<2xi32>, vector<8xi8>, vector<8xi8>) -> vector<2xi32>
    "func.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_1 {
            input: r#"func.func @arm_neon_smmla(%a: vector<16xi8>,
                          %b: vector<16xi8>,
                          %c: vector<4xi32>) -> vector<4xi32> {
  %0 = arm_neon.intr.smmla %c, %a, %b : vector<16xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_smmla(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>) -> vector<4xi32> {
    %0 = arm_neon.intr.smmla %arg2, %arg0, %arg1 : vector<16xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>, vector<16xi8>, vector<4xi32>) -> vector<4xi32>, sym_name = "arm_neon_smmla"}> ({
  ^bb0(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>):
    %0 = "arm_neon.intr.smmla"(%arg2, %arg0, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_2 {
            input: r#"func.func @arm_neon_ummla(%a: vector<16xi8>,
                          %b: vector<16xi8>,
                          %c: vector<4xi32>) -> vector<4xi32> {
  %0 = arm_neon.intr.ummla %c, %a, %b : vector<16xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_ummla(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>) -> vector<4xi32> {
    %0 = arm_neon.intr.ummla %arg2, %arg0, %arg1 : vector<16xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>, vector<16xi8>, vector<4xi32>) -> vector<4xi32>, sym_name = "arm_neon_ummla"}> ({
  ^bb0(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>):
    %0 = "arm_neon.intr.ummla"(%arg2, %arg0, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_3 {
            input: r#"func.func @arm_neon_usmmla(%a: vector<16xi8>,
                            %b: vector<16xi8>,
                            %c: vector<4xi32>) -> vector<4xi32> {
  %0 = arm_neon.intr.usmmla %c, %a, %b : vector<16xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_usmmla(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>) -> vector<4xi32> {
    %0 = arm_neon.intr.usmmla %arg2, %arg0, %arg1 : vector<16xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi8>, vector<16xi8>, vector<4xi32>) -> vector<4xi32>, sym_name = "arm_neon_usmmla"}> ({
  ^bb0(%arg0: vector<16xi8>, %arg1: vector<16xi8>, %arg2: vector<4xi32>):
    %0 = "arm_neon.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_4 {
            input: r#"func.func @arm_neon_bfmmla(%a: vector<8xbf16>,
                           %b: vector<8xbf16>,
                           %c: vector<4xf32>) -> vector<4xf32> {
  %0 = arm_neon.intr.bfmmla %c, %a, %b : vector<8xbf16> to vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_bfmmla(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = arm_neon.intr.bfmmla %arg2, %arg0, %arg1 : vector<8xbf16> to vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>, sym_name = "arm_neon_bfmmla"}> ({
  ^bb0(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>):
    %0 = "arm_neon.intr.bfmmla"(%arg2, %arg0, %arg1) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_5 {
            input: r#"func.func @arm_neon_sdot2d_4x4_i8i8(%a: vector<4xi32>, %b: vector<4x4xi8>, %c: vector<4x4xi8>) -> vector<4xi32> {
  %0 = arm_neon.2d.sdot %a, %b, %c : vector<4x4xi8>, vector<4x4xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}

func.func @arm_neon_sdot2d_2x4_i8i8(%a: vector<2xi32>, %b: vector<2x4xi8>, %c: vector<2x4xi8>) -> vector<2xi32> {
  %0 = arm_neon.2d.sdot %a, %b, %c : vector<2x4xi8>, vector<2x4xi8> to vector<2xi32>
  return %0 : vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_sdot2d_4x4_i8i8(%arg0: vector<4xi32>, %arg1: vector<4x4xi8>, %arg2: vector<4x4xi8>) -> vector<4xi32> {
    %0 = arm_neon.2d.sdot %arg0, %arg1, %arg2 : vector<4x4xi8>, vector<4x4xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @arm_neon_sdot2d_2x4_i8i8(%arg0: vector<2xi32>, %arg1: vector<2x4xi8>, %arg2: vector<2x4xi8>) -> vector<2xi32> {
    %0 = arm_neon.2d.sdot %arg0, %arg1, %arg2 : vector<2x4xi8>, vector<2x4xi8> to vector<2xi32>
    return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4x4xi8>, vector<4x4xi8>) -> vector<4xi32>, sym_name = "arm_neon_sdot2d_4x4_i8i8"}> ({
  ^bb0(%arg3: vector<4xi32>, %arg4: vector<4x4xi8>, %arg5: vector<4x4xi8>):
    %1 = "arm_neon.2d.sdot"(%arg3, %arg4, %arg5) : (vector<4xi32>, vector<4x4xi8>, vector<4x4xi8>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>, vector<2x4xi8>, vector<2x4xi8>) -> vector<2xi32>, sym_name = "arm_neon_sdot2d_2x4_i8i8"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<2x4xi8>, %arg2: vector<2x4xi8>):
    %0 = "arm_neon.2d.sdot"(%arg0, %arg1, %arg2) : (vector<2xi32>, vector<2x4xi8>, vector<2x4xi8>) -> vector<2xi32>
    "func.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_6 {
            input: r#"func.func @arm_neon_smull(%a: vector<8xi8>, %b: vector<8xi8>)
    -> (vector<8xi16>, vector<4xi32>, vector<2xi64>) {
  %0 = arm_neon.intr.smull %a, %b : vector<8xi8> to vector<8xi16>
  %00 = vector.extract_strided_slice %0 {offsets = [3], sizes = [4], strides = [1]}:
    vector<8xi16> to vector<4xi16>

  %1 = arm_neon.intr.smull %00, %00 : vector<4xi16> to vector<4xi32>
  %11 = vector.extract_strided_slice %1 {offsets = [1], sizes = [2], strides = [1]}:
    vector<4xi32> to vector<2xi32>

  %2 = arm_neon.intr.smull %11, %11 : vector<2xi32> to vector<2xi64>

  return %0, %1, %2 : vector<8xi16>, vector<4xi32>, vector<2xi64>
}
"#,
            custom: r#"module {
  func.func @arm_neon_smull(%arg0: vector<8xi8>, %arg1: vector<8xi8>) -> (vector<8xi16>, vector<4xi32>, vector<2xi64>) {
    %0 = arm_neon.intr.smull %arg0, %arg1 : vector<8xi8> to vector<8xi16>
    %1 = vector.extract_strided_slice %0 {offsets = [3], sizes = [4], strides = [1]} : vector<8xi16> to vector<4xi16>
    %2 = arm_neon.intr.smull %1, %1 : vector<4xi16> to vector<4xi32>
    %3 = vector.extract_strided_slice %2 {offsets = [1], sizes = [2], strides = [1]} : vector<4xi32> to vector<2xi32>
    %4 = arm_neon.intr.smull %3, %3 : vector<2xi32> to vector<2xi64>
    return %0, %2, %4 : vector<8xi16>, vector<4xi32>, vector<2xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xi8>, vector<8xi8>) -> (vector<8xi16>, vector<4xi32>, vector<2xi64>), sym_name = "arm_neon_smull"}> ({
  ^bb0(%arg0: vector<8xi8>, %arg1: vector<8xi8>):
    %0 = "arm_neon.intr.smull"(%arg0, %arg1) : (vector<8xi8>, vector<8xi8>) -> vector<8xi16>
    %1 = "vector.extract_strided_slice"(%0) <{offsets = [3], sizes = [4], strides = [1]}> : (vector<8xi16>) -> vector<4xi16>
    %2 = "arm_neon.intr.smull"(%1, %1) : (vector<4xi16>, vector<4xi16>) -> vector<4xi32>
    %3 = "vector.extract_strided_slice"(%2) <{offsets = [1], sizes = [2], strides = [1]}> : (vector<4xi32>) -> vector<2xi32>
    %4 = "arm_neon.intr.smull"(%3, %3) : (vector<2xi32>, vector<2xi32>) -> vector<2xi64>
    "func.return"(%0, %2, %4) : (vector<8xi16>, vector<4xi32>, vector<2xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_neon_dialect_cover_7 {
            input: r#"!rich_t = vector<8xbf16>
func.func @rich(%rich_c: i1, %a: !rich_t,
                           %b: vector<8xbf16>,
                           %c: vector<4xf32>) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %0 = arm_neon.intr.bfmmla %c, %a, %b : vector<8xbf16> to vector<4xf32>
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  func.func @rich(%arg0: i1, %arg1: vector<8xbf16>, %arg2: vector<8xbf16>, %arg3: vector<4xf32>) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = arm_neon.intr.bfmmla %arg3, %arg1, %arg2 : vector<8xbf16> to vector<4xf32>
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: vector<8xbf16>, %arg2: vector<8xbf16>, %arg3: vector<4xf32>):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "arm_neon.intr.bfmmla"(%arg3, %arg1, %arg2) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
