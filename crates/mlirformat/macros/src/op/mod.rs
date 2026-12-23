//! `#[mlir::op]`：组装 op 宏。
//!
//! 本文件负责宏参数、结构体字段的建模、`Op`（含 `state()` 与 `from_op`）与 `result_names`；
//! op 自己的约束（`traits(..)` 里的项）由 [`verify`] 生成 `IRVerify`；
//! 三段格式分别交给 [`format`]（IR 文字 → IRParse/IRPrint）、[`asmfmt`]（汇编）、[`mc`]（`mcfmt`，机器码），不写就不生成。

mod asmfmt;
mod format;
mod mc;
mod mem_access;
mod readers;
mod sdm;
mod verify;

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Error, Fields, Ident, ItemStruct, LitStr, Meta, Token, Type};

/// 宏参数：`#[mlir::op("ns.name", format = "..", asmfmt = "..", mcfmt = "..", traits(..), ..)]`
pub struct Args {
    name: LitStr,
    format: Option<LitStr>,
    asmfmt: Option<LitStr>,
    mcfmt: Option<LitStr>,
    /// `op_en = ".."`：`mcfmt` 是 Intel SDM 写法（x86 这类不定长编码，见 [`sdm`]），这是各行缺省的 Op/En
    op_en: Option<LitStr>,
    /// `disp8n = "4"`：SDM 形式里 EVEX disp8*N 的 N 固定为此值（Tuple1 Scalar 这类按元素压缩、与内存宽度不同的）
    disp8n: Option<LitStr>,
    traits: Vec<Ident>,
    /// 带参数的 trait：`AllTypesMatch(a, b, ..)`（MLIR 的 `AllTypesMatch<["a", "b"]>`），各组字段类型相同
    matches: Vec<Vec<Ident>>,
    /// traits(..) 里的全部项，按写的次序（生成校验用，见 [`verify`]）
    items: Vec<verify::Item>,
    default_dialect: Option<LitStr>,
    /// `terminator = ".."`：MLIR 的 `SingleBlockImplicitTerminator<"..">`，读时补上、写时省掉不带 operand 的终结符
    terminator: Option<LitStr>,
    asm_name: Option<LitStr>,
    asm_names: Option<syn::Path>,
    /// `generic_only`：没有 custom 形式（MLIR 里没有 assembly format 的 op），custom 输出里也写通用格式
    generic_only: bool,
    /// `generic_when = f`（`fn f(&self, ssa: &SsaCfg) -> bool`）：为真时 custom 输出里改写通用格式。
    /// 双重身份的 op（上游向量 op 分配寄存器之后）custom 格式写不出寄存器结果时用。
    generic_when: Option<syn::Path>,
    /// `opcode = N`：字节码里的指令编号（`Op::OPCODE`）
    opcode: Option<syn::LitInt>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut a = Self { name: input.parse()?, format: None, asmfmt: None, mcfmt: None, op_en: None, disp8n: None, traits: Vec::new(), matches: Vec::new(), items: Vec::new(), default_dialect: None, terminator: None, asm_name: None, asm_names: None, generic_only: false, generic_when: None, opcode: None };
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            let lit = |input: ParseStream| -> syn::Result<LitStr> {
                input.parse::<Token![=]>()?;
                input.parse()
            };
            match key.to_string().as_str() {
                "format" => a.format = Some(lit(input)?),
                "asmfmt" => a.asmfmt = Some(lit(input)?),
                "mcfmt" => a.mcfmt = Some(lit(input)?),
                "op_en" => a.op_en = Some(lit(input)?),
                "disp8n" => a.disp8n = Some(lit(input)?),
                "default_dialect" => a.default_dialect = Some(lit(input)?),
                "terminator" => a.terminator = Some(lit(input)?),
                "asm_name" => a.asm_name = Some(lit(input)?),
                "generic_only" => a.generic_only = true,
                "opcode" => {
                    input.parse::<Token![=]>()?;
                    a.opcode = Some(input.parse()?);
                }
                "asm_names" => {
                    input.parse::<Token![=]>()?;
                    a.asm_names = Some(input.parse()?);
                }
                "generic_when" => {
                    input.parse::<Token![=]>()?;
                    a.generic_when = Some(input.parse()?);
                }
                "traits" => {
                    let c;
                    syn::parenthesized!(c in input);
                    // `Name`、`Name(a, b, ..)` 或 `Name<参数>(a, b, ..)`
                    while !c.is_empty() {
                        let t: Ident = c.parse()?;
                        let generics: Option<syn::AngleBracketedGenericArguments> = if c.peek(Token![<]) { Some(c.parse()?) } else { None };
                        if c.peek(syn::token::Paren) {
                            let inner;
                            syn::parenthesized!(inner in c);
                            let list: Vec<Ident> = Punctuated::<Ident, Token![,]>::parse_terminated(&inner)?.into_iter().collect();
                            if t == "AllTypesMatch" {
                                a.matches.push(list.clone());
                            }
                            a.items.push((t, generics, Some(list)));
                        } else {
                            if let Some(g) = generics {
                                return Err(Error::new_spanned(g, "带参数的项要写字段：`名字<参数>(字段, ..)`"));
                            }
                            // `Pure`：总能推测执行、不碰内存（MLIR 的 `Pure`），展开成这两个位
                            let names = if t == "Pure" { vec![Ident::new("AlwaysSpeculatableImplTrait", t.span()), Ident::new("NoMemoryEffect", t.span())] } else { vec![t] };
                            for t in names {
                                a.items.push((t.clone(), None, None));
                                // 无参数的访存项（`ReadsAny`、`CustomMemAccess` 等）不是 trait 位
                                if !mem_access::NAMES.iter().any(|n| t == n) {
                                    a.traits.push(t);
                                }
                            }
                        }
                        if c.parse::<Option<Token![,]>>()?.is_none() {
                            break;
                        }
                    }
                }
                _ => return Err(Error::new(key.span(), "expected `format`, `asmfmt`, `mcfmt`, `op_en`, `disp8n`, `traits(..)`, `default_dialect`, `terminator`, `asm_name`, `asm_names`, `generic_only`, `generic_when` or `opcode`")),
            }
        }
        Ok(a)
    }
}

/// 一组值的个数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    One,
    Optional,
    Variadic,
}

