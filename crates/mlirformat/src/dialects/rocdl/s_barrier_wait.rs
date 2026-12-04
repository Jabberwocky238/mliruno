#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wait on a barrier by id. Available on gfx1200+.
///
/// Example:
/// ```mlir
/// // Wait on barrier with id -1 (all barriers).
/// rocdl.s.barrier.wait id = -1
/// ```
#[mlir::op(
    "rocdl.s.barrier.wait",
    format = "`id` `=` $id attr-dict",
    ods("id" = C::Int {
        width: 16,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct BarrierWaitOp<'a> {
    #[attr(int = "i16")]
    pub id: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_barrier_wait_written {
            input: r#"func.func @f() {
  "rocdl.s.barrier.wait"() <{id = 0 : i16}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.s.barrier.wait id = 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.s.barrier.wait"() <{id = 0 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
