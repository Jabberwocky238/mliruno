#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Available on gfx1200+.
///
/// Example:
/// ```mlir
/// // Signal barrier and check if this wave is first to arrive.
/// %0 = rocdl.s.barrier.signal.isfirst id = 1 -> i1
/// ```
#[mlir::op(
    "rocdl.s.barrier.signal.isfirst",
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
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct BarrierSignalIsfirstOp<'a> {
    #[attr(int = "i32")]
    pub id: Attribute<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_barrier_signal_isfirst_written {
            input: r#"func.func @f() {
  %r = "rocdl.s.barrier.signal.isfirst"() <{id = 0 : i32}> : () -> i1
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = rocdl.s.barrier.signal.isfirst id = 0 -> i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "rocdl.s.barrier.signal.isfirst"() <{id = 0 : i32}> : () -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
