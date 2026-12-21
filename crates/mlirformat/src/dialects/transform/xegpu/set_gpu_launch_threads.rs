use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target `threads` `=` custom<DynamicIndexList>($threads, $static_threads) attr-dict `:` qualified(type(operands))`
#[mlir::op(
    "transform.xegpu.set_gpu_launch_threads",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), DenseI64ArrayAttr(static_threads))
)]
pub struct SetGPULaunchThreadsOp {
    pub target: ValueId,
    pub threads: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_threads: Option<Attribute<'static>>,
}

impl<'a> IRParse<'a> for SetGPULaunchThreadsOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.xegpu.set_gpu_launch_threads", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("threads") {
            return p.err("expected `threads`");
        }
        p.expect("=")?;
        let threads = f.index_list(p, ssa, "static_threads")?;
        f.operand(target);
        f.operands(&threads);
        f.read_dict(p)?;
        f.read_operand_types(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for SetGPULaunchThreadsOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let d = syntax::dict(p, ssa.interners(), &s, &["static_threads"], &[], false);
        format!(" {} threads = {}{d}{}", p.value(self.target), syntax::show_list(p, &self.threads, self.static_threads.as_ref()), syntax::show_operand_types(ssa, &s))
    }
}
