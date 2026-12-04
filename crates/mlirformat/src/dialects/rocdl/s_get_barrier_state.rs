#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1200+.
///
/// Example:
/// ```mlir
/// // Query barrier state by id.
/// %0 = rocdl.s.get.barrier.state id = 1 -> i32
/// ```
#[mlir::op(
    "rocdl.s.get.barrier.state",
    format = "`id` `=` $id attr-dict `->` type($res)",
    results(res),
    ods("id" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct GetBarrierStateOp<'a> {
    #[attr(int = "i32")]
    pub id: Attribute<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_get_barrier_state_written {
            input: r#"func.func @f() {
  %r = "rocdl.s.get.barrier.state"() <{id = 0 : i32}> : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = rocdl.s.get.barrier.state id = 0 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "rocdl.s.get.barrier.state"() <{id = 0 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
