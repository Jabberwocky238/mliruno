#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "llvm.invoke",
    custom,
    results(result),
    traits(
        AttrSizedOperandSegments,
        IsTerminator
    ),
    ods(
        "var_callee_type" = C::Type(Some(TypeOf::LlvmFunction)),
        "callee" = C::FlatSymbolRef,
        "branch_weights" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "op_bundle_sizes" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        }
    ),
    types("var_callee_type" = Tp::Dialect("llvm.func"))
)]
pub struct InvokeOp<'a> {
    #[slot(callee_operands_ty)]
    pub callee_operands: Vec<ValueId>,
    #[slot(normal_dest_operands_ty, name = "normalDestOperands")]
    pub normal_dest_operands: Vec<ValueId>,
    #[slot(unwind_dest_operands_ty, name = "unwindDestOperands")]
    pub unwind_dest_operands: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'a>>,
    pub callee: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[attr(name = "CConv", dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'a>,
    pub op_bundle_tags: Option<Attribute<'a>>,
    #[successor(name = "normalDest")]
    pub normal_dest: BlockId,
    #[successor(name = "unwindDest")]
    pub unwind_dest: BlockId,
    pub callee_operands_ty: Vec<Type<'a>>,
    pub normal_dest_operands_ty: Vec<Type<'a>>,
    pub unwind_dest_operands_ty: Vec<Type<'a>>,
    pub op_bundle_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

/// `llvm.invoke cconv? @f(%a) to ^ok(..) unwind ^err(..) vararg(t)? [bundles] {attrs} : (t) -> r`
impl<'a> crate::Parse<'a> for InvokeOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut cconv = None;
        if { p.ws(); p.peek() }.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            cconv = Some(p.ident()?);
        }
        let mut callee_operands = alloc::vec::Vec::new();
        let callee = if { p.ws(); p.peek() } == Some(b'@') {
            Some(p.symbol()?)
        } else {
            callee_operands.push(p.value()?);
            None
        };
        p.expect("(")?;
        callee_operands.extend(p.list(")", crate::Parser::value)?);
        p.expect_lit("to")?;
        let (normal_dest, normal_dest_operands, normal_dest_operands_ty) = LlvmHand::parse_dest(p)?;
        p.expect_lit("unwind")?;
        let (unwind_dest, unwind_dest_operands, unwind_dest_operands_ty) = LlvmHand::parse_dest(p)?;
        let var_callee_type = if p.eat_kw("vararg") {
            p.expect("(")?;
            let t = p.ty()?;
            p.expect(")")?;
            Some(t)
        } else {
            None
        };
        let (op_bundle_operands, op_bundle_operands_ty, bundle_sizes, tags) = LlvmHand::parse_bundles(p)?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let mut callee_operands_ty = alloc::vec::Vec::new();
        if callee.is_none() {
            callee_operands_ty.push(p.ty()?);
            p.expect(",")?;
        }
        let (arg_types, arg_dicts) = LlvmHand::parse_types_with_attrs(p)?;
        callee_operands_ty.extend(arg_types);
        let (result, res_dicts) = LlvmHand::parse_results(p)?;
        if callee_operands_ty.len() != callee_operands.len() {
            return p.err("`llvm.invoke`: a type for each operand");
        }
        dict.push(crate::op::named("op_bundle_sizes", Attribute::dense_i32(&bundle_sizes)));
        if !tags.is_empty() {
            dict.push(crate::op::named("op_bundle_tags", Attribute::Array(tags)));
        }
        if let Some(c) = callee {
            dict.push(crate::op::named("callee", Attribute::SymbolRef(alloc::vec![c.into()])));
        }
        dict.push(crate::op::named("CConv", Attribute::dialect_with("llvm.cconv", cconv.unwrap_or("ccc"))));
        if let Some(t) = var_callee_type {
            dict.push(crate::op::named("var_callee_type", Attribute::Type(t)));
        }
        if let Some(a) = Attribute::dicts(arg_dicts) {
            dict.push(crate::op::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            dict.push(crate::op::named("res_attrs", a));
        }
        let mut op = InvokeOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = InvokeOpParts { callee_operands, normal_dest_operands, unwind_dest_operands, op_bundle_operands, normal_dest, unwind_dest, callee_operands_ty, normal_dest_operands_ty, unwind_dest_operands_ty, op_bundle_operands_ty, result };
        Ok((op, InvokeOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for InvokeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = InvokeOp::parts(p.ssa(), op);
        let (Some(sizes), Some(tags)) = (self.op_bundle_sizes.dense_values(), LlvmHand::bundle_tags(self.op_bundle_tags.as_ref())) else { return p.generic(op) };
        let skip = usize::from(self.callee.is_none());
        if parts.callee_operands.len() < skip {
            return p.generic(op);
        }
        let cconv = self.c_conv.as_ref().and_then(|a| a.case_of("llvm.cconv")).filter(|c| *c != "ccc");
        let attrs = crate::op::visible(p, op, &["callee", "operandSegmentSizes", "CConv", "var_callee_type", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        if let Some(c) = cconv {
            write!(p, "{c} ")?;
        }
        match &self.callee {
            Some(c) => write!(p, "{c}")?,
            None => p.value(parts.callee_operands[0])?,
        }
        p.write_char('(')?;
        p.values(&parts.callee_operands[skip..], ", ")?;
        p.write_str(") to ")?;
        LlvmHand::print_dest(p, parts.normal_dest, &parts.normal_dest_operands, &parts.normal_dest_operands_ty)?;
        p.write_str(" unwind ")?;
        LlvmHand::print_dest(p, parts.unwind_dest, &parts.unwind_dest_operands, &parts.unwind_dest_operands_ty)?;
        if let Some(Attribute::Type(t)) = &self.var_callee_type {
            write!(p, " vararg({t})")?;
        }
        LlvmHand::print_bundles(p, &tags, &sizes, &parts.op_bundle_operands, &parts.op_bundle_operands_ty)?;
        p.attr_dict("", &attrs, &[])?;
        p.write_str(" : ")?;
        if skip == 1 {
            write!(p, "{}, ", parts.callee_operands_ty[0])?;
        }
        LlvmHand::types_with_attrs(p, &parts.callee_operands_ty[skip..], self.arg_attrs.as_ref())?;
        LlvmHand::print_result_types(p, &parts.result, self.res_attrs.as_ref())
    }
}

impl<'a> crate::BranchOpInterface<'a> for InvokeOp<'a> {
    // operand groups: callee's (0), normal destination's (1), unwind destination's (2), bundles' (3)
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, index: u32) -> crate::SuccessorOperands<'a> {
        crate::group_successor(ssa, op, 1 + index as usize)
    }

    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operand_index: u32) -> Option<ValueId> {
        crate::successor_block_argument(self, ssa, op, operand_index)
    }

    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        None
    }

    fn are_types_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept invoke_accept_0 {
            input: r#"llvm.func @foo() -> i8
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @invoke_result(%arg0 : !llvm.ptr) attributes { personality = @__gxx_personality_v0 } {
    %0 = llvm.invoke @foo() to ^bb1 unwind ^bb2 : () -> i8

^bb1:
    llvm.store %0, %arg0 : i8, !llvm.ptr
    llvm.return

^bb2:
    %7 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo() -> i8
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @invoke_result(%arg0: !llvm.ptr) attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.invoke @foo() to ^bb1 unwind ^bb2 : () -> i8
  ^bb1:  // pred: ^bb0
    llvm.store %0, %arg0 : i8, !llvm.ptr
    llvm.return
  ^bb2:  // pred: ^bb0
    %1 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i8 ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invoke_result", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.invoke"()[^bb1, ^bb2] <{CConv = #llvm.cconv<ccc>, callee = @foo, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> i8
  ^bb1:  // pred: ^bb0
    "llvm.store"(%0, %arg0) <{ordering = 0 : i64}> : (i8, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  ^bb2:  // pred: ^bb0
    %1 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_accept_1 {
            input: r#"llvm.func @foo()
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @invoke_phis() -> i32 attributes { personality = @__gxx_personality_v0 } {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.invoke @foo() to ^bb1(%0 : i32) unwind ^bb2 : () -> ()

^bb1(%1 : i32):
    llvm.return %1 : i32

^bb2:
    %2 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    %3 = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^bb1(%3 : i32)
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @invoke_phis() -> i32 attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.invoke @foo() to ^bb1(%0 : i32) unwind ^bb2 : () -> ()
  ^bb1(%1: i32):  // 2 preds: ^bb0, ^bb2
    llvm.return %1 : i32
  ^bb2:  // pred: ^bb0
    %2 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    %3 = llvm.mlir.constant(1 : i32) : i32
    llvm.br ^bb1(%3 : i32)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invoke_phis", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.invoke"(%0)[^bb1, ^bb2] <{CConv = #llvm.cconv<ccc>, callee = @foo, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 1, 0, 0>}> : (i32) -> ()
  ^bb1(%1: i32):  // 2 preds: ^bb0, ^bb2
    "llvm.return"(%1) : (i32) -> ()
  ^bb2:  // pred: ^bb0
    %2 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    %3 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "llvm.br"(%3)[^bb1] : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_accept_2 {
            input: r#"llvm.func @foo()
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @invoke_branch_weights() -> i32 attributes {personality = @__gxx_personality_v0} {
  %0 = llvm.mlir.constant(1 : i32) : i32
  llvm.invoke @foo() to ^bb2 unwind ^bb1 {branch_weights = array<i32 : 42, 99>} : () -> ()
^bb1:  // pred: ^bb0
  %1 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @invoke_branch_weights() -> i32 attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.mlir.constant(1 : i32) : i32
    llvm.invoke @foo() to ^bb2 unwind ^bb1 {branch_weights = array<i32: 42, 99>} : () -> ()
  ^bb1:  // pred: ^bb0
    %1 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invoke_branch_weights", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "llvm.invoke"()[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, branch_weights = array<i32: 42, 99>, callee = @foo, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
  ^bb1:  // pred: ^bb0
    %1 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_cover_0 {
            input: r#"llvm.func @test(%arg0: i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.signext}) attributes {personality = @__gxx_personality_v0} {
  %0 = llvm.mlir.zero : !llvm.ptr
  %1 = llvm.mlir.constant(0 : i16) : i16
  %2 = llvm.invoke @somefunc(%arg0) to ^bb2 unwind ^bb1 : (i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.signext})
^bb1:  // pred: ^bb0
  %3 = llvm.landingpad (catch %0 : !llvm.ptr) : !llvm.struct<(ptr, i32)>
  %4 = llvm.extractvalue %3[0] : !llvm.struct<(ptr, i32)>
  %5 = llvm.call tail @__cxa_begin_catch(%4) : (!llvm.ptr) -> !llvm.ptr
  llvm.call tail @__cxa_end_catch() : () -> ()
  llvm.br ^bb3(%1 : i16)
^bb2:  // pred: ^bb0
  llvm.br ^bb3(%2 : i16)
^bb3(%6: i16):  // 2 preds: ^bb1, ^bb2
  llvm.return %6 : i16
}

llvm.func @somefunc(i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.noundef, llvm.signext})
llvm.func @__gxx_personality_v0(...) -> i32
llvm.func @__cxa_begin_catch(!llvm.ptr) -> !llvm.ptr
llvm.func @__cxa_end_catch()
"#,
            custom: r#"module {
  llvm.func @test(%arg0: i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.signext}) attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.mlir.zero : !llvm.ptr
    %1 = llvm.mlir.constant(0 : i16) : i16
    %2 = llvm.invoke @somefunc(%arg0) to ^bb2 unwind ^bb1 : (i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.signext})
  ^bb1:  // pred: ^bb0
    %3 = llvm.landingpad (catch %0 : !llvm.ptr) : !llvm.struct<(ptr, i32)>
    %4 = llvm.extractvalue %3[0] : !llvm.struct<(ptr, i32)> 
    %5 = llvm.call tail @__cxa_begin_catch(%4) : (!llvm.ptr) -> !llvm.ptr
    llvm.call tail @__cxa_end_catch() : () -> ()
    llvm.br ^bb3(%1 : i16)
  ^bb2:  // pred: ^bb0
    llvm.br ^bb3(%2 : i16)
  ^bb3(%6: i16):  // 2 preds: ^bb1, ^bb2
    llvm.return %6 : i16
  }
  llvm.func @somefunc(i16 {llvm.noundef, llvm.signext}) -> (i16 {llvm.noundef, llvm.signext})
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @__cxa_begin_catch(!llvm.ptr) -> !llvm.ptr
  llvm.func @__cxa_end_catch()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.noundef, llvm.signext}], function_type = !llvm.func<i16 (i16)>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, res_attrs = [{llvm.signext}], sym_name = "test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i16):
    %0 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %1 = "llvm.mlir.constant"() <{value = 0 : i16}> : () -> i16
    %2 = "llvm.invoke"(%arg0)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.noundef, llvm.signext}], callee = @somefunc, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, res_attrs = [{llvm.signext}]}> : (i16) -> i16
  ^bb1:  // pred: ^bb0
    %3 = "llvm.landingpad"(%0) : (!llvm.ptr) -> !llvm.struct<(ptr, i32)>
    %4 = "llvm.extractvalue"(%3) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i32)>) -> !llvm.ptr
    %5 = "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<tail>, callee = @__cxa_begin_catch, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<tail>, callee = @__cxa_end_catch, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.br"(%1)[^bb3] : (i16) -> ()
  ^bb2:  // pred: ^bb0
    "llvm.br"(%2)[^bb3] : (i16) -> ()
  ^bb3(%6: i16):  // 2 preds: ^bb1, ^bb2
    "llvm.return"(%6) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.noundef, llvm.signext}], function_type = !llvm.func<i16 (i16)>, linkage = #llvm.linkage<external>, res_attrs = [{llvm.noundef, llvm.signext}], sym_name = "somefunc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "__cxa_begin_catch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "__cxa_end_catch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_cover_1 {
            input: r#"llvm.func @foo()

