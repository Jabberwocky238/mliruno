use proc_macro2::TokenStream as Ts;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Error, Fields, Ident, ItemStruct, LitStr, Meta, Token, Type, parse_quote};

pub struct OpArgs {
    name: LitStr,
    format: Option<LitStr>,
    results: Vec<Ident>,
    custom: bool,
    /// `segments = "operands" | "results" | "both" | "none"`: which `*SegmentSizes` the op carries
    segments: Option<LitStr>,
}

impl Parse for OpArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut a = Self { name: input.parse()?, format: None, results: Vec::new(), custom: false, segments: None };
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            match key.to_string().as_str() {
                "format" => {
                    input.parse::<Token![=]>()?;
                    a.format = Some(input.parse()?);
                }
                "results" => {
                    let c;
                    syn::parenthesized!(c in input);
                    a.results = Punctuated::<Ident, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                }
                "custom" => a.custom = true,
                "segments" => {
                    input.parse::<Token![=]>()?;
                    a.segments = Some(input.parse()?);
                }
                _ => return Err(Error::new(key.span(), "expected `format = \"...\"`, `results(...)`, `segments = \"...\"` or `custom`")),
            }
        }
        Ok(a)
    }
}

enum Kind {
    /// An operand field: its type variable, and the attribute of its groups' sizes (a
    /// `VariadicOfVariadic`)
    Slot(Ident, Option<String>),
    DType(Option<(String, Option<Ident>)>, Option<String>),
    Prop { int: Option<String>, dialect: Option<String>, default: Option<String>, dense: Option<String>, symbol: bool, bits: Option<String>, optional: bool, prop: Option<String> },
    Region,
    Successor,
}

struct Marked {
    ident: Ident,
    name: String,
    fixed: Option<String>,
    /// The second variable of a rule of two (`spread = x, by = y`)
    by: Option<Ident>,
    kind: Kind,
    variadic: bool,
    unit: bool,
    /// A `UnitProp`: `false` is written (`= false`), not left out as a `UnitAttr`'s
    unit_prop: bool,
}

fn last_segment(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

fn option_of(ty: &Type) -> Option<&Type> {
    wrapped(ty, "Option")
}

fn wrapped<'t>(ty: &'t Type, w: &str) -> Option<&'t Type> {
    let Type::Path(p) = ty else { return None };
    let seg = p.path.segments.last().filter(|s| s.ident == w)?;
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else { return None };
    args.args.iter().find_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t) } else { None })
}

