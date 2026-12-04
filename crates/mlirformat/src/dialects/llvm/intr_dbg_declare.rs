#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.dbg.declare`: Describes how the address relates to a source language variable.
#[mlir::op(
    "llvm.intr.dbg.declare",
    custom,
    format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $addr `:` qualified(type($addr)) attr-dict",
    types("addr" = Tp::Dialect("llvm.ptr"))
)]
pub struct DbgDeclareOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(name = "varInfo", dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'a>,
    #[attr(name = "locationExpr", dialect = "llvm.di_expression", default = "<>")]
    pub location_expr: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
}

/// `llvm.intr.dbg.declare #var #expr? = %v : t {..}`
impl<'a> crate::Parse<'a> for DbgDeclareOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let var = p.attr()?;
        let expr = if p.at(b'=') { Attribute::dialect_with("llvm.di_expression", "") } else { p.attr()? };
        let expr = match expr {
            Attribute::Extended { ext, .. } if ext.name == "llvm.di_expression" && ext.body.as_deref().is_none_or(str::is_empty) => crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read("#llvm.di_expression<>", |q| q.attr()).map(|a| a.owned())?,
            e => e,
        };
        p.expect("=")?;
        let addr = p.value()?;
        p.expect(":")?;
        let addr_ty = p.ty()?;
        let mut dict = p.opt_dict()?;
        dict.push(crate::op::named("varInfo", var));
        dict.push(crate::op::named("locationExpr", expr));
        let mut op = DbgDeclareOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, DbgDeclareOp::state(DbgDeclareOpParts { addr, addr_ty }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for DbgDeclareOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = DbgDeclareOp::parts(p.ssa(), op);
        let expr = self.location_expr.as_ref().filter(|e| alloc::string::ToString::to_string(e) != "#llvm.di_expression<>");
        let attrs = crate::op::visible(p, op, &["varInfo", "locationExpr"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {}", self.var_info)?;
        if let Some(e) = expr {
            write!(p, " {e}")?;
        }
        p.write_str(" = ")?;
        p.value(parts.addr)?;
        write!(p, " : {}", parts.addr_ty)?;
        p.attr_dict("", &attrs, &[])
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_dbg_declare_accept_0 {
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
    }
}
