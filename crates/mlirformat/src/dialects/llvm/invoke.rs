use super::*;

use mlircontext::Attr;

use super::common::{parse_bundles, parse_call_keywords, parse_call_sig, parse_callee, parse_vararg, print_bundles, print_call_keywords, print_call_sig, print_vararg};

/// `llvm.invoke cconv? (@f | %fnptr)(args) to ^normal(..) unwind ^unwind(..) vararg(type)? [bundles]? attr-dict : (fnptr-type,)? (arg-types) -> results`。
/// 手写，照 MLIR `InvokeOp::parse` / `print`：间接调用时函数指针是 `callee_operands` 的第一个。
#[mlir::op(
    "llvm.invoke",
    traits(IsTerminator, DenseI32ArrayAttr(branch_weights), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct InvokeOp {
    pub callee_operands: Vec<ValueId>,
    #[name = "normalDestOperands"]
    pub normal_dest_operands: Vec<ValueId>,
    #[name = "unwindDestOperands"]
    pub unwind_dest_operands: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attr>,
    pub callee: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attr>,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attr>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attr,
    pub op_bundle_tags: Option<Attr>,
    #[name = "normalDest"]
    pub normal_dest: BlockId,
    #[name = "unwindDest"]
    pub unwind_dest: BlockId,
    pub result: Vec<Ty>,
}

/// attr-dict 里不写的 property（单独写出或由签名表示）
const INVOKE_ELIDED: [&str; 7] = ["callee", "CConv", "var_callee_type", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"];

impl<'a> IRParse<'a> for InvokeOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (c_conv, _) = parse_call_keywords(p, false)?;
        let (fnptr, callee) = parse_callee(p, ssa)?;
        p.expect("(")?;
        let args = p.values(ssa)?;
        p.expect(")")?;
        if !p.eat_kw("to") {
            return p.err("expected 'to'");
        }
        let (normal_dest, normal_dest_operands) = p.successor_typed_args(ssa)?;
        if !p.eat_kw("unwind") {
            return p.err("expected 'unwind'");
        }
        let (unwind_dest, unwind_dest_operands) = p.successor_typed_args(ssa)?;
        let var_callee_type = parse_vararg(ssa.cfg().interners(), p)?;
        let bundles = parse_bundles(p, ssa)?;
        let dict = p.opt_dict()?;
        let (result, arg_attrs, res_attrs) = parse_call_sig(p, ssa, fnptr, &args)?;
        let mut op = InvokeOp {
            callee_operands: fnptr.into_iter().chain(args).collect(),
            normal_dest_operands,
            unwind_dest_operands,
            op_bundle_operands: bundles.operands,
            var_callee_type,
            callee,
            arg_attrs,
            res_attrs,
            c_conv,
            op_bundle_sizes: bundles.sizes,
            op_bundle_tags: bundles.tags,
            normal_dest,
            unwind_dest,
            result,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for InvokeOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let fnptr = if self.callee.is_none() { self.callee_operands.first().copied() } else { None };
        let args = &self.callee_operands[usize::from(fnptr.is_some())..];
        let callee = match (&self.callee, fnptr) {
            (Some(c), _) => Printer::attr_text(ssa.cfg().interners(), *c),
            (None, Some(f)) => p.value(f),
            (None, None) => String::new(),
        };
        alloc::format!(
            " {}{callee}({}) to {} unwind {}{}{}{}{}",
            print_call_keywords(ssa.cfg().interners(), self.c_conv, None),
            p.values(args),
            p.successor_typed_args(ssa, self.normal_dest, &self.normal_dest_operands),
            p.successor_typed_args(ssa, self.unwind_dest, &self.unwind_dest_operands),
            print_vararg(ssa.cfg().interners(), self.var_callee_type),
            print_bundles(p, ssa, &self.op_bundle_operands, self.op_bundle_sizes, self.op_bundle_tags),
            p.attr_dict(ssa.cfg().interners(), &self.__attrs_with_props(ssa.cfg().interners(), &INVOKE_ELIDED), &[]),
            print_call_sig(ssa, fnptr, args, &self.result, self.arg_attrs, self.res_attrs),
        )
    }
}
