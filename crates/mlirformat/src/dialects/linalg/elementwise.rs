use super::*;

use mlircontext::{Attr, Context};

/// `linalg.elementwise kind=#linalg.elementwise_kind<exp> [indexing_maps = [..]] {attrs} ins(..) outs(..) [-> t]`
///
/// 函数体按 `kind` 造（一元、二元、三元，同 MLIR `ElementwiseOp::regionBuilder`）；indexing maps 缺省为各操作数
/// 取输出秩的恒等，等于缺省时不打印。
#[mlir::op(
    "linalg.elementwise",
    traits(HasRecursiveMemoryEffects, LinalgOp, SingleBlock, Reads(inputs), Writes(inputs), Reads(outputs), Writes(outputs))
)]
pub struct Elementwise {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    pub kind: ElementwiseKind,
    pub indexing_maps: Option<Attr>,
    pub region: RegionId,
    pub result_tensors: Vec<Ty>,
}

impl ElementwiseKind {
    /// 元数（除输出外的操作数个数）
    fn arity(self) -> usize {
        use ElementwiseKind::{add, div, div_unsigned, max_signed, max_unsigned, min_signed, min_unsigned, mul, powf, select, sub};
        match self {
            add | sub | mul | div | div_unsigned | max_signed | min_signed | max_unsigned | min_unsigned | powf => 2,
            select => 3,
            _ => 1,
        }
    }
}

impl Elementwise {
    /// 缺省 maps：`n` 个操作数都取 `rank` 维的恒等
    fn default_maps(n: usize, rank: u32) -> Vec<AffineMap> {
        (0..n).map(|_| AffineMap::identity(rank)).collect()
    }
}

impl<'a> IRParse<'a> for Elementwise {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        if !p.eat_kw("kind") {
            return p.err("expected 'kind'");
        }
        p.expect("=")?;
        let kind = p.attr()?;
        let Some(kind) = ElementwiseKind::of(kind, p.ctx()) else { return p.err("expected ElementwiseKind attribute") };
        let arity = kind.arity();
        let n = parse_named(p, ssa)?;
        let types = n.operand_types();
        if types.len() != arity + 1 {
            p.ws();
            return p.err(format!("Elementwise regionBuilder expects {} args, got {}", arity + 1, types.len()));
        }
        let rank = n.outputs_ty.last().and_then(|&t| Shaped::dims_of(t, ssa.ctx())).map_or(0, |d| d.len() as u32);
        let maps = n.maps.unwrap_or_else(|| maps_attr(ssa.ctx(), &Self::default_maps(arity + 1, rank)));
        let mut b = RegionBuilder::new(p, ssa, &types);
        let v = match arity {
            1 => {
                let x = b.arg(0);
                b.unary(p, ssa, kind, x)
            }
            2 => {
                let (l, r) = (b.arg(0), b.arg(1));
                b.binary(p, ssa, kind, l, r)
            }
            _ => {
                let (c, t, f) = (b.arg(0), b.arg(1), b.arg(2));
                b.select(p, ssa, c, t, f)
            }
        };
        let region = b.finish(p, ssa, &[v]);
        Ok(Elementwise { inputs: n.inputs, outputs: n.outputs, kind, indexing_maps: Some(maps), region, result_tensors: n.results, attrs: n.attrs })
    }
}

impl IRPrint for Elementwise {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ctx = ssa.ctx();
        let n = self.inputs.len() + self.outputs.len();
        let rank = self.outputs.last().and_then(|&v| Shaped::dims_of(ssa.value(v).ty(), ctx)).map_or(0, |d| d.len() as u32);
        let maps = self.indexing_maps.filter(|&m| !is_default_maps(ctx, m, &Self::default_maps(n, rank)));
        format!(" kind={}{}", Printer::attr_text(ctx, self.kind.attr(ctx)), print_named(p, ssa, maps, &[], &self.attrs, &self.inputs, &self.outputs, &self.result_tensors))
    }
}

/// generalize 用：maps 为写了的或缺省的（各操作数取输出秩的恒等）
impl NamedStructured for Elementwise {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        NamedParts {
            inputs: &self.inputs,
            outputs: &self.outputs,
            maps: self.indexing_maps.and_then(|a| NamedParts::maps_of(ssa.ctx(), a)),
            region: self.region,
            result_tensors: &self.result_tensors,
        }
    }
}
