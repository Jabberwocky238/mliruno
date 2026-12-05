use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::RegionId;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod unrealized_conversion_cast;
pub use unrealized_conversion_cast::*;
mod module;
pub use module::*;

#[mlir::dialect(
    "builtin",
    ops = [
        ModuleOp<'a>,
        UnrealizedConversionCast<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            ModuleOp
        )
    ]
)]
pub enum BuiltinDialect<'a> {}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept builtin_dialect_cover_0 {
            input: r#"// The reduction passes are currently restricted to 'builtin.module'.

func.func private @foo()
"#,
            custom: r#"module {
  func.func private @foo()
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify builtin_rule_cover_0 {
            input: r#"%outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
"builtin.module"() ({
  %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
  "func.func"() <{function_type = () -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept builtin_dialect_cover_1 {
            input: r#"!rich_t = i32
func.func @rich(%rich_c: i1, %x: !rich_t) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %0 = builtin.unrealized_conversion_cast %x : !rich_t to i64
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
  func.func @rich(%arg0: i1, %arg1: i32) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = builtin.unrealized_conversion_cast %arg1 : i32 to i64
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
  "func.func"() <{function_type = (i1, i32) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: i32):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "builtin.unrealized_conversion_cast"(%arg1) : (i32) -> i64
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
