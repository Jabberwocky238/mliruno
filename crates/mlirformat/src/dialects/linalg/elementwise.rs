#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("linalg.elementwise", custom, results(result_tensors), traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom), ods("kind" = C::DialectCases("linalg.elementwise_kind", Pick::OneOf(&["exp", "log", "abs", "ceil", "floor", "negf", "reciprocal", "round", "sqrt", "rsqrt", "square", "tanh", "erf", "sin", "cos", "tan", "acos", "acosh", "asin", "asinh", "atan", "atanh", "log10", "log1p", "log2", "add", "sub", "mul", "div", "div_unsigned", "max_signed", "min_signed", "max_unsigned", "min_unsigned", "powf", "select"]))))]
pub struct Elementwise<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub kind: Attribute<'a>,
    pub indexing_maps: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Elementwise<'_> {
    pub(super) fn arity(kind: &Attribute<'_>) -> Option<(String, usize)> {
        let Attribute::Extended { ext, .. } = kind else { return None };
        let Extended { name, body: Some(b), .. } = &**ext else { return None };
        let k = b.strip_prefix('<')?.strip_suffix('>')?.trim();
        let n = match k {
            "exp" | "log" | "abs" | "ceil" | "floor" | "negf" | "reciprocal" | "round" | "sqrt" | "rsqrt" | "square" | "tanh" | "erf" | "sin" | "cos" | "tan" | "acos"
            | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "log10" | "log1p" | "log2" => 1,
            "add" | "sub" | "mul" | "div" | "div_unsigned" | "max_signed" | "min_signed" | "max_unsigned" | "min_unsigned" | "powf" => 2,
            "select" => 3,
            _ => return None,
        };
        (name == "linalg.elementwise_kind").then(|| (String::from(k), n))
    }

    #[inline]
    pub(super) fn defaults(arity: usize, rank: usize) -> Vec<String> {
        let dims = (0..rank).map(|d| alloc::format!("d{d}")).collect::<Vec<_>>().join(", ");
        alloc::vec![alloc::format!("({dims}) -> ({dims})"); arity + 1]
    }
}

impl Print for Elementwise<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some((_, arity)), Some(maps), Some(rank)) = (Self::arity(&self.kind), &self.indexing_maps, self.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len()))) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        write!(p, " kind={}", self.kind)?;
        let defaults = Self::defaults(arity, rank);
        if !Contraction::is_default(p, maps, &defaults.iter().map(String::as_str).collect::<Vec<_>>()) {
            write!(p, " indexing_maps = {maps}")?;
        }
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty), (&self.outputs, &self.outputs_ty), &self.result_tensors, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Elementwise<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        if !p.eat_kw("kind") {
            return p.err("linalg.elementwise: expected `kind`");
        }
        p.expect("=")?;
        let kind = p.attr()?;
        let Some((k, arity)) = Self::arity(&kind) else { return p.err("expected ElementwiseKind attribute") };
        let given = if p.eat_kw("indexing_maps") {
            p.expect("=")?;
            Some(p.attr()?)
        } else {
            None
        };
        let n = Named::parse(p)?;
        let rank = n.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len())).unwrap_or(0);
        let defaults = Self::defaults(arity, rank);
        let Some(indexing_maps) = given.or_else(|| Contraction::defaults(&defaults.iter().map(String::as_str).collect::<Vec<_>>())) else {
            return p.err("linalg.elementwise: indexing maps");
        };
        let (a0, a1, a2) = (Scalar::Arg(0), Scalar::Arg(1), Scalar::Arg(2));
        let body = match arity {
            1 => Scalar::Unary(&k, &a0),
            2 => Scalar::Binary(&k, &a0, &a1),
            _ => Scalar::Ternary(&k, &a0, &a1, &a2),
        };
        let Some(region) = n.region(p, &[], &[], core::slice::from_ref(&body)) else {
            return p.err("linalg.elementwise: the region builder cannot build a body for these types");
        };
        let op = Elementwise { inputs: n.inputs, outputs: n.outputs, kind, indexing_maps: Some(indexing_maps), region, inputs_ty: n.inputs_ty, outputs_ty: n.outputs_ty, result_tensors: n.results, attrs: n.attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
