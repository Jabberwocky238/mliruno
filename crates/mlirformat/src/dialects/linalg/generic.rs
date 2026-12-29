use super::*;

use mlircontext::{Attr, Interners};

/// `linalg.generic {indexing_maps = [..], iterator_types = ["parallel", ..], ..} ins(..) outs(..) [attrs =  {..}] { body } [-> t]`
///
/// `iterator_types` 在 custom 形式里写成字符串，通用格式里是 `#linalg.iterator_type<..>`；
/// 函数体入口参数名为 `%in` / `%out`（MLIR 的 `getAsmBlockArgumentNames`）。
#[mlir::op(
    "linalg.generic",
    traits(HasRecursiveMemoryEffects, LinalgOp, Reads(inputs), Writes(inputs), Reads(outputs), Writes(outputs))
)]
pub struct Generic {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Attr,
    pub iterator_types: Attr,
    pub doc: Option<Attr>,
    pub library_call: Option<Attr>,
    pub region: RegionId,
    pub result_tensors: Vec<Ty>,
}


/// `["parallel", ..]` 转成 `[#linalg.iterator_type<parallel>, ..]`
fn iterator_types(itn: &Interners, names: Attr) -> Option<Attr> {
    let types = Body::array(itn, names)?.iter().map(|&x| match itn.attr_data(x) {
        AttrData::Str { text, ty: None } => Some(Body::attr(itn, "linalg.iterator_type", &format!("<{}>", itn.sym_str(*text)))),
        _ => None,
    });
    types.collect::<Option<_>>().map(|xs| itn.attr(AttrData::Array(xs)))
}

impl<'a> IRParse<'a> for Generic {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let itn = p.interners().clone();
        let mut g = Generic::default();
        let (mut maps, mut iters) = (None, None);
        // 开头的字典（也可以是别名，读入时已展开）
        let head = p.attr()?;
        let AttrData::Dict(head) = itn.attr_data(head) else { return p.err("linalg.generic: expected a dictionary") };
        for &(name, v) in head {
            match itn.sym_str(name) {
                "indexing_maps" if v != Attr::UNIT => maps = Some(v),
                "iterator_types" if v != Attr::UNIT => iters = iterator_types(&itn, v),
                "doc" if v != Attr::UNIT => g.doc = Some(v),
                "library_call" if v != Attr::UNIT => g.library_call = Some(v),
                _ => g.attrs.push((name, v)),
            }
        }
        let (Some(maps), Some(iters)) = (maps, iters) else {
            return p.err("linalg.generic: needs indexing_maps and iterator_types (strings)");
        };
        (g.indexing_maps, g.iterator_types) = (maps, iters);
        g.attrs.extend(p.opt_dict()?);
        (g.inputs, _, g.outputs, _) = parse_ins_outs(p, ssa)?;
        if p.eat_kw("attrs") {
            p.expect("=")?;
            g.attrs.extend(p.opt_dict()?);
        }
        g.region = p.region(ctx, ssa)?;
        if p.eat("->") {
            g.result_tensors = p.arrow_types()?;
        }
        Ok(g)
    }
}

impl IRPrint for Generic {
    const ARG_NAMES: Option<crate::ArgNamesFn<Self>> = Some(Self::arg_names);

    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = String::from(" {");
        if let Some(d) = self.doc {
            out.push_str(&format!("doc = {}, ", Printer::attr_text(itn, d)));
        }
        let names = self.iterator_names(itn).unwrap_or_default();
        let names: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
        out.push_str(&format!("indexing_maps = {}, iterator_types = [{}]", Printer::attr_text(itn, self.indexing_maps), names.join(", ")));
        if let Some(l) = self.library_call {
            out.push_str(&format!(", library_call = {}", Printer::attr_text(itn, l)));
        }
        out.push('}');
        out.push_str(&print_named(p, ssa, None, &[], &[], &self.inputs, &self.outputs, &[]));
        let d = p.attr_dict(itn, &self.attrs, &[]);
        if !d.is_empty() {
            out.push_str(&format!(" attrs = {d}"));
        }
        if !ssa.region(self.region).blocks().is_empty() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.region, true));
        }
        match &self.result_tensors[..] {
            [] => {}
            [t] => out.push_str(&format!(" -> {}", Printer::type_text(itn, *t))),
            ts => out.push_str(&format!(" -> ({})", Printer::types_text(itn, ts.iter().copied()))),
        }
        out
    }
}

impl Generic {
    /// `iterator_types`（`[#linalg.iterator_type<parallel>, ..]`）各维的名字（`parallel`、`reduction`）；
    /// 不是这种数组时为 `None`
    pub fn iterator_names(&self, itn: &Interners) -> Option<Vec<String>> {
        let name = |&x: &Attr| Body::of(itn, x, "linalg.iterator_type")?.strip_prefix('<')?.strip_suffix('>').map(String::from);
        Body::array(itn, self.iterator_types)?.iter().map(name).collect()
    }

    fn arg_names(&self, ssa: &StaticSingleAssignment<'_>, _: usize) -> Vec<Option<String>> {
        let args = ssa.region(self.region).blocks().first().map_or(0, |b| ssa.block(*b).args().len());
        (0..args).map(|i| Some(String::from(if i < self.inputs.len() { "in" } else { "out" }))).collect()
    }
}
