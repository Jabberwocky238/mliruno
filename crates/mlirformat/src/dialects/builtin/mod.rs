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
    ops = [ModuleOp, UnrealizedConversionCast]
)]
pub struct BuiltinDialect;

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
    }
}
