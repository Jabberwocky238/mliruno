use super::*;

/// `linalg.transpose ins(%x : t) outs(%y : u) permutation = [..] {attrs}`：函数体只是把输入原样交出（文本里不写），按 `permutation` 转置
#[mlir::op(
    "linalg.transpose",
    asm_name = "transposed",
    traits(HasRecursiveMemoryEffects, Reads(input), Writes(input), Reads(init), Writes(init))
)]
pub struct Transpose {
    pub input: ValueId,
    pub init: ValueId,
    #[name = "permutation"]
    pub permutation: Attribute<'static>,
    pub region: RegionId,
    pub result: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for Transpose {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (ins, ins_ty, outs, outs_ty) = parse_ins_outs(p, ssa)?;
        let ([input], [input_ty], [init], [init_ty]) = (&ins[..], &ins_ty[..], &outs[..], &outs_ty[..]) else {
            return p.err("linalg.transpose: one input, one init");
        };
        p.expect_lit("permutation")?;
        p.expect("=")?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: i64 = p.number()?;
            Ok(Str::from(format!("{}", if neg { -n } else { n })))
        })?;
        let mut op = Transpose {
            input: *input,
            init: *init,
            permutation: Attribute::DenseArray { ty: Type::int(64), values: values.into() },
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

impl IRPrint for Transpose {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let values = match &self.permutation {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| String::from(&**v)).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        };
        let mut out = print_named(p, ssa, None, &[], &[], &[self.input], &[self.init], &[]);
        out.push_str(&format!(" permutation = [{values}] "));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// generalize 用：输入的 map 是置换的逆，输出恒等（MLIR `TransposeOp::getIndexingMaps`）
impl NamedStructured for Transpose {
    fn parts(&self, _: &SsaCfg<'_>) -> NamedParts<'_> {
        let perm = dense_values(&self.permutation);
        let rank = perm.len() as u32;
        let mut results = vec![mlircontext::AffineExpr::Dim(0); perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            if let Some(r) = usize::try_from(p).ok().and_then(|p| results.get_mut(p)) {
                *r = mlircontext::AffineExpr::Dim(i as u32);
            }
        }
        let maps = Some(vec![mlircontext::AffineMap { dims: rank, syms: 0, results }, mlircontext::AffineMap::identity(rank)]);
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
