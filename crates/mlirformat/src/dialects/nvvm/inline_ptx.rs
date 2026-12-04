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
#[mlir::op(
    "nvvm.inline_ptx",
    format = "$ptxCode (`ro` `(` $readOnlyArgs^ `:` type($readOnlyArgs) `)`)? (`rw` `(` $readWriteArgs^ `:` type($readWriteArgs) `)`)? (`,` `predicate` `=` $predicate^)? attr-dict (`->` type($writeOnlyArgs)^)?",
    results(write_only_args),
    traits(AttrSizedOperandSegments),
    ods("ptxCode" = C::Str),
    types(
        "readOnlyArgs" = Tp::Not(&Tp::Token),
        "readWriteArgs" = Tp::Not(&Tp::Token),
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "writeOnlyArgs" = Tp::Not(&Tp::Token)
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept inline_ptx_accept_0 {
            input: r#"llvm.func @inline_ptx_preserves_special_register() -> i32 {
  %0 = nvvm.inline_ptx "mov.u32 {$w0}, %laneid;" -> i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @inline_ptx_preserves_special_register() -> i32 {
    %0 = nvvm.inline_ptx "mov.u32 {$w0}, %laneid;" -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "inline_ptx_preserves_special_register", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "nvvm.inline_ptx"() <{operandSegmentSizes = array<i32: 0, 0, 0>, ptxCode = "mov.u32 {$w0}, %laneid;"}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_ptx_accept_1 {
            input: r#"llvm.func @inline_ptx_special_register_trailing_digit() -> i32 {
  %0 = nvvm.inline_ptx "mov.u32 {$w0}, %pm0;" -> i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @inline_ptx_special_register_trailing_digit() -> i32 {
    %0 = nvvm.inline_ptx "mov.u32 {$w0}, %pm0;" -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "inline_ptx_special_register_trailing_digit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "nvvm.inline_ptx"() <{operandSegmentSizes = array<i32: 0, 0, 0>, ptxCode = "mov.u32 {$w0}, %pm0;"}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_ptx_accept_2 {
            input: r#"llvm.func @init_mbarrier(
    %barrier_gen : !llvm.ptr, 
    %barrier : !llvm.ptr<3>, 
    %count : i32, 
    %pred : i1) {
  nvvm.inline_ptx "mbarrier.init.b64 [{$r0}], {$r1};" ro (%barrier_gen, %count : !llvm.ptr, i32)
  nvvm.inline_ptx "mbarrier.init.b64 [{$r0}], {$r1};" ro (%barrier_gen, %count : !llvm.ptr, i32), predicate = %pred
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @init_mbarrier(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i1) {
    nvvm.inline_ptx "mbarrier.init.b64 [{$r0}], {$r1};" ro(%arg0, %arg2 : !llvm.ptr, i32)
    nvvm.inline_ptx "mbarrier.init.b64 [{$r0}], {$r1};" ro(%arg0, %arg2 : !llvm.ptr, i32), predicate = %arg3
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<3>, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i1):
    "nvvm.inline_ptx"(%arg0, %arg2) <{operandSegmentSizes = array<i32: 2, 0, 0>, ptxCode = "mbarrier.init.b64 [{$r0}], {$r1};"}> : (!llvm.ptr, i32) -> ()
    "nvvm.inline_ptx"(%arg0, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 0, 1>, ptxCode = "mbarrier.init.b64 [{$r0}], {$r1};"}> : (!llvm.ptr, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_ptx_cover_0 {
            input: r#"llvm.func @inline_ptx_multi_rw(%a : i32, %b : i32,  %rw_c : f32, %rw_d : f32) -> f32 {
    nvvm.inline_ptx "{.reg .pred p; setp.ge.s32 p, {$r0}, {$r1}; selp.s32 {$rw0}, {$r0},{$r1}, p; selp.s32 {$rw1}, {$r0},{$r1}, p;}"
    ro (%a, %b : i32,i32) 
    rw (%rw_c, %rw_d: f32,f32)
   %r4 = llvm.fadd %rw_c, %rw_d : f32
   llvm.return %r4 : f32
}
"#,
            custom: r#"module {
  llvm.func @inline_ptx_multi_rw(%arg0: i32, %arg1: i32, %arg2: f32, %arg3: f32) -> f32 {
    nvvm.inline_ptx "{.reg .pred p; setp.ge.s32 p, {$r0}, {$r1}; selp.s32 {$rw0}, {$r0},{$r1}, p; selp.s32 {$rw1}, {$r0},{$r1}, p;}" ro(%arg0, %arg1 : i32, i32) rw(%arg2, %arg3 : f32, f32)
    %0 = llvm.fadd %arg2, %arg3 : f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (i32, i32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "inline_ptx_multi_rw", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: f32, %arg3: f32):
    "nvvm.inline_ptx"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 2, 0>, ptxCode = "{.reg .pred p; setp.ge.s32 p, {$r0}, {$r1}; selp.s32 {$rw0}, {$r0},{$r1}, p; selp.s32 {$rw1}, {$r0},{$r1}, p;}"}> : (i32, i32, f32, f32) -> ()
    %0 = "llvm.fadd"(%arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
