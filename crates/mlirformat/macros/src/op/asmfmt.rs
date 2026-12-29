//! `asmfmt = ".."` 段：汇编格式（SPEC 6.8.1）在编译期解析，生成 `AsmParse` / `AsmPrint`。
//!
//! 元素同 `format`：字面量（第一个是助记符）、`$f`（交给字段类型读写）、可选组 `( .. $f^)?`。
//! 寄存器 operand 读完整行后经 `read_reg` 连到当前值，寄存器结果经 `def_reg` 登记（含格式里没出现的，如条件标志；
//! 条件隐式 operand `#[dtype(reg = R, when = f)]` 在 `f` 成立时才接）；
//! 没出现的单个 successor 是落空目标，取布局上的下一块。

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error, LitStr};

use super::format::{Elem, parse};
use super::mc::Item;
use super::{Arity, Field, Role, Schema};

/// 字段在汇编 / 机器码里的种类
pub enum Kind<'s> {
    /// 寄存器 operand：寄存器类型（`#[dtype(reg = R)]` 的 `R`）
    RegOperand(&'s syn::Ident),
    /// 寄存器结果
    RegResult,
    Successor,
    /// 其余：立即数、符号、标志 …
    Value,
}

/// `f` 的种类；不能出现在汇编 / 机器码里的报错
pub fn kind<'s>(s: &'s Schema, f: &'s Field, err: &dyn Fn(String) -> Error) -> syn::Result<Kind<'s>> {
    Ok(match (&f.role, f.arity) {
        (Role::Operand { var: Some(r) }, Arity::One) if s.by_ident(r).is_none() => Kind::RegOperand(r),
        (Role::Result { .. }, Arity::One) if f.reg => Kind::RegResult,
        (Role::Successor, Arity::One) => Kind::Successor,
        (Role::Prop { .. }, _) => Kind::Value,
        _ => return Err(err(format!("`${}` 不能出现在 asmfmt / mcfmt 里（须为寄存器、单个 successor 或属性）", f.name))),
    })
}

/// 寄存器 operand 的局部变量名
pub fn reg_local(f: &Field) -> syn::Ident {
    format_ident!("__r_{}", f.ident)
}

