#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.nbarrier_wait`: It waits for a named barrier.
///
/// NbarrierWaitOp signals the hardware which named barrier
/// the current thread is waiting for, such that it can get notified when the
/// named barrier is completed.
#[mlir::op(
    "xegpu.nbarrier_wait",
    format = "$nbarrier attr-dict `:` qualified(type($nbarrier))",
    types("nbarrier" = Tp::Dialect("xegpu.nbarrier"))
)]
pub struct NbarrierWaitOp<'a> {
    #[slot(nbarrier_ty)]
    pub nbarrier: ValueId,
    #[dtype(is = "!xegpu.nbarrier")]
    pub nbarrier_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nbarrier_wait_hand {
            input: r#"gpu.module @m {
  gpu.func @f(%n: !xegpu.nbarrier) {
    xegpu.nbarrier_wait %n : !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.nbarrier) {
      xegpu.nbarrier_wait %arg0 : !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.nbarrier) -> ()}> ({
    ^bb0(%arg0: !xegpu.nbarrier):
      "xegpu.nbarrier_wait"(%arg0) : (!xegpu.nbarrier) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
