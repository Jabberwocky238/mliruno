#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.aggr.smem.size",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        NVVMRequiresSM = [900]
    ),
    effects(),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct AggrSmemSize<'a> {
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept read_ptx_sreg_aggr_smem_size_written {
            input: r#"func.func @f() {
  %r = "nvvm.read.ptx.sreg.aggr.smem.size"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = nvvm.read.ptx.sreg.aggr.smem.size : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "nvvm.read.ptx.sreg.aggr.smem.size"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
