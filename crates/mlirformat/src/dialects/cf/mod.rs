use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::BlockId;
use crate::Attribute;
use crate::Dim;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Shaped;
use crate::ShapedKind;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod _syntax;
use _syntax::*;
mod _types;
pub use _types::*;
mod assert;
pub use assert::*;
mod br;
pub use br::*;
mod switch;
pub use switch::*;

#[mlir::dialect(
    "cf",
    ops = [Br, CondBr, Assert, Switch],
    dependents = ["arith"]
)]
pub struct CfDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cf_combined_0 {
            input: r#"func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
  %c0_i32 = arith.constant 0 : i32
  cf.switch %arg0 : i32, [
    default: ^bb1,
    42: ^bb2
  ] {tag = "flag"}
^bb1:
  memref.store %c0_i32, %arg1[] : memref<i32>
  cf.br ^bb3
^bb2:
  memref.store %c0_i32, %arg2[] : memref<i32>
  cf.br ^bb3
^bb3:
  return
}
"#,
            custom: r#"module {
  func.func @test_3_BranchOpInterface_type_1.b(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>) {
    %c0_i32 = arith.constant 0 : i32
    cf.switch %arg0 : i32, [
      default: ^bb1,
      42: ^bb2
    ] {tag = "flag"}
  ^bb1:  // pred: ^bb0
    memref.store %c0_i32, %arg1[] : memref<i32>
    cf.br ^bb3
  ^bb2:  // pred: ^bb0
    memref.store %c0_i32, %arg2[] : memref<i32>
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>, memref<i32>) -> (), sym_name = "test_3_BranchOpInterface_type_1.b"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>, %arg2: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "cf.switch"(%arg0)[^bb1, ^bb2] <{case_operand_segments = array<i32: 0>, case_values = dense<42> : vector<1xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> {tag = "flag"} : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "memref.store"(%0, %arg1) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb2:  // pred: ^bb0
    "memref.store"(%0, %arg2) : (i32, memref<i32>) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb1, ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cf_combined_1 {
            input: r#"func.func private @foo(%arg: f32) -> f32
func.func private @bar(%arg: f32)

func.func @switch_with_fallthrough(%flag: i32, %arg1 : f32, %arg2 : f32) {
  cf.switch %flag : i32, [
    default: ^bb1(%arg1 : f32),
    0: ^bb2(%arg2 : f32),
    1: ^bb3
  ]

^bb1(%arg3 : f32):
  %0 = call @foo(%arg3) : (f32) -> f32
  cf.br ^bb2(%0 : f32)

^bb2(%arg4 : f32):
  call @bar(%arg4) : (f32) -> ()
  cf.br ^bb3

^bb3:
  return
}
"#,
            custom: r#"module {
  func.func private @foo(f32) -> f32
  func.func private @bar(f32)
  func.func @switch_with_fallthrough(%arg0: i32, %arg1: f32, %arg2: f32) {
    cf.switch %arg0 : i32, [
      default: ^bb1(%arg1 : f32),
      0: ^bb2(%arg2 : f32),
      1: ^bb3
    ]
  ^bb1(%0: f32):  // pred: ^bb0
    %1 = call @foo(%0) : (f32) -> f32
    cf.br ^bb2(%1 : f32)
  ^bb2(%2: f32):  // 2 preds: ^bb0, ^bb1
    call @bar(%2) : (f32) -> ()
    cf.br ^bb3
  ^bb3:  // 2 preds: ^bb0, ^bb2
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "bar", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i32, f32, f32) -> (), sym_name = "switch_with_fallthrough"}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: f32):
    "cf.switch"(%arg0, %arg1, %arg2)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 0>, case_values = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (i32, f32, f32) -> ()
  ^bb1(%0: f32):  // pred: ^bb0
    %1 = "func.call"(%0) <{callee = @foo}> : (f32) -> f32
    "cf.br"(%1)[^bb2] : (f32) -> ()
  ^bb2(%2: f32):  // 2 preds: ^bb0, ^bb1
    "func.call"(%2) <{callee = @bar}> : (f32) -> ()
    "cf.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb0, ^bb2
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cf_combined_2 {
            input: r#"func.func @test_switch(%flag: i32, %m0: memref<i32>) {
  %0 = arith.constant {tag = "c0"} 0 : i32
  cf.switch %flag : i32, [
      default: ^a(%0 : i32),
      42: ^b(%0 : i32),
      43: ^c(%0 : i32)
  ]
^a(%a0: i32):
  memref.store %a0, %m0[] {tag_name = "a"} : memref<i32>
  cf.br ^c(%a0 : i32)
^b(%b0: i32):
  memref.store %b0, %m0[] {tag_name = "b"} : memref<i32>
  cf.br ^c(%b0 : i32)
^c(%c0 : i32):
  memref.store %c0, %m0[] {tag_name = "c"} : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @test_switch(%arg0: i32, %arg1: memref<i32>) {
    %c0_i32 = arith.constant {tag = "c0"} 0 : i32
    cf.switch %arg0 : i32, [
      default: ^bb1(%c0_i32 : i32),
      42: ^bb2(%c0_i32 : i32),
      43: ^bb3(%c0_i32 : i32)
    ]
  ^bb1(%0: i32):  // pred: ^bb0
    memref.store %0, %arg1[] {tag_name = "a"} : memref<i32>
    cf.br ^bb3(%0 : i32)
  ^bb2(%1: i32):  // pred: ^bb0
    memref.store %1, %arg1[] {tag_name = "b"} : memref<i32>
    cf.br ^bb3(%1 : i32)
  ^bb3(%2: i32):  // 3 preds: ^bb0, ^bb1, ^bb2
    memref.store %2, %arg1[] {tag_name = "c"} : memref<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<i32>) -> (), sym_name = "test_switch"}> ({
  ^bb0(%arg0: i32, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> {tag = "c0"} : () -> i32
    "cf.switch"(%arg0, %0, %0, %0)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 1>, case_values = dense<[42, 43]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, i32, i32, i32) -> ()
  ^bb1(%1: i32):  // pred: ^bb0
    "memref.store"(%1, %arg1) {tag_name = "a"} : (i32, memref<i32>) -> ()
    "cf.br"(%1)[^bb3] : (i32) -> ()
  ^bb2(%2: i32):  // pred: ^bb0
    "memref.store"(%2, %arg1) {tag_name = "b"} : (i32, memref<i32>) -> ()
    "cf.br"(%2)[^bb3] : (i32) -> ()
  ^bb3(%3: i32):  // 3 preds: ^bb0, ^bb1, ^bb2
    "memref.store"(%3, %arg1) {tag_name = "c"} : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
