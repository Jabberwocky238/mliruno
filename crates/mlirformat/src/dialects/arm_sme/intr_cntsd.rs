#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sme.intr.cntsd",
    results(res)
)]
pub struct aarch64_sme_cntsd<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_cntsd_accept_0 {
            input: r#"llvm.func @arm_sme_streaming_vl() {
  %svl_d = "arm_sme.intr.cntsd"() : () -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_streaming_vl() {
    %0 = "arm_sme.intr.cntsd"() : () -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_streaming_vl", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arm_sme.intr.cntsd"() : () -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
