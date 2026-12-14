use super::*;

/// `linalg.broadcast ins(%x : t) outs(%y : u) dimensions = [..] {attrs}`：函数体只是把输入原样交出（文本里不写），沿 `dimensions` 广播
#[mlir::op(
    "linalg.broadcast",
    asm_name = "broadcasted",
    traits(HasRecursiveMemoryEffects, Reads(input), Writes(input), Reads(init), Writes(init))
)]
pub struct Broadcast {
    pub input: ValueId,
    pub init: ValueId,
    #[name = "dimensions"]
    pub dimensions: Attribute<'static>,
    pub region: RegionId,
    pub result: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for Broadcast {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (ins, ins_ty, outs, outs_ty) = parse_ins_outs(p, ssa)?;
        let ([input], [input_ty], [init], [init_ty]) = (&ins[..], &ins_ty[..], &outs[..], &outs_ty[..]) else {
            return p.err("linalg.broadcast: one input, one init");
        };
        p.expect_lit("dimensions")?;
        p.expect("=")?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: i64 = p.number()?;
            Ok(Str::from(format!("{}", if neg { -n } else { n })))
        })?;
        let mut op = Broadcast {
            input: *input,
            init: *init,
            dimensions: Attribute::DenseArray { ty: Type::int(64), values: values.into() },
            result: tensor_results(&outs_ty),
            ..Default::default()
        };
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let b = RegionBuilder::new(p, ssa, &[input_ty.clone(), init_ty.clone()]);
        let x = b.arg(0);
        op.region = b.finish(p, ssa, &[x]);
        Ok(op)
    }
}

impl IRPrint for Broadcast {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let values = match &self.dimensions {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| String::from(&**v)).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        };
        let mut out = print_named(p, ssa, None, &[], &[], &[self.input], &[self.init], &[]);
        out.push_str(&format!(" dimensions = [{values}] "));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// generalize 用：输入的 map 是去掉广播维的恒等，输出恒等（MLIR `BroadcastOp::getIndexingMaps`）
impl NamedStructured for Broadcast {
    fn parts(&self, ssa: &SsaCfg<'_>) -> NamedParts<'_> {
        let rank = ssa.value(self.init).ty().dims().map_or(0, |d| d.len() as u32);
        let dims = dense_values(&self.dimensions);
        let input = mlircontext::AffineMap { dims: rank, syms: 0, results: (0..rank).filter(|d| !dims.contains(&i64::from(*d))).map(mlircontext::AffineExpr::Dim).collect() };
        let maps = Some(vec![input, mlircontext::AffineMap::identity(rank)]);
        NamedParts { inputs: core::slice::from_ref(&self.input), outputs: core::slice::from_ref(&self.init), maps, region: self.region, result_tensors: &self.result }
    }
}

/// `array<i64: ..>` 的各个值
fn dense_values(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
        _ => Vec::new(),
    }
}
