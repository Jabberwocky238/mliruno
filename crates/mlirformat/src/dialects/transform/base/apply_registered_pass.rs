use super::*;

use mlircontext::{Attr, AttrData, Interners};

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$pass_name (`with` `options` `=` custom<ApplyRegisteredPassOptions>($options, $dynamic_options)^)? `to` $target attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.apply_registered_pass",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformParamTypeInterface(dynamic_options), TransformHandleTypeInterface(result), ApplyRegisteredPass(options, dynamic_options), StrAttr(pass_name))
)]
pub struct ApplyRegisteredPassOp {
    pub target: ValueId,
    pub pass_name: Attr,
    #[attr(default = "{}")]
    pub options: Option<Attr>,
    pub dynamic_options: Vec<ValueId>,
    pub result: Ty,
}

impl<'a> IRParse<'a> for ApplyRegisteredPassOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.apply_registered_pass", false);
        let name = p.attr()?;
        f.attr("pass_name", name);
        let mut dynamic = Vec::new();
        if p.eat_kw("with") {
            if !p.eat_kw("options") {
                return p.err("expected `options`");
            }
            p.expect("=")?;
            p.expect("{")?;
            let mut entries = p.list("}", |p| {
                p.ws();
                let key = if p.peek() == Some(b'"') { p.string()? } else { String::from(p.ident()?) };
                // 同通用格式的字典：能写成裸标识符的名字不带引号
                let key = p.interners().sym(&if is_bare(&key) { key } else { Printer::quoted(&key) });
                p.expect("=")?;
                let v = option_value(p, ssa, &mut dynamic)?;
                Ok((key, v))
            })?;
            let itn = p.interners();
            entries.sort_by_key(|a| itn.sym_str(a.0).trim_matches('"'));
            f.attr("options", itn.attr(AttrData::Dict(entries.into())));
        }
        if !p.eat_kw("to") {
            return p.err("expected `to`");
        }
        let target = p.value(ssa)?;
        f.operand(target);
        f.operands(&dynamic);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for ApplyRegisteredPassOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!(" {}", Printer::attr_text(itn, self.pass_name));
        if let Some(AttrData::Dict(d)) = self.options.map(|a| itn.attr_data(a))
            && !d.is_empty()
        {
            let parts: Vec<String> = d.iter().map(|&(n, a)| format!("{} = {}", key_text(itn.sym_str(n)), show_option(p, itn, a, &self.dynamic_options))).collect();
            out.push_str(&format!(" with options = {{{}}}", parts.join(", ")));
        }
        out.push_str(&format!(" to {}", p.value(self.target)));
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["pass_name", "options"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

/// 选项值：属性、`%operand`（记成 `#transform.param_operand<index = N : i64>`）或二者的数组
fn option_value(p: &mut Cursor<'_, '_>, ssa: &mut StaticSingleAssignment<'_>, dynamic: &mut Vec<ValueId>) -> Result<Attr, ParseError> {
    if p.eat("[") {
        let items = p.list("]", |p| option_value(p, ssa, dynamic))?;
        return Ok(p.interners().attr(AttrData::Array(items.into())));
    }
    if p.at(b'%') {
        dynamic.push(p.value(ssa)?);
        return Ok(Body::attr(p.interners(), "transform.param_operand", &format!("<index = {} : i64>", dynamic.len() - 1)));
    }
    p.attr()
}

/// `#transform.param_operand<index = N : i64>` 的 N
fn param_index(itn: &Interners, a: Attr) -> Option<usize> {
    let body = Body::of(itn, a, "transform.param_operand")?;
    body.trim_start_matches("<index = ").split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

fn show_option(p: &Printer<'_>, itn: &Interners, a: Attr, dynamic: &[ValueId]) -> String {
    if let Some(k) = param_index(itn, a)
        && let Some(v) = dynamic.get(k)
    {
        return p.value(*v);
    }
    if let Some(items) = Body::array(itn, a) {
        let parts: Vec<String> = items.iter().map(|&i| show_option(p, itn, i, dynamic)).collect();
        return format!("[{}]", parts.join(", "));
    }
    Printer::attr_text(itn, a)
}

fn is_bare(k: &str) -> bool {
    k.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && k.chars().all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c))
}

/// 选项名一律写成字符串（MLIR 打印 `StringAttr`）
fn key_text(k: &str) -> String {
    format!("\"{}\"", k.trim_matches('"'))
}
