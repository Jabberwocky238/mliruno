use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target oilist( `num_threads` custom<PackedOrDynamicIndexList>($packed_num_threads, $num_threads, $static_num_threads) | `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes)) (`(` `mapping` `=` $mapping^ `)`)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.tile_using_forall",
    traits(TransformOpInterface, DenseI64ArrayAttr(static_num_threads), DenseI64ArrayAttr(static_tile_sizes))
)]
pub struct TileUsingForallOp {
    pub target: ValueId,
    pub num_threads: Vec<ValueId>,
    pub tile_sizes: Vec<ValueId>,
    pub packed_num_threads: Option<ValueId>,
    pub packed_tile_sizes: Option<ValueId>,
    #[attr(dense = "i64")]
    pub static_num_threads: Option<Attr>,
    #[attr(dense = "i64")]
    pub static_tile_sizes: Option<Attr>,
    pub mapping: Option<Attr>,
    pub tiled_op: Ty,
    pub forall_op: Ty,
}

impl<'a> IRParse<'a> for TileUsingForallOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.tile_using_forall", true);
        let target = p.value(ssa)?;
        let (mut pn, mut n, mut pt, mut t) = (None, Vec::new(), None, Vec::new());
        loop {
            if p.eat_kw("num_threads") {
                (pn, n) = f.packed_list(p, ssa, "static_num_threads")?;
            } else if p.eat_kw("tile_sizes") {
                (pt, t) = f.packed_list(p, ssa, "static_tile_sizes")?;
            } else {
                break;
            }
        }
        if p.eat("(") {
            if !p.eat_kw("mapping") {
                return p.err("expected `mapping`");
            }
            p.expect("=")?;
            let a = p.attr()?;
            f.attr("mapping", a);
            p.expect(")")?;
        }
        f.operand(target);
        f.operands(&n);
        f.operands(&t);
        f.opt_operand(pn);
        f.opt_operand(pt);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for TileUsingForallOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!(" {}", p.value(self.target));
        if self.packed_num_threads.is_some() || self.static_num_threads.is_some() {
            out.push_str(&format!(" num_threads {}", syntax::show_packed(p, self.packed_num_threads, &self.num_threads, syntax::ints(itn, self.static_num_threads))));
        }
        if self.packed_tile_sizes.is_some() || self.static_tile_sizes.is_some() {
            out.push_str(&format!(" tile_sizes {}", syntax::show_packed(p, self.packed_tile_sizes, &self.tile_sizes, syntax::ints(itn, self.static_tile_sizes))));
        }
        if let Some(m) = self.mapping {
            out.push_str(&format!("(mapping = {})", Printer::attr_text(itn, m)));
        }
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["static_num_threads", "static_tile_sizes", "mapping"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl TileUsingForallOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
