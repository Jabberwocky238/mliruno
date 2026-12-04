#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.dbg.value`: Describes how the value relates to a source language variable.
#[mlir::op(
    "llvm.intr.dbg.value",
    custom,
    format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $value `:` qualified(type($value)) attr-dict"
)]
pub struct DbgValueOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "varInfo", dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'a>,
    #[attr(name = "locationExpr", dialect = "llvm.di_expression", default = "<>")]
    pub location_expr: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
}

/// `llvm.intr.dbg.value #var #expr? = %v : t {..}`
impl<'a> crate::Parse<'a> for DbgValueOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let var = p.attr()?;
        let expr = if p.at(b'=') { Attribute::dialect_with("llvm.di_expression", "") } else { p.attr()? };
        let expr = match expr {
            Attribute::Extended { ext, .. } if ext.name == "llvm.di_expression" && ext.body.as_deref().is_none_or(str::is_empty) => crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read("#llvm.di_expression<>", |q| q.attr()).map(|a| a.owned())?,
            e => e,
        };
        p.expect("=")?;
        let value = p.value()?;
        p.expect(":")?;
        let value_ty = p.ty()?;
        let mut dict = p.opt_dict()?;
        dict.push(crate::op::named("varInfo", var));
        dict.push(crate::op::named("locationExpr", expr));
        let mut op = DbgValueOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, DbgValueOp::state(DbgValueOpParts { value, value_ty }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for DbgValueOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = DbgValueOp::parts(p.ssa(), op);
        let expr = self.location_expr.as_ref().filter(|e| alloc::string::ToString::to_string(e) != "#llvm.di_expression<>");
        let attrs = crate::op::visible(p, op, &["varInfo", "locationExpr"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {}", self.var_info)?;
        if let Some(e) = expr {
            write!(p, " {e}")?;
        }
        p.write_str(" = ")?;
        p.value(parts.value)?;
        write!(p, " : {}", parts.value_ty)?;
        p.attr_dict("", &attrs, &[])
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_dbg_value_accept_0 {
            input: r#"#di_basic_type = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32, encoding = DW_ATE_signed>
#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_compile_unit = #llvm.di_compile_unit<
  id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file,
  producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true
>
#void_return = #llvm.di_null_type
#void_type = #llvm.di_subroutine_type<types = #void_return>
#di_subprogram = #llvm.di_subprogram<
  compileUnit = #di_compile_unit, scope = #di_file, name = "func",
  file = #di_file, subprogramFlags = Definition, type = #void_type>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a", file = #di_file, type = #di_basic_type>

#loc = loc("foo.mlir":0:0)

llvm.func @func_without_subprogram(%0 : i32) {
  llvm.intr.dbg.value #di_local_variable = %0 : i32 loc(fused<#di_subprogram>[#loc])
  llvm.return
}
"#,
            custom: r#"#di_basic_type = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32, encoding = DW_ATE_signed>
#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_null_type = #llvm.di_null_type
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "func", file = #di_file, subprogramFlags = Definition, type = #di_subroutine_type>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a", file = #di_file, type = #di_basic_type>
module {
  llvm.func @func_without_subprogram(%arg0: i32) {
    llvm.intr.dbg.value #di_local_variable = %arg0 : i32
    llvm.return
  }
}

"#,
            generic: r#"#di_basic_type = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32, encoding = DW_ATE_signed>
#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_null_type = #llvm.di_null_type
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "func", file = #di_file, subprogramFlags = Definition, type = #di_subroutine_type>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a", file = #di_file, type = #di_basic_type>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "func_without_subprogram", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "llvm.intr.dbg.value"(%arg0) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_dbg_value_accept_1 {
            input: r#"#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_compile_unit = #llvm.di_compile_unit<
  id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file,
  producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true
>
#void_return = #llvm.di_null_type
#void_type = #llvm.di_subroutine_type<types = #void_return>
#di_subprogram = #llvm.di_subprogram<
  compileUnit = #di_compile_unit, scope = #di_file, name = "outer_func",
  file = #di_file, subprogramFlags = "Definition|Optimized",
  type = #void_type
>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a">
#declared_var = #llvm.di_local_variable<scope = #di_subprogram, name = "alloc">
#di_label = #llvm.di_label<scope = #di_subprogram, name = "label", file = #di_file, line = 42>

llvm.func @dbg_intrinsics_with_no_location(%arg0: i32) -> (i32) {
  %allocCount = llvm.mlir.constant(1 : i32) : i32
  %alloc = llvm.alloca %allocCount x i64 : (i32) -> !llvm.ptr
  llvm.intr.dbg.value #di_local_variable = %arg0 : i32
  llvm.intr.dbg.declare #declared_var = %alloc : !llvm.ptr
  llvm.intr.dbg.label #di_label
  llvm.return %arg0 : i32
}
"#,
            custom: r#"#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_null_type = #llvm.di_null_type
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "outer_func", file = #di_file, subprogramFlags = "Definition|Optimized", type = #di_subroutine_type>
#di_label = #llvm.di_label<scope = #di_subprogram, name = "label", file = #di_file, line = 42>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a">
#di_local_variable1 = #llvm.di_local_variable<scope = #di_subprogram, name = "alloc">
module {
  llvm.func @dbg_intrinsics_with_no_location(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x i64 : (i32) -> !llvm.ptr
    llvm.intr.dbg.value #di_local_variable = %arg0 : i32
    llvm.intr.dbg.declare #di_local_variable1 = %1 : !llvm.ptr
    llvm.intr.dbg.label #di_label
    llvm.return %arg0 : i32
  }
}

"#,
            generic: r#"#di_file = #llvm.di_file<"foo.mlir" in "/test/">
#di_null_type = #llvm.di_null_type
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, producer = "MLIR", isOptimized = true, emissionKind = Full, isDebugInfoForProfiling = true>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "outer_func", file = #di_file, subprogramFlags = "Definition|Optimized", type = #di_subroutine_type>
#di_label = #llvm.di_label<scope = #di_subprogram, name = "label", file = #di_file, line = 42>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "a">
#di_local_variable1 = #llvm.di_local_variable<scope = #di_subprogram, name = "alloc">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "dbg_intrinsics_with_no_location", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{elem_type = i64}> : (i32) -> !llvm.ptr
    "llvm.intr.dbg.value"(%arg0) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (i32) -> ()
    "llvm.intr.dbg.declare"(%1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable1}> : (!llvm.ptr) -> ()
    "llvm.intr.dbg.label"() <{label = #di_label}> : () -> ()
    "llvm.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_dbg_value_accept_2 {
            input: r#"#bt = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32>
#file = #llvm.di_file<"debug-info.ll" in "/">
#void_return = #llvm.di_null_type
#void_type = #llvm.di_subroutine_type<types = #void_return>
#cu = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C,
 file = #file, isOptimized = false, emissionKind = Full, isDebugInfoForProfiling = false>
#sp = #llvm.di_subprogram<compileUnit = #cu, scope = #file, name = "test",
 file = #file, subprogramFlags = Definition, type = #void_type>
#var = #llvm.di_local_variable<scope = #sp, name = "string_size", type = #bt, flags = Artificial>
#sty1 = #llvm.di_string_type<tag = DW_TAG_string_type, name = "character(*)",
 sizeInBits = 32, alignInBits = 8, stringLength = #var,
 stringLengthExp = <[DW_OP_push_object_address, DW_OP_plus_uconst(8)]>,
 stringLocationExp = <[DW_OP_push_object_address, DW_OP_deref]>>
#var1 = #llvm.di_local_variable<scope = #sp, name = "str1", type = #sty1>
#sty2 = #llvm.di_string_type<tag = DW_TAG_string_type>
#var2 = #llvm.di_local_variable<scope = #sp, name = "str2", type = #sty2>

llvm.func @string_ty(%arg0: !llvm.ptr) {
  llvm.intr.dbg.value #var1 = %arg0 : !llvm.ptr
  llvm.intr.dbg.value #var2 = %arg0 : !llvm.ptr
  llvm.return
} loc(#loc2)

#loc1 = loc("test.f90":1:1)
#loc2 = loc(fused<#sp>[#loc1])
"#,
            custom: r#"#di_basic_type = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32>
#di_file = #llvm.di_file<"debug-info.ll" in "/">
#di_null_type = #llvm.di_null_type
#di_string_type = #llvm.di_string_type<tag = DW_TAG_string_type>
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, emissionKind = Full>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "test", file = #di_file, subprogramFlags = Definition, type = #di_subroutine_type>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "string_size", type = #di_basic_type, flags = Artificial>
#di_local_variable1 = #llvm.di_local_variable<scope = #di_subprogram, name = "str2", type = #di_string_type>
#di_string_type1 = #llvm.di_string_type<tag = DW_TAG_string_type, name = "character(*)", sizeInBits = 32, alignInBits = 8, stringLength = #di_local_variable, stringLengthExp = <[DW_OP_push_object_address, DW_OP_plus_uconst(8)]>, stringLocationExp = <[DW_OP_push_object_address, DW_OP_deref]>>
#di_local_variable2 = #llvm.di_local_variable<scope = #di_subprogram, name = "str1", type = #di_string_type1>
module {
  llvm.func @string_ty(%arg0: !llvm.ptr) {
    llvm.intr.dbg.value #di_local_variable2 = %arg0 : !llvm.ptr
    llvm.intr.dbg.value #di_local_variable1 = %arg0 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#"#di_basic_type = #llvm.di_basic_type<tag = DW_TAG_base_type, name = "int", sizeInBits = 32>
#di_file = #llvm.di_file<"debug-info.ll" in "/">
#di_null_type = #llvm.di_null_type
#di_string_type = #llvm.di_string_type<tag = DW_TAG_string_type>
#di_compile_unit = #llvm.di_compile_unit<id = distinct[0]<>, sourceLanguage = DW_LANG_C, file = #di_file, emissionKind = Full>
#di_subroutine_type = #llvm.di_subroutine_type<types = #di_null_type>
#di_subprogram = #llvm.di_subprogram<compileUnit = #di_compile_unit, scope = #di_file, name = "test", file = #di_file, subprogramFlags = Definition, type = #di_subroutine_type>
#di_local_variable = #llvm.di_local_variable<scope = #di_subprogram, name = "string_size", type = #di_basic_type, flags = Artificial>
#di_local_variable1 = #llvm.di_local_variable<scope = #di_subprogram, name = "str2", type = #di_string_type>
#di_string_type1 = #llvm.di_string_type<tag = DW_TAG_string_type, name = "character(*)", sizeInBits = 32, alignInBits = 8, stringLength = #di_local_variable, stringLengthExp = <[DW_OP_push_object_address, DW_OP_plus_uconst(8)]>, stringLocationExp = <[DW_OP_push_object_address, DW_OP_deref]>>
#di_local_variable2 = #llvm.di_local_variable<scope = #di_subprogram, name = "str1", type = #di_string_type1>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "string_ty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.intr.dbg.value"(%arg0) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable2}> : (!llvm.ptr) -> ()
    "llvm.intr.dbg.value"(%arg0) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable1}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
