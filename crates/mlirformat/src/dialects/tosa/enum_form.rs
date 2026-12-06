//! 带枚举属性的 tosa op 的 custom 形式（MLIR 的 `parseWithEnumHandling` / `printWithEnumHandling` /
//! `printWithNanPropagationHandling`）：
//!
//! `%a, %b {name = attr, mode = BILINEAR, ..} : (t, u) -> r`
//!
//! 属性表里写全部属性（properties 与可丢弃属性，按名字排序）；四种 tosa 枚举属性写裸关键字。
//! 读时只有本 op 的那个枚举属性（`key`）可以写裸关键字，也可以写完整的 `#tosa.<..><..>`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, Operation, OperationState, Str, Type, ValueId};

use crate::{Cursor, ParseError, Printer, SsaCfg};

/// 属性名对应的 tosa 枚举属性名
fn enum_attr_name(key: &str) -> Option<&'static str> {
    Some(match key {
        "nan_mode" => "tosa.nan_mode",
        "rounding_mode" => "tosa.rounding_mode",
        "mode" => "tosa.resize_mode",
        "block_size" => "tosa.block_size",
        _ => return None,
    })
}

/// 读：操作数、属性表、函数类型，拼成 `name` 的 op 再转成结构体；`key` 是可写裸关键字的枚举属性名
pub(super) fn parse<'a, T>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>, name: &'static str, key: &str) -> Result<T, ParseError>
where
    T: for<'x> TryFrom<&'x Operation<'a>>,
{
    let operands = p.values(ssa)?;
    let mut attrs = Vec::new();
    if p.eat("{") && !p.eat("}") {
        loop {
            p.ws();
            let n = p.ident()?;
            p.expect("=")?;
            p.ws();
            let bare = n == key && p.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_');
            let value = match enum_attr_name(key) {
                Some(ext) if bare => {
                    let w = p.ident()?;
                    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from(ext), body: Some(Str::from(format!("<{w}>"))), params: Vec::new() }), ty: None }
                }
                _ => p.attr()?,
            };
            attrs.push(NamedAttr { name: n.into(), value: Some(value) });
            if !p.eat(",") {
                p.expect("}")?;
                break;
            }
        }
    }
    p.expect(":")?;
    let fty = p.fn_ty()?;
    if fty.inputs.len() != operands.len() {
        return p.err(format!("{} operands present, but expected {}", operands.len(), fty.inputs.len()));
    }
    for (v, t) in operands.iter().zip(&fty.inputs) {
        p.typed(ssa, *v, t.clone());
    }
    let mut op = Operation::new(name);
    op.operands_mut().extend(operands);
    op.result_types_mut().extend(fty.results);
    op.attrs_mut().extend(attrs);
    T::try_from(&op).map_or_else(|_| p.err(format!("`{name}`: invalid attributes or types")), Ok)
}

/// 一项属性：tosa 枚举属性写裸关键字
fn show(a: &NamedAttr<'_>) -> String {
    if let Some(Attribute::Extended { ext, ty: None }) = &a.value
        && ["tosa.nan_mode", "tosa.rounding_mode", "tosa.resize_mode", "tosa.block_size"].contains(&&*ext.name)
        && let Some(w) = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>'))
    {
        return format!("{} = {w}", a.name);
    }
    format!("{a}")
}

fn is_default_nan(a: &NamedAttr<'_>) -> bool {
    matches!(&a.value, Some(Attribute::Extended { ext, ty: None }) if &*ext.name == "tosa.nan_mode" && ext.body.as_deref() == Some("<PROPAGATE>"))
}

/// 写；`nan` 时省掉 `nan_mode = PROPAGATE`
pub(super) fn print(p: &Printer<'_>, ssa: &SsaCfg<'_>, s: &OperationState<'_>, nan: bool) -> String {
    let operands: Vec<ValueId> = s.operands.concat();
    let mut attrs: Vec<NamedAttr<'_>> = match &s.props {
        Some(Attribute::Dict(d)) => d.to_vec(),
        _ => Vec::new(),
    };
    attrs.extend(s.attrs.iter().cloned());
    attrs.sort_by(|a, b| a.name.cmp(&b.name));
    if nan && let Some(i) = attrs.iter().position(is_default_nan) {
        attrs.remove(i);
    }
    let mut out = format!(" {}", p.values(&operands));
    if !attrs.is_empty() {
        let parts: Vec<String> = attrs.iter().map(show).collect();
        out.push_str(&format!(" {{{}}}", parts.join(", ")));
    }
    let ins: Vec<Type<'_>> = operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
    let results: Vec<Type<'_>> = s.results.concat();
    out.push_str(&format!(" : ({}) -> ", mlircontext::Type::join(&ins)));
    match &results[..] {
        [t] if !matches!(t, Type::Function(_)) => out.push_str(&format!("{t}")),
        ts => out.push_str(&format!("({})", mlircontext::Type::join(ts))),
    }
    out
}
