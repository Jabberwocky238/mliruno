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

use mlircontext::{Attr, AttrTrait, Context, Op, Operation, StaticSingleAssignment};

use super::{BlockSize, NanPropagationMode, ResizeMode, RoundingMode};
use crate::{Cases, Cursor, ParseError, Printer};

/// 读：操作数、属性表、函数类型，拼成 `name` 的 op 再转成结构体；`key` 是可写裸关键字的枚举属性 `E` 的名字
pub(super) fn parse<T: Op, E: Cases + AttrTrait>(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, '_>, name: &str, key: &str) -> Result<T, ParseError> {
    let operands = p.values(ssa)?;
    let mut attrs = Vec::new();
    if p.eat("{") && !p.eat("}") {
        loop {
            p.ws();
            let n = p.ident()?;
            p.expect("=")?;
            p.ws();
            let bare = n == key && p.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_');
            let value = if bare {
                let w = p.ident()?;
                let Some(e) = E::from_word(w) else { return p.err(format!("`{w}` is not a case")) };
                e.attr(ssa.ctx())
            } else {
                p.attr()?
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

/// 四种 tosa 枚举属性的关键字
fn word(ctx: &Context, a: Attr) -> Option<&'static str> {
    let nan = NanPropagationMode::of(a, ctx).map(Cases::word);
    nan.or_else(|| RoundingMode::of(a, ctx).map(Cases::word)).or_else(|| ResizeMode::of(a, ctx).map(Cases::word)).or_else(|| BlockSize::of(a, ctx).map(Cases::word))
}

/// 一项属性：tosa 枚举属性写裸关键字
fn show(ctx: &Context, name: &str, a: Attr) -> String {
    match word(ctx, a) {
        Some(w) => format!("{name} = {w}"),
        None => Printer::named_text(ctx, ctx.sym(name), a),
    }
}

/// 写；`nan` 时省掉 `nan_mode = PROPAGATE`
pub(super) fn print<T: Op>(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, op: &T, nan: bool) -> String {
    let ctx = ssa.ctx();
    let s = op.to_op(ctx);
    let operands = s.operands();
    let mut attrs: Vec<(&str, Attr)> = s.named::<T>(ctx).collect();
    attrs.sort_by_key(|a| a.0);
    if nan && let Some(i) = attrs.iter().position(|a| NanPropagationMode::of(a.1, ctx) == Some(NanPropagationMode::PROPAGATE)) {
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
