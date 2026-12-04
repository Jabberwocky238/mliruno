#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Signal a barrier by id. Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Signal barrier with id -1 (all barriers).
/// rocdl.s.barrier.signal id = -1
/// ```
#[mlir::op(
    "rocdl.s.barrier.signal",
    format = "`id` `=` $id attr-dict",
    ods("id" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct BarrierSignalOp<'a> {
    #[attr(int = "i32")]
    pub id: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_barrier_signal_written {
            input: r#"func.func @f() {
  "rocdl.s.barrier.signal"() <{id = 0 : i32}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.s.barrier.signal id = 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.s.barrier.signal"() <{id = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
