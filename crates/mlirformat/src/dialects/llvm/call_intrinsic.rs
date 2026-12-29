use super::*;

use mlircontext::Attr;

use super::common::{parse_bundles, parse_call_sig, print_bundles, print_call_sig, str_text};

/// `llvm.call_intrinsic "name"(args) [bundles]? attr-dict : (arg-types) -> results`。手写，照 MLIR `CallIntrinsicOp::parse` / `print`。
#[mlir::op(
    "llvm.call_intrinsic",
    traits(StrAttr(intrin), DenseI32ArrayAttr(op_bundle_sizes), ArrayAttr(op_bundle_tags))
)]
pub struct CallIntrinsicOp {
    pub args: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub intrin: Attr,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attr,
    pub op_bundle_tags: Option<Attr>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for CallIntrinsicOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let intrin = p.string()?;
        p.expect("(")?;
        let args = p.values(ssa)?;
        p.expect(")")?;
        let bundles = parse_bundles(p, ssa)?;
        let dict = p.opt_dict()?;
        let (results, arg_attrs, res_attrs) = parse_call_sig(p, ssa, None, &args)?;
        let mut op = CallIntrinsicOp {
            args,
            op_bundle_operands: bundles.operands,
            intrin: crate::Body::str_attr(ssa.cfg().interners(), &intrin),
            op_bundle_sizes: bundles.sizes,
            op_bundle_tags: bundles.tags,
            arg_attrs,
            res_attrs,
            results,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.cfg().interners(), dict) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for CallIntrinsicOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let intrin = str_text(ssa.cfg().interners(), self.intrin);
        alloc::format!(
            " {intrin}({}){}{}{}",
            p.values(&self.args),
            print_bundles(p, ssa, &self.op_bundle_operands, self.op_bundle_sizes, self.op_bundle_tags),
            p.attr_dict(ssa.cfg().interners(), &self.__attrs_with_props(ssa.cfg().interners(), &["op_bundle_sizes", "intrin", "op_bundle_tags", "arg_attrs", "res_attrs"]), &[]),
            print_call_sig(ssa, None, &self.args, &self.results, self.arg_attrs, self.res_attrs),
        )
    }
}