fn field_type(kind: &Kind, ty: &Type) -> Ts {
    let inner = option_of(ty);
    match kind {
        Kind::Prop { .. } if last_segment(inner.unwrap_or(ty)).as_deref() == Some("Attribute") => {
            let required = inner.is_none();
            quote!(::mlirformat::FieldType::Attr { required: #required })
        }
        Kind::Prop { .. } => quote!(::mlirformat::FieldType::of::<#ty>()),
        _ => quote!(::mlirformat::FieldType::Attr { required: false }),
    }
}

impl Marked {
    fn of(f: &mut syn::Field) -> syn::Result<Self> {
        let ident = f.ident.clone().ok_or_else(|| Error::new_spanned(&*f, "#[mlir::op] needs named fields"))?;
        let mut found = None;
        let mut name = None;
        let mut fixed: Option<String> = None;
        let mut by: Option<Ident> = None;
        let mut unit_prop = false;
        for a in &f.attrs {
            let Some(marker) = ["slot", "dtype", "attr", "region", "successor"].into_iter().find(|m| a.path().is_ident(m)) else { continue };
            let (mut prop, mut groups, mut ty_var, mut rule, mut int, mut dialect, mut default, mut dense, mut symbol, mut bits, mut strip, mut optional) = (None, None, None, None, None, None, None, None, false, None, None, false);
            if !matches!(a.meta, Meta::Path(_)) {
                a.parse_nested_meta(|m| {
                    let key = m.path.get_ident().map(Ident::to_string).unwrap_or_default();
                    let value = |m: &syn::meta::ParseNestedMeta| m.value().and_then(|v| v.parse::<LitStr>()).map(|s| s.value());
                    match (marker, key.as_str()) {
                        (_, "name") => name = Some(value(&m)?),
                        ("slot", "groups") => groups = Some(value(&m)?),
                        ("slot", _) => ty_var = m.path.get_ident().cloned(),
                        ("dtype", "is") => {
                            let v = m.value()?;
                            fixed = Some(if v.peek(LitStr) { v.parse::<LitStr>()?.value() } else { v.parse::<Ident>()?.to_string() });
                            rule = Some((key, None));
                        }
                        ("dtype", "by") => by = Some(m.value()?.parse::<Ident>()?),
                        ("dtype", "i1" | "of" | "eq" | "el" | "domain" | "width" | "svbool" | "outer" | "pair" | "field" | "range" | "pdl_value" | "spread" | "tensor") => {
                            let arg = if m.input.peek(Token![=]) { Some(m.value()?.parse::<Ident>()?) } else { None };
                            rule = Some((key, arg));
                        }
                        ("dtype", "strip") => strip = Some(value(&m)?),
                        ("attr", "int") => int = Some(value(&m)?),
                        ("attr", "prop") => prop = Some(value(&m)?),
                        ("attr", "dialect") => dialect = Some(value(&m)?),
                        ("attr", "default") => default = Some(value(&m)?),
                        ("attr", "dense") => dense = Some(value(&m)?),
                        ("attr", "symbol") => symbol = true,
                        ("attr", "optional") => optional = true,
                        ("attr", "unit_prop") => unit_prop = true,
                        ("attr", "bits") => bits = Some(value(&m)?),
                        _ => return Err(m.error(format!("unknown `#[{marker}(...)]` option"))),
                    }
                    Ok(())
                })?;
            }
            let kind = match marker {
                "slot" => Kind::Slot(ty_var.ok_or_else(|| Error::new_spanned(a, "`#[slot(T)]` needs its type variable"))?, groups.take()),
                "dtype" => Kind::DType(rule, strip),
                "attr" => Kind::Prop { int, dialect, default, dense, symbol, bits, optional, prop: prop.take() },
                "region" => Kind::Region,
                _ => Kind::Successor,
            };
            if found.replace(kind).is_some() {
                return Err(Error::new_spanned(a, "one role per field"));
            }
        }
        f.attrs.retain(|a| !["slot", "dtype", "attr", "region", "successor"].iter().any(|m| a.path().is_ident(m)));
        let kind = match found {
            Some(k) => k,
            None => match last_segment(wrapped(&f.ty, "Vec").unwrap_or(&f.ty)).as_deref() {
                Some("Type") => Kind::DType(None, None),
                Some("RegionId") => Kind::Region,
                Some("ValueId") => return Err(Error::new_spanned(&ident, "an operand needs #[slot(T)]: its type variable")),
                _ => Kind::Prop { int: None, dialect: None, default: None, dense: None, symbol: false, bits: None, optional: false, prop: None },
            },
        };
        let seg = last_segment(&f.ty);
        Ok(Self {
            name: name.unwrap_or_else(|| ident.to_string().trim_start_matches("r#").into()),
            ident,
            fixed,
            by,
            kind,
            variadic: seg.as_deref() == Some("Vec"),
            unit: seg.as_deref() == Some("bool"),
            unit_prop,
        })
    }
}

impl OpArgs {
    pub fn expand(self, mut item: ItemStruct) -> syn::Result<Ts> {
        let Fields::Named(named) = &mut item.fields else {
            return Err(Error::new_spanned(&item, "#[mlir::op] needs a struct with named fields"));
        };
        let marked = named.named.iter_mut().map(Marked::of).collect::<syn::Result<Vec<_>>>()?;
        let mlir_name = |id: &Ident| -> syn::Result<String> {
            marked.iter().find(|m| m.ident == *id).map(|m| m.name.clone()).ok_or_else(|| Error::new(id.span(), format!("no field `{id}`")))
        };
        let mut keys = Vec::new();
        let mut fields = Vec::new();
        let s = |v: &Option<String>| v.as_ref().map_or_else(|| quote!(::core::option::Option::None), |v| quote!(::core::option::Option::Some(#v)));
        for (f, m) in named.named.iter_mut().zip(&marked) {
            let role = match &m.kind {
                Kind::Slot(t, groups) => {
                    let t = mlir_name(t)?;
                    let groups = s(groups);
                    quote!(Operand { ty: #t, groups: #groups })
                }
                Kind::DType(rule, strip) => {
                    let result = self.results.iter().position(|r| *r == m.ident).map_or_else(|| quote!(::core::option::Option::None), |k| quote!(::core::option::Option::Some(#k)));
                    let var = |x: &Option<Ident>| x.as_ref().map(&mlir_name).ok_or_else(|| Error::new(m.ident.span(), "`#[dtype(..)]` rule needs `= field`"))?;
                    let infer = match rule.as_ref().map(|(r, x)| (r.as_str(), x)) {
                        None => quote!(::core::option::Option::None),
                        Some(("is", _)) => {
                            let ty = m.fixed.as_deref().unwrap_or_default();
                            quote!(::core::option::Option::Some(::mlirformat::Infer::Is(#ty)))
                        }
                        Some(("i1", None)) => quote!(::core::option::Option::Some(::mlirformat::Infer::I1)),
                        Some(("spread", x)) => {
                            let (v, by) = (var(x)?, var(&m.by)?);
                            quote!(::core::option::Option::Some(::mlirformat::Infer::Spread(#v, #by)))
                        }
                        Some((r, x)) => {
                            let v = var(x)?;
                            let rule = Ident::new(match r { "i1" => "I1Like", "of" => "TypeOf", "eq" => "Same", "el" => "ElemOf", "domain" => "DomainOf", "range" => "PdlRangeOf", "pdl_value" => "PdlValueOf", "svbool" => "Svbool", "outer" => "OuterTile", "pair" => "Pair", "field" => "Field", "tensor" => "IfTensor", _ => "Width" }, m.ident.span());
                            quote!(::core::option::Option::Some(::mlirformat::Infer::#rule(#v)))
                        }
                    };
                    let strip = s(strip);
                    quote!(Type { result: #result, infer: #infer, strip: #strip })
                }
                Kind::Prop { int, dialect, default, dense, symbol, bits, optional, prop } => {
                    // a `UnitProp` absent is `false` (as MLIR's properties hold it), not left out
                    let default = if m.unit_prop && default.is_none() { Some(String::from("false")) } else { default.clone() };
                    let (unit, int, dialect, default, dense, bits, prop) = (m.unit, s(int), s(dialect), s(&default), s(dense), s(bits), s(prop));
                    quote!(Prop { unit: #unit, int: #int, dialect: #dialect, default: #default, dense: #dense, symbol: #symbol, bits: #bits, optional: #optional, prop: #prop })
                }
                Kind::Region => quote!(Region),
                Kind::Successor => quote!(Successor),
            };
            let (key, variadic, ty) = (&m.name, m.variadic, field_type(&m.kind, &f.ty));
            fields.push(quote!(::mlirformat::Field { name: #key, variadic: #variadic, role: ::mlirformat::Role::#role, ty: #ty }));
            let id = &m.ident;
            let (take, put) = match (&m.kind, m.variadic) {
                _ if m.unit_prop => (
                    quote!(#id: f.or_default(#key)?),
                    quote!((#key, ::mlirformat::Content::Attr(if self.#id { ::mlirformat::Attribute::Unit } else { ::mlirformat::Attribute::Bool(false) }))),
                ),
                _ if m.unit => (quote!(#id: f.or_default(#key)?), quote!((#key, ::mlirformat::Content::of(&self.#id)?))),
                _ => (quote!(#id: f.take(#key)?), quote!((#key, ::mlirformat::Content::of(&self.#id)?))),
            };
            let by_ref = if m.unit_prop { put.clone() } else { quote!((#key, ::mlirformat::Content::of(&self.#id)?)) };
            keys.push((key.clone(), take, put, by_ref));
        }
        if let Some(r) = self.results.iter().find(|r| !marked.iter().any(|m| m.ident == **r && matches!(m.kind, Kind::DType(..)))) {
            return Err(Error::new(r.span(), format!("`{r}` is not a #[dtype] field")));
        }
        if item.generics.type_params().next().is_some() || item.generics.const_params().next().is_some() || item.generics.lifetimes().count() > 1 {
            return Err(Error::new_spanned(&item.generics, "#[mlir::op] takes a struct of at most one lifetime"));
        }
        if item.generics.lifetimes().next().is_none() {
            item.generics.params.push(parse_quote!('a));
        }
        let lt = {
            let l = &item.generics.lifetimes().next().expect("a lifetime").lifetime;
            quote!(#l)
        };
        let (args, idents): (Vec<_>, Vec<_>) = named.named.iter().map(|f| {
            let (id, t) = (&f.ident, &f.ty);
            (quote!(#id: #t), quote!(#id))
        }).unzip();
        named.named.push(parse_quote!(pub attrs: ::mlirformat::__Vec<::mlirformat::NamedAttr<#lt>>));
        named.named.push(parse_quote!(pub loc: ::core::option::Option<::mlirformat::Str<#lt>>));
        keys.push(("{}".into(), quote!(attrs: f.or_default("{}")?), quote!(("{}", ::mlirformat::Content::of(&self.attrs)?)), quote!(("{}", ::mlirformat::Content::of(&self.attrs)?))));
        keys.push(("@".into(), quote!(loc: f.or_default("@")?), quote!(("@", ::mlirformat::Content::of(&self.loc)?)), quote!(("@", ::mlirformat::Content::of(&self.loc)?))));
        let (mut takes, mut puts, mut refs) = (Vec::new(), Vec::new(), Vec::new());
        let keys: Vec<String> = keys.into_iter().map(|(k, t, p, r)| {
            takes.push(t);
            puts.push(p);
            refs.push(r);
            k
        }).collect();
        let extra = |name: &str, role: Ts| quote!(::mlirformat::Field { name: #name, variadic: false, role: ::mlirformat::Role::#role, ty: ::mlirformat::FieldType::Attr { required: false } });
        fields.extend([extra("{}", quote!(Attrs)), extra("@", quote!(Loc))]);
        let fns = quote! {
            fn from_fields(f: &mut ::mlirformat::Fields) -> ::core::result::Result<Self, ::mlirformat::Error> {
                ::core::result::Result::Ok(Self { #(#takes),* })
            }
            fn into_fields(self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlirformat::Error> {
                ::core::result::Result::Ok(::mlirformat::__vec![#(#puts),*])
            }
            fn fields(&self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlirformat::Error> {
                ::core::result::Result::Ok(::mlirformat::__vec![#(#refs),*])
            }
        };

        let ty = &item.ident;
        let name = &self.name;
        let (ig, tg, wc) = item.generics.split_for_impl();
        let mut de_generics = item.generics.clone();
        de_generics.params.insert(0, parse_quote!('de));
        let (de_ig, _, _) = de_generics.split_for_impl();
        let dual = quote! {
            impl #ig ::mlirformat::Print for #ty #tg #wc {
                #[inline]
                fn print(&self, p: &mut ::mlirformat::Printer<'_, '_>) -> ::core::fmt::Result {
                    ::mlirformat::Op::print_by_format(self, p)
                }
            }

            impl #ig ::mlirformat::Parse for #ty #tg #wc {
                #[inline]
                fn parse(p: &mut ::mlirformat::Parser<'_, '_>) -> ::mlirformat::R<Self> {
                    <Self as ::mlirformat::Op>::parse_by_format(p)
                }
            }
        };
        let (format, custom, dual) = match (&self.format, self.custom) {
            (_, true) => (quote!(""), true, quote!()),
            (Some(f), false) => (quote!(#f), true, dual),
            (None, false) => (quote!(""), false, dual),
        };

        // the groups, a slice of each field
        let slices = |pick: &dyn Fn(&Marked) -> bool| -> (Vec<Ts>, Vec<Ts>) {
            marked.iter().filter(|m| pick(m)).map(|m| {
                let id = &m.ident;
                match m.variadic {
                    true => (quote!(&self.#id[..]), quote!(&mut self.#id[..])),
                    false => (quote!(::core::slice::from_ref(&self.#id)), quote!(::core::slice::from_mut(&mut self.#id))),
                }
            }).unzip()
        };
        let (operands, operands_mut) = slices(&|m| matches!(m.kind, Kind::Slot(..)));
        let (successors, successors_mut) = slices(&|m| matches!(m.kind, Kind::Successor));
        let (regions, regions_mut) = slices(&|m| matches!(m.kind, Kind::Region));
        let (results, results_mut): (Vec<Ts>, Vec<Ts>) = self.results.iter().map(|r| {
            let m = marked.iter().find(|m| m.ident == *r).expect("a result field");
            match m.variadic {
                true => (quote!(&self.#r[..]), quote!(&mut self.#r[..])),
                false => (quote!(::core::slice::from_ref(&self.#r)), quote!(::core::slice::from_mut(&mut self.#r))),
            }
        }).unzip();

        // the properties: how each reads as an attribute and is set from one
        let unit = quote!(::mlirformat::Attribute::Unit);
        let (mut gets, mut sets, mut prop_keys) = (Vec::new(), Vec::new(), Vec::new());
        for ((i, m), f) in marked.iter().enumerate().zip(named.named.iter()).filter(|((_, m), _)| matches!(m.kind, Kind::Prop { .. })) {
            let (id, key) = (&m.ident, &m.name);
            let field = quote!(<Self as ::mlirformat::Op<#lt>>::spec().fields[#i]);
            let inner = option_of(&f.ty);
            let is_attr = last_segment(inner.unwrap_or(&f.ty)).as_deref() == Some("Attribute");
            let without = format!("`{}` cannot be without `{key}`", self.name.value());
            let required = quote!(::core::result::Result::Err(::core::convert::From::from(#without)));
            let of = |t: &Type| quote!(::mlirformat::Content::Attr(::mlirformat::IntoStatic::into_static(a)).to::<#t>()?);
            let (get, set) = match (is_attr, inner, m.unit) {
                (true, None, _) => (quote!(#field.retype(::core::option::Option::Some(self.#id.clone())).ok().flatten()), quote!(match a {
                    ::core::option::Option::Some(a) => self.#id = a,
                    ::core::option::Option::None => return #required,
                })),
                (true, Some(_), _) => (quote!(#field.retype(self.#id.clone()).ok().flatten()), quote!(self.#id = a)),
                (_, _, true) => (quote!(self.#id.then_some(#unit)), quote!(match a {
                    ::core::option::Option::None => self.#id = false,
                    ::core::option::Option::Some(#unit) => self.#id = true,
                    // a `UnitProp`'s `false`
                    ::core::option::Option::Some(::mlirformat::Attribute::Bool(false)) => self.#id = false,
                    ::core::option::Option::Some(_) => return ::core::result::Result::Err(::core::convert::From::from("a unit attribute")),
                })),
                (false, Some(t), _) => {
                    let of = of(t);
                    (quote!(#field.attr(::mlirformat::Content::of(&self.#id).ok()?).ok().flatten()), quote!(self.#id = match a {
                        ::core::option::Option::Some(a) => ::core::option::Option::Some(#of),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }))
                }
                (false, None, _) => {
                    let of = of(&f.ty);
                    (quote!(#field.attr(::mlirformat::Content::of(&self.#id).ok()?).ok().flatten()), quote!(match a {
                        ::core::option::Option::Some(a) => self.#id = #of,
                        ::core::option::Option::None => return #required,
                    }))
                }
            };
            gets.push(get);
            sets.push(set);
            prop_keys.push(key.clone());
        }
        // by default an op of several variadic operand groups tells their sizes (`AttrSizedOperandSegments`)
        let variadic_operands = marked.iter().filter(|m| m.variadic && matches!(m.kind, Kind::Slot(..))).count();
        let (seg_operands, seg_results) = match self.segments.as_ref().map(LitStr::value).as_deref() {
            None => (variadic_operands > 1, false),
            Some("operands") => (true, false),
            Some("results") => (false, true),
            Some("both") => (true, true),
            Some("none") => (false, false),
            Some(_) => return Err(Error::new(self.segments.as_ref().map_or(name.span(), LitStr::span), "`segments` is \"operands\", \"results\", \"both\" or \"none\"")),
        };
        let static_ty = quote!(#ty<'static>);
        let op_impl = quote! {
            // SAFETY: `type_key` is the struct's of `'static`; the struct is `Op` of its own lifetime alone
            unsafe impl #ig ::mlirformat::Op<#lt> for #ty #tg #wc {
                #[inline]
                fn spec() -> &'static ::mlirformat::OpSpec {
                    const { &::mlirformat::OpSpec { name: #name, keys: &[#(#keys),*], fields: &[#(#fields),*], format: #format, custom: #custom, segments: ::mlirformat::Segments { operands: #seg_operands, results: #seg_results } } }
                }

                #[inline]
                fn static_key() -> ::core::any::TypeId {
                    ::core::any::TypeId::of::<#static_ty>()
                }

                #[inline]
                fn build<'__b>(op: ::mlirformat::Operation<'__b>) -> ::core::result::Result<::mlirformat::__Box<dyn ::mlirformat::Op<'__b> + '__b>, (::mlirformat::Error, ::mlirformat::Operation<'__b>)> {
                    match op.to_op::<#ty<'__b>>() {
                        ::core::result::Result::Ok(x) => ::core::result::Result::Ok(::mlirformat::__Box::new(x)),
                        ::core::result::Result::Err(e) => ::core::result::Result::Err((e, op)),
                    }
                }

                #fns

                #[inline]
                fn name(&self) -> &str {
                    #name
                }

                #[inline]
                fn type_key(&self) -> ::core::any::TypeId {
                    ::core::any::TypeId::of::<#static_ty>()
                }

                #[inline]
                fn parts(&self) -> ::mlirformat::Parts<'_, #lt> {
                    let mut p = ::mlirformat::Parts::default();
                    #(p.operands.push(#operands);)*
                    #(p.results.push(#results);)*
                    #(p.successors.push(#successors);)*
                    #(p.regions.push(#regions);)*
                    p.attrs = &self.attrs;
                    p.loc = self.loc.as_ref();
                    p
                }

                #[inline]
                fn parts_mut(&mut self) -> ::mlirformat::PartsMut<'_, #lt> {
                    let mut p = ::mlirformat::PartsMut::default();
                    #(p.operands.push(#operands_mut);)*
                    #(p.results.push(#results_mut);)*
                    #(p.successors.push(#successors_mut);)*
                    #(p.regions.push(#regions_mut);)*
                    p.attrs = ::core::option::Option::Some(&mut self.attrs);
                    p.loc = ::core::option::Option::Some(&mut self.loc);
                    p
                }

                #[inline]
                fn attr(&self, name: &str) -> ::core::option::Option<::mlirformat::Attribute<#lt>> {
                    match name {
                        #(#prop_keys => #gets,)*
                        _ => self.attrs.iter().find(|a| a.name == name).map(::mlirformat::__value_of),
                    }
                }

                #[allow(unreachable_code)]
                fn set_attr(&mut self, name: &str, a: ::core::option::Option<::mlirformat::Attribute<#lt>>) -> ::core::result::Result<(), ::mlirformat::Error> {
                    match name {
                        #(#prop_keys => { #sets; })*
                        _ => ::mlirformat::__set_in(&mut self.attrs, name, a),
                    }
                    ::core::result::Result::Ok(())
                }

                #[inline]
                fn to_operation(&self) -> ::core::result::Result<::mlirformat::Operation<#lt>, ::mlirformat::Error> {
                    ::mlirformat::Operation::of_op(self)
                }

                #[inline]
                fn clone_box(&self) -> ::mlirformat::__Box<dyn ::mlirformat::Op<#lt> + #lt> {
                    ::mlirformat::__Box::new(::core::clone::Clone::clone(self))
                }

                #[inline]
                fn eq_dyn(&self, other: &dyn ::mlirformat::Op<#lt>) -> bool {
                    ::mlirformat::downcast_ref::<Self>(other).is_some_and(|o| o == self)
                }
            }

            #dual
        };
        Ok(quote! {
            #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq, ::core::default::Default)]
            #item

            #op_impl

            impl #ig ::mlirformat::__serde::Serialize for #ty #tg #wc {
                #[inline]
                fn serialize<S: ::mlirformat::__serde::Serializer>(&self, s: S) -> ::core::result::Result<S::Ok, S::Error> {
                    ::mlirformat::Op::serialize_fields(self, s)
                }
            }

            impl #de_ig ::mlirformat::__serde::Deserialize<'de> for #ty #tg #wc {
                #[inline]
                fn deserialize<D: ::mlirformat::__serde::Deserializer<'de>>(d: D) -> ::core::result::Result<Self, D::Error> {
                    let mut f = ::mlirformat::Fields::read(d, #name, <Self as ::mlirformat::Op<#lt>>::spec().keys)?;
                    <Self as ::mlirformat::Op<#lt>>::from_fields(&mut f).map_err(<D::Error as ::mlirformat::__serde::de::Error>::custom)
                }
            }

            impl #ig #ty #tg #wc {
                #[allow(clippy::too_many_arguments)]
                #[inline]
                pub fn new(#(#args),*) -> Self {
                    Self { #(#idents,)* attrs: ::mlirformat::__Vec::new(), loc: ::core::option::Option::None }
                }
            }

            impl #ty<'static> {
                /// How the op reads and prints, to load into an [`MlirOpt`](::mlirformat::MlirOpt)
                #[inline]
                pub fn template() -> ::mlirformat::Template {
                    ::mlirformat::Template::of::<Self>()
                }
            }

            impl #ig ::core::convert::TryFrom<&::mlirformat::Operation<'_>> for #ty #tg #wc {
                type Error = ::mlirformat::Error;
                #[inline]
                fn try_from(op: &::mlirformat::Operation<'_>) -> ::core::result::Result<Self, ::mlirformat::Error> {
                    op.to_op()
                }
            }

            impl #ig ::core::convert::TryFrom<&#ty #tg> for ::mlirformat::Operation<'static> #wc {
                type Error = ::mlirformat::Error;
                #[inline]
                fn try_from(op: &#ty #tg) -> ::core::result::Result<Self, ::mlirformat::Error> {
                    ::mlirformat::Operation::of_op(op)
                }
            }

            impl #ig ::core::convert::TryFrom<&str> for #ty #tg #wc {
                type Error = ::mlirformat::ParseError;
                #[inline]
                fn try_from(src: &str) -> ::mlirformat::R<Self> {
                    ::mlirformat::Parser::read(src, |p| {
                        p.op_name(<Self as ::mlirformat::Op<#lt>>::spec().name)?;
                        <Self as ::mlirformat::Parse>::parse(p)
                    })
                }
            }

            impl #ig ::core::fmt::Display for #ty #tg #wc {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::mlirformat::Printer::write(f, |p| ::mlirformat::Print::print(self, p))
                }
            }
        })
    }
}
