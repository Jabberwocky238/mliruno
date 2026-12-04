#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The InlineAsmOp mirrors the underlying LLVM semantics with a notable
/// exception: the embedded `asm_string` is not allowed to define or reference
/// any symbol or any global variable: only the operands of the op may be read,
/// written, or referenced.
/// Attempting to define or reference any symbol or any global behavior is
/// considered undefined behavior at this time.
/// If `tail_call_kind` is used, the operation behaves like the specified
/// tail call kind. The `musttail` kind it's not available for this operation,
/// since it isn't supported by LLVM's inline asm.
#[mlir::op("llvm.inline_asm", format = "(`has_side_effects` $has_side_effects^)? (`is_align_stack` $is_align_stack^)? (`tail_call_kind` `=` $tail_call_kind^)? (`asm_dialect` `=` $asm_dialect^)? (`operand_attrs` `=` $operand_attrs^)? attr-dict $asm_string `,` $constraints $operands `:` functional-type($operands, $res)", results(res), effects(custom), ods("asm_string" = C::Str, "constraints" = C::Str, "has_side_effects" = C::Unit, "is_align_stack" = C::Unit, "asm_dialect" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1]) }))]
pub struct InlineAsmOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub asm_string: Attribute<'a>,
    pub constraints: Attribute<'a>,
    pub has_side_effects: bool,
    pub is_align_stack: bool,
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub asm_dialect: Option<AsmDialect>,
    pub operand_attrs: Option<Attribute<'a>>,
    pub operands_ty: Vec<Type<'a>>,
    pub res: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept inline_asm_accept_0 {
            input: r#"llvm.func @inline_asm_side_effects(%x : i32) {
  llvm.inline_asm "pure inline asm", "r" %x : (i32) -> ()
  llvm.inline_asm has_side_effects "inline asm with side effects", "r" %x : (i32) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @inline_asm_side_effects(%arg0: i32) {
    llvm.inline_asm "pure inline asm", "r" %arg0 : (i32) -> ()
    llvm.inline_asm has_side_effects "inline asm with side effects", "r" %arg0 : (i32) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "inline_asm_side_effects", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "llvm.inline_asm"(%arg0) <{asm_string = "pure inline asm", constraints = "r", tail_call_kind = #llvm.tailcallkind<none>}> : (i32) -> ()
    "llvm.inline_asm"(%arg0) <{asm_string = "inline asm with side effects", constraints = "r", has_side_effects, tail_call_kind = #llvm.tailcallkind<none>}> : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_asm_accept_1 {
            input: r#"module {
  llvm.func @printI64(i64)
  llvm.func @entry()  {
    %c2 = llvm.mlir.constant(-42: i64) :i64
    %val = llvm.inline_asm "xor $0, $0", "=r,r" %c2 :
      (i64) -> i64

    llvm.call @printI64(%val) : (i64) -> ()
    llvm.return
  }
}
"#,
            custom: r#"module {
  llvm.func @printI64(i64)
  llvm.func @entry() {
    %0 = llvm.mlir.constant(-42 : i64) : i64
    %1 = llvm.inline_asm "xor $0, $0", "=r,r" %0 : (i64) -> i64
    llvm.call @printI64(%1) : (i64) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "printI64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "entry", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = -42 : i64}> : () -> i64
    %1 = "llvm.inline_asm"(%0) <{asm_string = "xor $0, $0", constraints = "=r,r", tail_call_kind = #llvm.tailcallkind<none>}> : (i64) -> i64
    "llvm.call"(%1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_asm_accept_2 {
            input: r#"llvm.func @useInlineAsm2(%arg0: !llvm.ptr, %arg1: i64, %arg2: !llvm.ptr, %arg3: i64) {
  %0 = llvm.inline_asm has_side_effects operand_attrs = [
    {elementtype = !llvm.array<16 x i64>}, {}, {elementtype = !llvm.array<16 x i64>},
    {}, {}, {}, {elementtype = !llvm.array<16 x i64>}]
    "ldr x4, [$2], #8   \0A\09ldr x5, [$1]       \0A\09mul x6, x4, $4     \0A\09",
    "=r,=r,=r,=*m,r,*m,0,1,2,*m,~{x4},~{x5},~{x6},~{x7},~{cc}"
    %arg0, %arg1, %arg2, %arg3, %arg0, %arg2, %arg0 :
      (!llvm.ptr, i64, !llvm.ptr, i64, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.struct<(i64, ptr, ptr)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @useInlineAsm2(%arg0: !llvm.ptr, %arg1: i64, %arg2: !llvm.ptr, %arg3: i64) {
    %0 = llvm.inline_asm has_side_effects operand_attrs = [{elementtype = !llvm.array<16 x i64>}, {}, {elementtype = !llvm.array<16 x i64>}, {}, {}, {}, {elementtype = !llvm.array<16 x i64>}] "ldr x4, [$2], #8   \0A\09ldr x5, [$1]       \0A\09mul x6, x4, $4     \0A\09", "=r,=r,=r,=*m,r,*m,0,1,2,*m,~{x4},~{x5},~{x6},~{x7},~{cc}" %arg0, %arg1, %arg2, %arg3, %arg0, %arg2, %arg0 : (!llvm.ptr, i64, !llvm.ptr, i64, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.struct<(i64, ptr, ptr)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64, ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "useInlineAsm2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i64, %arg2: !llvm.ptr, %arg3: i64):
    %0 = "llvm.inline_asm"(%arg0, %arg1, %arg2, %arg3, %arg0, %arg2, %arg0) <{asm_string = "ldr x4, [$2], #8   \0A\09ldr x5, [$1]       \0A\09mul x6, x4, $4     \0A\09", constraints = "=r,=r,=r,=*m,r,*m,0,1,2,*m,~{x4},~{x5},~{x6},~{x7},~{cc}", has_side_effects, operand_attrs = [{elementtype = !llvm.array<16 x i64>}, {}, {elementtype = !llvm.array<16 x i64>}, {}, {}, {}, {elementtype = !llvm.array<16 x i64>}], tail_call_kind = #llvm.tailcallkind<none>}> : (!llvm.ptr, i64, !llvm.ptr, i64, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.struct<(i64, ptr, ptr)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
