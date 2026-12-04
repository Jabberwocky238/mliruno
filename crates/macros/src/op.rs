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
    /// `traits(IsTerminator, SingleBlockImplicitTerminator = Yield, HasParent = [A, B])`
    traits: Vec<TraitArg>,
    /// `effects(read(operand = 0), alloc(result = 0, resource = "R"))`, `effects(custom)`;
    /// `None`: not declared (unknown)
    effects: Option<Effects>,
    /// `ods("name" = C::Int { .. }, ..)`: the ODS constraint of each inherent attribute
    ods: Vec<(LitStr, syn::Expr)>,
    /// `kinds(operands = [K::Integer, ..], results = [K::Index])`: the kind of each operand's and
    /// result's type ODS asks for
    kinds: (Option<Vec<syn::Expr>>, Option<Vec<syn::Expr>>),
    /// `types("name" = Tp::Float(..), ..)`: the ODS type constraint of each operand group and
    /// result group, by its ODS name
    types: Vec<(LitStr, syn::Expr)>,
    /// `matches("summary" = Same(What::Type, &["a", "b"]), ..)`: the ODS traits relating the types
    /// of the op's values
    matches: Vec<(LitStr, syn::Expr)>,
    /// `asm_name = "alloc"`: the name the custom form gives the first result (MLIR's
    /// `getAsmResultNames`)
    asm_name: Option<LitStr>,
    /// `asm_names = f`: `fn(&Operation<'_>) -> Vec<Option<String>>`, each result's name where one
    /// starts a group
    asm_names: Option<syn::Path>,
    /// `asm_arg_names = f`: `fn(&Operation<'_>, region, args) -> Vec<Option<String>>`, the names of
    /// a region's entry arguments (MLIR's `getAsmBlockArgumentNames`)
    asm_arg_names: Option<syn::Path>,
    /// `default_dialect = "pdl"`: the dialect whose ops the op's regions name without it (MLIR's
    /// `getDefaultDialect`)
    default_dialect: Option<LitStr>,
    /// `interfaces(BranchOpInterface, RegionBranchOpInterface<Cx>)`: the interfaces the op struct
    /// implements, offered by the generated `OpInterface::as_interface`; `interfaces(hand)`: the
    /// op file writes its `impl OpInterface` itself. `None`: the op implements none
    interfaces: Option<Vec<syn::Path>>,
    /// `verifier`: the op file writes an `impl VerifyOp` (MLIR's `hasVerifier` /
    /// `hasRegionVerifier`), which the generated `Op::verify_op` / `Op::verify_op_regions` call
    verifier: bool,
}

/// One trait of `traits(..)`: a name, and the parameter of one that takes one
struct TraitArg {
    name: Ident,
    value: Option<TraitValue>,
}

enum TraitValue {
    /// `= Op` (a path to an op struct)
    Op(syn::Path),
    /// `= [A, B]` (op structs) or `= [90, 100]` (numbers)
    List(Vec<syn::Expr>),
}

enum Effects {
    Custom,
    Known(Vec<EffectArg>),
}

struct EffectArg {
    kind: Ident,
    on: Ts,
    resource: String,
}

impl Parse for TraitArg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        let value = if input.parse::<Option<Token![=]>>()?.is_some() {
            if input.peek(syn::token::Bracket) {
                let c;
                syn::bracketed!(c in input);
                Some(TraitValue::List(Punctuated::<syn::Expr, Token![,]>::parse_terminated(&c)?.into_iter().collect()))
            } else {
                Some(TraitValue::Op(input.parse()?))
            }
        } else {
            None
        };
        Ok(Self { name, value })
    }
}

