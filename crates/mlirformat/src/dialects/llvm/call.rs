use super::*;

use mlircontext::{Attr, Interners};

use super::common::{parse_bundles, parse_call_keywords, parse_call_sig, parse_callee, parse_vararg, print_bundles, print_call_keywords, print_call_sig, print_vararg};
use crate::traits::LlvmTy;

/// `llvm.call cconv? tailcallkind? (@f | %fnptr)(args) vararg(type)? [bundles]? attr-dict : (fnptr-type,)? (arg-types) -> results`。
/// 手写，照 MLIR `CallOp::parse` / `print`：间接调用时函数指针是 `callee_operands` 的第一个。
#[mlir::op(
    "llvm.call",
    traits(StrAttr(modular_format), ArrayAttr(nobuiltins), DenseI32ArrayAttr(allocsize), StrAttr(zero_call_used_regs), StrAttr(trap_func_name), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct CallOp {
    pub callee_operands: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attr>,
    pub callee: Option<Attr>,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attr>,
    #[name = "TailCallKind"]
    #[attr(dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attr>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attr>,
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
    pub modular_format: Option<Attr>,
    pub nobuiltins: Option<Attr>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attr>,
    pub optsize: bool,
    pub minsize: bool,
    pub builtin: bool,
    pub nobuiltin: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attr>,
    pub trap_func_name: Option<Attr>,
    pub default_func_attrs: Option<Attr>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attr,
    pub op_bundle_tags: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub result: Vec<Ty>,
}

impl CallOp {
    /// `musttail` 的 `tail_call_kind`
    pub fn musttail(itn: &Interners) -> Attr {
        super::common::dialect_attr(itn, "llvm.tailcallkind", "musttail")
    }

    /// 保证的尾调用（`musttail`）：后面紧跟返回，返回的就是它的结果；不能退成普通调用
    pub fn is_musttail(&self, itn: &Interners) -> bool {
        self.tail_call_kind.and_then(|a| LlvmTy::dialect_word(itn, a, "llvm.tailcallkind")) == Some("musttail")
    }
}

/// attr-dict 里不写的 property（单独写出或由签名表示）
const CALL_ELIDED: [&str; 8] = ["callee", "TailCallKind", "var_callee_type", "CConv", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"];

impl<'a> IRParse<'a> for CallOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (c_conv, tail_call_kind) = parse_call_keywords(p, true)?;
        let (fnptr, callee) = parse_callee(p, ssa)?;
        p.expect("(")?;
        let args = p.values(ssa)?;
        p.expect(")")?;
        let var_callee_type = parse_vararg(ssa.cfg().interners(), p)?;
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
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for CallOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let fnptr = if self.callee.is_none() { self.callee_operands.first().copied() } else { None };
        let args = &self.callee_operands[usize::from(fnptr.is_some())..];
        let callee = match (&self.callee, fnptr) {
            (Some(c), _) => Printer::attr_text(ssa.cfg().interners(), *c),
            (None, Some(f)) => p.value(f),
            (None, None) => String::new(),
        };
        alloc::format!(
            " {}{callee}({}){}{}{}{}",
            print_call_keywords(ssa.cfg().interners(), self.c_conv, self.tail_call_kind),
            p.values(args),
            print_vararg(ssa.cfg().interners(), self.var_callee_type),
            print_bundles(p, ssa, &self.op_bundle_operands, self.op_bundle_sizes, self.op_bundle_tags),
            p.attr_dict(ssa.cfg().interners(), &self.__attrs_with_props(ssa.cfg().interners(), &CALL_ELIDED), &[]),
            print_call_sig(ssa, fnptr, args, &self.result, self.arg_attrs, self.res_attrs),
        )
    }
}
