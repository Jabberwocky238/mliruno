use super::*;

use mlircontext::Attr;

/// `vector.contract {indexing_maps = [..], iterator_types = ["parallel", ..], kind = #vector.kind<add>} %lhs, %rhs, %acc {attrs}
///  : vector<..>, vector<..> into t`
///
/// 开头的字典照 MLIR 的 `ContractionOp::print`：`iterator_types` 写成字符串，`kind` 总在（读入时缺省补 `add`），
/// `fastmath` 为 `none` 时不写。
#[mlir::op(
    "vector.contract",
    traits(Pure, Contract(lhs, rhs, acc, indexing_maps, iterator_types, result))
)]
pub struct ContractionOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    pub indexing_maps: Attr,
    pub iterator_types: Attr,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attr>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}

/// 开头字典里的属性名（MLIR 的 `getTraitAttrNames`）
const TRAIT: [&str; 4] = ["fastmath", "indexing_maps", "iterator_types", "kind"];

impl<'a> IRParse<'a> for ContractionOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ContractionOp::default();
        let itn = ssa.cfg().interners().clone();
        let AttrData::Dict(head) = itn.attr_data(p.attr()?) else { return p.err("vector.contract: expected an attribute dictionary") };
        let mut iters = None;
        for &(name, value) in head {
            // 只写名字的算没给值
            let given = Some(value).filter(|v| *v != Attr::UNIT);
            match (itn.sym_str(name), itn.attr_data(value)) {
                ("indexing_maps", _) if given.is_some() => op.indexing_maps = value,
                // 旧写法的字符串，转成 `#vector.iterator_type<..>`
                ("iterator_types", AttrData::Array(xs)) => {
                    let names: Option<Box<[Attr]>> = xs
                        .iter()
                        .map(|&x| match itn.attr_data(x) {
                            AttrData::Str { text, ty: None } => Some(Body::attr(&itn, "vector.iterator_type", &format!("<{}>", itn.sym_str(*text)))),
                            AttrData::Extended { .. } => Some(x),
                            _ => None,
                        })
                        .collect();
                    iters = names.map(|xs| itn.attr(AttrData::Array(xs)));
                }
                ("kind", _) => op.kind = given,
                ("fastmath", _) => op.fastmath = given,
                _ => op.attrs.push((name, value)),
            }
        }
        let Some(iters) = iters else { return p.err("expected iterator_types array attribute") };
        op.iterator_types = iters;
        op.kind = op.kind.or_else(|| Some(Body::attr(&itn, "vector.kind", "<add>")));
        op.lhs = p.value(ssa)?;
        p.expect(",")?;
        op.rhs = p.value(ssa)?;
        p.expect(",")?;
        op.acc = p.value(ssa)?;
        op.attrs.extend(p.opt_dict()?);
        p.expect(":")?;
        // MLIR 读一列类型，取前两个
        let types = p.types()?;
        let [lhs_ty, rhs_ty, ..] = &types[..] else { return p.err("expected `,`") };
        p.expect_lit("into")?;
        let result = p.ty()?;
        op.result = result;
        p.typed(ssa, op.lhs, *lhs_ty);
        p.typed(ssa, op.rhs, *rhs_ty);
        p.typed(ssa, op.acc, result);
        Ok(op)
    }
}

impl IRPrint for ContractionOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut head = Vec::new();
        if let Some(f) = self.fastmath
            && Body::of(itn, f, "arith.fastmath") != Some("<none>")
        {
            head.push(format!("fastmath = {}", Printer::attr_text(itn, f)));
        }
        head.push(format!("indexing_maps = {}", Printer::attr_text(itn, self.indexing_maps)));
        let iters: Vec<String> = match itn.attr_data(self.iterator_types) {
            AttrData::Array(xs) => xs
                .iter()
                .map(|&x| {
                    let case = Body::of(itn, x, "vector.iterator_type").and_then(|b| b.strip_prefix('<')?.strip_suffix('>'));
                    case.map_or_else(|| Printer::attr_text(itn, x), |c| format!("\"{c}\""))
                })
                .collect(),
            _ => vec![Printer::attr_text(itn, self.iterator_types)],
        };
        head.push(format!("iterator_types = [{}]", iters.join(", ")));
        if let Some(k) = self.kind {
            head.push(format!("kind = {}", Printer::attr_text(itn, k)));
        }
        let mut out = format!(" {{{}}} {}, {}, {}", head.join(", "), p.value(self.lhs), p.value(self.rhs), p.value(self.acc));
        out.push_str(&p.attr_dict(itn, &self.attrs, &TRAIT));
        out.push_str(&format!(" : {} into {}", Printer::types_text(itn, [ssa.value(self.lhs).ty(), ssa.value(self.rhs).ty()]), Printer::type_text(itn, self.result)));
        out
    }
}
