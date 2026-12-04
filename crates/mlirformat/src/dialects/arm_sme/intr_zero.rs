#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "arm_sme.intr.zero",
    ods("tile_mask" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct aarch64_sme_zero<'a> {
    #[attr(int = "i32")]
    pub tile_mask: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_zero_accept_0 {
            input: r#"llvm.func @arm_sme_zero() {
  "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_zero() {
    "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
