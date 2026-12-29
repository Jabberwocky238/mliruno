//! 函数类 op（`func.func`、`gpu.func` 等）共用的签名读写，对应 MLIR 的 `function_interface_impl`。
//!
//! 参数：带函数体时写 `%arg0: t {attrs}`，声明时只写 `t {attrs}`；结果：单个且无属性时写 `-> t`，否则 `-> (t {attrs}, ..)`。
//! 每个参数 / 结果的属性存成 `[{..}, {}, ..]`（全为空时不存）。

use mlircontext::{Attribute, BlockId, Interners, IntoStatic, NamedAttr, Str, Ty, TypeData};

use crate::{Cursor, ParseError, Printer, SsaCfg};

/// 在 region 之前写出的一个入口块参数：名字、类型、位置
pub(crate) type EntryArg<'a> = (Str<'a>, Ty, Option<Str<'a>>);

/// 读到的参数：带名字的（region 之前写出的入口块参数）、各参数类型、各参数的属性
pub(crate) struct Args<'a> {
    pub named: Vec<EntryArg<'a>>,
    pub types: Vec<Ty>,
    pub attrs: Vec<Vec<NamedAttr<'static>>>,
}

/// `(%arg0: t {attrs}, ..)` 或 `(t {attrs}, ..)`
pub(crate) fn parse_args<'a>(p: &mut Cursor<'_, 'a>) -> Result<Args<'a>, ParseError> {
    parse_args_variadic(p, false).map(|(a, _)| a)
}

/// 同 [`parse_args`]，`allow_variadic` 时末尾可以写 `...`（`llvm.func`）：返回参数与是否变参
pub(crate) fn parse_args_variadic<'a>(p: &mut Cursor<'_, 'a>, allow_variadic: bool) -> Result<(Args<'a>, bool), ParseError> {
    let mut a = Args { named: Vec::new(), types: Vec::new(), attrs: Vec::new() };
    let mut variadic = false;
    p.expect("(")?;
    if p.eat(")") {
        return Ok((a, variadic));
    }
    loop {
        p.ws();
        if allow_variadic && p.eat("...") {
            variadic = true;
            break;
        }
        if p.peek() == Some(b'%') {
            let name = p.value_name()?;
            p.expect(":")?;
            let ty = p.ty()?;
            let attrs = p.opt_dict()?;
            let loc = p.opt_loc()?;
            a.types.push(ty);
            a.named.push((name, ty, loc));
            a.attrs.push(attrs.into_iter().map(IntoStatic::into_static).collect());
        } else {
            a.types.push(p.ty()?);
            a.attrs.push(p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect());
        }
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    Ok((a, variadic))
}

/// `-> t` / `-> (t {attrs}, ..)`；没有 `->` 时没有结果
pub(crate) fn parse_results(p: &mut Cursor<'_, '_>) -> Result<(Vec<Ty>, Vec<Vec<NamedAttr<'static>>>), ParseError> {
    let (mut types, mut attrs) = (Vec::new(), Vec::new());
    if !p.eat("->") {
        return Ok((types, attrs));
    }
    if p.eat("(") {
        if !p.eat(")") {
            loop {
                types.push(p.ty()?);
                attrs.push(p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect());
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
        }
    } else {
        types.push(p.ty()?);
        attrs.push(Vec::new());
    }
    Ok((types, attrs))
}

/// 每个参数 / 结果的属性字典：全为空时为 `None`，否则 `[{..}, {}, ..]`
pub(crate) fn per_value(dicts: Vec<Vec<NamedAttr<'static>>>) -> Option<Attribute<'static>> {
    if dicts.iter().all(Vec::is_empty) {
        return None;
    }
    Some(Attribute::Array(dicts.into_iter().map(Attribute::Dict).collect()))
}

/// [`per_value`] 的第 `i` 个字典（没有为空）
pub(crate) fn dict_at<'x>(a: &'x Option<Attribute<'static>>, i: usize) -> &'x [NamedAttr<'static>] {
    match a {
        Some(Attribute::Array(xs)) => match xs.get(i) {
            Some(Attribute::Dict(d)) => d,
            _ => &[],
        },
        _ => &[],
    }
}

/// ` {a = 1}`，空字典为空串
pub(crate) fn dict_text(d: &[NamedAttr<'_>]) -> String {
    if d.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = d.iter().map(|a| format!("{a}")).collect();
    format!(" {{{}}}", parts.join(", "))
}

/// `(%arg0: t {attrs}, ..)`（有入口块时）或 `(t {attrs}, ..)`
pub(crate) fn print_args(p: &Printer<'_>, ssa: &SsaCfg<'_>, entry: Option<BlockId>, inputs: &[Ty], arg_attrs: &Option<Attribute<'static>>) -> String {
    let args: Vec<String> = inputs
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let t = Printer::type_text(ssa.interners(), t);
            let d = dict_text(dict_at(arg_attrs, i));
            match entry.and_then(|b| ssa.block(b).args().get(i).copied()) {
                // 带函数体时参数属性按 region 参数打印：mlir-opt 不统计其中的别名
                Some(v) => format!("{}: {t}{}{}", p.value(v), p.unvisited(&d), p.arg_loc(ssa, v)),
                None => format!("{t}{d}"),
            }
        })
        .collect();
    format!("({})", args.join(", "))
}

/// ` -> t` / ` -> (t {attrs}, ..)`；没有结果为空串
pub(crate) fn print_results(itn: &Interners, results: &[Ty], res_attrs: &Option<Attribute<'static>>) -> String {
    let any_attrs = (0..results.len()).any(|i| !dict_at(res_attrs, i).is_empty());
    match results {
        [] => String::new(),
        [t] if !any_attrs && !matches!(itn.ty_data(*t), TypeData::Function { .. }) => format!(" -> {}", Printer::type_text(itn, *t)),
        ts => {
            let parts: Vec<String> = ts.iter().enumerate().map(|(i, t)| format!("{}{}", Printer::type_text(itn, *t), dict_text(dict_at(res_attrs, i)))).collect();
            format!(" -> ({})", parts.join(", "))
        }
    }
}
