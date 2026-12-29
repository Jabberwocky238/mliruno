use super::*;

use mlircontext::Attr;

/// `linalg.transpose ins(%x : t) outs(%y : u) permutation = [..] {attrs}`：函数体只是把输入原样交出（文本里不写），按 `permutation` 转置
#[mlir::op(
    "linalg.transpose",
    asm_name = "transposed",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(input), Writes(input), Reads(init), Writes(init))
)]
pub struct Transpose {
    pub input: ValueId,
    pub init: ValueId,
    #[name = "permutation"]
    pub permutation: Attr,
    pub region: RegionId,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for Transpose {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
            Ok(if neg { -n } else { n })
        })?;
        let mut op = Transpose {
            input: *input,
            init: *init,
            permutation: ssa.cfg().interners().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }),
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

impl IRPrint for Transpose {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let values = match itn.attr_data(self.permutation) {
            AttrData::DenseArray { values, .. } => values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        };
        let mut out = print_named(p, ssa, None, &[], &[], &[self.input], &[self.init], &[]);
        out.push_str(&format!(" permutation = [{values}] "));
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out
    }
}

impl Transpose {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// generalize 用：输入的 map 是置换的逆，输出恒等（MLIR `TransposeOp::getIndexingMaps`）
impl NamedStructured for Transpose {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>) -> NamedParts<'_> {
        let perm = Const::ints_of(ssa.cfg().interners(), self.permutation).unwrap_or_default();
        let rank = perm.len() as u32;
        let mut results = vec![AffineExpr::Dim(0); perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            if let Some(r) = usize::try_from(p).ok().and_then(|p| results.get_mut(p)) {
                *r = AffineExpr::Dim(i as u32);
            }
        }
        let maps = Some(vec![AffineMap { dims: rank, syms: 0, results }, AffineMap::identity(rank)]);
        NamedParts { inputs: core::slice::from_ref(&self.input), outputs: core::slice::from_ref(&self.init), maps, region: self.region, result_tensors: &self.result }
    }
}

