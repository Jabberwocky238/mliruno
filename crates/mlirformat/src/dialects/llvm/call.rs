use super::*;

use super::common::{parse_bundles, parse_call_keywords, parse_call_sig, parse_callee, parse_vararg, print_bundles, print_call_keywords, print_call_sig, print_vararg};

/// `llvm.call cconv? tailcallkind? (@f | %fnptr)(args) vararg(type)? [bundles]? attr-dict : (fnptr-type,)? (arg-types) -> results`。
/// 手写，照 MLIR `CallOp::parse` / `print`：间接调用时函数指针是 `callee_operands` 的第一个。
#[mlir::op(
    "llvm.call",
    traits(StrAttr(modular_format), ArrayAttr(nobuiltins), DenseI32ArrayAttr(allocsize), StrAttr(zero_call_used_regs), StrAttr(trap_func_name), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct CallOp {
    pub callee_operands: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'static>>,
    pub callee: Option<Attribute<'static>>,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    #[name = "TailCallKind"]
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attribute<'static>>,
    pub convergent: bool,
    pub no_unwind: bool,
    pub will_return: bool,
    pub noreturn: bool,
    pub returns_twice: bool,
    pub hot: bool,
    pub cold: bool,
    pub noduplicate: bool,
    pub no_caller_saved_registers: bool,
    pub nocallback: bool,
    pub modular_format: Option<Attribute<'static>>,
    pub nobuiltins: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attribute<'static>>,
    pub optsize: bool,
    pub minsize: bool,
    pub builtin: bool,
    pub nobuiltin: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attribute<'static>>,
    pub trap_func_name: Option<Attribute<'static>>,
    pub default_func_attrs: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub result: Vec<Ty>,
}

impl CallOp {
    /// `musttail` 的 `tail_call_kind`
    pub fn musttail() -> Attribute<'static> {
        super::common::dialect_attr("llvm.tailcallkind", "musttail")
    }

    /// 保证的尾调用（`musttail`）：后面紧跟返回，返回的就是它的结果；不能退成普通调用
    pub fn is_musttail(&self) -> bool {
        self.tail_call_kind.as_ref().and_then(|a| super::common::dialect_word(a, "llvm.tailcallkind")) == Some("musttail")
    }
}

/// attr-dict 里不写的 property（单独写出或由签名表示）
const CALL_ELIDED: [&str; 8] = ["callee", "TailCallKind", "var_callee_type", "CConv", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"];

impl<'a> IRParse<'a> for CallOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (c_conv, tail_call_kind) = parse_call_keywords(p, true)?;
        let (fnptr, callee) = parse_callee(p, ssa)?;
        p.expect("(")?;
        let args = p.values(ssa)?;
        p.expect(")")?;
        let var_callee_type = parse_vararg(ssa.interners(), p)?;
        let bundles = parse_bundles(p, ssa)?;
        let dict = p.opt_dict()?;
        let (result, arg_attrs, res_attrs) = parse_call_sig(p, ssa, fnptr, &args)?;
        let mut op = CallOp {
            callee_operands: fnptr.into_iter().chain(args).collect(),
            op_bundle_operands: bundles.operands,
            var_callee_type,
            callee,
            c_conv,
            tail_call_kind,
            op_bundle_sizes: bundles.sizes,
            op_bundle_tags: bundles.tags,
            arg_attrs,
            res_attrs,
            result,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for CallOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let fnptr = if self.callee.is_none() { self.callee_operands.first().copied() } else { None };
        let args = &self.callee_operands[usize::from(fnptr.is_some())..];
        let callee = match (&self.callee, fnptr) {
            (Some(c), _) => alloc::format!("{c}"),
            (None, Some(f)) => p.value(f),
            (None, None) => String::new(),
        };
        alloc::format!(
            " {}{callee}({}){}{}{}{}",
            print_call_keywords(&self.c_conv, Some(&self.tail_call_kind)),
            p.values(args),
            print_vararg(&self.var_callee_type),
            print_bundles(p, ssa, &self.op_bundle_operands, &self.op_bundle_sizes, &self.op_bundle_tags),
            p.attr_dict(&self.__attrs_with_props(ssa.interners(), &CALL_ELIDED), &[]),
            print_call_sig(ssa, fnptr, args, &self.result, &self.arg_attrs, &self.res_attrs),
        )
    }
}
