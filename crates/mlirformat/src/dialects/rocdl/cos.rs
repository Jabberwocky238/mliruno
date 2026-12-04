#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from rocdl.gen.rs ----

///
/// Note: In the general case, prefer the conventional `arith`, `math`, or `llvm` ops over this.
/// Use this ROCDL-specific operation only when you fully understand its implication and
/// when it is strictly necessary. This op is usually chosen when a small loss in precision is
/// acceptable in exchange for higher execution speed.
///
/// Example:
/// ```mlir
/// %0 = rocdl.cos %a f32 -> f32
/// ```
#[mlir::op(
    "rocdl.cos",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects()
)]
pub struct ROCDLCos<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cos_written {
            input: r#"func.func @f(%a0: f32) {
  %r = "rocdl.cos"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = rocdl.cos %arg0 f32 -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "rocdl.cos"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
