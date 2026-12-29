use super::*;

use mlircontext::Attr;

/// `linalg.reduce [{ payload }] ins(..) outs(..) dimensions = [..] {attrs} [(%in: t, .., %init: t, ..) { .. }]`
///
/// operand 前一半是输入、后一半是 init；短形式 `{ arith.addf }` 的 op 以 `(init, in)` 为 operand；入口参数名 `%in` / `%init`。
#[mlir::op(
    "linalg.reduce",
    asm_name = "reduced",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(operands), Writes(operands))
)]
pub struct Reduce {
    pub operands: Vec<ValueId>,
    pub dimensions: Attr,
    pub combiner: RegionId,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for Reduce {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let short = parse_short(p)?;
        let (mut operands, mut operands_ty, inits, inits_ty) = parse_ins_outs(p, ssa)?;
        p.expect_lit("dimensions")?;
        p.expect("=")?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
        })?;
        let mut r = Reduce { dimensions: ssa.cfg().interners().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }), result: tensor_results(ssa, &inits_ty), ..Default::default() };
        r.attrs = p.opt_dict()?;
        operands.extend(inits);
        operands_ty.extend(inits_ty);
        r.combiner = match short {
            Some((name, attrs)) => {
                let mut b = RegionBuilder::new(p, ssa, &operands_ty);
                let n = operands.len();
                let order: Vec<usize> = std::iter::once(n - 1).chain(0..n - 1).collect();
                let Some(v) = b.payload(p, ssa, &name, attrs, &order) else { return p.err(format!("linalg.reduce: cannot build `{name}`")) };
                b.finish(p, ssa, &[v])
            }
            None => parse_long(ctx, ssa, p)?,
        };
        r.operands = operands;
        Ok(r)
    }
}

impl IRPrint for Reduce {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);
    const ARG_NAMES: Option<crate::ArgNamesFn<Self>> = Some(Self::arg_names);

    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let half = self.operands.len() / 2;
        let short = short_payload(ssa, self.combiner, true);
        let mut out = short.map(|op| print_short(p, ssa, op)).unwrap_or_default();
        out.push_str(&print_named(p, ssa, None, &[], &[], &self.operands[..half], &self.operands[half..], &[]));
        let dims = match itn.attr_data(self.dimensions) {
            AttrData::DenseArray { values, .. } => values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        };
        out.push_str(&format!(" dimensions = [{dims}] "));
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        if short.is_none() {
            out.push_str(&p.region_with_signature(ctx, ssa, self.combiner));
        }
        out
    }
}

impl Reduce {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }

    fn arg_names(&self, ssa: &StaticSingleAssignment<'_>, _: usize) -> Vec<Option<String>> {
        let args = ssa.region(self.combiner).blocks().first().map_or(0, |b| ssa.block(*b).args().len());
        let half = self.operands.len() / 2;
        (0..args).map(|i| Some(String::from(if i < half { "in" } else { "init" }))).collect()
    }
}
