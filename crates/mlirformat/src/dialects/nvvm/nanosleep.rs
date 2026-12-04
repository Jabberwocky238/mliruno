#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.nanosleep`: Suspends the thread for a specified duration.
///
/// The op suspends the thread for a sleep duration approximately close to the
/// delay `$duration`, specified in nanoseconds.
///
/// The sleep duration is approximated, but guaranteed to be in the
/// interval [0, 2*t]. The maximum sleep duration is 1 millisecond.
/// The implementation may reduce the sleep duration for individual threads
/// within a warp such that all sleeping threads in the warp wake up together.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#miscellaneous-instructions-nanosleep)
#[mlir::op(
    "nvvm.nanosleep",
    format = "attr-dict $duration",
    kinds(operands = [K::Integer]),
    types("duration" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct NanosleepOp<'a> {
    #[slot(duration_ty)]
    pub duration: ValueId,
    #[dtype(is = i32)]
    pub duration_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nanosleep_accept_0 {
            input: r#"llvm.func @nanosleep(%duration: i32) {
  nvvm.nanosleep %duration
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nanosleep(%arg0: i32) {
    nvvm.nanosleep %arg0
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "nanosleep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "nvvm.nanosleep"(%arg0) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