impl Arity {
    /// 运行时的 `SlotArity`
    pub fn tokens(self, root: &TokenStream) -> TokenStream {
        match self {
            Arity::One => quote!(#root::SlotArity::One),
            Arity::Optional => quote!(#root::SlotArity::Optional),
            Arity::Variadic => quote!(#root::SlotArity::Variadic),
        }
    }
}

/// 结果类型的推导规则（`#[dtype(..)]`）
#[derive(Clone)]
pub enum Infer {
    /// `i1 = x`：形状同 `x` 的 i1
    I1(Ident),
    /// `eq = x`：同 `x`
    Eq(Ident),
    /// `of = x`：属性 `x` 自带的类型
    Of(Ident),
    /// `is = index` / `is = "!gpu.async.token"`：固定类型
    Is(String),
    /// `el = x`：`x` 的元素类型（`vector<4xf32>` 得 `f32`；不是带形状的类型时为它本身）
    El(Ident),
    /// `tensor = x`：`x` 是张量类型时结果就是它，否则没有结果（目标风格 op 的结果）
    Tensor(Ident),
    /// `map(x, f)`：`f(&x)`，`f: fn(&Type) -> Type<'static>`（MLIR 的 `TypesMatchWith` 带变换）
    Map(Ident, syn::Path),
}

/// 字段的角色
#[derive(Clone)]
pub enum Role {
    /// operand：`var` 是决定它类型的类型变量（宏按 traits 合成，或是同组的结果）；不是字段时是寄存器类型
    /// （`#[dtype(reg = Gpr)]`，SPEC 6.8.1），此时 `type($x)` 直接读写值的类型
    Operand { var: Option<Ident> },
    /// 结果类型：没有 `#[attr]` 的 `Type` 字段，或带 `#[dtype]` 的寄存器类型字段
    Result { infer: Option<Infer> },
    /// 宏按 traits 合成的类型变量（operand 的类型）：不是结构体字段，读 custom 形式时是局部变量
    TypeVar,
    /// 属性 / property
    Prop { name: String, dialect: Option<String>, default: Option<String>, int: Option<String>, symbol: bool, dense: Option<String> },
    Region,
    Successor,
}

#[derive(Clone)]
pub struct Field {
    pub ident: Ident,
    /// 在格式里的名字（`$name`）
    pub name: String,
    pub ty: Type,
    pub role: Role,
    pub arity: Arity,
    /// 寄存器类型的结果（字段类型不是 `Type`，经 `mlirformat::Reg` 与 `Type` 互转）
    pub reg: bool,
    /// 存驻留句柄 `Ty` 的字段：结果字段除寄存器外都是；宏合成的类型变量不是（存结构化的 `Type`）
    pub handle: bool,
    /// 条件隐式寄存器 operand（`#[dtype(reg = R, when = f)]`，字段为 `Option<ValueId>`）：字段 `f` 的
    /// `mlirformat::ImpliesReg` 为真时才有，读汇编 / 机器码时接上寄存器 `R` 的当前值；不出现在 asmfmt / mcfmt 里
    pub when: Option<Ident>,
    /// 在 `Op::SLOTS` 里的下标（宏合成的类型变量不在表里，为 `usize::MAX`）
    pub slot: usize,
    /// `#[dtype(stripped = "!llvm.ptr")]`：`type($x)` 省掉这个方言前缀（MLIR 里约束是具体方言类型时）
    pub stripped: Option<String>,
}

impl Field {
    /// 结果字段的一个类型值 `place`（字段本身或其中一项）当 `&Type` 用：存句柄的经驻留表取（生成代码里要有 `ssa`）
    pub fn type_ref(&self, place: TokenStream) -> TokenStream {
        if self.handle { quote!(ssa.interners().legacy_type(#place)) } else { quote!(&#place) }
    }

    /// 把 `Type` 值 `e` 变成这个字段的一项：存句柄的驻留（生成代码里要有 `ssa`）
    pub fn type_val(&self, e: TokenStream) -> TokenStream {
        if self.handle { quote!(ssa.interners().legacy_ty(&(#e))) } else { e }
    }
}

/// op 的全部静态信息，交给各段格式的生成器
pub struct Schema {
    pub ident: Ident,
    pub op: String,
    pub fields: Vec<Field>,
    /// 是否生成了 `__result_names`（给了 `asm_name` / `asm_names`，或有多个结果）：生成的 IRPrint 的 `result_names` 转给它
    pub has_names: bool,
    /// 带推导规则的类型变量（`#[dtype(is = ..)]`、`#[dtype(el = ..)]` 等，不在 results 中）
    pub fixed: Vec<(Ident, Infer)>,
    /// region 只有一个块（`SingleBlock` / `NoTerminator` / `SingleBlockImplicitTerminator`）：读到空 region 时补一个空块
    pub single_block: bool,
    /// 隐式终结符（`terminator = ".."`）
    pub terminator: Option<String>,
    /// `generic_when = f`：生成的 IRPrint 的 `custom` 为 `!f(self, ssa)`
    pub generic_when: Option<syn::Path>,
    /// 生成代码里 mlirformat 的根路径（[`crate::root::root`]）
    pub root: TokenStream,
}

impl Schema {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    pub fn by_ident(&self, id: &Ident) -> Option<&Field> {
        self.fields.iter().find(|f| f.ident == *id)
    }

    /// 类型变量 `var` 的 operand 字段
    pub fn operands_of(&self, var: &Ident) -> Vec<&Field> {
        self.fields.iter().filter(|f| matches!(&f.role, Role::Operand { var: Some(v) } if v == var)).collect()
    }

    pub fn props(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| matches!(f.role, Role::Prop { .. }))
    }
}

/// 属性字段在槽位表里的那一项（`Op::SLOTS[i]`，`PropValue` 的读写按它取写法）
pub fn spec(root: &TokenStream, f: &Field) -> TokenStream {
    let i = f.slot;
    quote!(<Self as #root::Op<'_>>::SLOTS[#i])
}

/// 方言属性缺省值的 `<..>` 体在编译期拼好放进 `Slot::default_body`，读缺省值时直接借用、不再 format!
fn default_body(dialect: &Option<String>, default: &Option<String>) -> Option<String> {
    match (dialect, default) {
        (Some(ns), Some(d)) if !d.starts_with('#') => Some(match ns.split_once('<') {
            Some((_, mnemonic)) => format!("<{mnemonic} {d}>"),
            None if d.starts_with('<') => d.clone(),
            None => format!("<{d}>"),
        }),
        _ => None,
    }
}

fn last_segment(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

fn wrapped<'t>(ty: &'t Type, w: &str) -> Option<&'t Type> {
    let Type::Path(p) = ty else { return None };
    let seg = p.path.segments.last().filter(|s| s.ident == w)?;
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else { return None };
    args.args.iter().find_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t) } else { None })
}

/// `Vec<X>` / `Option<X>` / `X` 的个数与里面的 `X`
fn arity_of(ty: &Type) -> (Arity, &Type) {
    if let Some(t) = wrapped(ty, "Vec") {
        (Arity::Variadic, t)
    } else if let Some(t) = wrapped(ty, "Option") {
        (Arity::Optional, t)
    } else {
        (Arity::One, ty)
    }
}

/// `IsTerminator` → `IS_TERMINATOR`（与 mlircontext::Traits 的常量名一致）
fn screaming(name: &str) -> String {
    let cs: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            let prev = cs[i - 1];
            let next_lower = cs.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if prev.is_ascii_lowercase() || prev.is_ascii_digit() || (prev.is_ascii_uppercase() && next_lower) {
                out.push('_');
            }
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

const MARKERS: [&str; 5] = ["dtype", "attr", "region", "successor", "name"];

fn field_of(f: &syn::Field, results: &[Ident], fixed: &mut Vec<(Ident, Infer)>) -> syn::Result<Field> {
    let ident = f.ident.clone().ok_or_else(|| Error::new_spanned(f, "#[mlir::op] 需要具名字段"))?;
    let mut name = ident.to_string().trim_start_matches("r#").to_string();
    let mut role = None;
    let mut stripped: Option<String> = None;
    for a in &f.attrs {
        // `#[name = ".."]`：字段在格式里的名字（MLIR 的 `$asyncDependencies`；Rust 字段名用 snake_case）
        if a.path().is_ident("name") {
            let Meta::NameValue(nv) = &a.meta else { return Err(Error::new_spanned(a, "写成 #[name = \"..\"]")) };
            let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(l), .. }) = &nv.value else { return Err(Error::new_spanned(nv, "名字须为字符串")) };
            name = l.value();
            continue;
        }
        let Some(marker) = MARKERS.into_iter().find(|m| a.path().is_ident(m)) else { continue };
        let (mut infer, mut dialect, mut default, mut int, mut symbol, mut dense) = (None, None, None, None, false, None);
        // `#[dtype(reg = Gpr)]`：寄存器 operand，寄存器类型
        let mut reg_class: Option<Ident> = None;
        let mut when: Option<Ident> = None;
        if !matches!(a.meta, Meta::Path(_)) {
            a.parse_nested_meta(|m| {
                let key = m.path.get_ident().map(Ident::to_string).unwrap_or_default();
                let value = |m: &syn::meta::ParseNestedMeta| m.value().and_then(|v| v.parse::<LitStr>()).map(|s| s.value());
                match (marker, key.as_str()) {
                    (_, "name") => return Err(m.error("名字写成字段上的 `#[name = \"..\"]`")),
                    ("dtype", "reg") => reg_class = Some(m.value()?.parse()?),
                    ("dtype", "stripped") => stripped = Some(value(&m)?),
                    ("dtype", "when") => when = Some(m.value()?.parse()?),
                    ("dtype", "is") => {
                        let v = m.value()?;
                        let t = if v.peek(LitStr) { v.parse::<LitStr>()?.value() } else { v.parse::<Ident>()?.to_string() };
                        infer = Some(Infer::Is(t));
                    }
                    ("dtype", "map") => {
                        let body;
                        syn::parenthesized!(body in m.input);
                        let x: Ident = body.parse()?;
                        body.parse::<syn::Token![,]>()?;
                        infer = Some(Infer::Map(x, body.parse()?));
                    }
                    ("dtype", "i1" | "eq" | "of" | "el" | "tensor") => {
                        let x: Ident = m.value()?.parse()?;
                        infer = Some(match key.as_str() {
                            "i1" => Infer::I1(x),
                            "eq" => Infer::Eq(x),
                            "el" => Infer::El(x),
                            "tensor" => Infer::Tensor(x),
                            _ => Infer::Of(x),
                        });
                    }
                    ("attr", "dialect") => dialect = Some(value(&m)?),
                    ("attr", "default") => default = Some(value(&m)?),
                    ("attr", "int") => int = Some(value(&m)?),
                    ("attr", "symbol") => symbol = true,
                    ("attr", "dense") => dense = Some(value(&m)?),
                    _ => return Err(m.error(format!("`#[{marker}(..)]` 不支持 `{key}`"))),
                }
                Ok(())
            })?;
        }
        if marker == "dtype" && stripped.is_some() && infer.is_none() && reg_class.is_none() && when.is_none() {
            continue;
        }
        if let Some(cls) = reg_class {
            if last_segment(arity_of(&f.ty).1).as_deref() != Some("ValueId") {
                return Err(Error::new_spanned(a, "`#[dtype(reg = ..)]` 只用于 operand（ValueId 字段）"));
            }
            if infer.is_some() {
                return Err(Error::new_spanned(a, "寄存器 operand 的类型就是寄存器类型，不再带别的规则"));
            }
            let optional = arity_of(&f.ty).0 == Arity::Optional;
            if optional != when.is_some() {
                return Err(Error::new_spanned(a, "寄存器 operand 为 `Option<ValueId>` 时须带 `when = 字段`（条件隐式 operand），反之亦然"));
            }
            let r = Role::Operand { var: Some(cls) };
            if role.replace(r.clone()).is_some() {
                return Err(Error::new_spanned(a, "一个字段只能有一个角色"));
            }
            if when.is_some() {
                return Ok(Field { ident, name, ty: f.ty.clone(), role: r, arity: Arity::Optional, reg: false, handle: false, when, slot: usize::MAX, stripped: stripped.clone() });
            }
            continue;
        }
        if when.is_some() {
            return Err(Error::new_spanned(a, "`when` 只用于寄存器 operand（`#[dtype(reg = .., when = ..)]`）"));
        }
        let r = match marker {
            "dtype" => Role::Result { infer },
            "attr" => Role::Prop { name: name.clone(), dialect, default, int, symbol, dense },
            "region" => Role::Region,
            _ => Role::Successor,
        };
        if role.replace(r).is_some() {
            return Err(Error::new_spanned(a, "一个字段只能有一个角色"));
        }
    }
    let (arity, inner) = arity_of(&f.ty);
    // `ValueId` 字段就是 operand，其上的 `#[dtype(..)]` 是它类型的规则（MLIR 的 `Variadic<Index>:$x` 之类）
    if last_segment(inner).as_deref() == Some("ValueId") {
        if let Some(Role::Operand { var: Some(cls) }) = &role {
            if arity_of(&f.ty).0 != Arity::One {
                return Err(Error::new_spanned(&ident, "寄存器 operand 只能是单个"));
            }
            return Ok(Field { ident, name, ty: f.ty.clone(), role: Role::Operand { var: Some(cls.clone()) }, arity: Arity::One, reg: false, handle: false, when: None, slot: usize::MAX, stripped: stripped.clone() });
        }
        if let Some(Role::Result { infer: Some(rule) }) = &role {
            fixed.push((ident.clone(), rule.clone()));
        } else if role.is_some() {
            return Err(Error::new_spanned(&ident, "operand 只能带 #[dtype(..)]"));
        }
        return Ok(Field { ident, name, ty: f.ty.clone(), role: Role::Operand { var: None }, arity, reg: false, handle: false, when: None, slot: usize::MAX, stripped: stripped.clone() });
    }
    // 结果：`Type` 字段（没有 `#[attr]`）与带 `#[dtype]` 的寄存器类型字段（`results` 由 expand 算好）
    let role = match role {
        Some(Role::Prop { dialect, default, int, symbol, dense, .. }) => Role::Prop { name: name.clone(), dialect, default, int, symbol, dense },
        Some(r) => r,
        None if results.contains(&ident) => Role::Result { infer: None },
        None => match last_segment(inner).as_deref() {
            Some("RegionId") => Role::Region,
            Some("BlockId") => Role::Successor,
            _ => Role::Prop { name: name.clone(), dialect: None, default: None, int: None, symbol: false, dense: None },
        },
    };
    // 属性字段的个数由它自己的 PropValue 决定，不按 Option / Vec 拆
    let arity = if matches!(role, Role::Prop { .. }) { Arity::One } else { arity };
    let is_result = matches!(role, Role::Result { .. });
    if is_result && last_segment(inner).as_deref() == Some("Type") {
        return Err(Error::new_spanned(&f.ty, "结果字段存驻留句柄：写 `Ty`（`Option<Ty>`、`Vec<Ty>`），不写 `Type`；是属性就加 `#[attr]`"));
    }
    let handle = is_result && last_segment(inner).as_deref() == Some("Ty");
    let reg = is_result && !handle;
    Ok(Field { ident, name, ty: f.ty.clone(), role, arity, reg, handle, when: None, slot: usize::MAX, stripped: stripped.clone() })
}

/// 按 traits 把 operand 与结果分成“类型相同”的组（MLIR 的 `SameOperandsAndResultType`、`SameTypeOperands`、
/// `AllTypesMatch`），每组一个类型变量：组里有结果时就是那个结果，否则宏合成一个（读时的局部变量）。
/// operand 上的 `#[dtype]` 规则归到它所在组的类型变量；规则里引用的 operand 换成它的类型变量
fn type_groups(root: &TokenStream, args: &Args, fields: &mut Vec<Field>, fixed: &mut Vec<(Ident, Infer)>) -> syn::Result<()> {
    let has = |t: &str| args.traits.iter().any(|x| x == t);
    // 寄存器 operand 的类型就是寄存器类型，不进类型组
    let operands: Vec<Ident> = fields.iter().filter(|f| matches!(f.role, Role::Operand { var: None })).map(|f| f.ident.clone()).collect();
    let results: Vec<Ident> = fields.iter().filter(|f| matches!(f.role, Role::Result { .. }) && !f.reg).map(|f| f.ident.clone()).collect();
    let mut groups: Vec<Vec<Ident>> = Vec::new();
    if has("SameOperandsAndResultType") {
        groups.push(operands.iter().chain(&results).cloned().collect());
    } else if has("SameTypeOperands") {
        groups.push(operands.clone());
    }
    for m in &args.matches {
        for x in m {
            if !operands.contains(x) && !results.contains(x) {
                return Err(Error::new(x.span(), format!("AllTypesMatch: `{x}` 不是 operand 或结果")));
            }
        }
        groups.push(m.clone());
    }
    // 合并有交集的组
    let mut merged: Vec<Vec<Ident>> = Vec::new();
    for g in groups {
        let mut g = g;
        let mut k = 0;
        while k < merged.len() {
            if merged[k].iter().any(|x| g.contains(x)) {
                for x in merged.remove(k) {
                    if !g.contains(&x) {
                        g.push(x);
                    }
                }
                k = 0;
            } else {
                k += 1;
            }
        }
        merged.push(g);
    }
    // 不在任何组里的 operand 各自一组
    for o in &operands {
        if !merged.iter().any(|g| g.contains(o)) {
            merged.push(vec![o.clone()]);
        }
    }
    let mut var_of: Vec<(Ident, Ident)> = Vec::new();
    for g in &merged {
        let ops: Vec<&Ident> = g.iter().filter(|x| operands.contains(x)).collect();
        let res: Vec<&Ident> = g.iter().filter(|x| results.contains(x)).collect();
        let var = match res.first() {
            Some(r) => {
                // 组里其余结果同它
                for other in &res[1..] {
                    if let Some(f) = fields.iter_mut().find(|f| f.ident == **other)
                        && let Role::Result { infer: infer @ None } = &mut f.role
                    {
                        *infer = Some(Infer::Eq((*r).clone()));
                    }
                }
                (*r).clone()
            }
            None => {
                let Some(first) = ops.first() else { continue };
                let var = format_ident!("__ty_{}", first);
                // 只有一个 operand 的组：类型变量的个数同它；多个 operand 共用一个类型
                let arity = if ops.len() == 1 { fields.iter().find(|f| f.ident == **first).map_or(Arity::One, |f| f.arity) } else { Arity::One };
                let ty: Type = match arity {
                    Arity::One => syn::parse_quote!(#root::Type<'static>),
                    Arity::Optional => syn::parse_quote!(::core::option::Option<#root::Type<'static>>),
                    Arity::Variadic => syn::parse_quote!(::std::vec::Vec<#root::Type<'static>>),
                };
                fields.push(Field { ident: var.clone(), name: var.to_string(), ty, role: Role::TypeVar, arity, reg: false, handle: false, when: None, slot: usize::MAX, stripped: None });
                var
            }
        };
        for o in ops {
            var_of.push(((*o).clone(), var.clone()));
            if let Some(f) = fields.iter_mut().find(|f| f.ident == *o) {
                f.role = Role::Operand { var: Some(var.clone()) };
            }
        }
    }
    let var = |x: &Ident| var_of.iter().find(|(o, _)| o == x).map_or_else(|| x.clone(), |(_, v)| v.clone());
    // operand 上的规则归到它的类型变量
    for (x, _) in fixed.iter_mut() {
        *x = var(x);
    }
    // 规则里引用的 operand 换成它的类型变量
    let remap = |r: &mut Infer| match r {
        Infer::I1(x) | Infer::Eq(x) | Infer::Of(x) | Infer::El(x) | Infer::Tensor(x) | Infer::Map(x, _) => *x = var(x),
        Infer::Is(_) => {}
    };
    for (_, r) in fixed.iter_mut() {
        remap(r);
    }
    for f in fields.iter_mut() {
        if let Role::Result { infer: Some(r) } = &mut f.role {
            remap(r);
        }
    }
    Ok(())
}

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    crate::layout::check(&args)?;
    let args: Args = Parser::parse2(Args::parse, args)?;
    let mut item: ItemStruct = syn::parse2(item)?;
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item.generics, "注册的 op 结构体不带生命周期或泛型参数（数据用 'static）"));
    }
    let Fields::Named(named) = &mut item.fields else { return Err(Error::new_spanned(&item, "#[mlir::op] 需要具名字段的结构体")) };
    let mut fixed = Vec::new();
    // `Type` 字段都是结果，operand 的类型由 traits 与 `#[dtype]` 决定
    let results: Vec<Ident> = named
        .named
        .iter()
        .filter(|f| {
            let t = last_segment(arity_of(&f.ty).1);
            let has = |m: &str| f.attrs.iter().any(|a| a.path().is_ident(m));
            // `Type` 字段；或带 `#[dtype]` 的寄存器类型字段（`#[dtype] pub rd: Gpr`）
            (matches!(t.as_deref(), Some("Type" | "Ty")) && !has("attr")) || (has("dtype") && !matches!(t.as_deref(), Some("Type" | "Ty" | "ValueId")))
        })
        .filter_map(|f| f.ident.clone())
        .collect();
    let mut fields = named.named.iter().map(|f| field_of(f, &results, &mut fixed)).collect::<syn::Result<Vec<_>>>()?;
    type_groups(root, &args, &mut fields, &mut fixed)?;
    // 槽位表的下标：按字段次序，宏合成的类型变量不算
    let mut k = 0usize;
    for f in fields.iter_mut().filter(|f| !matches!(f.role, Role::TypeVar)) {
        f.slot = k;
        k += 1;
    }
    for f in named.named.iter_mut() {
        f.attrs.retain(|a| !MARKERS.iter().any(|m| a.path().is_ident(m)));
    }
    if fields.iter().any(|f| f.ident == "attrs") {
        return Err(Error::new(Span::call_site(), "字段名 `attrs` 留给可丢弃属性"));
    }
    named.named.push(syn::Field::parse_named.parse2(quote! {
        /// 可丢弃属性（通用格式里的 `{..}`、custom 形式的 attr-dict）
        pub attrs: ::std::vec::Vec<#root::NamedAttr<'static>>
    })?);
    let op = args.name.value();
    let Some((dialect, short)) = op.split_once('.') else { return Err(Error::new(args.name.span(), "op 名须为 `方言.名字`")) };
    // 给了结果名，或有多个结果（MLIR 的 ODS 生成器此时总会生成 `getAsmResultNames`，与格式是否声明式无关）
    let has_names = args.asm_name.is_some() || args.asm_names.is_some() || fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).count() >= 2;
    let single_block = args.traits.iter().any(|t| t == "SingleBlock" || t == "NoTerminator" || t == "SingleBlockImplicitTerminator");
    let terminator = args.terminator.as_ref().map(LitStr::value);
    let schema = Schema { ident: item.ident.clone(), op: op.clone(), fields, has_names, fixed, single_block, terminator, generic_when: args.generic_when.clone(), root: root.clone() };

    let from_op = from_op(&schema)?;
    let op_impl = op_impl(&schema, &args, dialect, short, from_op);
    let readers = readers::field_readers(&schema);
    let ir = match (&args.format, args.generic_only) {
        (Some(f), false) => format::expand(&schema, f)?,
        (Some(f), true) => return Err(Error::new(f.span(), "`generic_only` 的 op 没有 format")),
        (None, true) => generic_only(&schema),
        // 机器指令（只有 asmfmt / mcfmt）不读写 IR 的 custom 形式，不生成
        (None, false) if args.asmfmt.is_none() && args.mcfmt.is_none() => hand_written(&schema),
        (None, false) => quote!(),
    };
    let ties = match (&args.mcfmt, &args.op_en) {
        (Some(f), None) => mc::ties(f)?,
        _ => Vec::new(),
    };
    // 有 `op_en` 时不带反引号的 `asmfmt` 是 SDM 的 Instruction 列，由 sdm 一起生成
    let sdm_asm = args.asmfmt.as_ref().filter(|f| args.op_en.is_some() && !f.value().contains('`'));
    let asm = match &args.asmfmt {
        Some(_) if sdm_asm.is_some() => quote!(),
        Some(f) => asmfmt::expand(&schema, f, &ties)?,
        None => quote!(),
    };
    let mc = match (&args.mcfmt, &args.op_en) {
        (Some(f), Some(en)) => sdm::expand(&schema, f, en, sdm_asm, args.disp8n.as_ref())?,
        (Some(f), None) => mc::expand(&schema, f)?,
        (None, Some(en)) => return Err(Error::new(en.span(), "`op_en` 要与 SDM 形式的 `mcfmt` 一起写")),
        (None, None) => quote!(),
    };
    let names = result_names(&schema, &args);
    let check = verify::body(&schema, &args.items)?;
    let props = verify::props(&schema, &args.items);
    let mem = mem_access::expand(&schema, &args.items)?;
    let ident = &schema.ident;
    // 有约束 / property 转换的才生成函数并挂到 `IRVerify::VERIFY` / `PROPS` 钩子上；没有的用缺省的 `None`，注册表不为它实例化包装
    let (verify_fn, verify_hook) = match &check {
        Some(check) => (
            quote! {
                fn __ir_verify(&self, ctx: &#root::Context, ssa: &#root::SsaCfg<'_>, op: #root::OpId) -> ::core::result::Result<(), #root::VerifyMsg> {
                    let _ = (ctx, ssa, op);
                    #check
                }
            },
            quote!(const VERIFY: ::core::option::Option<#root::VerifyFn<Self>> = ::core::option::Option::Some(Self::__ir_verify);),
        ),
        None => (quote!(), quote!()),
    };
    let (props_fn, props_hook) = match &props {
        Some(props) => (
            quote! {
                fn __ir_props(op: &#root::Operation<'_>, itn: &#root::Interners) -> ::core::result::Result<(), ::std::string::String> {
                    let _ = itn;
                    #props
                }
            },
            quote!(const PROPS: ::core::option::Option<#root::PropsFn> = ::core::option::Option::Some(Self::__ir_props);),
        ),
        None => (quote!(), quote!()),
    };
    let verify = quote! {
        impl #ident {
            #verify_fn
            #props_fn
        }

        impl #root::IRVerify for #ident {
            #verify_hook
            #props_hook
        }
    };
    Ok(quote! {
        #[derive(Debug, Clone, Default)]
        #item
        #op_impl
        #readers
        #ir
        #names
        #verify
        #mem
        #asm
        #mc
    })
}

/// `Op::from_op`：按字段的个数把平铺的 operand / 结果类型 / region / successor 分组，属性按名字取
fn from_op(s: &Schema) -> syn::Result<TokenStream> {
    let root = &s.root;
    let op = &s.op;
    let group = |kind: &str, list: TokenStream, pred: &dyn Fn(&Role) -> bool, seg: &str| -> (TokenStream, Vec<TokenStream>) {
        let fs: Vec<&Field> = s.fields.iter().filter(|f| pred(&f.role)).collect();
        let ranges = format_ident!("__{}", kind);
        // Operation 自带的分组个数对得上时用它（读机器码 / 汇编后补进 successor 分组的块参数只更新它）；否则按分段属性分
        let part = format_ident!("{}", match kind { "operands" => "Operands", "results" => "Results", "regions" => "Regions", _ => "Successors" });
        let n = fs.len();
        // 都是单个：第 k 个字段就在第 k 位，只核对个数，不分组
        let single = fs.iter().all(|f| f.arity == Arity::One);
        let setup = if n == 0 {
            TokenStream::new()
        } else if single {
            quote! {
                if #list.len() != #n {
                    return ::core::result::Result::Err(());
                }
            }
        } else {
            // 组数编译期已知：自带的分组个数对得上（通常如此）就直接累加成定长数组，不收集各组个数、不按名字找分段属性
            quote! {
                let #ranges: [(usize, usize); #n] = match op.group_sizes(#root::Part::#part) {
                    __g if __g.len() == #n => {
                        let mut __at = 0usize;
                        ::core::array::from_fn(|__k| {
                            let __r = (__at, __at + __g[__k] as usize);
                            __at = __r.1;
                            __r
                        })
                    }
                    _ => {
                        let __v = op.groups(itn, #root::Part::#part, <Self as #root::Op<'_>>::SLOTS, #seg).ok_or(())?;
                        ::core::array::from_fn(|__k| __v[__k])
                    }
                };
            }
        };
        let inits = fs
            .iter()
            .enumerate()
            .map(|(k, f)| {
                let (id, ty) = (&f.ident, &f.ty);
                // 单个字段的位置：都是单个时就是 k，否则取分组区间的起点
                let at = if single { quote!(#k) } else { quote!(#ranges[#k].0) };
                let take = match (kind, f.arity) {
                    ("results", Arity::One) if f.reg => quote!(<#ty as #root::Reg>::from_type(itn.legacy_type(#list[#at]))?),
                    ("results", Arity::Optional | Arity::Variadic) if f.reg => {
                        let inner = arity_of(ty).1;
                        let each = quote!(#list[#ranges[#k].0..#ranges[#k].1].iter().map(|&t| <#inner as #root::Reg>::from_type(itn.legacy_type(t))));
                        if f.arity == Arity::Optional { quote!(#each.next().transpose()?) } else { quote!(#each.collect::<::core::result::Result<_, _>>()?) }
                    }
                    (_, Arity::One) => quote!(#list[#at]),
                    (_, Arity::Optional) => quote!(#list[#ranges[#k].0..#ranges[#k].1].first().copied()),
                    (_, Arity::Variadic) => quote!(#list[#ranges[#k].0..#ranges[#k].1].to_vec()),
                };
                quote!(#id: #take)
            })
            .collect();
        (setup, inits)
    };
    let (op_setup, op_inits) = group("operands", quote!(op.operands()), &|r| matches!(r, Role::Operand { .. }), "operandSegmentSizes");
    let (res_setup, res_inits) = group("results", quote!(op.result_types()), &|r| matches!(r, Role::Result { .. }), "resultSegmentSizes");
    let (reg_setup, reg_inits) = group("regions", quote!(op.regions()), &|r| matches!(r, Role::Region), "");
    let (suc_setup, suc_inits) = group("successors", quote!(op.successors()), &|r| matches!(r, Role::Successor), "");
    let mut prop_names = Vec::new();
    let prop_inits: Vec<TokenStream> = s
        .props()
        .enumerate()
        .map(|(k, f)| {
            let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
            let Role::Prop { name, .. } = &f.role else { unreachable!() };
            prop_names.push(name.clone());
            quote!(#id: <#ty as #root::PropValue>::from_attr(__props[#k], &#sp)?)
        })
        .collect();
    // 属性只扫一遍、按名字分派到各字段（同 `prop_or_attr_ref`：先 properties 后可丢弃属性，同名取第一个）；
    // 原来每个字段各线性找一遍，`get::<T>()` 是热路径
    let n_props = prop_names.len();
    let props_scan = if n_props == 0 {
        quote!()
    } else {
        let ks = 0..n_props;
        quote! {
            // properties 按槽位次序存值：第 k 个就在第 k 位（同名的可丢弃属性只在 property 缺席时补上）
            let mut __props: [::core::option::Option<&#root::Attribute<'a>>; #n_props] = [::core::option::Option::None; #n_props];
            for (__k, __v) in op.props().iter().take(#n_props).enumerate() {
                if let ::core::option::Option::Some(__a) = __v {
                    __props[__k] = ::core::option::Option::Some(itn.legacy_attr(*__a));
                }
            }
            if !op.attrs().is_empty() {
                for (__n, __v) in op.attr_list(itn) {
                    let __k = match __n {
                        #(#prop_names => #ks,)*
                        _ => continue,
                    };
                    if __props[__k].is_none() {
                        __props[__k] = ::core::option::Option::Some(__v);
                    }
                }
            }
        }
    };
    // 每个 op 只留一份：注册表的各包装（accepts / restate / verify / print …）与 `get::<T>()` 都转调它，不各内联一份（编译时间，X 节 47–49）
    Ok(quote! {
            #[inline(never)]
            fn from_op(op: &#root::Operation<'a>, itn: &#root::Interners) -> ::core::result::Result<Self, ()> {
                let _ = itn;
                if &**op.name() != #op {
                    return ::core::result::Result::Err(());
                }
                #props_scan
                #op_setup
                #res_setup
                #reg_setup
                #suc_setup
                ::core::result::Result::Ok(Self {
                    #(#op_inits,)*
                    #(#res_inits,)*
                    #(#reg_inits,)*
                    #(#suc_inits,)*
                    #(#prop_inits,)*
                    // 多数 op 没有可丢弃属性：不走迭代器
                    attrs: if op.attrs().is_empty() {
                        ::std::vec::Vec::new()
                    } else {
                        op.attr_list(itn)
                            .filter(|(__n, _)| ![#(#prop_names),*].contains(__n))
                            .map(|(__n, __v)| #root::NamedAttr {
                                name: #root::Str::from(::std::string::String::from(__n)),
                                value: if ::core::matches!(__v, #root::Attribute::Unit) { ::core::option::Option::None } else { ::core::option::Option::Some(#root::IntoStatic::into_static(__v.clone())) },
                            })
                            .collect()
                    },
                })
            }
    })
}

/// 手写 custom 形式（既没有 `format` 也不是 `generic_only`）用的 attr-dict 读写：property 与 attr-dict 之间的换算由宏生成，
/// 手写代码只管自己格式里单独写出的部分
fn hand_written(s: &Schema) -> TokenStream {
    let root = &s.root;
    let ident = &s.ident;
    let (mut arms, mut pushes) = (Vec::new(), Vec::new());
    for f in s.props() {
        let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
        let Role::Prop { name, .. } = &f.role else { unreachable!() };
        arms.push(quote! {
            #name => {
                let v = __a.value.clone().unwrap_or(#root::Attribute::Unit);
                self.#id = <#ty as #root::PropValue>::from_attr(::core::option::Option::Some(&v), &#sp).map_err(|()| ::std::format!("bad attribute `{}`", #name))?;
            }
        });
        pushes.push(quote! {
            if !elided.contains(&#name)
                && <#ty as #root::PropValue>::present(&self.#id, &#sp)
                && let ::core::option::Option::Some(a) = <#ty as #root::PropValue>::to_attr(&self.#id, &#sp)
            {
                __all.push(#root::NamedAttr::of(#name, a));
            }
        });
    }
    quote! {
        impl #ident {
            /// 读到的 attr-dict：名字是 property 的落到对应字段，其余追加到 `self.attrs`
            #[doc(hidden)]
            pub fn __absorb_attrs(&mut self, attrs: ::std::vec::Vec<#root::NamedAttr<'_>>) -> ::core::result::Result<(), ::std::string::String> {
                for __a in attrs {
                    match &*__a.name {
                        #(#arms)*
                        _ => self.attrs.push(#root::IntoStatic::into_static(__a)),
                    }
                }
                ::core::result::Result::Ok(())
            }

            /// 要写进 attr-dict 的属性：`self.attrs` 加上不在 `elided` 里、取值不是缺省值的 property，按名字排序
            #[doc(hidden)]
            pub fn __attrs_with_props(&self, elided: &[&str]) -> ::std::vec::Vec<#root::NamedAttr<'static>> {
                let _ = elided;
                let mut __all: ::std::vec::Vec<#root::NamedAttr<'static>> = self.attrs.clone();
                #(#pushes)*
                #root::NamedAttr::sort_by_name(&mut __all);
                __all
            }
        }
    }
}

/// `generic_only`：custom 形式不可读；打印时让打印器改写通用格式
fn generic_only(s: &Schema) -> TokenStream {
    let root = &s.root;
    let (ident, op) = (&s.ident, &s.op);
    let msg = format!("`{op}` has no custom assembly form");
    // 结果名字与 custom 形式无关（MLIR ODS 给多个结果的 op 生成的 `getAsmResultNames` 在通用格式下也用）
    let names_fn = if s.has_names {
        quote! {
            const RESULT_NAMES: ::core::option::Option<#root::ResultNamesFn<Self>> = ::core::option::Option::Some(Self::__result_names);
        }
    } else {
        quote!()
    };
    quote! {
        impl<'a> #root::IRParse<'a> for #ident {
            fn ir_parse(_: &#root::Context, _: &mut #root::SsaCfg<'a>, p: &mut #root::Cursor<'_, 'a>) -> ::core::result::Result<Self, #root::ParseError> {
                p.err(#msg)
            }
        }

        impl #root::IRPrint for #ident {
            const PRINT: ::core::option::Option<#root::PrintFn<Self>> = ::core::option::Option::None;

            fn ir_print(&self, _: &#root::Context, _: &#root::SsaCfg<'_>, _: &#root::Printer<'_>) -> ::std::string::String {
                ::std::string::String::new()
            }

            #names_fn
        }
    }
}

/// `Op`：名字、特性常量与写回 `state()`
fn op_impl(s: &Schema, args: &Args, dialect: &str, short: &str, from_op: TokenStream) -> TokenStream {
    let root = &s.root;
    let ident = &s.ident;
    let isolated = args.traits.iter().any(|t| t == "IsIsolatedFromAbove");
    // trait 名引用 mlircontext::Traits 的常量：写错名字直接编译不过
    let traits: Vec<Ident> = args.traits.iter().map(|t| Ident::new(&screaming(&t.to_string()), t.span())).collect();
    let default_dialect = args.default_dialect.as_ref().map_or_else(String::new, LitStr::value);
    let push = |kind: &str, f: &Field| -> TokenStream {
        let id = &f.ident;
        let field = format_ident!("{}", kind);
        let groups = format_ident!("{}_groups", kind.trim_end_matches('s'));
        match (kind, f.arity) {
            ("regions", Arity::One) => quote!(s.regions.push(1);),
            ("regions", Arity::Optional) => quote!(s.regions.push(self.#id.is_some() as u32);),
            ("regions", Arity::Variadic) => quote!(s.regions.push(self.#id.len() as u32);),
            // 扁平存放：值接在 `s.<部分>` 后面，组的个数记进 `s.<部分>_groups`（见 OperationState）
            ("results", Arity::One) if f.reg => quote!(s.results.push((#root::Reg::ty(self.#id, itn))); s.result_groups.push(1);),
            ("results", Arity::One) => quote!(s.results.push(self.#id); s.result_groups.push(1);),
            ("results", _) if f.reg => quote! {
                let n = s.results.len();
                s.results.extend(self.#id.iter().map(|&r| #root::Reg::ty(r, itn)));
                s.result_groups.push((s.results.len() - n) as u32);
            },
            ("results", _) => quote! {
                let n = s.results.len();
                s.results.extend(self.#id.iter().copied());
                s.result_groups.push((s.results.len() - n) as u32);
            },
            (_, Arity::One) => quote!(s.#field.push(::core::clone::Clone::clone(&self.#id)); s.#groups.push(1);),
            (_, Arity::Optional | Arity::Variadic) => quote! {
                let n = s.#field.len();
                s.#field.extend(self.#id.iter().cloned());
                s.#groups.push((s.#field.len() - n) as u32);
            },
        }
    };
    let operands: Vec<TokenStream> = s.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).map(|f| push("operands", f)).collect();
    let results: Vec<TokenStream> = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).map(|f| push("results", f)).collect();
    let regions: Vec<TokenStream> = s.fields.iter().filter(|f| matches!(f.role, Role::Region)).map(|f| push("regions", f)).collect();
    let successors: Vec<TokenStream> = s.fields.iter().filter(|f| matches!(f.role, Role::Successor)).map(|f| push("successors", f)).collect();
    // `SameVariadicOperandSize` / `SameVariadicResultSize`：可变组平分，不存分段属性
    let same = |t: &str| args.traits.iter().any(|x| x == t);
    let has_segs = |pred: &dyn Fn(&Role) -> bool, name: &str| -> bool {
        let fs: Vec<&Field> = s.fields.iter().filter(|f| pred(&f.role)).collect();
        let even = if name == "operandSegmentSizes" { same("SameVariadicOperandSize") } else { same("SameVariadicResultSize") };
        !even && fs.iter().filter(|f| f.arity != Arity::One).count() >= 2
    };
    let segs = |pred: &dyn Fn(&Role) -> bool, name: &str| -> TokenStream {
        let fs: Vec<&Field> = s.fields.iter().filter(|f| pred(&f.role)).collect();
        if !has_segs(pred, name) {
            return quote!();
        }
        let sizes = fs.iter().map(|f| {
            let id = &f.ident;
            match f.arity {
                Arity::One => quote!(1usize),
                _ => quote!(self.#id.iter().count()),
            }
        });
        quote!(s.push_prop(itn, ::core::option::Option::Some(&#root::Attribute::dense_i32::<usize>(&[#(#sizes),*])));)
    };
    let op_segs = segs(&|r| matches!(r, Role::Operand { .. }), "operandSegmentSizes");
    let seg_flags = [has_segs(&|r| matches!(r, Role::Operand { .. }), "operandSegmentSizes"), has_segs(&|r| matches!(r, Role::Result { .. }), "resultSegmentSizes")];
    let [op_has, res_has] = seg_flags;
    let res_segs = segs(&|r| matches!(r, Role::Result { .. }), "resultSegmentSizes");
    let props: Vec<TokenStream> = s
        .props()
        .map(|f| {
            let (id, ty, sp) = (&f.ident, &f.ty, spec(root, f));
            quote! {
                s.push_prop_id(<#ty as #root::PropValue>::to_attr_id(&self.#id, itn, &#sp));
            }
        })
        .collect();
    let slots = slots(s);
    let opcode = match &args.opcode {
        Some(n) => quote!(::core::option::Option::Some(#n)),
        None => quote!(::core::option::Option::None),
    };
    quote! {
        impl<'a> #root::Op<'a> for #ident {
            const NAME: &str = #short;
            const SLOTS: &'static [#root::Slot] = &[#(#slots),*];
            const OPCODE: ::core::option::Option<u32> = #opcode;
            const SEGMENTS: [bool; 2] = [#op_has, #res_has];
            const DIALECT: &str = #dialect;
            const ISOLATED_FROM_ABOVE: bool = #isolated;
            const DEFAULT_DIALECT: &str = #default_dialect;
            const TRAITS: &[&str] = &[#(#root::Traits::#traits),*];

            fn state(&self, itn: &#root::Interners) -> #root::OperationState<'a> {
                let _ = itn;
                let mut s = #root::OperationState::default();
                #(#operands)*
                #(#results)*
                #(#successors)*
                #(#regions)*
                // properties 按槽位次序、分段属性在末尾（同 `Op::SEGMENTS`）；值当场驻留
                #(#props)*
                #op_segs
                #res_segs
                s.attrs.extend(self.attrs.iter().map(|a| itn.named_attr(a)));
                s.slots = ::core::option::Option::Some((<Self as #root::Op<'a>>::SLOTS, <Self as #root::Op<'a>>::SEGMENTS));
                s
            }

            #from_op
        }
    }
}

/// custom 形式下结果的名字：`asm_name = ".."`、`asm_names = f`（`fn f(op: &Self, ssa: &SsaCfg) -> Vec<Option<String>>`），
/// 或多个结果时的缺省名字；手写 IRPrint 的 op 在 `result_names` 里转调 `__result_names`
/// `Op::SLOTS`：每个字段一项，按字段次序（宏按 traits 合成的类型变量不是字段，不列）
fn slots(s: &Schema) -> Vec<TokenStream> {
    let root = &s.root;
    let opt = |x: &Option<String>| match x {
        Some(v) => quote!(::core::option::Option::Some(#v)),
        None => quote!(::core::option::Option::None),
    };
    s.fields
        .iter()
        .filter(|f| !matches!(f.role, Role::TypeVar))
        .map(|f| {
            let group = match &f.role {
                Role::Operand { .. } => Some(quote!(Operands)),
                Role::Result { .. } => Some(quote!(Results)),
                Role::Successor => Some(quote!(Successors)),
                Role::Region => Some(quote!(Regions)),
                _ => None,
            };
            let rust = last_segment(arity_of(&f.ty).1).unwrap_or_default();
            // 属性槽：`Option<..>` 与单元属性（`bool`）可缺，其余恰一个；分组槽按字段本身的个数
            let arity = match (&f.role, arity_of(&f.ty).0) {
                (Role::Prop { .. }, Arity::Optional) => Arity::Optional,
                (Role::Prop { .. }, _) if rust == "bool" => Arity::Optional,
                (Role::Prop { .. }, _) => Arity::One,
                _ => f.arity,
            }
            .tokens(root);
            let none = None;
            let (dialect, default, int, dense, symbol) = match &f.role {
                Role::Prop { dialect, default, int, dense, symbol, .. } => (dialect, default, int, dense, *symbol),
                _ => (&none, &none, &none, &none, false),
            };
            let name = &f.name;
            // 绝大多数字段只有名字、个数、类型：写成一行调用，不展开成十几行的字面量
            if !symbol && [dialect, default, int, dense].iter().all(|x| x.is_none()) {
                return match group {
                    Some(part) => quote!(#root::group_slot(#root::Part::#part, #name, #arity, #rust)),
                    None => quote!(#root::attr_slot(#name, #arity, #rust)),
                };
            }
            let part = match group {
                Some(part) => quote!(::core::option::Option::Some(#root::Part::#part)),
                None => quote!(::core::option::Option::None),
            };
            let body = opt(&default_body(dialect, default));
            let (dialect, default, int, dense) = (opt(dialect), opt(default), opt(int), opt(dense));
            quote! {
                #root::Slot {
                    part: #part,
                    name: #name,
                    arity: #arity,
                    dialect: #dialect,
                    default: #default,
                    default_body: #body,
                    int: #int,
                    symbol: #symbol,
                    dense: #dense,
                    rust: #rust,
                }
            }
        })
        .collect()
}

fn result_names(s: &Schema, args: &Args) -> TokenStream {
    let root = &s.root;
    let ident = &s.ident;
    let body = match (&args.asm_name, &args.asm_names) {
        (_, Some(f)) => quote!(#f(self, ssa)),
        (Some(n), None) => quote!(::std::vec![::core::option::Option::Some(::std::string::String::from(#n))]),
        (None, None) => {
            let results: Vec<&Field> = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).collect();
            if results.len() < 2 {
                return quote!();
            }
            // MLIR 的 ODS 生成器：多个结果分组时，每个非空分组的第一个值用该结果的名字（`%sum, %overflow`）
            let pushes: Vec<TokenStream> = results
                .iter()
                .map(|f| {
                    let (id, name) = (&f.ident, &f.name);
                    match f.arity {
                        Arity::One => quote!(v.push(::core::option::Option::Some(::std::string::String::from(#name)));),
                        Arity::Optional => quote! {
                            if self.#id.is_some() {
                                v.push(::core::option::Option::Some(::std::string::String::from(#name)));
                            }
                        },
                        Arity::Variadic => quote! {
                            for k in 0..self.#id.len() {
                                v.push(if k == 0 { ::core::option::Option::Some(::std::string::String::from(#name)) } else { ::core::option::Option::None });
                            }
                        },
                    }
                })
                .collect();
            quote! {
                let mut v = ::std::vec::Vec::new();
                #(#pushes)*
                v
            }
        }
    };
    quote! {
        impl #ident {
            #[doc(hidden)]
            pub fn __result_names(&self, ssa: &#root::SsaCfg<'_>) -> ::std::vec::Vec<::core::option::Option<::std::string::String>> {
                let _ = ssa;
                #body
            }
        }
    }
}
