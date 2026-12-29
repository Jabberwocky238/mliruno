use super::*;

/// `linalg.map [{ payload }] ins(..) outs(%init : t) {attrs} [(%in: t, .., %init: t) { .. }]`
///
/// 函数体只有一个 op 时写短形式 `{ arith.addf }`（读入时按名字造出 op），否则写长形式；入口参数名 `%in` / `%init`。
#[mlir::op(
    "linalg.map",
    asm_name = "mapped",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(inputs), Writes(inputs), Reads(init), Writes(init))
)]
pub struct Map {
    pub inputs: Vec<ValueId>,
    pub init: ValueId,
    pub mapper: RegionId,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for Map {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let short = parse_short(p)?;
        let (inputs, inputs_ty, outs, outs_ty) = parse_ins_outs(p, ssa)?;
        let ([init], [init_ty]) = (&outs[..], &outs_ty[..]) else { return p.err("linalg.map: one init") };
        let mut m = Map { inputs, init: *init, result: tensor_results(ssa, &outs_ty), ..Default::default() };
        m.attrs = p.opt_dict()?;
        m.mapper = match short {
            Some((name, attrs)) => {
                let types: Vec<Ty> = inputs_ty.iter().chain([init_ty]).copied().collect();
                let mut b = RegionBuilder::new(p, ssa, &types);
                let operands: Vec<usize> = (0..m.inputs.len()).collect();
                let Some(v) = b.payload(p, ssa, &name, attrs, &operands) else { return p.err(format!("linalg.map: cannot build `{name}`")) };
                b.finish(p, ssa, &[v])
            }
            None => parse_long(ctx, ssa, p)?,
        };
        Ok(m)
    }
}

impl IRPrint for Map {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);
    const ARG_NAMES: Option<crate::ArgNamesFn<Self>> = Some(Self::arg_names);

    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let short = short_payload(ssa, self.mapper, false);
        let mut out = short.map(|op| print_short(p, ssa, op)).unwrap_or_default();
        out.push_str(&print_named(p, ssa, None, &[], &[], &self.inputs, &[self.init], &[]));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        if short.is_none() {
            out.push_str(&p.region_with_signature(ctx, ssa, self.mapper));
        }
        out
    }
}

impl Map {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }

    fn arg_names(&self, ssa: &StaticSingleAssignment<'_>, _: usize) -> Vec<Option<String>> {
        let args = ssa.region(self.mapper).blocks().first().map_or(0, |b| ssa.block(*b).args().len());
        (0..args).map(|i| Some(String::from(if i < self.inputs.len() { "in" } else { "init" }))).collect()
    }
}

/// generalize 用：逐元素（maps 按秩取恒等），函数体没有输出的入口参数（改写时补上）
impl NamedStructured for Map {
    fn parts(&self, _: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        NamedParts { inputs: &self.inputs, outputs: core::slice::from_ref(&self.init), maps: None, region: self.mapper, result_tensors: &self.result }
    }
}
