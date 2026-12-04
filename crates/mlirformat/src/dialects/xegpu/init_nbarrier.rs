#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.init_nbarrier`: It assigns a named barrier to the current thread.
///
/// InitNbarrierOp assigns the named barrier with the specified
/// barrier ID (0~31) to the current thread. Multiple threads may bind to the
/// same named barrier, and the `participant_thread_num` specifies the total
/// number of threads associated with the nbarrier. It returns an object of
/// NbarrierType representing the barrier
#[mlir::op(
    "xegpu.init_nbarrier",
    format = "$nbarrier_id `,` $participant_thread_num attr-dict `:` type($nbarrier_id) `,` type($participant_thread_num) `->` qualified(type($result))",
    results(result),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "nbarrier_id" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "participant_thread_num" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "result" = Tp::Dialect("xegpu.nbarrier")
    )
)]
pub struct InitNbarrierOp<'a> {
    #[slot(nbarrier_id_ty)]
    pub nbarrier_id: ValueId,
    #[slot(participant_thread_num_ty)]
    pub participant_thread_num: ValueId,
    #[dtype(is = i8)]
    pub nbarrier_id_ty: Type<'a>,
    #[dtype(is = i8)]
    pub participant_thread_num_ty: Type<'a>,
    #[dtype(is = "!xegpu.nbarrier")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept init_nbarrier_hand {
            input: r#"gpu.module @m {
  gpu.func @f() {
    %a = arith.constant 1 : i8
    %b = arith.constant 16 : i8
    %n = xegpu.init_nbarrier %a, %b : i8, i8 -> !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f() {
      %c1_i8 = arith.constant 1 : i8
      %c16_i8 = arith.constant 16 : i8
      %0 = xegpu.init_nbarrier %c1_i8, %c16_i8 : i8, i8 -> !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i8}> : () -> i8
      %1 = "arith.constant"() <{value = 16 : i8}> : () -> i8
      %2 = "xegpu.init_nbarrier"(%0, %1) : (i8, i8) -> !xegpu.nbarrier
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
