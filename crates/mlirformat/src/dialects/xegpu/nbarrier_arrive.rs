#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.nbarrier_arrive`: It signals the arrival at the named barrier.
///
/// NbarrierArriveOp signals the hardware (or other threads)
/// that the current thread has produced its data for the consumer threads. When
/// the hardware signalled by `participant_thread_num` threads for the named barrier,
/// it will notify the threads waiting for the named barrier to continue their work.
#[mlir::op(
    "xegpu.nbarrier_arrive",
    format = "$nbarrier attr-dict `:` qualified(type($nbarrier))",
    types("nbarrier" = Tp::Dialect("xegpu.nbarrier"))
)]
pub struct NbarrierArriveOp<'a> {
    #[slot(nbarrier_ty)]
    pub nbarrier: ValueId,
    #[dtype(is = "!xegpu.nbarrier")]
    pub nbarrier_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nbarrier_arrive_hand {
            input: r#"gpu.module @m {
  gpu.func @f(%n: !xegpu.nbarrier) {
    xegpu.nbarrier_arrive %n : !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.nbarrier) {
      xegpu.nbarrier_arrive %arg0 : !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.nbarrier) -> ()}> ({
    ^bb0(%arg0: !xegpu.nbarrier):
      "xegpu.nbarrier_arrive"(%arg0) : (!xegpu.nbarrier) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
