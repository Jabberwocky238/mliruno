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
#[mlir::op(
    "llvm.inline_asm",
    format = "(`has_side_effects` $has_side_effects^)? (`is_align_stack` $is_align_stack^)? (`tail_call_kind` `=` $tail_call_kind^)? (`asm_dialect` `=` $asm_dialect^)? (`operand_attrs` `=` $operand_attrs^)? attr-dict $asm_string `,` $constraints $operands `:` functional-type($operands, $res)",
    results(res),
    effects(custom),
    ods(
        "asm_string" = C::Str,
        "constraints" = C::Str,
        "has_side_effects" = C::Unit,
        "is_align_stack" = C::Unit,
        "asm_dialect" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1
            ])
        }
    )
)]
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


impl<'a> crate::MemoryEffectOpInterface<'a> for InlineAsmOp<'a> {
    /// `InlineAsmOp::getEffects` (LLVMDialect.cpp): with side effects, any memory written and read; else none
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        let _ = (ssa, op);
        if self.has_side_effects { alloc::vec![crate::EffectInstance::on(EffectKind::Write, None), crate::EffectInstance::on(EffectKind::Read, None)] } else { alloc::vec::Vec::new() }
    }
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
        accept inline_asm_cover_0 {
            input: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = distinct[0]<>, description = "The domain">
#alias_scope = #llvm.alias_scope<id = distinct[0]<>, domain = #alias_scope_domain, description = "The domain">
#alias_scope_domain2 = #llvm.alias_scope_domain<id = "domainid", description = "The domain">
#alias_scope2 = #llvm.alias_scope<id = "stringid", domain = #alias_scope_domain2, description = "The domain">
llvm.func @useInlineAsm(%arg0: i32) {
  %0 = llvm.inline_asm "bswap $0", "=r,r" %arg0 : (i32) -> i8

  %1 = llvm.inline_asm "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8

  %2 = llvm.inline_asm has_side_effects "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8

  %3 = llvm.inline_asm is_align_stack "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8

  %5 = llvm.inline_asm "foo", "=r,=r,r" %arg0 : (i32) -> !llvm.struct<(i8, i8)>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @useInlineAsm(%arg0: i32) {
    %0 = llvm.inline_asm "bswap $0", "=r,r" %arg0 : (i32) -> i8
    %1 = llvm.inline_asm "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8
    %2 = llvm.inline_asm has_side_effects "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8
    %3 = llvm.inline_asm is_align_stack "foo", "bar" %arg0, %arg0 : (i32, i32) -> i8
    %4 = llvm.inline_asm "foo", "=r,=r,r" %arg0 : (i32) -> !llvm.struct<(i8, i8)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "useInlineAsm", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.inline_asm"(%arg0) <{asm_string = "bswap $0", constraints = "=r,r", tail_call_kind = #llvm.tailcallkind<none>}> : (i32) -> i8
    %1 = "llvm.inline_asm"(%arg0, %arg0) <{asm_string = "foo", constraints = "bar", tail_call_kind = #llvm.tailcallkind<none>}> : (i32, i32) -> i8
    %2 = "llvm.inline_asm"(%arg0, %arg0) <{asm_string = "foo", constraints = "bar", has_side_effects, tail_call_kind = #llvm.tailcallkind<none>}> : (i32, i32) -> i8
    %3 = "llvm.inline_asm"(%arg0, %arg0) <{asm_string = "foo", constraints = "bar", is_align_stack, tail_call_kind = #llvm.tailcallkind<none>}> : (i32, i32) -> i8
    %4 = "llvm.inline_asm"(%arg0) <{asm_string = "foo", constraints = "=r,=r,r", tail_call_kind = #llvm.tailcallkind<none>}> : (i32) -> !llvm.struct<(i8, i8)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept inline_asm_cover_1 {
            input: r#"#file = #llvm.di_file<"foo.mlir" in "/foo/">
#variable = #llvm.di_local_variable<scope = #file>
#variableAddr = #llvm.di_local_variable<scope = #file>
#label = #llvm.di_label<scope = #file>

func.func @inner_func_inlinable(%ptr : !llvm.ptr) -> i32 {
  %0 = llvm.mlir.constant(42 : i32) : i32
  %stack = llvm.intr.stacksave : !llvm.ptr
  llvm.store %0, %ptr { alignment = 8 } : i32, !llvm.ptr
  %1 = llvm.load %ptr { alignment = 8 } : !llvm.ptr -> i32
  llvm.intr.dbg.value #variable = %0 : i32
  llvm.intr.dbg.declare #variableAddr = %ptr : !llvm.ptr
  llvm.intr.dbg.label #label
  %byte = llvm.mlir.constant(43 : i8) : i8
  %true = llvm.mlir.constant(1 : i1) : i1
  "llvm.intr.memset"(%ptr, %byte, %0) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
  "llvm.intr.memmove"(%ptr, %ptr, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memcpy"(%ptr, %ptr, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  llvm.intr.assume %true : i1
  llvm.fence release
  %2 = llvm.atomicrmw add %ptr, %0 monotonic : !llvm.ptr, i32
  %3 = llvm.cmpxchg %ptr, %0, %1 acq_rel monotonic : !llvm.ptr, i32
  llvm.inline_asm has_side_effects "foo", "bar" : () -> ()
  llvm.cond_br %true, ^bb1, ^bb2
^bb1:
  llvm.unreachable
^bb2:
  llvm.intr.stackrestore %stack : !llvm.ptr
  llvm.call_intrinsic "llvm.x86.sse41.round.ss"() : () -> (vector<8xf32>)
  return %1 : i32
}

func.func @test_inline(%ptr : !llvm.ptr) -> i32 {
  %0 = call @inner_func_inlinable(%ptr) : (!llvm.ptr) -> i32
  return %0 : i32
}
"#,
            custom: r#"#di_file = #llvm.di_file<"foo.mlir" in "/foo/">
#di_label = #llvm.di_label<scope = #di_file>
#di_local_variable = #llvm.di_local_variable<scope = #di_file>
module {
  func.func @inner_func_inlinable(%arg0: !llvm.ptr) -> i32 {
    %0 = llvm.mlir.constant(42 : i32) : i32
    %1 = llvm.intr.stacksave : !llvm.ptr
    llvm.store %0, %arg0 {alignment = 8 : i64} : i32, !llvm.ptr
    %2 = llvm.load %arg0 {alignment = 8 : i64} : !llvm.ptr -> i32
    llvm.intr.dbg.value #di_local_variable = %0 : i32
    llvm.intr.dbg.declare #di_local_variable = %arg0 : !llvm.ptr
    llvm.intr.dbg.label #di_label
    %3 = llvm.mlir.constant(43 : i8) : i8
    %4 = llvm.mlir.constant(true) : i1
    "llvm.intr.memset"(%arg0, %3, %0) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.intr.memmove"(%arg0, %arg0, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy"(%arg0, %arg0, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    llvm.intr.assume %4 : i1
    llvm.fence release
    %5 = llvm.atomicrmw add %arg0, %0 monotonic : !llvm.ptr, i32
    %6 = llvm.cmpxchg %arg0, %0, %2 acq_rel monotonic : !llvm.ptr, i32
    llvm.inline_asm has_side_effects "foo", "bar"  : () -> ()
    llvm.cond_br %4, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.unreachable
  ^bb2:  // pred: ^bb0
    llvm.intr.stackrestore %1 : !llvm.ptr
    %7 = llvm.call_intrinsic "llvm.x86.sse41.round.ss"() : () -> vector<8xf32>
    return %2 : i32
  }
  func.func @test_inline(%arg0: !llvm.ptr) -> i32 {
    %0 = call @inner_func_inlinable(%arg0) : (!llvm.ptr) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#"#di_file = #llvm.di_file<"foo.mlir" in "/foo/">
#di_label = #llvm.di_label<scope = #di_file>
#di_local_variable = #llvm.di_local_variable<scope = #di_file>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "inner_func_inlinable"}> ({
  ^bb0(%arg1: !llvm.ptr):
    %1 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %2 = "llvm.intr.stacksave"() : () -> !llvm.ptr
    "llvm.store"(%1, %arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "llvm.load"(%arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.dbg.value"(%1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (i32) -> ()
    "llvm.intr.dbg.declare"(%arg1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (!llvm.ptr) -> ()
    "llvm.intr.dbg.label"() <{label = #di_label}> : () -> ()
    %4 = "llvm.mlir.constant"() <{value = 43 : i8}> : () -> i8
    %5 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    "llvm.intr.memset"(%arg1, %4, %1) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.intr.memmove"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.assume"(%5) <{op_bundle_sizes = array<i32>}> : (i1) -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    %6 = "llvm.atomicrmw"(%arg1, %1) <{bin_op = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %7 = "llvm.cmpxchg"(%arg1, %1, %3) <{failure_ordering = 2 : i64, success_ordering = 6 : i64}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    "llvm.inline_asm"() <{asm_string = "foo", constraints = "bar", has_side_effects, tail_call_kind = #llvm.tailcallkind<none>}> : () -> ()
    "llvm.cond_br"(%5)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.unreachable"() : () -> ()
  ^bb2:  // pred: ^bb0
    "llvm.intr.stackrestore"(%2) : (!llvm.ptr) -> ()
    %8 = "llvm.call_intrinsic"() <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.x86.sse41.round.ss", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> vector<8xf32>
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "test_inline"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "func.call"(%arg0) <{callee = @inner_func_inlinable}> : (!llvm.ptr) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
