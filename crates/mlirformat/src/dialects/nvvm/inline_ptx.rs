#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.inline_ptx`: Inline PTX Op
///
/// This op allows using PTX directly within the NVVM
/// dialect, while greatly simplifying llvm.inline_asm generation. It
/// automatically handles register size selection and sets the correct
/// read/write access for each operand. The operation leverages the
/// `BasicPtxBuilderInterface` to abstract away low-level details of
/// PTX assembly formatting.
///
/// The `predicate` attribute is used to specify a predicate for the
/// PTX instruction.
///
/// Example 1: Read-only Parameters
/// ```mlir
/// nvvm.inline_ptx "mbarrier.init.b64 [$0], $1;" (%barrier_gen, %count) : !llvm.ptr, i32
///
/// // Lowers to:
/// llvm.inline_asm has_side_effects asm_dialect = att
///   "mbarrier.init.b64 [$0], $1;", "l,r" %arg0, %arg2 : (!llvm.ptr, i32) -> ()
/// ```
///
/// Example 2: Read-only and Write-only Parameters
/// ```mlir
/// %0 = nvvm.inline_ptx "ex2.approx.ftz.f32 $0, $1;" (%input) : f32 -> f32
///
/// // Lowers to:
/// %0 = llvm.inline_asm has_side_effects asm_dialect = att
///   "ex2.approx.ftz.f32 $0, $1;", "=f,f" %arg0 : (f32) -> f32
/// ```
///
/// Example 3: Predicate Usage
/// ```mlir
/// nvvm.inline_ptx "mbarrier.init.b64 [$0], $1;" (%barrier_gen, %count),
///   predicate = %pred : !llvm.ptr, i32, i1
///
/// // Lowers to:
/// llvm.inline_asm has_side_effects asm_dialect = att
///   "@$2 mbarrier.init.b64 [$0], $1;", "l,r,b" %arg0, %arg2, %arg3
///   : (!llvm.ptr, i32, i1) -> ()
/// ```
#[mlir::op("nvvm.inline_ptx", format = "$ptxCode ( `ro` `(` $readOnlyArgs^ `:` type($readOnlyArgs) `)` )? ( `rw` `(` $readWriteArgs^ `:` type($readWriteArgs) `)` )? (`,` `predicate` `=` $predicate^)? attr-dict ( `->` type($writeOnlyArgs)^)?", results(write_only_args), traits(AttrSizedOperandSegments), ods("ptxCode" = C::Str))]
pub struct InlinePtxOp<'a> {
    #[slot(read_only_args_ty, name = "readOnlyArgs")]
    pub read_only_args: Vec<ValueId>,
    #[slot(read_write_args_ty, name = "readWriteArgs")]
    pub read_write_args: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(name = "ptxCode")]
    pub ptx_code: Attribute<'a>,
    pub read_only_args_ty: Vec<Type<'a>>,
    pub read_write_args_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    #[dtype(name = "writeOnlyArgs")]
    pub write_only_args: Vec<Type<'a>>,
}