llvm.func @call_with_empty_opbundle() {
  llvm.call @foo() [] : () -> ()
  llvm.return
}


llvm.func @call_with_empty_opbundle_operands() {
  llvm.call @foo() ["tag"()] : () -> ()
  llvm.return
}


llvm.func @call_with_opbundle() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(3 : i32) : i32
  llvm.call @foo() ["tag1"(%0, %1 : i32, i32), "tag2"(%2 : i32)] : () -> ()
  llvm.return
}


llvm.func @__gxx_personality_v0(...) -> i32
llvm.func @invoke_with_opbundle() attributes { personality = @__gxx_personality_v0 } {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(3 : i32) : i32
  llvm.invoke @foo() to ^bb2 unwind ^bb1 ["tag1"(%0, %1 : i32, i32), "tag2"(%2 : i32)] : () -> ()

^bb1:
  %3 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.return

^bb2:
  llvm.return
}


llvm.func @call_intrin_with_opbundle(%arg0 : !llvm.ptr) {
  %0 = llvm.mlir.constant(1 : i1) : i1
  %1 = llvm.mlir.constant(16 : i32) : i32
  llvm.call_intrinsic "llvm.assume"(%0) ["align"(%arg0, %1 : !llvm.ptr, i32)] : (i1) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @call_with_empty_opbundle() {
    llvm.call @foo() : () -> ()
    llvm.return
  }
  llvm.func @call_with_empty_opbundle_operands() {
    llvm.call @foo() ["tag"()] : () -> ()
    llvm.return
  }
  llvm.func @call_with_opbundle() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(3 : i32) : i32
    llvm.call @foo() ["tag1"(%0, %1 : i32, i32), "tag2"(%2 : i32)] : () -> ()
    llvm.return
  }
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @invoke_with_opbundle() attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(3 : i32) : i32
    llvm.invoke @foo() to ^bb2 unwind ^bb1 ["tag1"(%0, %1 : i32, i32), "tag2"(%2 : i32)] : () -> ()
  ^bb1:  // pred: ^bb0
    %3 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.return
  ^bb2:  // pred: ^bb0
    llvm.return
  }
  llvm.func @call_intrin_with_opbundle(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(16 : i32) : i32
    llvm.call_intrinsic "llvm.assume"(%0) ["align"(%arg0, %1 : !llvm.ptr, i32)] : (i1) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "call_with_empty_opbundle", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "call_with_empty_opbundle_operands", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32: 0>, op_bundle_tags = ["tag"], operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "call_with_opbundle", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %6 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %7 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %8 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    "llvm.call"(%6, %7, %8) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32: 2, 1>, op_bundle_tags = ["tag1", "tag2"], operandSegmentSizes = array<i32: 0, 3>}> : (i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invoke_with_opbundle", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %4 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    "llvm.invoke"(%2, %3, %4)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, callee = @foo, op_bundle_sizes = array<i32: 2, 1>, op_bundle_tags = ["tag1", "tag2"], operandSegmentSizes = array<i32: 0, 0, 0, 3>}> : (i32, i32, i32) -> ()
  ^bb1:  // pred: ^bb0
    %5 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    "llvm.return"() : () -> ()
  ^bb2:  // pred: ^bb0
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "call_intrin_with_opbundle", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = 16 : i32}> : () -> i32
    "llvm.call_intrinsic"(%0, %arg0, %1) <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.assume", op_bundle_sizes = array<i32: 2>, op_bundle_tags = ["align"], operandSegmentSizes = array<i32: 1, 2>}> : (i1, !llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_variant3_hand_cover_0 {
            input: r#"llvm.func @__gxx_personality_v0(...) -> i32
