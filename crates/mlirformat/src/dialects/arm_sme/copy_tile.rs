#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_sme.gen.rs ----

/// `arm_sme.copy_tile`: Copies an SME tile value
///
/// Copies an SME "virtual tile" value to a new SSA value. This operation is
/// primarily intended to be used to normalize the IR prior to tile allocation.
///
/// Example:
///
/// ```mlir
/// %copy = arm_sme.copy_tile %tile : vector<[4]x[4]xf32>
/// ```
#[mlir::op("arm_sme.copy_tile", format = "$tile attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CopyTileOp<'a> {
    #[slot(result)]
    pub tile: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept copy_tile_accept_0 {
            input: r#"func.func @arm_sme_usmops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %reuslt = arm_sme.usmops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %reuslt : vector<[2]x[2]xi64>
}


func.func @arm_sme_copy_tile(%vec: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.copy_tile %vec : vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_usmops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.usmops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
  func.func @arm_sme_copy_tile(%arg0: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.copy_tile %arg0 : vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_usmops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg1: vector<[8]xi16>, %arg2: vector<[8]xi16>):
    %1 = "arm_sme.usmops_4way"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%1) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_copy_tile"}> ({
  ^bb0(%arg0: vector<[4]x[4]xf32>):
    %0 = "arm_sme.copy_tile"(%arg0) : (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
