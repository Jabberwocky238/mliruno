#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.rcp.approx.ftz.f",
    format = "$arg attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Float],
        results = [K::Float]
    ),
    types(
        "arg" = Tp::Float(FloatKind::F32),
        "res" = Tp::Float(FloatKind::F32)
    )
)]
pub struct RcpApproxFtzF32Op<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = f32)]
    pub arg_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rcp_approx_ftz_f_written {
            input: r#"func.func @f(%a0: f32) {
  %r = "nvvm.rcp.approx.ftz.f"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = nvvm.rcp.approx.ftz.f %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.rcp.approx.ftz.f"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
