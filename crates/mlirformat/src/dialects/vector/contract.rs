use super::*;

use mlircontext::{Extended, NamedAttr, Str};

/// `vector.contract {indexing_maps = [..], iterator_types = ["parallel", ..], kind = #vector.kind<add>} %lhs, %rhs, %acc {attrs}
///  : vector<..>, vector<..> into t`
///
/// 开头的字典照 MLIR 的 `ContractionOp::print`：`iterator_types` 写成字符串，`kind` 总在（读入时缺省补 `add`），
/// `fastmath` 为 `none` 时不写。
#[mlir::op(
    "vector.contract",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ContractionOp {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: ValueId,
    pub indexing_maps: Attribute<'static>,
    pub iterator_types: Attribute<'static>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attribute<'static>>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub lhs_ty: Type<'static>,
    pub rhs_ty: Type<'static>,
    pub acc_ty: Type<'static>,
    pub result: Type<'static>,
}

/// 开头字典里的属性名（MLIR 的 `getTraitAttrNames`）
const TRAIT: [&str; 4] = ["fastmath", "indexing_maps", "iterator_types", "kind"];

fn default_kind() -> Attribute<'static> {
    Attribute::dialect_with("vector.kind", "add")
}

impl<'a> IRParse<'a> for ContractionOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ContractionOp::default();
        let Attribute::Dict(head) = p.attr()? else { return p.err("vector.contract: expected an attribute dictionary") };
        let mut iters = None;
        for a in head {
            let a = a.into_static();
            match (&*a.name, a.value) {
                ("indexing_maps", Some(v)) => op.indexing_maps = v,
                // 旧写法的字符串，转成 `#vector.iterator_type<..>`
                ("iterator_types", Some(Attribute::Array(xs))) => {
                    let names: Option<Vec<Attribute<'static>>> = xs
                        .into_iter()
                        .map(|x| match x {
                            Attribute::Str { lit, ty: None } => Some(Attribute::Extended { ext: Box::new(Extended { name: Str::from("vector.iterator_type"), body: Some(Str::from(format!("<{lit}>"))), params: Vec::new() }), ty: None }),
                            x @ Attribute::Extended { .. } => Some(x),
                            _ => None,
                        })
                        .collect();
                    iters = names.map(Attribute::Array);
                }
                ("kind", v) => op.kind = v,
                ("fastmath", v) => op.fastmath = v,
                (name, value) => op.attrs.push(NamedAttr { name: Str::from(String::from(name)), value }),
            }
        }
        let Some(iters) = iters else { return p.err("expected iterator_types array attribute") };
        op.iterator_types = iters;
        if op.kind.is_none() {
            op.kind = Some(default_kind());
        }
        op.lhs = p.value(ssa)?;
        p.expect(",")?;
        op.rhs = p.value(ssa)?;
        p.expect(",")?;
        op.acc = p.value(ssa)?;
        op.attrs.extend(p.opt_dict()?.into_iter().map(IntoStatic::into_static));
        p.expect(":")?;
        // MLIR 读一列类型，取前两个
        let types = p.types()?;
        let [lhs_ty, rhs_ty, ..] = &types[..] else { return p.err("expected `,`") };
        (op.lhs_ty, op.rhs_ty) = (lhs_ty.clone().into_static(), rhs_ty.clone().into_static());
        p.expect_lit("into")?;
        op.result = p.ty()?.into_static();
        op.acc_ty = op.result.clone();
        p.typed(ssa, op.lhs, op.lhs_ty.clone());
        p.typed(ssa, op.rhs, op.rhs_ty.clone());
        p.typed(ssa, op.acc, op.acc_ty.clone());
        Ok(op)
    }
}

impl IRPrint for ContractionOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut head = Vec::new();
        if let Some(f) = &self.fastmath
            && f.case_of("arith.fastmath") != Some("none")
        {
            head.push(format!("fastmath = {f}"));
        }
        head.push(format!("indexing_maps = {}", self.indexing_maps));
        let iters: Vec<String> = match &self.iterator_types {
            Attribute::Array(xs) => xs.iter().map(|x| x.case_of("vector.iterator_type").map_or_else(|| format!("{x}"), |c| format!("\"{c}\""))).collect(),
            a => vec![format!("{a}")],
        };
        head.push(format!("iterator_types = [{}]", iters.join(", ")));
        if let Some(k) = &self.kind {
            head.push(format!("kind = {k}"));
        }
        let mut out = format!(" {{{}}} {}, {}, {}", head.join(", "), p.value(self.lhs), p.value(self.rhs), p.value(self.acc));
        out.push_str(&p.attr_dict(&self.attrs, &TRAIT));
        out.push_str(&format!(" : {}, {} into {}", ssa.value_type(self.lhs), ssa.value_type(self.rhs), self.result));
        out
    }
}
