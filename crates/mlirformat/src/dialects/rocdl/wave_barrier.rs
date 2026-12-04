#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a wave-level (subgroup) barrier. Synchronizes lanes within a
/// single wave/wavefront without any memory ordering guarantees.
///
/// Example:
/// ```mlir
/// rocdl.wave.barrier
/// ```
#[mlir::op(
    "rocdl.wave.barrier",
    format = "attr-dict"
)]
pub struct WaveBarrierOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wave_barrier_written {
            input: r#"func.func @f() {
  "rocdl.wave.barrier"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.wave.barrier
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.wave.barrier"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
