#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.prefetch",
    ods(
        "rw" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "hint" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "cache" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types("addr" = Tp::Dialect("llvm.ptr"))
)]
pub struct Prefetch<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i32")]
    pub rw: Attribute<'a>,
    #[attr(int = "i32")]
    pub hint: Attribute<'a>,
    #[attr(int = "i32")]
    pub cache: Attribute<'a>,
    pub addr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_prefetch_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  "llvm.intr.prefetch"(%a0) <{rw = 0 : i32, hint = 0 : i32, cache = 0 : i32}> : (!llvm.ptr) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    "llvm.intr.prefetch"(%arg0) <{cache = 0 : i32, hint = 0 : i32, rw = 0 : i32}> : (!llvm.ptr) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.intr.prefetch"(%arg0) <{cache = 0 : i32, hint = 0 : i32, rw = 0 : i32}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
