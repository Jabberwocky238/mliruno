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
#[mlir::op("nvvm.nanosleep", format = "attr-dict $duration", kinds(operands = [K::Integer]))]
pub struct NanosleepOp<'a> {
    #[slot(duration_ty)]
    pub duration: ValueId,
    #[dtype(is = i32)]
    pub duration_ty: Type<'a>,
}
