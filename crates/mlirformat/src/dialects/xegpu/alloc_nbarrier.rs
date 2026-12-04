#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.alloc_nbarrier`: It allocates a set of named barriers.
///
/// AllocNbarrier is to create a set of named barriers as
/// specified by `nbarrier_num`. Named barriers are workgroup level resources,
///   and are shared by all threads in the workgroup. For example, there are
///   up to 32 barriers (range 0-31) for each XeCore on PVC. A typical use case
///   is that a workgroup is partitioned into N subgroups of threads (N <= 32),
///   and each subgroup coordinating their work with a separate barrier with id
///   range from 0 to N respectively.
#[mlir::op(
    "xegpu.alloc_nbarrier",
    format = "$nbarrier_num attr-dict",
    ods("nbarrier_num" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct AllocNbarrierOp<'a> {
    #[attr(int = "i64")]
    pub nbarrier_num: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloc_nbarrier_written {
            input: r#"func.func @f() {
  "xegpu.alloc_nbarrier"() <{nbarrier_num = 0 : i64}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    xegpu.alloc_nbarrier 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "xegpu.alloc_nbarrier"() <{nbarrier_num = 0 : i64}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
