#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.printf`: Device-side printf, as in CUDA or OpenCL, for debugging
///
/// `gpu.printf` takes a literal format string `format` and an arbitrary number of
/// scalar arguments that should be printed.
///
/// The format string is a C-style printf string, subject to any restrictions
/// imposed by one's target platform.
#[mlir::op("gpu.printf", format = "$format attr-dict (`,` $args^ `:` type($args))?", effects(write(op)), ods("format" = C::Str))]
pub struct PrintfOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub format: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
}
