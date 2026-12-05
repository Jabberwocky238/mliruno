use proc_macro2::TokenStream as Ts;
use quote::{format_ident, quote};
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
    /// `asm_names = f`: `fn f<'a, O: Registry<'a>>(op: &Self, ssa: &SSA<'a, O>, id: OpId) -> AsmNamed`, each result's name where one
    /// starts a group
    asm_names: Option<syn::Path>,
    /// `asm_arg_names = f`: `fn f<'a, O: Registry<'a>>(op: &Self, ssa: &SSA<'a, O>, id: OpId, region, args) -> AsmNamed`, the names of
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
                "op" => on = Some(quote!(::mlircontext::EffectOn::Op)),
                "operand" | "result" => {
                    c.parse::<Token![=]>()?;
                    let n: syn::LitInt = c.parse()?;
                    let n = n.base10_parse::<u32>()?;
                    on = Some(if key == "operand" { quote!(::mlircontext::EffectOn::Operand(#n)) } else { quote!(::mlircontext::EffectOn::Result(#n)) });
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
        let op_ref = |p: &syn::Path| quote!(((|| <#p<'static> as ::mlircontext::Op>::SPEC) as ::mlircontext::OpRef));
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
            None => quote!(::mlircontext::Effects::Unknown),
            Some(Effects::Custom) => quote!(::mlircontext::Effects::Custom),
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
                        Ok(quote!(::mlircontext::Effect { kind: ::mlircontext::EffectKind::#kind, on: #on, resource: #resource }))
                    })
                    .collect::<syn::Result<Vec<_>>>()?;
                quote!(::mlircontext::Effects::Known(&[#(#items),*]))
            }
        };
        Ok(quote! {
            ::mlircontext::Traits {
                set: ::mlircontext::TraitSet { #(#flags: true,)* ..::mlircontext::TraitSet::EMPTY },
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
        let dialect = match &self.default_dialect {
            Some(d) => quote!(::core::option::Option::Some(#d)),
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
            asm: ::mlirformat::AsmNames { name: #asm_name, dialect: #dialect },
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
        // the struct keeps its properties alone (SPEC phase 4): its operands, results, successors,
        // regions and their types are the SSA's, declared here and read through the accessors
        let tys: Vec<Type> = named.named.iter().map(|f| f.ty.clone()).collect();
        let props: Punctuated<syn::Field, Token![,]> = named.named.iter().zip(&marked).filter(|(_, m)| matches!(m.kind, Kind::Prop { .. })).map(|(f, _)| f.clone()).collect();
        let lt_name = lt.to_string();
        let uses_lt = props.iter().any(|f| quote!(#f).to_string().contains(&lt_name));
        // the rest (operands, results' types, successors, regions, type variables): `<Op>Parts`
        let parts_fields: Vec<syn::Field> = named.named.iter().zip(&marked).filter(|(_, m)| !matches!(m.kind, Kind::Prop { .. })).map(|(f, _)| {
            let mut f = f.clone();
            f.vis = parse_quote!(pub);
            f
        }).collect();
        named.named = props;
        if !uses_lt {
            named.named.push(parse_quote!(#[doc(hidden)] pub __lifetime: ::core::marker::PhantomData<&#lt ()>));
        }
        keys.retain(|(k, ..)| marked.iter().any(|m| m.name == *k && matches!(m.kind, Kind::Prop { .. })));
        let (mut takes, mut puts) = (Vec::new(), Vec::new());
        for (_, t, _, r) in &keys {
            takes.push(t.clone());
            puts.push(r.clone());
        }
        let all_keys: Vec<String> = marked.iter().map(|m| m.name.clone()).collect();
        let fill = if uses_lt { quote!() } else { quote!(__lifetime: ::core::marker::PhantomData,) };

        // the groups, in the order ODS declares them, and an accessor for each
        let group = |m: &Marked, ty: &Type| {
            let n = &m.name;
            if m.variadic {
                quote!(::mlircontext::Group::variadic(#n))
            } else if option_of(ty).is_some() {
                quote!(::mlircontext::Group::optional(#n))
            } else {
                quote!(::mlircontext::Group::one(#n))
            }
        };
        let part_of = |pick: &dyn Fn(&Marked) -> bool| -> Vec<(usize, &Marked, &Type)> {
            marked.iter().zip(&tys).filter(|(m, _)| pick(m)).enumerate().map(|(k, (m, t))| (k, m, t)).collect()
        };
        let operands = part_of(&|m| matches!(m.kind, Kind::Slot(..)));
        let successors = part_of(&|m| matches!(m.kind, Kind::Successor));
        let regions = part_of(&|m| matches!(m.kind, Kind::Region));
        let results: Vec<(usize, &Marked, &Type)> = self.results.iter().enumerate().map(|(k, r)| {
            let i = marked.iter().position(|m| m.ident == *r).expect("a result field");
            (k, &marked[i], &tys[i])
        }).collect();
        let groups = |part: &[(usize, &Marked, &Type)]| part.iter().map(|(_, m, t)| group(m, t)).collect::<Vec<_>>();
        let (g_operands, g_results, g_successors, g_regions) = (groups(&operands), groups(&results), groups(&successors), groups(&regions));
        let mut accessors = Vec::new();
        for (part, of, id_ty) in [(&operands, quote!(operand_group), quote!(::mlircontext::ValueId)), (&results, quote!(result_group), quote!(::mlircontext::ValueId)), (&successors, quote!(successor_group), quote!(::mlircontext::BlockId)), (&regions, quote!(region_group), quote!(::mlircontext::RegionId))] {
            for (k, m, t) in part.iter() {
                let id = &m.ident;
                // a name the macro's own functions take (`X::state`, `X::take_inherent`): no accessor
                if id == "state" || id == "take_inherent" || id == "parts" {
                    continue;
                }
                let doc = format!("`{}` of the op (its group {k})", m.name);
                accessors.push(if m.variadic {
                    quote! {
                        #[doc = #doc]
                        #[inline]
                        pub fn #id<'__s, __O: ::mlircontext::Registry>(ssa: &'__s ::mlircontext::SSA<'_, __O>, op: ::mlircontext::OpId) -> &'__s [#id_ty] {
                            ssa.#of(op, #k)
                        }
                    }
                } else if option_of(t).is_some() {
                    quote! {
                        #[doc = #doc]
                        #[inline]
                        pub fn #id<__O: ::mlircontext::Registry>(ssa: &::mlircontext::SSA<'_, __O>, op: ::mlircontext::OpId) -> ::core::option::Option<#id_ty> {
                            ssa.#of(op, #k).first().copied()
                        }
                    }
                } else {
                    quote! {
                        #[doc = #doc]
                        #[inline]
                        pub fn #id<__O: ::mlircontext::Registry>(ssa: &::mlircontext::SSA<'_, __O>, op: ::mlircontext::OpId) -> #id_ty {
                            ssa.#of(op, #k)[0]
                        }
                    }
                });
            }
        }

        let ty = &item.ident;
        let name = &self.name;
        let (ig, tg, wc) = item.generics.split_for_impl();

        // `<Op>Parts` and `Op::state`: the groups of an op a custom form reads, in the order the
        // declaration has them, made by the macro (a hand-written `Parse` names the parts, never
        // their order)
        let parts_ty = format_ident!("{}Parts", ty);
        let vis = &item.vis;
        let parts_use_lt = parts_fields.iter().any(|f| quote!(#f).to_string().contains(&lt_name));
        let parts_phantom = if parts_use_lt { quote!() } else { quote!(#[doc(hidden)] pub __lifetime: ::core::marker::PhantomData<&#lt ()>,) };
        let field_ty = |id: &Ident| -> Option<&Type> { marked.iter().zip(&tys).find(|(m, _)| m.ident == *id).map(|(_, t)| t) };
        let is_vec = |t: &Type| wrapped(t, "Vec").is_some();
        let mut typing = Vec::new();
        for (_, m, t) in &operands {
            let Kind::Slot(var, _) = &m.kind else { continue };
            let Some(vt) = field_ty(var) else { continue };
            let v = &m.ident;
            typing.push(match (is_vec(t), option_of(t).is_some(), is_vec(vt), option_of(vt).is_some()) {
                (false, false, false, false) => quote!(p.typed(parts.#v, parts.#var.clone());),
                (true, _, true, _) => quote!(for (v, t) in parts.#v.iter().zip(&parts.#var) { p.typed(*v, t.clone()); }),
                (_, true, false, false) => quote!(if let ::core::option::Option::Some(v) = parts.#v { p.typed(v, parts.#var.clone()); }),
                (_, true, _, true) => quote!(if let (::core::option::Option::Some(v), ::core::option::Option::Some(t)) = (parts.#v, &parts.#var) { p.typed(v, t.clone()); }),
                _ => quote!(),
            });
        }
        let region_order: Vec<Ts> = regions.iter().map(|(_, m, t)| {
            let id = &m.ident;
            if is_vec(t) {
                quote!(__regions.extend(parts.#id.iter().copied());)
            } else if option_of(t).is_some() {
                quote!(__regions.extend(parts.#id);)
            } else {
                quote!(__regions.push(parts.#id);)
            }
        }).collect();
        let mut chain = Vec::new();
        for (part, one, many) in [(&operands, quote!(operand), quote!(operands)), (&results, quote!(result), quote!(results)), (&successors, quote!(successor), quote!(successors))] {
            for (_, m, t) in part.iter() {
                let id = &m.ident;
                chain.push(if is_vec(t) || option_of(t).is_some() { quote!(.#many(parts.#id)) } else { quote!(.#one(parts.#id)) });
            }
        }
        for (_, m, t) in &regions {
            let id = &m.ident;
            chain.push(if is_vec(t) {
                quote!(.regions(parts.#id.len() as u32))
            } else if option_of(t).is_some() {
                quote!(.regions(u32::from(parts.#id.is_some())))
            } else {
                quote!(.region())
            });
        }
        // `Op::parts`: the parts back from the SSA (what `Op::state` made them into), for a hand-written
        // `Print` or check; a type variable is the type of the first operand of its `#[slot(T)]`
        let none_ty = quote!(::mlircontext::Type::NoneType);
        let types_of = |values: Ts, t: &Type| -> Ts {
            if is_vec(t) {
                quote!(#values.iter().map(|v| ssa.value_type(*v).clone()).collect())
            } else if option_of(t).is_some() {
                quote!(#values.first().map(|v| ssa.value_type(*v).clone()))
            } else {
                quote!(#values.first().map(|v| ssa.value_type(*v).clone()).unwrap_or(#none_ty))
            }
        };
        let ids_of = |values: Ts, t: &Type| -> Ts {
            if is_vec(t) {
                quote!(#values.to_vec())
            } else if option_of(t).is_some() {
                quote!(#values.first().copied())
            } else {
                quote!(#values[0])
            }
        };
        let mut back = Vec::new();
        for (m, t) in marked.iter().zip(&tys) {
            if matches!(m.kind, Kind::Prop { .. }) {
                continue;
            }
            let id = &m.ident;
            let at = |part: &[(usize, &Marked, &Type)]| part.iter().find(|(_, x, _)| x.ident == *id).map(|(k, ..)| *k);
            let value = if let Some(k) = at(&operands) {
                ids_of(quote!(ssa.operand_group(op, #k)), t)
            } else if let Some(k) = at(&successors) {
                ids_of(quote!(ssa.successor_group(op, #k)), t)
            } else if let Some(k) = at(&regions) {
                ids_of(quote!(ssa.region_group(op, #k)), t)
            } else if let Some(k) = at(&results) {
                types_of(quote!(ssa.result_group(op, #k)), t)
            } else if let Some((k, ..)) = operands.iter().find(|(_, x, _)| matches!(&x.kind, Kind::Slot(var, _) if var == id)) {
                types_of(quote!(ssa.operand_group(op, #k)), t)
            } else if is_vec(t) {
                quote!(::mlirformat::__Vec::new())
            } else if option_of(t).is_some() {
                quote!(::core::option::Option::None)
            } else {
                none_ty.clone()
            };
            back.push(quote!(#id: #value));
        }
        let back_phantom = if parts_use_lt { quote!() } else { quote!(__lifetime: ::core::marker::PhantomData,) };
        let parts_doc = format!("The operands, result types, successors, regions and type variables of `{}` (its properties are the op's own fields): what [`{ty}::state`] makes its groups of", self.name.value());
        let parts_struct = quote! {
            #[doc = #parts_doc]
            #[allow(clippy::type_complexity)]
            #vis struct #parts_ty<#lt> {
                #(#parts_fields,)*
                #parts_phantom
            }

            impl<#lt> #parts_ty<#lt> {
                /// Reading's side: each operand read before its definition takes the type of its
                /// type variable
                #[allow(unused_variables)]
                pub fn typed<__O: ::mlirformat::Registry<#lt>>(self, p: &mut ::mlirformat::Parser<#lt, '_, __O>) -> Self {
                    let parts = &self;
                    #(#typing)*
                    // the regions read, in the order of the declaration's groups
                    let mut __regions: ::mlirformat::__Vec<::mlircontext::RegionId> = ::mlirformat::__Vec::new();
                    #(#region_order)*
                    p.declare_regions(&__regions);
                    self
                }
            }

            impl #ig #ty #tg #wc {
                /// The groups of an op of `parts`, in the order the declaration has them, with its
                /// discardable attributes and location (building an op takes no parser)
                #[allow(unused_variables, clippy::unused_unit)]
                pub fn state(parts: #parts_ty<#lt>, attrs: ::mlirformat::__Vec<::mlircontext::NamedAttr<#lt>>, loc: ::core::option::Option<::mlircontext::Str<#lt>>) -> ::mlircontext::OperationState<#lt> {
                    let mut state = ::mlircontext::OperationState::default() #(#chain)*;
                    state.attrs = attrs;
                    state.loc = loc;
                    state
                }

                /// The parts of the op `op` back from the SSA: its operands, successors and regions by
                /// group, its results' types, and each type variable as the type of the first operand
                /// of its `#[slot(T)]`
                #[allow(unused_variables)]
                pub fn parts<__O: ::mlircontext::Registry>(ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId) -> #parts_ty<#lt> {
                    #parts_ty { #(#back,)* #back_phantom }
                }

                /// The attributes of `dict` that are this op's properties (a custom form's attribute
                /// dictionary may write them) set on it, as MLIR's `setInherentAttr` does: one not of
                /// its property's kind is dropped. The rest are its discardable attributes.
                pub fn take_inherent(&mut self, dict: ::mlirformat::__Vec<::mlircontext::NamedAttr<#lt>>) -> ::mlirformat::__Vec<::mlircontext::NamedAttr<#lt>> {
                    let mut rest = ::mlirformat::__Vec::new();
                    for a in dict {
                        // a name with no value in a dictionary is a unit attribute
                        let value = ::core::option::Option::Some(a.value.clone().unwrap_or(::mlircontext::Attribute::Unit));
                        if <Self as ::mlirformat::Op<#lt>>::FORMAT.fields.iter().any(|f| f.name == &*a.name && value.as_ref().is_some_and(|v| !f.admits(v))) {
                            continue;
                        }
                        match <Self as ::mlirformat::Op<#lt>>::set_prop(self, &a.name, value) {
                            ::core::result::Result::Ok(true) | ::core::result::Result::Err(_) => {}
                            ::core::result::Result::Ok(false) => rest.push(a),
                        }
                    }
                    rest
                }
            }
        };
        // a `custom` op's format, where it has one, is what its hand-written syntax reads and prints
        // through (`by_format`)
        let (format, custom) = match (&self.format, self.custom) {
            (Some(f), _) => (quote!(#f), true),
            (None, true) => (quote!(""), true),
            (None, false) => (quote!(""), false),
        };
        let named = {
            let results = self.asm_names.as_ref().map(|f| quote! {
                #[inline]
                fn result_names<__O: ::mlirformat::Registry<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId) -> ::mlirformat::AsmNamed {
                    #f(self, ssa, op)
                }
            });
            let args = self.asm_arg_names.as_ref().map(|f| quote! {
                #[inline]
                fn arg_names<__O: ::mlirformat::Registry<#lt>>(&self, ssa: &::mlircontext::SSA<#lt, __O>, op: ::mlircontext::OpId, region: usize, args: usize) -> ::mlirformat::AsmNamed {
                    #f(self, ssa, op, region, args)
                }
            });
            quote!(#results #args)
        };
        let hand = if self.custom {
            quote! {
                #[inline]
                fn parse<__O: ::mlirformat::Registry<#lt>>(p: &mut ::mlirformat::Parser<#lt, '_, __O>) -> ::mlirformat::R<(Self, ::mlircontext::OperationState<#lt>)> {
                    <Self as ::mlirformat::Parse<#lt>>::parse(p)
                }

                #[inline]
                fn print<__O: ::mlirformat::Registry<#lt>>(&self, op: ::mlircontext::OpId, p: &mut ::mlirformat::Printer<'_, '_, #lt, __O>) -> ::core::fmt::Result {
                    <Self as ::mlirformat::Print<#lt>>::print(self, op, p)
                }
            }
        } else {
            quote!()
        };

        // the properties: how each reads as an attribute and is set from one
        let unit = quote!(::mlircontext::Attribute::Unit);
        let (mut gets, mut sets, mut prop_keys) = (Vec::new(), Vec::new(), Vec::new());
        for (i, m) in marked.iter().enumerate().filter(|(_, m)| matches!(m.kind, Kind::Prop { .. })) {
            let (id, key, fty) = (&m.ident, &m.name, &tys[i]);
            let field = quote!(<Self as ::mlirformat::Op<#lt>>::FORMAT.fields[#i]);
            let inner = option_of(fty);
            let is_attr = last_segment(inner.unwrap_or(fty)).as_deref() == Some("Attribute");
            let without = format!("`{}` cannot be without `{key}`", self.name.value());
            let required = quote!(::core::result::Result::Err(::core::convert::From::from(#without)));
            let of = |t: &Type| quote!(::mlirformat::Content::Attr(::mlircontext::IntoStatic::into_static(a)).to::<#t>()?);
            let (get, set) = match (is_attr, inner, m.unit) {
                (true, None, _) => (quote!(#field.retype(::core::option::Option::Some(self.#id.clone())).ok().flatten()), quote!(match a {
                    ::core::option::Option::Some(a) => self.#id = a,
                    ::core::option::Option::None => return #required,
                })),
                (true, Some(_), _) => (quote!(#field.retype(self.#id.clone()).ok().flatten()), quote!(self.#id = a)),
                // a `UnitProp` holds `false` too, which MLIR's properties write (`disjoint = false`)
                (_, _, true) if m.unit_prop => (quote!(::core::option::Option::Some(if self.#id { #unit } else { ::mlircontext::Attribute::Bool(false) })), quote!(match a {
                    ::core::option::Option::None => self.#id = false,
                    ::core::option::Option::Some(#unit) => self.#id = true,
                    ::core::option::Option::Some(::mlircontext::Attribute::Bool(b)) => self.#id = b,
                    ::core::option::Option::Some(_) => return ::core::result::Result::Err(::core::convert::From::from("a unit attribute")),
                })),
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
                    let of = of(fty);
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
        let verify = if self.verifier {
            quote! {
                #[inline]
                fn verify<__O: ::mlirformat::Registry<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    <Self as ::mlirformat::VerifyOp<#lt>>::verify(self, cx, op)
                }

                #[inline]
                fn verify_regions<__O: ::mlirformat::Registry<#lt>>(&self, cx: &::mlirformat::VerifyCx<'_, #lt, __O>, op: ::mlircontext::OpId) -> ::core::result::Result<(), ::mlirformat::Invalid> {
                    <Self as ::mlirformat::VerifyOp<#lt>>::verify_regions(self, cx, op)
                }
            }
        } else {
            quote!()
        };
        let ods_fields = self.ods_fields();
        let every: Vec<Ident> = item.fields.iter().filter_map(|f| f.ident.clone()).collect();
        Ok(quote! {
            #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::cmp::PartialEq)]
            #item

            /// Each field its type's default, a property of a default value (not an optional one)
            /// holding it, as MLIR's builders set a `DefaultValuedAttr`
            impl #ig ::core::default::Default for #ty #tg #wc {
                fn default() -> Self {
                    let mut op = Self { #(#every: ::core::default::Default::default(),)* };
                    for f in <Self as ::mlirformat::Op<#lt>>::FORMAT.fields.iter().filter(|f| ::core::matches!(f.role, ::mlirformat::Role::Prop { optional: false, .. })) {
                        if <Self as ::mlirformat::Op<#lt>>::prop(&op, f.name).is_none()
                            && let ::core::option::Option::Some(d) = f.default_attr()
                        {
                            let _ = <Self as ::mlirformat::Op<#lt>>::set_prop(&mut op, f.name, ::core::option::Option::Some(d));
                        }
                    }
                    op
                }
            }

            impl #ig ::mlircontext::OpTraits for #ty #tg #wc {
                const TRAITS: ::mlircontext::Traits = #traits;
            }

            impl #ig ::mlircontext::Op for #ty #tg #wc {
                const SPEC: &'static ::mlircontext::OpSpec = &::mlircontext::OpSpec {
                    name: #name,
                    operands: &[#(#g_operands),*],
                    results: &[#(#g_results),*],
                    successors: &[#(#g_successors),*],
                    regions: &[#(#g_regions),*],
                    traits: <#static_ty as ::mlircontext::OpTraits>::TRAITS,
                };
            }

            impl #ig ::mlirformat::Op<#lt> for #ty #tg #wc {
                const FORMAT: &'static ::mlirformat::FormatSpec = &::mlirformat::FormatSpec {
                    name: #name,
                    keys: &[#(#all_keys),*],
                    fields: &[#(#fields),*],
                    format: #format,
                    custom: #custom,
                    segments: ::mlirformat::Segments { operands: #seg_operands, results: #seg_results },
                    #ods_fields
                };

                fn from_props(f: &mut ::mlirformat::Fields) -> ::core::result::Result<Self, ::mlircontext::Error> {
                    ::core::result::Result::Ok(Self { #(#takes,)* #fill })
                }

                fn props(&self) -> ::core::result::Result<::mlirformat::__Vec<(&'static str, ::mlirformat::Content)>, ::mlircontext::Error> {
                    ::core::result::Result::Ok(::mlirformat::__vec![#(#puts),*])
                }

                #[inline]
                fn prop(&self, name: &str) -> ::core::option::Option<::mlircontext::Attribute<#lt>> {
                    match name {
                        #(#prop_keys => #gets,)*
                        _ => ::core::option::Option::None,
                    }
                }

                #[allow(unreachable_code)]
                fn set_prop(&mut self, name: &str, a: ::core::option::Option<::mlircontext::Attribute<#lt>>) -> ::core::result::Result<bool, ::mlircontext::Error> {
                    match name {
                        #(#prop_keys => { #sets; })*
                        _ => return ::core::result::Result::Ok(false),
                    }
                    ::core::result::Result::Ok(true)
                }

                #hand

                #named

                #verify
            }

            impl #ig #ty #tg #wc {
                #(#accessors)*
            }

            #parts_struct
        })
    }
}
