use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$pass_name (`with` `options` `=` custom<ApplyRegisteredPassOptions>($options, $dynamic_options)^)? `to` $target attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.apply_registered_pass",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformParamTypeInterface(dynamic_options), TransformHandleTypeInterface(result), ApplyRegisteredPass(options, dynamic_options), StrAttr(pass_name))
)]
pub struct ApplyRegisteredPassOp {
    pub target: ValueId,
    pub pass_name: Attribute<'static>,
    #[attr(default = "{}")]
    pub options: Option<Attribute<'static>>,
    pub dynamic_options: Vec<ValueId>,
    pub result: Ty,
}

impl<'a> IRParse<'a> for ApplyRegisteredPassOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.apply_registered_pass", false);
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
                let key = if p.peek() == Some(b'"') { p.string()? } else { p.ident()? };
                // 同通用格式的字典：能写成裸标识符的名字不带引号
                let key: mlircontext::Str<'a> = if is_bare(key) { key.into() } else { format!("\"{key}\"").into() };
                p.expect("=")?;
                let v = option_value(p, ssa, &mut dynamic)?;
                Ok(mlircontext::NamedAttr { name: key, value: Some(v) })
            })?;
            entries.sort_by(|a, b| a.name.trim_matches('"').cmp(b.name.trim_matches('"')));
            f.attr("options", Attribute::Dict(entries));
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
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = format!(" {}", self.pass_name);
        if let Some(Attribute::Dict(d)) = &self.options
            && !d.is_empty()
        {
            let parts: Vec<String> = d.iter().map(|a| format!("{} = {}", key_text(&a.name), a.value.as_ref().map_or_else(String::new, |v| show_option(p, v, &self.dynamic_options)))).collect();
            out.push_str(&format!(" with options = {{{}}}", parts.join(", ")));
        }
        out.push_str(&format!(" to {}", p.value(self.target)));
        out.push_str(&syntax::dict(p, ssa.interners(), &s, &["pass_name", "options"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

/// 选项值：属性、`%operand`（记成 `#transform.param_operand<index = N : i64>`）或二者的数组
fn option_value<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, dynamic: &mut Vec<ValueId>) -> Result<Attribute<'a>, ParseError> {
    if p.eat("[") {
        let items = p.list("]", |p| option_value(p, ssa, dynamic))?;
        return Ok(Attribute::Array(items));
    }
    if p.at(b'%') {
        dynamic.push(p.value(ssa)?);
        let text = format!("#transform.param_operand<index = {} : i64>", dynamic.len() - 1);
        return crate::text::parse_attr(ssa.interners(), &text).map(Into::into);
    }
    p.attr()
}

/// `#transform.param_operand<index = N : i64>` 的 N
fn param_index(a: &Attribute<'_>) -> Option<usize> {
    let Attribute::Extended { ext, .. } = a else { return None };
    if &*ext.name != "transform.param_operand" {
        return None;
    }
    let body = ext.body.as_deref()?;
    body.trim_start_matches("<index = ").split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

fn show_option(p: &Printer<'_>, a: &Attribute<'_>, dynamic: &[ValueId]) -> String {
    if let Some(k) = param_index(a)
        && let Some(v) = dynamic.get(k)
    {
        return p.value(*v);
    }
    if let Attribute::Array(items) = a {
        let parts: Vec<String> = items.iter().map(|i| show_option(p, i, dynamic)).collect();
        return format!("[{}]", parts.join(", "));
    }
    format!("{a}")
}

fn is_bare(k: &str) -> bool {
    k.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && k.chars().all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c))
}

/// 选项名一律写成字符串（MLIR 打印 `StringAttr`）
fn key_text(k: &str) -> String {
    format!("\"{}\"", k.trim_matches('"'))
}
