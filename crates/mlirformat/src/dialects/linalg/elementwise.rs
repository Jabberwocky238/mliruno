use super::*;

use mlircontext::{Attr, Interners};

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
    pub kind: Attr,
    pub indexing_maps: Option<Attr>,
    pub region: RegionId,
    pub result_tensors: Vec<Ty>,
}

/// 一元的 kind（MLIR 的 `UnaryFn`）
const UNARY: [&str; 25] = [
    "exp", "log", "abs", "ceil", "floor", "negf", "reciprocal", "round", "sqrt", "rsqrt", "square", "tanh", "erf", "sin", "cos", "tan", "acos", "acosh", "asin", "asinh", "atan", "atanh", "log10", "log1p", "log2",
];

/// 二元的 kind（MLIR 的 `BinaryFn`）
const BINARY: [&str; 10] = ["add", "sub", "mul", "div", "div_unsigned", "max_signed", "min_signed", "max_unsigned", "min_unsigned", "powf"];

impl Elementwise {
    /// `#linalg.elementwise_kind<exp>` 里的名字
    fn kind_name(itn: &Interners, kind: Attr) -> Option<&str> {
        Body::of(itn, kind, "linalg.elementwise_kind")?.strip_prefix('<')?.strip_suffix('>')
    }

    /// kind 的元数（不认识为 `None`）
    fn arity(name: &str) -> Option<usize> {
        if UNARY.contains(&name) {
            Some(1)
        } else if BINARY.contains(&name) {
            Some(2)
        } else if name == "select" {
            Some(3)
        } else {
            None
        }
    }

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
        let Some(name) = Self::kind_name(p.interners(), kind).map(String::from) else { return p.err("expected ElementwiseKind attribute") };
        let Some(arity) = Self::arity(&name) else { return p.err(format!("unknown elementwise kind `{name}`")) };
        let n = parse_named(p, ssa)?;
        let types = n.operand_types();
        if types.len() != arity + 1 {
            p.ws();
            return p.err(format!("Elementwise regionBuilder expects {} args, got {}", arity + 1, types.len()));
        }
        let rank = n.outputs_ty.last().and_then(|&t| Shaped::dims_of(t, ssa.cfg().interners())).map_or(0, |d| d.len() as u32);
        let maps = n.maps.unwrap_or_else(|| maps_attr(ssa.cfg().interners(), &Self::default_maps(arity + 1, rank)));
        let mut b = RegionBuilder::new(p, ssa, &types);
        let v = match arity {
            1 => {
                let x = b.arg(0);
                b.unary(p, ssa, &name, x)
            }
            2 => {
                let (l, r) = (b.arg(0), b.arg(1));
                b.binary(p, ssa, &name, l, r)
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
        let itn = ssa.cfg().interners();
        let n = self.inputs.len() + self.outputs.len();
        let rank = self.outputs.last().and_then(|&v| Shaped::dims_of(ssa.value(v).ty(), itn)).map_or(0, |d| d.len() as u32);
        let maps = self.indexing_maps.filter(|&m| !is_default_maps(itn, m, &Self::default_maps(n, rank)));
        format!(" kind={}{}", Printer::attr_text(itn, self.kind), print_named(p, ssa, maps, &[], &self.attrs, &self.inputs, &self.outputs, &self.result_tensors))
    }
}

/// generalize 用：maps 为写了的或缺省的（各操作数取输出秩的恒等）
impl NamedStructured for Elementwise {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        NamedParts {
            inputs: &self.inputs,
            outputs: &self.outputs,
            maps: self.indexing_maps.and_then(|a| NamedParts::maps_of(ssa.cfg().interners(), a)),
            region: self.region,
            result_tensors: &self.result_tensors,
        }
    }
}
