use super::*;

/// `linalg.map [{ payload }] ins(..) outs(%init : t) {attrs} [(%in: t, .., %init: t) { .. }]`
///
/// 函数体只有一个 op 时写短形式 `{ arith.addf }`（读入时按名字造出 op），否则写长形式；入口参数名 `%in` / `%init`。
#[mlir::op("linalg.map", results(result), asm_name = "mapped")]
pub struct Map {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(init_ty)]
    pub init: ValueId,
    pub mapper: RegionId,
    pub inputs_ty: Vec<Type<'static>>,
    pub init_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for Map {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let short = parse_short(p)?;
        let (inputs, inputs_ty, outs, outs_ty) = parse_ins_outs(p, ssa)?;
        let ([init], [init_ty]) = (&outs[..], &outs_ty[..]) else { return p.err("linalg.map: one init") };
        let mut m = Map { inputs, inputs_ty, init: *init, init_ty: init_ty.clone(), result: tensor_results(&outs_ty), ..Default::default() };
        m.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        m.mapper = match short {
            Some((name, attrs)) => {
                let types: Vec<Type<'static>> = m.inputs_ty.iter().chain([&m.init_ty]).cloned().collect();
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
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let short = short_payload(ssa, self.mapper, false);
        let mut out = short.map(|op| print_short(p, ssa, op)).unwrap_or_default();
        out.push_str(&print_named(p, ssa, None, &[], &[], &self.inputs, &[self.init], &[]));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        if short.is_none() {
            out.push_str(&p.region_with_signature(ctx, ssa, self.mapper));
        }
        out
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }

    fn arg_names(&self, ssa: &SsaCfg<'_>, _: usize) -> Vec<Option<String>> {
        let args = ssa.blocks(self.mapper).first().map_or(0, |b| ssa.args(*b).len());
        (0..args).map(|i| Some(String::from(if i < self.inputs.len() { "in" } else { "init" }))).collect()
    }
}
