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

use mlircontext::{Attr, Context, Op, Operation, StaticSingleAssignment};

use crate::{Body, Cursor, ParseError, Printer};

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
pub(super) fn parse<T: Op>(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, '_>, name: &str, key: &str) -> Result<T, ParseError> {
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
                    Body::attr(ssa.ctx(), ext, &format!("<{w}>"))
                }
                _ => p.attr()?,
            };
            attrs.push((ssa.ctx().sym(n), value));
            if !p.eat(",") {
                p.expect("}")?;
                break;
            }
        }
    }
    p.expect(":")?;
    let fty = p.fn_ty()?;
    if fty.0.len() != operands.len() {
        return p.err(format!("{} operands present, but expected {}", operands.len(), fty.0.len()));
    }
    for (v, t) in operands.iter().zip(&fty.0) {
        p.typed(ssa, *v, *t);
    }
    let ctx = ssa.ctx();
    let mut op = Operation::new(ctx.sym(name));
    op.operands_mut().extend(operands);
    op.result_types_mut().extend(fty.1.iter().copied());
    op.set_attrs(attrs);
    T::from_op(&op, ctx).map_or_else(|| p.err(format!("`{name}`: invalid attributes or types")), Ok)
}

/// 一项属性：tosa 枚举属性写裸关键字
fn show(ctx: &Context, name: &str, a: Attr) -> String {
    if ctx.attr_data(a).own_type().is_none()
        && Body::name(ctx, a).is_some_and(|n| ["tosa.nan_mode", "tosa.rounding_mode", "tosa.resize_mode", "tosa.block_size"].contains(&n))
        && let Some(w) = Body::text(ctx, a).and_then(|b| b.strip_prefix('<')?.strip_suffix('>'))
    {
        return format!("{name} = {w}");
    }
    Printer::named_text(ctx, ctx.sym(name), a)
}

fn is_default_nan(ctx: &Context, a: Attr) -> bool {
    ctx.attr_data(a).own_type().is_none() && Body::of(ctx, a, "tosa.nan_mode") == Some("<PROPAGATE>")
}

/// 写；`nan` 时省掉 `nan_mode = PROPAGATE`
pub(super) fn print<T: Op>(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, op: &T, nan: bool) -> String {
    let ctx = ssa.ctx();
    let s = op.to_op(ctx);
    let operands = s.operands();
    let mut attrs: Vec<(&str, Attr)> = s.named::<T>(ctx).collect();
    attrs.sort_by_key(|a| a.0);
    if nan && let Some(i) = attrs.iter().position(|a| is_default_nan(ctx, a.1)) {
        attrs.remove(i);
    }
    let mut out = format!(" {}", p.values(operands));
    if !attrs.is_empty() {
        let parts: Vec<String> = attrs.iter().map(|a| show(ctx, a.0, a.1)).collect();
        out.push_str(&format!(" {{{}}}", parts.join(", ")));
    }
    out.push_str(&format!(" : ({}) -> ", Printer::types_text(ctx, operands.iter().map(|v| ssa.value(*v).ty()))));
    out.push_str(&Printer::results_text(ctx, s.result_types()));
    out
}
