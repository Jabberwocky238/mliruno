#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.set_gpu_launch_threads`: Set number of threads for a given gpu.launch operation
///
/// Overrides the x,y,z threads operands of a given `gpu.launch` operation in-place.
#[mlir::op("transform.xegpu.set_gpu_launch_threads", format = "$target `threads` `=` custom<DynamicIndexList>($threads, $static_threads) attr-dict `:` qualified(type($target, $threads))")]
pub struct SetGPULaunchThreadsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(threads_ty)]
    pub threads: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_threads: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub threads_ty: Vec<Type<'a>>,
}
