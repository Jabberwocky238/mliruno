use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$producer_op `into` $containing_op (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.fuse_into_containing_op",
    traits(TransformOpInterface, TransformHandleTypeInterface(producer_op), TransformHandleTypeInterface(containing_op), TransformHandleTypeInterface(fused_op), TransformHandleTypeInterface(new_containing_op), InnerTileAlignments(inner_tile_alignments), DenseI64ArrayAttr(inner_tile_alignments))
)]
pub struct FuseIntoContainingOp {
    pub producer_op: ValueId,
    pub containing_op: ValueId,
    #[attr(dense = "i64")]
    pub inner_tile_alignments: Option<Attr>,
    pub fused_op: Ty,
    pub new_containing_op: Ty,
}

impl<'a> IRParse<'a> for FuseIntoContainingOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.fuse_into_containing_op", false);
        let producer = p.value(ssa)?;
        if !p.eat_kw("into") {
            return p.err("expected `into`");
        }
        let containing = p.value(ssa)?;
        f.operand(producer);
        f.operand(containing);
        f.alignments(p)?;
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for FuseIntoContainingOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let d = syntax::dict::<Self>(p, itn, &s, &["inner_tile_alignments"], &[], false);
        format!(" {} into {}{}{d}{}", p.value(self.producer_op), p.value(self.containing_op), syntax::show_opt_alignments(itn, self.inner_tile_alignments), syntax::show_fn(ssa, &s))
    }
}

impl FuseIntoContainingOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
