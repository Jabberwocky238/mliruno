#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("affine.parallel", custom, results(results), traits(AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, MemRefsNormalizable, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::affine::AffineYieldOp), ods("lowerBoundsGroups" = C::Elements { elem: Elem::Int(32), shape: None }, "upperBoundsGroups" = C::Elements { elem: Elem::Int(32), shape: None }))]
pub struct Parallel<'a> {
    #[slot(map_operands_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    pub reductions: Attribute<'a>,
    #[attr(name = "lowerBoundsMap")]
    pub lower_bounds_map: Attribute<'a>,
    #[attr(name = "lowerBoundsGroups")]
    pub lower_bounds_groups: Attribute<'a>,
    #[attr(name = "upperBoundsMap")]
    pub upper_bounds_map: Attribute<'a>,
    #[attr(name = "upperBoundsGroups")]
    pub upper_bounds_groups: Attribute<'a>,
    pub steps: Attribute<'a>,
    pub region: RegionId,
    #[dtype(name = "mapOperands_ty", is = index)]
    pub map_operands_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for Parallel<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (lo, hi) = {
            let alias = |n: &str| p.alias(n).map(String::from);
            (map_body(&self.lower_bounds_map, &alias), map_body(&self.upper_bounds_map, &alias))
        };
        let entry = p.blocks_of(self.region).first().map(|b| p.args_of(*b));
        let (Some(lo_text), Some(hi_text), Some(steps), Some(entry)) = (lo, hi, self.steps.int_values(), entry) else {
            return self.print_generic(p);
        };
        let (Ok(lm), Ok(hm)) = (Map::try_from(lo_text.as_str()), Map::try_from(hi_text.as_str())) else {
            return self.print_generic(p);
        };
        let ivs = entry.len();
        let inputs = |m: &Map<'_>| m.dims.len() + m.syms.as_ref().map_or(0, Vec::len);
        let split = inputs(&lm);
        let (Some(lg), Some(ug)) = (groups_of(&self.lower_bounds_groups, ivs), groups_of(&self.upper_bounds_groups, ivs)) else {
            return self.print_generic(p);
        };
        let shaped = lm.results.len() == lg.iter().sum::<usize>()
            && hm.results.len() == ug.iter().sum::<usize>()
            && steps.len() == ivs
            && split + inputs(&hm) == self.map_operands.len();
        let kinds: Option<Vec<&str>> = match &self.reductions {
            Attribute::Array(xs) => xs.iter().map(|x| ATOMIC_RMW_KINDS.get(usize::try_from(x.int().ok()?).ok()?).copied()).collect(),
            _ => None,
        };
        let Some(kinds) = kinds.filter(|k| k.len() == self.results.len()) else {
            return self.print_generic(p);
        };
        if !shaped {
            return self.print_generic(p);
        }
        let (lt, ht) = (indices_texts(p, &self.map_operands[..split]), indices_texts(p, &self.map_operands[split..]));
        if indices_read(&indices_write(&lm, &lt)) != Some((lo_text.clone(), lt.clone())) || indices_read(&indices_write(&hm, &ht)) != Some((hi_text.clone(), ht.clone())) {
            return self.print_generic(p);
        }
        let (lows, highs) = (grouped(&lm, &lt, &lg, "max"), grouped(&hm, &ht, &ug, "min"));
        p.op_name(Self::spec().name)?;
        let names = entry.iter().map(|x| p.value_text(x.value)).collect::<Vec<_>>().join(", ");
        write!(p, " ({names}) = ({lows}) to ({highs})")?;
        if steps.iter().any(|s| *s != 1) {
            write!(p, " step ({})", steps.iter().map(|s| format!("{s}")).collect::<Vec<_>>().join(", "))?;
        }
        if !kinds.is_empty() {
            write!(p, " reduce ({}) -> ({})", kinds.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(", "), Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        p.region_body(self.region, "affine.yield")?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Parallel<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let ivs = read_names(p)?;
        p.expect("=")?;
        let (lower_bounds_map, lower_ops, lower_groups) = read_bounds(p)?;
        p.expect_lit("to")?;
        let (upper_bounds_map, upper_ops, upper_groups) = read_bounds(p)?;
        let steps = match p.eat_kw("step") {
            true => read_names(p)?.iter().map(|s| s.parse::<i64>().unwrap_or(1)).collect(),
            false => alloc::vec![1; ivs.len()],
        };
        let (mut reductions, mut results) = (Vec::new(), Vec::new());
        if p.eat_kw("reduce") {
            p.expect("(")?;
            while !p.eat(")") {
                let Attribute::Str { lit, .. } = p.attr()? else { return p.err("affine.parallel: a reduction is a string") };
                let Some(k) = ATOMIC_RMW_KINDS.iter().position(|k| *k == &*lit) else { return p.err(format!("invalid reduction value: \"{lit}\"")) };
                reductions.push(Attribute::Int { lit: Str::Owned(format!("{k}")), ty: None });
                p.eat(",");
            }
            p.expect("->")?;
            results = p.results_ty()?;
        }
        let region = p.region()?;
        p.close_region(region, "affine.yield");
        let args = ivs.into_iter().map(|n| p.new_arg(n, Type::Index, None)).collect();
        p.set_entry_args(region, args);
        let mut map_operands = lower_ops;
        map_operands.extend(upper_ops);
        let op = Parallel {
            map_operands,
            reductions: Attribute::Array(reductions),
            lower_bounds_map,
            lower_bounds_groups: groups_attr(&lower_groups),
            upper_bounds_map,
            upper_bounds_groups: groups_attr(&upper_groups),
            steps: Attribute::int_array(&steps),
            region,
            map_operands_ty: Type::Index,
            results,
            attrs: p.opt_dict()?,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}
