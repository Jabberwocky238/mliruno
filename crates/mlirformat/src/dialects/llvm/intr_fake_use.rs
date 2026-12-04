#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.fake.use",
    format = "$args attr-dict `:` type($args)"
)]
pub struct FakeUseOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_fake_use_written {
            input: r#"func.func @f(%a0: i32) {
  "llvm.intr.fake.use"(%a0) : (i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    llvm.intr.fake.use %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "llvm.intr.fake.use"(%arg0) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_fake_use_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "llvm.intr.fake.use"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    llvm.intr.fake.use  : 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "llvm.intr.fake.use"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