llvm.func @f(%fp: !llvm.ptr, %x: i32) attributes {personality = @__gxx_personality_v0} {
  llvm.invoke %fp(%x) to ^bb1 unwind ^bb2(%x : i32) : !llvm.ptr, (i32) -> ()
^bb1:
  llvm.return
^bb2(%a: i32):
  %0 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @f(%arg0: !llvm.ptr, %arg1: i32) attributes {personality = @__gxx_personality_v0} {
    llvm.invoke %arg0(%arg1) to ^bb1 unwind ^bb2(%arg1 : i32) : !llvm.ptr, (i32) -> ()
  ^bb1:  // pred: ^bb0
    llvm.return
  ^bb2(%0: i32):  // pred: ^bb0
    %1 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "llvm.invoke"(%arg0, %arg1, %arg1)[^bb1, ^bb2] <{CConv = #llvm.cconv<ccc>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0, 1, 0>}> : (!llvm.ptr, i32, i32) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"() : () -> ()
  ^bb2(%0: i32):  // pred: ^bb0
    %1 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept invoke_variant6_hand_cover_0 {
            input: r#"llvm.func @__gxx_personality_v0(...) -> i32
llvm.func @g(!llvm.ptr, ...)
llvm.func @f(%p: !llvm.ptr, %x: i32) attributes {personality = @__gxx_personality_v0} {
  llvm.invoke @g(%p, %x) to ^bb1 unwind ^bb2 vararg(!llvm.func<void (ptr, ...)>) : (!llvm.ptr, i32) -> ()
^bb1:
  llvm.return
^bb2:
  %0 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @g(!llvm.ptr, ...)
  llvm.func @f(%arg0: !llvm.ptr, %arg1: i32) attributes {personality = @__gxx_personality_v0} {
    llvm.invoke @g(%arg0, %arg1) to ^bb1 unwind ^bb2 vararg(!llvm.func<void (ptr, ...)>) : (!llvm.ptr, i32) -> ()
  ^bb1:  // pred: ^bb0
    llvm.return
  ^bb2:  // pred: ^bb0
    %0 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ...)>, linkage = #llvm.linkage<external>, sym_name = "g", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "llvm.invoke"(%arg0, %arg1)[^bb1, ^bb2] <{CConv = #llvm.cconv<ccc>, callee = @g, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0, 0, 0>, var_callee_type = !llvm.func<void (ptr, ...)>}> : (!llvm.ptr, i32) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"() : () -> ()
  ^bb2:  // pred: ^bb0
    %0 = "llvm.landingpad"() <{cleanup}> : () -> !llvm.struct<(ptr, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for InvokeOp<'a> {}

impl<'a> crate::CallOpInterface<'a> for InvokeOp<'a> {}