impl Parse for EffectArg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let kind: Ident = input.parse()?;
        let c;
        syn::parenthesized!(c in input);
        let (mut on, mut resource) = (None, String::from("DefaultResource"));
        while !c.is_empty() {
            let key: Ident = c.parse()?;
            match key.to_string().as_str() {
                "op" => on = Some(quote!(::mlirformat::EffectOn::Op)),
                "operand" | "result" => {
                    c.parse::<Token![=]>()?;
                    let n: syn::LitInt = c.parse()?;
                    let n = n.base10_parse::<u32>()?;
                    on = Some(if key == "operand" { quote!(::mlirformat::EffectOn::Operand(#n)) } else { quote!(::mlirformat::EffectOn::Result(#n)) });
                }
                "resource" => {
                    c.parse::<Token![=]>()?;
                    resource = c.parse::<LitStr>()?.value();
                }
                _ => return Err(Error::new(key.span(), "expected `op`, `operand = N`, `result = N` or `resource = \"..\"`")),
            }
            if c.parse::<Option<Token![,]>>()?.is_none() {
                break;
            }
        }
        let on = on.ok_or_else(|| Error::new(kind.span(), "an effect is on `op`, `operand = N` or `result = N`"))?;
        Ok(Self { kind, on, resource })
    }
}

/// `IsIsolatedFromAbove` → `is_isolated_from_above`: the field of `TraitSet`
fn snake(name: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev_lower = i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let prev_upper = i > 0 && chars[i - 1].is_ascii_uppercase();
            if i > 0 && (prev_lower || (prev_upper && next_lower)) {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(*c);
        }
    }
    out
}

impl OpArgs {
    /// The `Traits` const of the op: `traits(..)` and `effects(..)` as written
    fn traits_const(&self) -> syn::Result<Ts> {
        let op_ref = |p: &syn::Path| quote!(<#p<'static> as ::mlirformat::Op<'static>>::spec as ::mlirformat::OpRef);
        let op_list = |name: &Ident, v: &Option<TraitValue>| -> syn::Result<Vec<Ts>> {
            match v {
                Some(TraitValue::List(xs)) => xs
                    .iter()
                    .map(|x| match x {
                        syn::Expr::Path(p) => Ok(op_ref(&p.path)),
                        _ => Err(Error::new_spanned(x, "expected an op struct")),
                    })
                    .collect(),
                Some(TraitValue::Op(p)) => Ok(vec![op_ref(p)]),
                None => Err(Error::new(name.span(), format!("`{name}` takes `= [Op, ..]`"))),
            }
        };
        let (mut flags, mut implicit, mut parents, mut ancestor, mut one_of, mut sm) = (Vec::new(), quote!(::core::option::Option::None), Vec::new(), quote!(::core::option::Option::None), Vec::new(), Vec::new());
        for t in &self.traits {
            let n = t.name.to_string();
            match n.as_str() {
                "SingleBlockImplicitTerminator" | "HasAncestor" => {
                    let Some(TraitValue::Op(p)) = &t.value else { return Err(Error::new(t.name.span(), format!("`{n}` takes `= Op`"))) };
                    let r = op_ref(p);
                    let slot = if n == "HasAncestor" { &mut ancestor } else { &mut implicit };
                    *slot = quote!(::core::option::Option::Some(#r));
                }
                "HasParent" => parents = op_list(&t.name, &t.value)?,
                "AtMostOneChildOf" => one_of = op_list(&t.name, &t.value)?,
                "NVVMRequiresSM" => {
                    let Some(TraitValue::List(xs)) = &t.value else { return Err(Error::new(t.name.span(), "`NVVMRequiresSM` takes `= [N, ..]`")) };
                    sm = xs.iter().map(|x| quote!(#x)).collect();
                }
                _ => {
                    if t.value.is_some() {
                        return Err(Error::new(t.name.span(), format!("`{n}` takes no parameter")));
                    }
                    flags.push(Ident::new(&snake(&n), t.name.span()));
                }
            }
        }
        let effects = match &self.effects {
            None => quote!(::mlirformat::Effects::Unknown),
            Some(Effects::Custom) => quote!(::mlirformat::Effects::Custom),
            Some(Effects::Known(list)) => {
                let items = list
                    .iter()
                    .map(|e| {
                        let kind = match e.kind.to_string().as_str() {
                            "read" => quote!(Read),
                            "write" => quote!(Write),
                            "alloc" => quote!(Allocate),
                            "free" => quote!(Free),
                            _ => return Err(Error::new(e.kind.span(), "an effect is `read`, `write`, `alloc` or `free`")),
                        };
                        let (on, resource) = (&e.on, &e.resource);
                        Ok(quote!(::mlirformat::Effect { kind: ::mlirformat::EffectKind::#kind, on: #on, resource: #resource }))
                    })
                    .collect::<syn::Result<Vec<_>>>()?;
                quote!(::mlirformat::Effects::Known(&[#(#items),*]))
            }
        };
        Ok(quote! {
            ::mlirformat::Traits {
                set: ::mlirformat::TraitSet { #(#flags: true,)* ..::mlirformat::TraitSet::EMPTY },
                implicit_terminator: #implicit,
                parents: &[#(#parents),*],
                ancestor: #ancestor,
                at_most_one_child_of: &[#(#one_of),*],
                requires_sm: &[#(#sm),*],
                effects: #effects,
            }
        })
    }

    /// The `ods` and `kinds` of the op, as `OpSpec` fields
    fn ods_fields(&self) -> Ts {
        let names = self.ods.iter().map(|(k, _)| k);
        let values = self.ods.iter().map(|(_, v)| v);
        let kinds = |k: &Option<Vec<syn::Expr>>| match k {
            Some(v) => quote!(::core::option::Option::Some(&[#(#v),*])),
            None => quote!(::core::option::Option::None),
        };
        let (ins, outs) = (kinds(&self.kinds.0), kinds(&self.kinds.1));
        let type_names = self.types.iter().map(|(k, _)| k);
        let type_values = self.types.iter().map(|(_, v)| v);
        let match_names = self.matches.iter().map(|(k, _)| k);
        let match_values = self.matches.iter().map(|(_, v)| v);
        let asm_name = match &self.asm_name {
            Some(n) => quote!(::core::option::Option::Some(#n)),
            None => quote!(::core::option::Option::None),
        };
        let asm_names = match &self.asm_names {
            Some(f) => quote!(::core::option::Option::Some(#f as fn(&::mlirformat::Operation<'_>) -> ::mlirformat::AsmNamed)),
            None => quote!(::core::option::Option::None),
        };
        let dialect = match &self.default_dialect {
            Some(d) => quote!(::core::option::Option::Some(#d)),
            None => quote!(::core::option::Option::None),
        };
        let asm_args = match &self.asm_arg_names {
            Some(f) => quote!(::core::option::Option::Some(#f as fn(&::mlirformat::Operation<'_>, usize, usize) -> ::mlirformat::AsmNamed)),
            None => quote!(::core::option::Option::None),
        };
        quote! {
            ods: {
                #[allow(unused_imports)]
                use ::mlirformat::{OdsAttr as C, OdsElem as Elem, OdsKind as K, OdsOrder as Order, OdsPick as Pick, OdsSign as Sign, OdsTypeOf as TypeOf};
                &[#((#names, #values)),*]
            },
            operand_kinds: {
                #[allow(unused_imports)]
                use ::mlirformat::OdsKind as K;
                #ins
            },
            result_kinds: {
                #[allow(unused_imports)]
                use ::mlirformat::OdsKind as K;
                #outs
            },
            types: {
                #[allow(unused_imports)]
                use ::mlircontext::FloatKind;
                use ::mlirformat::{OdsCmp as Cmp, OdsSign as Sign, OdsType as Tp};
                &[#((#type_names, #type_values)),*]
            },
            matches: {
                #[allow(unused_imports)]
                use ::mlirformat::{OdsMatch::{Same, With}, OdsWhat as What, OdsXf as Xf};
                &[#((#match_names, #match_values)),*]
            },
            asm: ::mlirformat::AsmNames { name: #asm_name, results: #asm_names, args: #asm_args, dialect: #dialect },
        }
    }
}

impl Parse for OpArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut a = Self { name: input.parse()?, format: None, results: Vec::new(), custom: false, segments: None, traits: Vec::new(), effects: None, ods: Vec::new(), kinds: (None, None), types: Vec::new(), matches: Vec::new(), asm_name: None, asm_names: None, asm_arg_names: None, default_dialect: None, interfaces: Some(Vec::new()), verifier: false };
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
                "verifier" => a.verifier = true,
                "traits" => {
                    let c;
                    syn::parenthesized!(c in input);
                    a.traits = Punctuated::<TraitArg, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                }
                "ods" => {
                    let c;
                    syn::parenthesized!(c in input);
                    while !c.is_empty() {
                        let k: LitStr = c.parse()?;
                        c.parse::<Token![=]>()?;
                        let v: syn::Expr = c.parse()?;
                        a.ods.push((k, v));
                        if c.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                "types" => {
                    let c;
                    syn::parenthesized!(c in input);
                    while !c.is_empty() {
                        let k: LitStr = c.parse()?;
                        c.parse::<Token![=]>()?;
                        let v: syn::Expr = c.parse()?;
                        a.types.push((k, v));
                        if c.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                "matches" => {
                    let c;
                    syn::parenthesized!(c in input);
                    while !c.is_empty() {
                        let k: LitStr = c.parse()?;
                        c.parse::<Token![=]>()?;
                        let v: syn::Expr = c.parse()?;
                        a.matches.push((k, v));
                        if c.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                "kinds" => {
                    let c;
                    syn::parenthesized!(c in input);
                    while !c.is_empty() {
                        let k: Ident = c.parse()?;
                        c.parse::<Token![=]>()?;
                        let l;
                        syn::bracketed!(l in c);
                        let v: Vec<syn::Expr> = Punctuated::<syn::Expr, Token![,]>::parse_terminated(&l)?.into_iter().collect();
                        match k.to_string().as_str() {
                            "operands" => a.kinds.0 = Some(v),
                            "results" => a.kinds.1 = Some(v),
                            _ => return Err(Error::new(k.span(), "expected `operands = [..]` or `results = [..]`")),
                        }
                        if c.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                "effects" => {
                    let c;
                    syn::parenthesized!(c in input);
                    a.effects = Some(if c.peek(Ident) && c.fork().parse::<Ident>().is_ok_and(|i| i == "custom") {
                        c.parse::<Ident>()?;
                        Effects::Custom
                    } else {
                        Effects::Known(Punctuated::<EffectArg, Token![,]>::parse_terminated(&c)?.into_iter().collect())
                    });
                }
                "segments" => {
                    input.parse::<Token![=]>()?;
                    a.segments = Some(input.parse()?);
                }
                "asm_name" => {
                    input.parse::<Token![=]>()?;
                    a.asm_name = Some(input.parse()?);
                }
                "asm_names" => {
                    input.parse::<Token![=]>()?;
                    a.asm_names = Some(input.parse()?);
                }
                "asm_arg_names" => {
                    input.parse::<Token![=]>()?;
                    a.asm_arg_names = Some(input.parse()?);
                }
                "default_dialect" => {
                    input.parse::<Token![=]>()?;
                    a.default_dialect = Some(input.parse()?);
                }
                "interfaces" => {
                    let c;
                    syn::parenthesized!(c in input);
                    let paths: Vec<syn::Path> = Punctuated::<syn::Path, Token![,]>::parse_terminated(&c)?.into_iter().collect();
                    a.interfaces = match paths.as_slice() {
                        [p] if p.is_ident("hand") => None,
                        _ => Some(paths),
                    };
                }
                _ => return Err(Error::new(key.span(), "expected `format = \"...\"`, `results(...)`, `segments = \"...\"`, `traits(..)`, `effects(..)`, `ods(..)`, `kinds(..)`, `types(..)`, `matches(..)`, `asm_name = \"..\"`, `asm_names = f`, `asm_arg_names = f`, `default_dialect = \"..\"`, `interfaces(..)`, `verifier` or `custom`")),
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
                    quote!((#key, ::mlirformat::Content::Attr(if self.#id { ::mlircontext::Attribute::Unit } else { ::mlircontext::Attribute::Bool(false) }))),
                ),
                _ if m.unit => (quote!(#id: f.or_default(#key)?), quote!((#key, ::mlirformat::Content::of(&self.#id)?))),
                _ => (quote!(#id: f.take(#key)?), quote!((#key, ::mlirformat::Content::of(&self.#id)?))),
            };
            let by_ref = if m.unit_prop { put.clone() } else { quote!((#key, ::mlirformat::Content::of(&self.#id)?)) };
            keys.push((key.clone(), take, put, by_ref));
        }
        // `SameOperandsAndResultType`: the operands and results are of one type variable
        if self.traits.iter().any(|t| t.name == "SameOperandsAndResultType") {
            let var_of = |id: &Ident| -> String {
                let mut at = id.clone();
                for _ in 0..marked.len() {
                    match marked.iter().find(|m| m.ident == at).map(|m| &m.kind) {
                        Some(Kind::DType(Some((rule, Some(x))), _)) if rule == "eq" => at = x.clone(),
                        _ => break,
                    }
                }
                at.to_string()
            };
            let mut vars: Vec<String> = marked.iter().filter_map(|m| if let Kind::Slot(t, _) = &m.kind { Some(var_of(t)) } else { None }).chain(self.results.iter().map(var_of)).collect();
            vars.sort();
            vars.dedup();
            if vars.len() > 1 {
                return Err(Error::new(self.name.span(), format!("`SameOperandsAndResultType`: the operands and results take one type variable, not {}", vars.join(", "))));
            }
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
        named.named.push(parse_quote!(pub attrs: ::mlirformat::__Vec<::mlircontext::NamedAttr<#lt>>));
        named.named.push(parse_quote!(pub loc: ::core::option::Option<::mlircontext::Str<#lt>>));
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
            fn from_fields(f: &mut ::mlirformat::Fields) -> ::core::result::Result<Self, ::mlircontext::Error> {
                ::core::result::Result::Ok(Self { #(#takes),* })
            }
            fn into_fields(self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlircontext::Error> {
                ::core::result::Result::Ok(::mlirformat::__vec![#(#puts),*])
            }
            fn fields(&self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlircontext::Error> {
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
        let unit = quote!(::mlircontext::Attribute::Unit);
        let (mut gets, mut sets, mut prop_keys) = (Vec::new(), Vec::new(), Vec::new());
        for ((i, m), f) in marked.iter().enumerate().zip(named.named.iter()).filter(|((_, m), _)| matches!(m.kind, Kind::Prop { .. })) {
            let (id, key) = (&m.ident, &m.name);
            let field = quote!(<Self as ::mlirformat::Op<#lt>>::spec().fields[#i]);
            let inner = option_of(&f.ty);
            let is_attr = last_segment(inner.unwrap_or(&f.ty)).as_deref() == Some("Attribute");
            let without = format!("`{}` cannot be without `{key}`", self.name.value());
            let required = quote!(::core::result::Result::Err(::core::convert::From::from(#without)));
            let of = |t: &Type| quote!(::mlirformat::Content::Attr(::mlircontext::IntoStatic::into_static(a)).to::<#t>()?);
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
                    ::core::option::Option::Some(::mlircontext::Attribute::Bool(false)) => self.#id = false,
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
        let traits = self.traits_const()?;
        let verify_fns = if self.verifier {
            quote! {
                #[inline]
                fn verify_op(&self, cx: &::mlirformat::VerifyCx<'_, '_>) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    <Self as ::mlirformat::VerifyOp>::verify(self, cx)
                }

                #[inline]
                fn verify_op_regions(&self, cx: &::mlirformat::VerifyCx<'_, '_>) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    <Self as ::mlirformat::VerifyOp>::verify_regions(self, cx)
                }
            }
        } else {
            quote! {
                #[inline]
                fn verify_op(&self, _: &::mlirformat::VerifyCx<'_, '_>) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    ::core::result::Result::Ok(())
                }

                #[inline]
                fn verify_op_regions(&self, _: &::mlirformat::VerifyCx<'_, '_>) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    ::core::result::Result::Ok(())
                }
            }
        };
        let interfaces = self.interfaces.as_ref().map(|list| {
            let offers = list.iter().map(|p| {
                let (at_static, at_lt) = (with_lifetime(p, quote!('static)), with_lifetime(p, lt.clone()));
                quote!(want.offer::<dyn #at_static>(|| self as &(dyn #at_lt + #lt));)
            });
            quote! {
                impl #ig ::mlirformat::OpInterface<#lt> for #ty #tg #wc {
                    #[inline]
                    #[allow(unused_variables)]
                    fn as_interface<'__s>(&'__s self, want: &mut ::mlirformat::Want<'_, '__s, #lt>) {
                        #(#offers)*
                    }
                }
            }
        });
        let ods_fields = self.ods_fields();
        let op_impl = quote! {
            // SAFETY: `type_key` is the struct's of `'static`; the struct is `Op` of its own lifetime alone
            unsafe impl #ig ::mlirformat::Op<#lt> for #ty #tg #wc {
                #[inline]
                fn spec() -> &'static ::mlirformat::OpSpec {
                    const { &::mlirformat::OpSpec { name: #name, keys: &[#(#keys),*], fields: &[#(#fields),*], format: #format, custom: #custom, segments: ::mlirformat::Segments { operands: #seg_operands, results: #seg_results }, traits: <#static_ty as ::mlirformat::OpTraits>::TRAITS, #ods_fields } }
                }

                #[inline]
                fn static_key() -> ::core::any::TypeId {
                    ::core::any::TypeId::of::<#static_ty>()
                }

                #[inline]
                fn build<'__b>(op: ::mlirformat::Operation<'__b>) -> ::core::result::Result<::mlirformat::__Box<dyn ::mlirformat::Op<'__b> + '__b>, (::mlircontext::Error, ::mlirformat::Operation<'__b>)> {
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
                fn traits(&self) -> ::mlirformat::Traits {
                    <Self as ::mlirformat::OpTraits>::TRAITS
                }

                #[inline]
                fn type_key(&self) -> ::core::any::TypeId {
                    ::core::any::TypeId::of::<#static_ty>()
                }

                #[inline]
                fn interfaces(&self) -> &dyn ::mlirformat::OpInterface<#lt> {
                    self
                }

                #verify_fns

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
                fn attr(&self, name: &str) -> ::core::option::Option<::mlircontext::Attribute<#lt>> {
                    match name {
                        #(#prop_keys => #gets,)*
                        _ => self.attrs.iter().find(|a| a.name == name).map(::mlirformat::__value_of),
                    }
                }

                #[allow(unreachable_code)]
                fn set_attr(&mut self, name: &str, a: ::core::option::Option<::mlircontext::Attribute<#lt>>) -> ::core::result::Result<(), ::mlircontext::Error> {
                    match name {
                        #(#prop_keys => { #sets; })*
                        _ => ::mlirformat::__set_in(&mut self.attrs, name, a),
                    }
                    ::core::result::Result::Ok(())
                }

                #[inline]
                fn to_operation(&self) -> ::core::result::Result<::mlirformat::Operation<#lt>, ::mlircontext::Error> {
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

            #interfaces

            impl #ig ::mlirformat::OpTraits for #ty #tg #wc {
                const TRAITS: ::mlirformat::Traits = #traits;
            }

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
                type Error = ::mlircontext::Error;
                #[inline]
                fn try_from(op: &::mlirformat::Operation<'_>) -> ::core::result::Result<Self, ::mlircontext::Error> {
                    op.to_op()
                }
            }

            impl #ig ::core::convert::TryFrom<&#ty #tg> for ::mlirformat::Operation<'static> #wc {
                type Error = ::mlircontext::Error;
                #[inline]
                fn try_from(op: &#ty #tg) -> ::core::result::Result<Self, ::mlircontext::Error> {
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

/// `X<A, B>` as `X<'l, A, B>`: an interface path with the op's lifetime first
fn with_lifetime(p: &syn::Path, l: Ts) -> syn::Path {
    let mut p = p.clone();
    let last = p.segments.last_mut().expect("a path has a segment");
    let lt: syn::GenericArgument = parse_quote!(#l);
    match &mut last.arguments {
        syn::PathArguments::AngleBracketed(a) => a.args.insert(0, lt),
        args => *args = syn::PathArguments::AngleBracketed(parse_quote!(<#lt>)),
    }
    p
}
