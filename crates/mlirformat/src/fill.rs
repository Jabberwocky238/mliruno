//! 类型、属性的 `format` 里一条填几个字段的指令，各方言共用的部分：读在 [`Cursor`] 上，写在 [`Printer`] 上，同名成对。
//! 只一个方言用的放在那个方言里；全部指令列在宏的 `FILLS`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, FloatKind, Ty};

use crate::{ApFloat, ApInt, Cursor, ParseError, Printer, Shaped};

type R<T> = Result<T, ParseError>;

impl Cursor<'_, '_> {
    /// `4x?xf32`：各维（动态的为 [`Shaped::DYNAMIC`]）与元素类型
    pub fn shape(&mut self) -> R<(Vec<i64>, Ty)> {
        let shape = self.dims()?.iter().map(Shaped::dim_len).collect();
        Ok((shape, self.ty()?))
    }

    /// `[1, 2]`
    pub fn ints(&mut self) -> R<Option<Vec<i64>>> {
        self.opt_list("[", "]", Cursor::signed).map(Some)
    }

    /// 整数或 `?`
    pub fn dyn_int(&mut self) -> R<Option<i64>> {
        if self.eat("?") { Ok(None) } else { self.signed().map(Some) }
    }

    /// 可带类型的整数：`2`、`2 : i64`
    pub fn typed_int(&mut self) -> R<i64> {
        let a = self.attr()?;
        let v = self.ctx().attr_data(a).as_i64();
        v.map_or_else(|| self.err("expected integer"), Ok)
    }

    /// 位宽同整数类型 `ty` 的整数
    pub fn sized_int(&mut self, ty: &Ty) -> R<ApInt> {
        let Some((w, _)) = Shaped::int_width_of(*ty, self.ctx()) else { return self.err("expected integer type") };
        let neg = self.eat("-");
        let v: i128 = self.number()?;
        Ok(ApInt::new(w, if neg { -v } else { v }))
    }

    /// `<下界:上界>`
    pub fn range(&mut self) -> R<(Option<i64>, Option<i64>)> {
        self.expect("<")?;
        let lo = self.signed()?;
        self.expect(":")?;
        let hi = self.signed()?;
        self.expect(">")?;
        Ok((Some(lo), Some(hi)))
    }

    /// 浮点数，写法同 MLIR 的 `printFloat`
    pub fn float(&mut self) -> R<String> {
        let a = self.attr_bare()?;
        let text = Printer::attr_untyped(self.ctx(), a);
        ApFloat::parse(FloatKind::F64, &text).map_or_else(|| self.err("expected floating point literal"), |f| Ok(f.print()))
    }

    /// `1.0,2.0`；到右括号为止，可以一个没有
    pub fn floats(&mut self) -> R<Vec<String>> {
        self.until_close(Cursor::float)
    }

    /// 浮点类型
    pub fn float_type<T: From<Ty>>(&mut self) -> R<T> {
        let t = self.ty()?;
        if self.ctx().ty_data(t).float().is_none() {
            return self.err("expressed type must be floating point");
        }
        Ok(t.into())
    }

    /// 不带类型的属性，逗号分隔
    pub fn untyped(&mut self) -> R<Vec<Attr>> {
        self.until_close(Cursor::attr_bare)
    }

    /// 字符串属性
    pub fn string_attr(&mut self) -> R<Attr> {
        if self.at(b'"') { self.attr() } else { self.err("expected a string") }
    }

    /// `键 = 值, ..`，任意的键；按键排好
    pub fn dict_attr(&mut self) -> R<Attr> {
        let mut items = self.until_close(|p| {
            let key = p.ident()?;
            p.expect("=")?;
            Ok((p.ctx().sym(key), p.attr()?))
        })?;
        items.sort_by_key(|a| self.ctx().sym_str(a.0));
        Ok(self.ctx().attr(AttrData::Dict(items.into())))
    }

    /// 逗号分隔的各项，到右括号为止（不读它）；可以一项没有
    pub(crate) fn until_close<T>(&mut self, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        let mut out = Vec::new();
        self.ws();
        while !matches!(self.peek(), Some(b')' | b']' | b'}' | b'>') | None) {
            out.push(f(self)?);
            if !self.eat(",") {
                break;
            }
            self.ws();
        }
        Ok(out)
    }
}

impl Printer<'_> {
    pub fn shape(ctx: &Context, shape: &[i64], elem: &Ty) -> String {
        let mut out: String = shape.iter().map(|&d| if d == Shaped::DYNAMIC { String::from("?x") } else { format!("{d}x") }).collect();
        out.push_str(&Printer::type_text(ctx, *elem));
        out
    }

    pub fn ints(_: &Context, v: &Option<Vec<i64>>) -> String {
        format!("{:?}", v.as_deref().unwrap_or_default())
    }

    pub fn dyn_int(_: &Context, v: &Option<i64>) -> String {
        v.map_or_else(|| String::from("?"), |v| format!("{v}"))
    }

    pub fn typed_int(_: &Context, v: &i64) -> String {
        format!("{v} : i64")
    }

    pub fn sized_int(_: &Context, v: &ApInt, _: &Ty) -> String {
        format!("{}", v.signed())
    }

    pub fn range(_: &Context, lo: &Option<i64>, hi: &Option<i64>) -> String {
        lo.zip(*hi).map_or_else(String::new, |(lo, hi)| format!("<{lo}:{hi}>"))
    }

    pub fn float(_: &Context, v: &str) -> String {
        String::from(v)
    }

    pub fn floats(_: &Context, v: &[String]) -> String {
        v.join(",")
    }

    pub fn float_type<T: Copy + Into<Option<Ty>>>(ctx: &Context, t: &T) -> String {
        (*t).into().map_or_else(String::new, |t| Printer::type_text(ctx, t))
    }

    pub fn untyped(ctx: &Context, v: &[Attr]) -> String {
        v.iter().map(|&a| Printer::attr_untyped(ctx, a)).collect::<Vec<_>>().join(", ")
    }

    pub fn string_attr(ctx: &Context, a: &Attr) -> String {
        Printer::attr_text(ctx, *a)
    }

    pub fn dict_attr(ctx: &Context, a: &Attr) -> String {
        let AttrData::Dict(items) = ctx.attr_data(*a) else { return String::new() };
        items.iter().map(|&(k, v)| format!("{} = {}", ctx.sym_str(k), Printer::attr_text(ctx, v))).collect::<Vec<_>>().join(", ")
    }
}
