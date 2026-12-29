use super::*;

use mlircontext::Attr;

/// `linalg.broadcast ins(%x : t) outs(%y : u) dimensions = [..] {attrs}`：函数体只是把输入原样交出（文本里不写），沿 `dimensions` 广播
#[mlir::op(
    "linalg.broadcast",
    asm_name = "broadcasted",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(input), Writes(input), Reads(init), Writes(init))
)]
pub struct Broadcast {
    pub input: ValueId,
    pub init: ValueId,
    #[name = "dimensions"]
    pub dimensions: Attr,
    pub region: RegionId,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for Broadcast {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
            Ok(if neg { -n } else { n })
        })?;
        let mut op = Broadcast {
            input: *input,
            init: *init,
            dimensions: ssa.cfg().interners().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }),
            result: tensor_results(ssa, &outs_ty),
            ..Default::default()
        };
        op.attrs = p.opt_dict()?;
        let b = RegionBuilder::new(p, ssa, &[*input_ty, *init_ty]);
        let x = b.arg(0);
        op.region = b.finish(p, ssa, &[x]);
        Ok(op)
    }
}

impl IRPrint for Broadcast {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let values = match itn.attr_data(self.dimensions) {
            AttrData::DenseArray { values, .. } => values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        };
        let mut out = print_named(p, ssa, None, &[], &[], &[self.input], &[self.init], &[]);
        out.push_str(&format!(" dimensions = [{values}] "));
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out
    }
}

impl Broadcast {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// generalize 用：输入的 map 是去掉广播维的恒等，输出恒等（MLIR `BroadcastOp::getIndexingMaps`）
impl NamedStructured for Broadcast {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        let itn = ssa.cfg().interners();
        let rank = Shaped::dims_of(ssa.value(self.init).ty(), itn).map_or(0, |d| d.len() as u32);
        let dims = Const::ints_of(itn, self.dimensions).unwrap_or_default();
        let input = AffineMap { dims: rank, syms: 0, results: (0..rank).filter(|d| !dims.contains(&i64::from(*d))).map(AffineExpr::Dim).collect() };
        let maps = Some(vec![input, AffineMap::identity(rank)]);
        NamedParts { inputs: core::slice::from_ref(&self.input), outputs: core::slice::from_ref(&self.init), maps, region: self.region, result_tensors: &self.result }
    }
}

