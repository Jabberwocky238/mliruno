use super::*;

use super::common::{parse_bundles, parse_call_sig, print_bundles, print_call_sig};

/// `llvm.call_intrinsic "name"(args) [bundles]? attr-dict : (arg-types) -> results`。手写，照 MLIR `CallIntrinsicOp::parse` / `print`。
#[mlir::op(
    "llvm.call_intrinsic",
    traits(AttrSizedOperandSegments, StrAttr(intrin), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct CallIntrinsicOp {
    pub args: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub intrin: Attribute<'static>,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for CallIntrinsicOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let intrin = Attribute::Str { lit: Str::Owned(String::from(p.string()?)), ty: None };
        p.expect("(")?;
        let args = p.values(ssa)?;
        p.expect(")")?;
        let bundles = parse_bundles(p, ssa)?;
        let dict = p.opt_dict()?;
        let (results, arg_attrs, res_attrs) = parse_call_sig(p, ssa, None, &args)?;
        let mut op = CallIntrinsicOp {
            args,
            op_bundle_operands: bundles.operands,
            intrin,
            op_bundle_sizes: bundles.sizes,
            op_bundle_tags: bundles.tags,
            arg_attrs,
            res_attrs,
            results,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for CallIntrinsicOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let intrin = match &self.intrin {
            Attribute::Str { lit, .. } => alloc::format!("\"{lit}\""),
            a => alloc::format!("{a}"),
        };
        alloc::format!(
            " {intrin}({}){}{}{}",
            p.values(&self.args),
            print_bundles(p, ssa, &self.op_bundle_operands, &self.op_bundle_sizes, &self.op_bundle_tags),
            p.attr_dict(&self.__attrs_with_props(&["op_bundle_sizes", "intrin", "op_bundle_tags", "arg_attrs", "res_attrs"]), &[]),
            print_call_sig(ssa, None, &self.args, &self.results, &self.arg_attrs, &self.res_attrs),
        )
    }
}