/// 读完后：寄存器 operand 连到当前值、寄存器结果登记写入（按字段顺序）
pub fn track(s: &Schema) -> TokenStream {
    let root = &s.root;
    let mut out = TokenStream::new();
    for f in &s.fields {
        let id = &f.ident;
        match &f.role {
            Role::Operand { var: Some(r) } if f.arity == Arity::One && s.by_ident(r).is_none() => {
                let l = reg_local(f);
                out.extend(quote! {
                    let __t = #root::Reg::ty(#l, ssa.cfg().interners());
                    __op.#id = p.read_reg(ssa, #root::Reg::unit(&#l), __t);
                });
            }
            // 条件隐式 operand：条件成立才接上寄存器的当前值
            Role::Operand { var: Some(r) } if f.when.is_some() => {
                let w = &f.when;
                out.extend(quote! {
                    if #root::ImpliesReg::implies_reg(&__op.#w) {
                        let __d = <#r as ::core::default::Default>::default();
                        let __t = #root::Reg::ty(__d, ssa.cfg().interners());
                        __op.#id = ::core::option::Option::Some(p.read_reg(ssa, #root::Reg::unit(&__d), __t));
                    }
                });
            }
            _ => {}
        }
    }
    for f in &s.fields {
        if matches!(f.role, Role::Result { .. }) && f.reg {
            let id = &f.ident;
            out.extend(match f.arity {
                Arity::One => quote!(p.def_reg(#root::Reg::def_unit(&__op.#id));),
                _ => quote!(for __r in __op.#id.iter() { p.def_reg(#root::Reg::def_unit(__r)); }),
            });
        }
    }
    out
}

/// 寄存器 operand 的局部变量（初值为缺省寄存器：格式里没出现的就用它，如条件标志）
pub fn reg_locals(s: &Schema) -> TokenStream {
    let mut out = TokenStream::new();
    for f in &s.fields {
        if let Role::Operand { var: Some(r) } = &f.role
            && f.arity == Arity::One
            && s.by_ident(r).is_none()
        {
            let l = reg_local(f);
            out.extend(quote!(let mut #l = <#r as ::core::default::Default>::default();));
        }
    }
    out
}

/// 打印 / 编码前：取出 `fields` 里各寄存器 operand 的寄存器（取自值的类型），再按绑定（`{rd.wide, rn.wide}:1`）
/// 把 operand 的成员改成源的值——源是组里第一个不是寄存器 operand 的量（没有则第一个）。读宽由 op 决定（SPEC 6.7）。
pub fn print_locals(s: &Schema, fields: &[String], ties: &[Vec<Item>], err: &dyn Fn(String) -> Error) -> syn::Result<TokenStream> {
    let root = &s.root;
    let op = &s.op;
    let mut out = TokenStream::new();
    let mut done: Vec<&str> = Vec::new();
    let all = fields.iter().map(String::as_str).chain(ties.iter().flatten().map(|i| i.field.as_str()));
    for n in all {
        let f = s.field(n).ok_or_else(|| err(format!("`{n}` 不是字段")))?;
        if done.contains(&n) {
            continue;
        }
        done.push(n);
        if let Kind::RegOperand(r) = kind(s, f, err)? {
            let (id, l) = (&f.ident, reg_local(f));
            out.extend(quote!(let mut #l = <#r as #root::Reg>::of_value(ssa, self.#id, #op)?;));
        }
    }
    for group in ties {
        let is_operand = |i: &Item| s.field(&i.field).is_some_and(|f| matches!(kind(s, f, err), Ok(Kind::RegOperand(_))));
        let src = group.iter().find(|i| !is_operand(i)).unwrap_or(&group[0]);
        let src_expr = item_expr(s, src, false, err)?;
        for it in group {
            if it != src && is_operand(it) && it.member.is_some() {
                let dst = item_expr(s, it, false, err)?;
                out.extend(quote!(#dst = #src_expr;));
            }
        }
    }
    Ok(out)
}

/// 量的表达式：寄存器 operand 用局部变量，其余用字段（`parse` 时为 `__op.`，否则 `self.`）
pub fn item_expr(s: &Schema, it: &Item, parse: bool, err: &dyn Fn(String) -> Error) -> syn::Result<TokenStream> {
    let f = s.field(&it.field).ok_or_else(|| err(format!("`{}` 不是字段", it.field)))?;
    let base = match kind(s, f, err)? {
        Kind::RegOperand(_) => {
            let l = reg_local(f);
            quote!(#l)
        }
        _ => {
            let id = &f.ident;
            if parse { quote!(__op.#id) } else { quote!(self.#id) }
        }
    };
    Ok(match &it.member {
        Some(m) => {
            let m = format_ident!("{m}");
            quote!(#base.#m)
        }
        None => base,
    })
}

fn names(elems: &[Elem], out: &mut Vec<String>) {
    for e in elems {
        match e {
            Elem::Var(n) => out.push(n.clone()),
            Elem::Group { elems, .. } => names(elems, out),
            _ => {}
        }
    }
}

struct Gen<'s> {
    s: &'s Schema,
    ties: &'s [Vec<Item>],
    op: String,
    err: &'s dyn Fn(String) -> Error,
}

impl Gen<'_> {
    fn field(&self, n: &str) -> syn::Result<&Field> {
        self.s.field(n).ok_or_else(|| (self.err)(format!("asmfmt 中的 `${n}` 不是字段")))
    }

    fn is_bool(f: &Field) -> bool {
        matches!(&f.ty, syn::Type::Path(p) if p.path.is_ident("bool"))
    }

    fn print(&self, elems: &[Elem], anchor: Option<&str>) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let op = &self.op;
        let mut out = TokenStream::new();
        for e in elems {
            out.extend(match e {
                Elem::Lit(l) => quote!(pr.push(&mut out, #l);),
                // bool 锚点只是有无的标志，本身不打印
                Elem::Var(n) if anchor == Some(n.as_str()) && Self::is_bool(self.field(n)?) => quote!(),
                Elem::Var(n) => {
                    let f = self.field(n)?;
                    let id = &f.ident;
                    let text = match kind(self.s, f, self.err)? {
                        Kind::RegOperand(_) => {
                            let l = reg_local(f);
                            quote!(#root::Reg::name_in(&#l, #op)?)
                        }
                        Kind::RegResult => quote!(#root::Reg::name_in(&self.#id, #op)?),
                        Kind::Successor => quote!(::std::string::String::from(pr.label(self.#id)?)),
                        Kind::Value => quote!(#root::AsmValue::asm_print(&self.#id)?),
                    };
                    quote!(pr.push(&mut out, &#text);)
                }
                Elem::Group { anchor: a, elems } => {
                    let f = self.field(a)?;
                    let (id, ty) = (&f.ident, &f.ty);
                    let body = self.print(elems, Some(a))?;
                    if Self::is_bool(f) {
                        quote!(if self.#id { #body })
                    } else {
                        // 非 bool 锚点同 format：属性不取缺省值时才写出这一组
                        let sp = super::spec(root, f);
                        quote!(if <#ty as #root::PropValue>::present(&self.#id, ssa.cfg().interners(), &#sp) { #body })
                    }
                }
                _ => return Err((self.err)("asmfmt 只能有字面量、`$f` 与可选组".into())),
            });
        }
        Ok(out)
    }

    /// 读完后的绑定：组里写在汇编里的量须相同，没写的照抄
    fn parse_ties(&self, mentioned: &[String]) -> syn::Result<TokenStream> {
        let mut out = TokenStream::new();
        for group in self.ties {
            let (read, rest): (Vec<&Item>, Vec<&Item>) = group.iter().partition(|i| mentioned.contains(&i.field));
            let Some((first, others)) = read.split_first() else { continue };
            let src = item_expr(self.s, first, true, self.err)?;
            for o in others {
                let e = item_expr(self.s, o, true, self.err)?;
                let msg = format!("{}: `{}` 与 `{}` 不一致", self.op, first.field, o.field);
                out.extend(quote!(if #e != #src { return p.err(#msg); }));
            }
            for o in rest {
                let e = item_expr(self.s, o, true, self.err)?;
                out.extend(quote!(#e = #src;));
            }
        }
        Ok(out)
    }

    fn parse(&self, elems: &[Elem], anchor: Option<&str>) -> syn::Result<TokenStream> {
        let root = &self.s.root;
        let mut out = TokenStream::new();
        for e in elems {
            out.extend(match e {
                Elem::Lit(l) => quote!(p.expect_lit(#l)?;),
                Elem::Var(n) if anchor == Some(n.as_str()) && Self::is_bool(self.field(n)?) => quote!(),
                Elem::Var(n) => {
                    let f = self.field(n)?;
                    let (id, ty) = (&f.ident, &f.ty);
                    match kind(self.s, f, self.err)? {
                        Kind::RegOperand(r) => {
                            let l = reg_local(f);
                            quote!(#l = p.reg::<#r>()?;)
                        }
                        Kind::RegResult => quote!(__op.#id = p.reg::<#ty>()?;),
                        Kind::Successor => quote!(__op.#id = p.label(ssa)?;),
                        Kind::Value => quote!(__op.#id = <#ty as #root::AsmValue>::asm_parse(p)?;),
                    }
                }
                Elem::Group { anchor: a, elems } => {
                    let Some((Elem::Lit(first), rest)) = elems.split_first() else {
                        return Err((self.err)("asmfmt 可选组须以字面量开头".into()));
                    };
                    let f = self.field(a)?;
                    let id = &f.ident;
                    let body = self.parse(rest, Some(a))?;
                    // 没写这一组：bool 锚点为假，其余锚点保持缺省值（`Default`）
                    let set = if Self::is_bool(f) { quote!(__op.#id = true;) } else { quote!() };
                    quote! {
                        if p.lit(#first) {
                            #set
                            #body
                        }
                    }
                }
                _ => return Err((self.err)("asmfmt 只能有字面量、`$f` 与可选组".into())),
            });
        }
        Ok(out)
    }
}

pub fn expand(s: &Schema, lit: &LitStr, ties: &[Vec<Item>]) -> syn::Result<TokenStream> {
    let root = &s.root;
    let err = |m: String| Error::new(lit.span(), format!("{}: {m}", s.op));
    let elems = parse(&lit.value()).map_err(err)?;
    let Some((Elem::Lit(mnemonic), rest)) = elems.split_first() else {
        return Err(err("asmfmt 须以助记符字面量开头".into()));
    };
    let g = Gen { s, ties, op: s.op.clone(), err: &err };
    let print = g.print(rest, None)?;
    let parse = g.parse(rest, None)?;
    let mut mentioned = Vec::new();
    names(rest, &mut mentioned);
    let locals_print = print_locals(s, &mentioned, ties, &err)?;
    let ties_parse = g.parse_ties(&mentioned)?;
    // 没出现的单个 successor：落空目标，布局上的下一块
    let falls: Vec<TokenStream> = s
        .fields
        .iter()
        .filter(|f| matches!(f.role, Role::Successor) && f.arity == Arity::One && !mentioned.contains(&f.name))
        .map(|f| {
            let id = &f.ident;
            quote!(__op.#id = p.next_block(ssa);)
        })
        .collect();
    let locals = reg_locals(s);
    let track = track(s);
    let ident = &s.ident;
    let not = format!("不是 {mnemonic}");
    Ok(quote! {
        impl<'a> #root::AsmParse<'a> for #ident {
            const MNEMONICS: &'static [&'static str] = &[#mnemonic];

            #[allow(unused_variables, unused_mut)]
            fn asm_parse(ctx: &#root::Context, ssa: &mut #root::StaticSingleAssignment<'_>, p: &mut #root::AsmCursor<'_>) -> ::core::result::Result<Self, #root::ParseError> {
                let mut __op = <Self as ::core::default::Default>::default();
                #locals
                if p.word()? != #mnemonic {
                    return p.err(#not);
                }
                #parse
                p.end_line()?;
                #ties_parse
                #(#falls)*
                #track
                ::core::result::Result::Ok(__op)
            }
        }

        impl #root::AsmPrint for #ident {
            #[allow(unused_variables)]
            fn asm_print(&self, ctx: &#root::Context, ssa: &#root::StaticSingleAssignment<'_>, pr: &#root::AsmPrinter) -> ::core::result::Result<::std::string::String, #root::PrintError> {
                #locals_print
                let mut out = ::std::string::String::from(#mnemonic);
                #print
                ::core::result::Result::Ok(out)
            }
        }
    })
}
