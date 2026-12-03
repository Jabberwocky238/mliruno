//! The `custom<Name>(..)` directives of ODS formats that MLIR's C++ reads and prints by code of
//! its own (`parseName` / `printName`), here in Rust: what each reads into the op's fields and
//! prints of them. A format naming one is an op's custom form like any other.

use crate::common::{Attribute, Dim, Elem, Error, Extended, Field, Format, NamedAttr, Role, Str, Type};
use crate::ValueId;
use crate::parser::{Parser, Slots, View, R};
use crate::printer::{Printer, Sep};
use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Write;

/// A `custom<Name>(..)` directive: how it reads the fields its arguments name from the text into
/// the op's [`Slots`], and prints them from its [`View`]. MLIR's own are mlirformat's; a plugin
/// registers those of its dialects with [`crate::MlirOpt::directive`].
#[derive(Clone, Copy)]
pub struct Directive {
    pub parse: for<'a> fn(&Format<'_>, &[Elem<'_>], &mut Slots<'a>, &mut Parser<'a, '_>) -> R<()>,
    pub print: fn(&Format<'_>, &[Elem<'_>], &View<'_, '_>, &mut Printer<'_, '_>) -> Result<(), Error>,
    /// Whether the text at `p` begins the directive, for one anchoring an optional group (a
    /// C++ `parse` of an `OptionalParseResult`); `p`'s position is restored after
    pub ahead: fn(&Format<'_>, &[Elem<'_>], &mut Parser<'_, '_>) -> bool,
}

/// The [`Directive::ahead`] of a directive that anchors no group
pub fn never_ahead(_: &Format<'_>, _: &[Elem<'_>], _: &mut Parser<'_, '_>) -> bool {
    false
}

/// MLIR's own directives by name
const DIRECTIVES: &[(&str, Directive)] = &[
    ("AsyncDependencies", Directive { parse: async_parse, print: async_print, ahead: never_ahead }),
    ("Var", Directive { parse: var_parse, print: var_print, ahead: never_ahead }),
    ("AccVar", Directive { parse: acc_var_parse, print: acc_var_print, ahead: never_ahead }),
    ("VarPtrType", Directive { parse: var_ptr_type_parse, print: var_ptr_type_print, ahead: never_ahead }),
    ("RecipeSym", Directive { parse: recipe_parse, print: recipe_print, ahead: never_ahead }),
    ("DeviceTypeOperandsWithKeywordOnly", Directive { parse: keyword_only_parse, print: keyword_only_print, ahead: never_ahead }),
    ("OperandWithKeywordOnly", Directive { parse: operand_keyword_parse, print: operand_keyword_print, ahead: never_ahead }),
    ("OperandsWithKeywordOnly", Directive { parse: operands_keyword_parse, print: operands_keyword_print, ahead: never_ahead }),
    ("NumGangs", Directive { parse: segments_parse, print: segments_print, ahead: never_ahead }),
    ("DeviceTypeOperandsWithSegment", Directive { parse: segments_parse, print: segments_print, ahead: never_ahead }),
    ("WaitClause", Directive { parse: wait_parse, print: wait_print, ahead: never_ahead }),
    ("DeviceTypeOperands", Directive { parse: device_operands_parse, print: device_operands_print, ahead: never_ahead }),
    ("CombinedConstructsLoop", Directive { parse: combined_parse, print: combined_print, ahead: never_ahead }),
    ("GangClause", Directive { parse: gang_parse, print: gang_print, ahead: never_ahead }),
    ("LoopControl", Directive { parse: loop_control_parse, print: loop_control_print, ahead: never_ahead }),
    ("PackedOrDynamicIndexList", Directive { parse: packed_parse, print: packed_print, ahead: never_ahead }),
    ("InnerTileAlignmentArray", Directive { parse: alignments_parse, print: alignments_print, ahead: never_ahead }),
    ("DynamicIndexList", Directive { parse: index_list_parse, print: index_list_print, ahead: never_ahead }),
    ("AwaitResultType", Directive { parse: await_parse, print: await_print, ahead: never_ahead }),
    ("GlobalMemrefOpTypeAndInitialValue", Directive { parse: global_parse, print: global_print, ahead: never_ahead }),
    ("SemiFunctionType", Directive { parse: semi_parse, print: semi_print, ahead: never_ahead }),
    ("CachePolicy", Directive { parse: cache_parse, print: cache_print, ahead: never_ahead }),
    ("BindName", Directive { parse: bind_parse, print: bind_print, ahead: never_ahead }),
    ("RoutineGangClause", Directive { parse: routine_gang_parse, print: routine_gang_print, ahead: never_ahead }),
    ("DeviceTypeArrayAttr", Directive { parse: dt_array_parse, print: dt_array_print, ahead: never_ahead }),
    ("AllReduceOperation", Directive { parse: optional_case_parse, print: optional_case_print, ahead: never_ahead }),
    ("ClauseAttr", Directive { parse: case_parse, print: case_print, ahead: never_ahead }),
    ("AllocateAndAllocator", Directive { parse: allocate_parse, print: allocate_print, ahead: never_ahead }),
    ("LLVMLinkage", Directive { parse: linkage_parse, print: linkage_print, ahead: never_ahead }),
    ("CreateOperationOpAttributes", Directive { parse: named_values_parse, print: named_values_print, ahead: never_ahead }),
    ("OperationOpAttributes", Directive { parse: named_values_parse, print: named_values_print, ahead: never_ahead }),
    ("CreateOperationOpResults", Directive { parse: create_results_parse, print: create_results_print, ahead: never_ahead }),
    ("RangeType", Directive { parse: range_type_parse, print: range_type_print, ahead: never_ahead }),
    ("DimensionList", Directive { parse: dimension_list_parse, print: dimension_list_print, ahead: never_ahead }),
    ("MNKDimensionList", Directive { parse: mnk_parse, print: mnk_print, ahead: never_ahead }),
    ("LevelRange", Directive { parse: level_range_parse, print: level_range_print, ahead: never_ahead }),
    ("SingleBlockRegion", Directive { parse: single_block_parse, print: single_block_print, ahead: never_ahead }),
    ("IndirectBrOpSucessors", Directive { parse: indirect_br_parse, print: indirect_br_print, ahead: never_ahead }),
    ("GrainsizeClause", Directive { parse: granularity_parse, print: granularity_print, ahead: never_ahead }),
    ("NumTasksClause", Directive { parse: granularity_parse, print: granularity_print, ahead: never_ahead }),
    ("NamedValueList", Directive { parse: irdl_values_parse, print: irdl_values_print, ahead: never_ahead }),
    ("NamedValueListWithVariadicity", Directive { parse: irdl_values_parse, print: irdl_values_print, ahead: never_ahead }),
    ("SequenceOpOperands", Directive { parse: sequence_parse, print: sequence_print, ahead: never_ahead }),
    ("ApplyRegisteredPassOptions", Directive { parse: pass_options_parse, print: pass_options_print, ahead: never_ahead }),
    ("LoopTransformClis", Directive { parse: clis_parse, print: clis_print, ahead: never_ahead }),
    ("SymbolVisibility", Directive { parse: visibility_parse, print: visibility_print, ahead: never_ahead }),
    ("TypedInitialValue", Directive { parse: initial_value_parse, print: initial_value_print, ahead: never_ahead }),
    ("TokenOrdering", Directive { parse: token_ordering_parse, print: token_ordering_print, ahead: never_ahead }),
    ("OffloadingHandler", Directive { parse: offloading_parse, print: offloading_print, ahead: never_ahead }),
    ("VariableOpTypeOrInitialValue", Directive { parse: tosa_variable_parse, print: tosa_variable_print, ahead: never_ahead }),
    ("IteratorHeader", Directive { parse: iterator_header_parse, print: iterator_header_print, ahead: never_ahead }),
    ("EmitCGlobalOpTypeAndInitialValue", Directive { parse: emitc_global_parse, print: emitc_global_print, ahead: never_ahead }),
    ("EmitCFieldOpTypeAndInitialValue", Directive { parse: emitc_global_parse, print: emitc_global_print, ahead: never_ahead }),
    ("DependVarList", Directive { parse: depend_parse, print: depend_print, ahead: never_ahead }),
    ("SwitchOpCases", Directive { parse: switch_cases_parse, print: switch_cases_print, ahead: never_ahead }),
    ("MultitileSizesTypes", Directive { parse: one_to_all_parse, print: one_to_all_print, ahead: never_ahead }),
    ("ContinuousTileSizeTypes", Directive { parse: one_to_all_parse, print: one_to_all_print, ahead: never_ahead }),
    ("OpBundles", Directive { parse: bundles_parse, print: bundles_print, ahead: bundles_ahead }),
    ("ImageOperands", Directive { parse: image_operands_parse, print: image_operands_print, ahead: never_ahead }),
    ("AttributesOp", Directive { parse: irdl_attributes_parse, print: irdl_attributes_print, ahead: never_ahead }),
    ("HeapAllocClause", Directive { parse: heap_alloc_parse, print: heap_alloc_print, ahead: never_ahead }),
    ("AlternativesOpSelectedRegion", Directive { parse: selected_region_parse, print: selected_region_print, ahead: selected_region_ahead }),
    ("SwitchCases", Directive { parse: case_regions_parse, print: case_regions_print, ahead: never_ahead }),
    ("ForeachMatchSymbols", Directive { parse: foreach_match_parse, print: foreach_match_print, ahead: never_ahead }),
    ("TransformMatchDims", Directive { parse: match_dims_parse, print: match_dims_print, ahead: never_ahead }),
];

/// MLIR's own directive `name`
pub(crate) fn find(name: &str) -> Option<Directive> {
    DIRECTIVES.iter().find(|(n, _)| *n == name).map(|(_, d)| *d)
}

/// The name an argument names: `$x`, `type($x)`, `qualified(..)`
fn named<'f>(e: &Elem<'f>) -> Result<&'f str, Error> {
    match e {
        Elem::Var(n) | Elem::QVar(n) | Elem::TypeOf(n, _) => Ok(n),
        e => Err(Error(format!("a directive's argument `{e:?}` names no field"))),
    }
}

fn io(_: core::fmt::Error) -> Error {
    Error("write failed".into())
}

/// The `N` arguments of `custom<name>`, each the field it names
fn fields<'f, const N: usize>(f: &'f Format<'_>, name: &str, args: &[Elem<'_>]) -> Result<[&'f Field; N], Error> {
    let args: &[Elem<'_>; N] = args.try_into().map_err(|_| Error(format!("custom<{name}> takes {N} argument(s)")))?;
    let mut out = [None; N];
    for (o, a) in out.iter_mut().zip(args) {
        *o = Some(match a {
            Elem::TypeOf(n, _) => f.type_var(n)?,
            a => f.field(named(a)?)?,
        });
    }
    Ok(out.map(|o| o.unwrap_or_else(|| unreachable!())))
}

/// The error of a parser at where it is
fn at<T>(p: &Parser<'_, '_>, r: Result<T, Error>) -> R<T> {
    r.or_else(|e| p.err(e.0))
}

/// The type of the values of operand field `f` (the first of them)
fn operand_ty<'v, 'a>(f: &Format<'_>, field: &Field, v: &'v View<'_, 'a>) -> Result<Option<&'v Type<'a>>, Error> {
    let Role::Operand { ty, .. } = field.role else { return Err(Error(format!("`{}` is no operand", field.name))) };
    Ok(v.types(f.type_var(ty)?)?.first())
}

/// What an OpenACC pointer-like type points to: `None` for a type no pointer, the type itself
/// for an opaque pointer
fn pointee<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Type<'a>> {
    match t {
        Type::Shaped(s) if s.kind == crate::common::ShapedKind::MemRef => Some(&s.elem),
        Type::Extended(e) if e.name == "llvm.ptr" => Some(t),
        Type::Extended(e) if e.name == "acc.private" => match e.params.first() {
            Some(Attribute::Type(t)) => Some(t),
            _ => Some(t),
        },
        _ => None,
    }
}

/// The type `text` reads as
fn ty<'a>(text: &str) -> Result<Type<'a>, Error> {
    Parser::read(text, |q| q.ty()).map(|t| t.owned()).map_err(|e| Error(e.msg))
}

/// Sets the operands of `f` and, where their type is one of its own, the types
fn operands<'a>(f: &Format<'_>, field: &Field, vs: Vec<crate::ValueId>, t: Type<'a>, r: &mut Slots<'a>) {
    let n = vs.len();
    r.set_values(field, vs);
    if let Role::Operand { ty, .. } = field.role
        && let Ok(tf) = f.field(ty)
        && tf.variadic
    {
        r.bind(tf.name, alloc::vec![t; n]);
    }
}

/// `async [%a, %b]` (`GPUDialect.cpp`): `async` where the op has its async token, the token
/// dependencies in square brackets where it has some
fn async_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [tok, deps] = args else { return p.err("custom<AsyncDependencies> takes 2 arguments") };
    let token = ty("!gpu.async.token").or_else(|e| p.err(e.0))?;
    let tok = f.type_var(named(tok).or_else(|e| p.err(e.0))?).copied().or_else(|e| p.err(e.0))?;
    // without `async` no token: none bound, where a token's type is the field's own the result
    // count says it is not there
    if p.eat_kw("async") {
        r.bind(tok.name, alloc::vec![token.clone()]);
    } else if tok.variadic {
        r.bind(tok.name, Vec::new());
    }
    let deps = f.field(named(deps).or_else(|e| p.err(e.0))?).copied().or_else(|e| p.err(e.0))?;
    let vs = if p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
    operands(f, &deps, vs, token, r);
    Ok(())
}

fn async_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [tok, deps] = args else { return Err(Error("custom<AsyncDependencies> takes 2 arguments".into())) };
    let has_token = !v.types(f.type_var(named(tok)?)?)?.is_empty();
    let deps = v.values(f.field(named(deps)?)?)?;
    if has_token {
        p.write_str("async").map_err(io)?;
    }
    if !deps.is_empty() {
        if has_token {
            p.write_char(' ').map_err(io)?;
        }
        p.write_char('[').map_err(io)?;
        p.values(deps, ", ").map_err(io)?;
        p.write_char(']').map_err(io)?;
    }
    Ok(())
}

/// `var(%v` or `varPtr(%v` (`OpenACC.cpp`): `varPtr` for a pointer-like value; the `:` and the
/// type with the closing parenthesis are `custom<VarPtrType>`'s
fn var_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [var] = at(p, fields::<1>(f, "Var", args))?;
    if !p.eat_kw("varPtr") {
        p.expect_lit("var")?;
    }
    p.expect("(")?;
    let v = p.value()?;
    r.set_values(var, alloc::vec![v]);
    Ok(())
}

fn var_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [var] = fields::<1>(f, "Var", args)?;
    let ptr = operand_ty(f, var, v)?.is_some_and(|t| pointee(t).is_some());
    p.write_str(if ptr { "varPtr(" } else { "var(" }).map_err(io)?;
    let &[x] = v.values(var)? else { return Err(Error("custom<Var>: one value".into())) };
    p.value(x).map_err(io)
}

/// `accVar(%v : t)` or `accPtr(%v : t)`
fn acc_var_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [var, ty] = at(p, fields::<2>(f, "AccVar", args))?;
    if !p.eat_kw("accPtr") {
        p.expect_lit("accVar")?;
    }
    p.expect("(")?;
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(var, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn acc_var_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [var, ty] = fields::<2>(f, "AccVar", args)?;
    let &[x] = v.values(var)? else { return Err(Error("custom<AccVar>: one value".into())) };
    let [t] = v.types(ty)? else { return Err(Error("custom<AccVar>: one type".into())) };
    p.write_str(if pointee(t).is_some() { "accPtr(" } else { "accVar(" }).map_err(io)?;
    p.value(x).map_err(io)?;
    write!(p, " : {t})").map_err(io)
}

/// `t)` and ` varType(t2)` where the variable's type is not what `t` points to
fn var_ptr_type_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty, var_type] = at(p, fields::<2>(f, "VarPtrType", args))?;
    let t = p.ty()?;
    p.expect(")")?;
    let of = if p.eat_kw("varType") {
        p.expect("(")?;
        let t = p.ty()?;
        p.expect(")")?;
        t
    } else {
        pointee(&t).unwrap_or(&t).clone()
    };
    r.bind(ty.name, alloc::vec![t]);
    r.set(var_type, Attribute::Type(of));
    Ok(())
}

fn var_ptr_type_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty, var_type] = fields::<2>(f, "VarPtrType", args)?;
    let [t] = v.types(ty)? else { return Err(Error("custom<VarPtrType>: one type".into())) };
    write!(p, "{t})").map_err(io)?;
    match v.prop(var_type)?.as_deref() {
        Some(Attribute::Type(of)) if of == pointee(t).unwrap_or(t) => Ok(()),
        Some(Attribute::Type(of)) => write!(p, " varType({of})").map_err(io),
        _ => Err(Error("custom<VarPtrType>: `varType` is a type".into())),
    }
}

/// A symbol reference as it is
fn recipe_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [recipe] = at(p, fields::<1>(f, "RecipeSym", args))?;
    let a = p.attr()?;
    r.set(recipe, a);
    Ok(())
}

fn recipe_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [recipe] = fields::<1>(f, "RecipeSym", args)?;
    let a = v.prop(recipe)?.ok_or_else(|| Error("custom<RecipeSym>: no recipe".into()))?;
    write!(p, "{a}").map_err(io)
}

/// The `#acc.device_type<none>` of a clause without one
fn device_none<'a>() -> crate::common::Attribute<'a> {
    Attribute::dialect_with("acc.device_type", "none")
}

fn is_none_device(a: &crate::common::Attribute<'_>) -> bool {
    a == &device_none()
}

/// Nothing (the keyword alone, for no device type), or `([#dt, ..], %v : t [#dt], ..)`: the
/// device types of the keyword alone in square brackets, then the operands each with its device
/// type where it is not `none`
fn keyword_only_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, only] = at(p, fields::<4>(f, "DeviceTypeOperandsWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    if p.eat("[") {
        let kw = p.list("]", Parser::attr)?;
        r.set(only, Attribute::Array(kw));
        if !p.eat(",") {
            p.expect(")")?;
            r.set_values(ops, Vec::new());
            r.bind(tys.name, Vec::new());
            return Ok(());
        }
    }
    let mut vs = Vec::new();
    let mut ts = Vec::new();
    let items = p.list(")", |p| {
        let v = p.value()?;
        p.expect(":")?;
        let t = p.ty()?;
        let d = if p.eat("[") {
            let d = p.attr()?;
            p.expect("]")?;
            d
        } else {
            device_none()
        };
        Ok((v, t, d))
    })?;
    let mut ds = Vec::new();
    for (v, t, d) in items {
        vs.push(v);
        ts.push(t);
        ds.push(d);
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    Ok(())
}

fn keyword_only_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, only] = fields::<4>(f, "DeviceTypeOperandsWithKeywordOnly", args)?;
    let vs = v.values(ops)?;
    let ts = v.types(tys)?;
    let array = |a: Option<alloc::borrow::Cow<'_, crate::common::Attribute<'_>>>| -> Vec<crate::common::Attribute<'static>> {
        match a.as_deref() {
            Some(Attribute::Array(xs)) => xs.iter().map(|x| crate::printer::IntoStatic::into_static(x.clone())).collect(),
            _ => Vec::new(),
        }
    };
    let (kw, ds) = (array(v.prop(only)?), array(v.prop(devs)?));
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::printer::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    if !ds.is_empty() {
        for (i, (x, d)) in vs.iter().zip(&ds).enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            p.value(*x).map_err(io)?;
            write!(p, " : {}", ts.get(i).ok_or_else(|| Error("custom<DeviceTypeOperandsWithKeywordOnly>: a type for each operand".into()))?).map_err(io)?;
            if !is_none_device(d) {
                write!(p, " [{d}]").map_err(io)?;
            }
        }
    }
    p.write_char(')').map_err(io)
}

/// Nothing (the unit set) or `(%v : t)`
fn operand_keyword_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [op, ty, unit] = at(p, fields::<3>(f, "OperandWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(unit, Attribute::Unit);
        r.set_values(op, Vec::new());
        r.bind(ty.name, Vec::new());
        return Ok(());
    }
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(op, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn operand_keyword_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [op, ty, unit] = fields::<3>(f, "OperandWithKeywordOnly", args)?;
    if v.prop(unit)?.is_some() {
        return Ok(());
    }
    let (&[x], [t]) = (v.values(op)?, v.types(ty)?) else { return Err(Error("custom<OperandWithKeywordOnly>: one operand".into())) };
    p.write_char('(').map_err(io)?;
    p.value(x).map_err(io)?;
    write!(p, " : {t})").map_err(io)
}

/// The elements of an array property, `[]` where it is not set
fn array_prop<'a>(v: &View<'_, 'a>, f: &Field) -> Result<Vec<Attribute<'a>>, Error> {
    Ok(match v.prop(f)?.as_deref() {
        Some(Attribute::Array(xs)) => xs.clone(),
        _ => Vec::new(),
    })
}

/// The integers of a dense array property
fn ints_prop(v: &View<'_, '_>, f: &Field) -> Result<Vec<usize>, Error> {
    match v.prop(f)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| x.parse().map_err(|_| Error(format!("`{}`: not a count", f.name)))).collect(),
        _ => Ok(Vec::new()),
    }
}

fn i32s<'a>(ns: &[usize]) -> Attribute<'a> {
    Attribute::DenseArray { ty: Type::int(32), values: ns.iter().map(|n| crate::Str::Owned(format!("{n}"))).collect() }
}

/// ` [#dt]` after an operand or group, nothing for `none`
fn device_suffix<'a>(p: &mut Parser<'a, '_>) -> R<Attribute<'a>> {
    if p.eat("[") {
        let d = p.attr()?;
        p.expect("]")?;
        Ok(d)
    } else {
        Ok(device_none())
    }
}

fn write_device(p: &mut Printer<'_, '_>, d: &Attribute<'_>) -> Result<(), Error> {
    if !is_none_device(d) {
        write!(p, " [{d}]").map_err(io)?;
    }
    Ok(())
}

/// `%v : t` one after another, comma separated, into `vs` and `ts`
fn typed_operands<'a>(p: &mut Parser<'a, '_>, vs: &mut Vec<crate::ValueId>, ts: &mut Vec<Type<'a>>) -> R<()> {
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        if !p.eat(",") {
            return Ok(());
        }
    }
}

fn write_typed(p: &mut Printer<'_, '_>, vs: &[crate::ValueId], ts: &[Type<'_>]) -> Result<(), Error> {
    for (i, x) in vs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {}", ts.get(i).ok_or_else(|| Error("a type for each operand".into()))?).map_err(io)?;
    }
    Ok(())
}

/// The groups `{%v : t, ..} [#dt], ..` (with `devnum: ` first in a group where `devnum` says):
/// the operands, their types, the device types, the counts of the groups and the devnum flags
#[allow(clippy::type_complexity)]
fn groups<'a>(p: &mut Parser<'a, '_>, devnum: bool) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>, Vec<Attribute<'a>>, Vec<usize>, Vec<Attribute<'a>>)> {
    let (mut vs, mut ts, mut ds, mut segs, mut nums) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        p.expect("{")?;
        let before = vs.len();
        if devnum {
            let has = p.eat_kw("devnum");
            if has {
                p.expect(":")?;
            }
            nums.push(Attribute::Bool(has));
        }
        typed_operands(p, &mut vs, &mut ts)?;
        segs.push(vs.len() - before);
        p.expect("}")?;
        ds.push(device_suffix(p)?);
        if !p.eat(",") {
            return Ok((vs, ts, ds, segs, nums));
        }
    }
}

fn write_groups(p: &mut Printer<'_, '_>, vs: &[crate::ValueId], ts: &[Type<'_>], ds: &[Attribute<'_>], segs: &[usize], nums: Option<&[Attribute<'_>]>) -> Result<(), Error> {
    let mut at = 0;
    for (i, d) in ds.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.write_char('{').map_err(io)?;
        if nums.and_then(|n| n.get(i)) == Some(&Attribute::Bool(true)) {
            p.write_str("devnum: ").map_err(io)?;
        }
        let n = *segs.get(i).ok_or_else(|| Error("a count for each device type".into()))?;
        let end = (at + n).min(vs.len());
        write_typed(p, &vs[at..end], ts.get(at..end).unwrap_or(&[]))?;
        at = end;
        p.write_char('}').map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// `{%v : t, ..} [#dt], ..` (`NumGangs`, `DeviceTypeOperandsWithSegment`)
fn segments_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, segs] = at(p, fields::<4>(f, "NumGangs", args))?;
    let (vs, ts, ds, ns, _) = groups(p, false)?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    Ok(())
}

fn segments_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, segs] = fields::<4>(f, "NumGangs", args)?;
    write_groups(p, v.values(ops)?, v.types(tys)?, &array_prop(v, devs)?, &ints_prop(v, segs)?, None)
}

/// Nothing (the keyword alone), or `([#dt, ..], {devnum: %v : t, ..} [#dt], ..)`
fn wait_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, segs, nums, only] = at(p, fields::<6>(f, "WaitClause", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    // the device types of the keyword alone are set, none or some, where there are parentheses
    let kw = if p.eat("[") {
        let kw = p.list("]", Parser::attr)?;
        p.expect(",")?;
        kw
    } else {
        Vec::new()
    };
    r.set(only, Attribute::Array(kw));
    let (vs, ts, ds, ns, dn) = groups(p, true)?;
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    r.set(nums, Attribute::Array(dn));
    Ok(())
}

fn wait_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, segs, nums, only] = fields::<6>(f, "WaitClause", args)?;
    let (vs, kw, ds) = (v.values(ops)?, array_prop(v, only)?, array_prop(v, devs)?);
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::printer::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    write_groups(p, vs, v.types(tys)?, &ds, &ints_prop(v, segs)?, Some(&array_prop(v, nums)?))?;
    p.write_char(')').map_err(io)
}

/// `%v : t [#dt], ..`
fn device_operands_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs] = at(p, fields::<3>(f, "DeviceTypeOperands", args))?;
    let (mut vs, mut ts, mut ds) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        ds.push(device_suffix(p)?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    Ok(())
}

fn device_operands_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs] = fields::<3>(f, "DeviceTypeOperands", args)?;
    let (vs, ts, ds) = (v.values(ops)?, v.types(tys)?, array_prop(v, devs)?);
    for (i, (x, d)) in vs.iter().zip(&ds).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {}", ts.get(i).ok_or_else(|| Error("a type for each operand".into()))?).map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// Nothing (the unit set) or `(%a, %b : t1, t2)`
fn operands_keyword_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, unit] = at(p, fields::<3>(f, "OperandsWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(unit, Attribute::Unit);
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    let mut vs = alloc::vec![p.value()?];
    while p.eat(",") {
        vs.push(p.value()?);
    }
    p.expect(":")?;
    let mut ts = alloc::vec![p.ty()?];
    while p.eat(",") {
        ts.push(p.ty()?);
    }
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    Ok(())
}

fn operands_keyword_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, unit] = fields::<3>(f, "OperandsWithKeywordOnly", args)?;
    if v.prop(unit)?.is_some() {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    p.values(v.values(ops)?, ", ").map_err(io)?;
    write!(p, " : {})", crate::printer::Sep(v.types(tys)?, ", ")).map_err(io)
}

/// `kernels`, `parallel` or `serial`: the combined construct
const COMBINED: [(&str, &str); 3] = [("kernels", "kernels_loop"), ("parallel", "parallel_loop"), ("serial", "serial_loop")];

fn combined_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [attr] = at(p, fields::<1>(f, "CombinedConstructsLoop", args))?;
    let Some((_, case)) = COMBINED.iter().find(|(kw, _)| p.eat_kw(kw)) else { return p.err("expected compute construct name") };
    r.set(attr, Attribute::dialect_with("acc.combined_constructs", case));
    Ok(())
}

fn combined_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [attr] = fields::<1>(f, "CombinedConstructsLoop", args)?;
    if let Some(a) = v.prop(attr)?
        && let Some((kw, _)) = COMBINED.iter().find(|(_, case)| a.case_of("acc.combined_constructs") == Some(*case))
    {
        p.write_str(kw).map_err(io)?;
    }
    Ok(())
}

/// The gang argument kinds: the keyword and the case of `#acc.gang_arg_type`
const GANG_ARGS: [(&str, &str); 3] = [("num", "Num"), ("dim", "Dim"), ("static", "Static")];

/// Nothing (the keyword alone), or `([#dt, ..], {num=%v : t, dim=..} [#dt], ..)`
fn gang_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, kinds, devs, segs, only] = at(p, fields::<6>(f, "GangClause", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    let mut kw = Vec::new();
    let mut groups = true;
    if p.eat("[") {
        kw = p.list("]", Parser::attr)?;
        groups = p.eat(",");
    }
    let (mut vs, mut ts, mut ks, mut ds, mut ns) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    while groups {
        p.expect("{")?;
        let before = vs.len();
        loop {
            let Some((_, case)) = GANG_ARGS.iter().find(|(k, _)| p.eat_kw(k)) else { return p.err("expect at least one of num, dim or static values") };
            p.expect("=")?;
            vs.push(p.value()?);
            p.expect(":")?;
            ts.push(p.ty()?);
            ks.push(Attribute::dialect_with("acc.gang_arg_type", case));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
        ds.push(device_suffix(p)?);
        ns.push(vs.len() - before);
        groups = p.eat(",");
    }
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(kinds, Attribute::Array(ks));
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    r.set(only, Attribute::Array(kw));
    Ok(())
}

fn gang_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, kinds, devs, segs, only] = fields::<6>(f, "GangClause", args)?;
    let (vs, ts, kw, ds, ks, ns) = (v.values(ops)?, v.types(tys)?, array_prop(v, only)?, array_prop(v, devs)?, array_prop(v, kinds)?, ints_prop(v, segs)?);
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::printer::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    let mut at = 0;
    for (i, d) in ds.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.write_char('{').map_err(io)?;
        for j in 0..*ns.get(i).ok_or_else(|| Error("a count for each device type".into()))? {
            if j > 0 {
                p.write_str(", ").map_err(io)?;
            }
            let k = ks.get(at).and_then(|k| GANG_ARGS.iter().find(|(_, c)| k.case_of("acc.gang_arg_type") == Some(*c))).ok_or_else(|| Error("a gang argument kind for each operand".into()))?;
            write!(p, "{}=", k.0).map_err(io)?;
            let (x, t) = vs.get(at).zip(ts.get(at)).ok_or_else(|| Error("as many gang operands as counted".into()))?;
            p.value(*x).map_err(io)?;
            write!(p, " : {t}").map_err(io)?;
            at += 1;
        }
        p.write_char('}').map_err(io)?;
        write_device(p, d)?;
    }
    p.write_char(')').map_err(io)
}

/// `%a, %b : t1, t2` in parentheses, `n` of them
fn paren_operands<'a>(p: &mut Parser<'a, '_>, n: usize) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>)> {
    p.expect("(")?;
    let mut vs = Vec::new();
    for i in 0..n {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value()?);
    }
    p.expect(":")?;
    let mut ts = alloc::vec![p.ty()?];
    while p.eat(",") {
        ts.push(p.ty()?);
    }
    p.expect(")")?;
    Ok((vs, ts))
}

/// `control(%i : t, ..) = (%lb : t, ..) to (%ub : t, ..)  step (%s : t, ..) ` before the region,
/// whose entry block they are the arguments of; the region alone without them
fn loop_control_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [region, lb, lb_ty, ub, ub_ty, step, step_ty] = at(p, fields::<7>(f, "LoopControl", args))?;
    let mut ivs = Vec::new();
    let mut bounds: [(Vec<crate::ValueId>, Vec<Type<'a>>); 3] = Default::default();
    if p.eat_kw("control") {
        p.expect("(")?;
        loop {
            let name = p.sigil('%')?;
            p.expect(":")?;
            ivs.push((name, p.ty()?));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
        p.expect("=")?;
        bounds[0] = paren_operands(p, ivs.len())?;
        p.expect_lit("to")?;
        bounds[1] = paren_operands(p, ivs.len())?;
        p.expect_lit("step")?;
        bounds[2] = paren_operands(p, ivs.len())?;
    }
    let body = p.region()?;
    if !ivs.is_empty() {
        let args = ivs.into_iter().map(|(n, t)| p.new_arg(n, t, None)).collect();
        p.set_entry_args(body, args);
    }
    r.set(region, at(p, crate::common::Content::of(&body))?);
    for ((ops, tys), (vs, ts)) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().zip(bounds) {
        r.set_values(ops, vs);
        r.bind(tys.name, ts);
    }
    Ok(())
}

fn loop_control_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [region, lb, lb_ty, ub, ub_ty, step, step_ty] = fields::<7>(f, "LoopControl", args)?;
    let &[body] = v.regions(region)? else { return Err(Error("custom<LoopControl>: one region".into())) };
    let ivs = p.entry_args(body).unwrap_or_default();
    if !ivs.is_empty() {
        p.write_str("control(").map_err(io)?;
        for (i, a) in ivs.iter().enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            p.value(a.value).map_err(io)?;
            write!(p, " : {}", a.ty).map_err(io)?;
        }
        p.write_str(") = ").map_err(io)?;
        for (k, (ops, tys)) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().enumerate() {
            p.write_str(["", " to ", "  step "][k]).map_err(io)?;
            p.write_char('(').map_err(io)?;
            p.values(v.values(ops)?, ", ").map_err(io)?;
            write!(p, " : {})", crate::printer::Sep(v.types(tys)?, ", ")).map_err(io)?;
        }
        p.write_char(' ').map_err(io)?;
    }
    p.region(body, false).map_err(io)
}

/// `[1, %v, ..]` as `custom<DynamicIndexList>` reads and prints it, of `values` and `integers`
fn index_list<'f>(values: &'f str, integers: &'f str) -> [Elem<'f>; 3] {
    [Elem::Lit("["), Elem::Zip { integers, values }, Elem::Lit("]")]
}

/// The parts of a `custom<DynamicIndexList>`: the values, the integers (the dynamic ones
/// `ShapedType::kDynamic`), the scalable flags if any, and the delimiters
struct IndexList<'f> {
    values: &'f Field,
    integers: &'f Field,
    scalable: Option<&'f Field>,
    types: Option<&'f Field>,
    delims: (&'static str, &'static str),
}

impl<'f> IndexList<'f> {
    fn of(f: &'f Format<'_>, args: &[Elem<'_>]) -> Result<Self, Error> {
        let bad = || Error(format!("custom<DynamicIndexList>: arguments `{args:?}` not known"));
        let field = |e: &Elem<'_>| f.field(named(e)?);
        let (values, integers) = match args {
            [v, i, ..] => (field(v)?, field(i)?),
            _ => return Err(bad()),
        };
        let mut list = IndexList { values, integers, scalable: None, types: None, delims: ("[", "]") };
        for a in &args[2..] {
            match a {
                Elem::Lit("{}") => {}
                Elem::Lit(d) if d.ends_with("Delimiter::Paren") => list.delims = ("(", ")"),
                Elem::Lit(d) if d.ends_with("Delimiter::Square") => {}
                Elem::Lit(d) if d.ends_with("Delimiter::LessGreater") => list.delims = ("<", ">"),
                Elem::Lit(d) if d.ends_with("Delimiter::Braces") => list.delims = ("{", "}"),
                Elem::TypeOf(n, _) => list.types = Some(f.type_var(n)?),
                Elem::Var(_) => list.scalable = Some(field(a)?),
                _ => return Err(bad()),
            }
        }
        Ok(list)
    }
}

/// `[1, %v, [4], %w : i32]`: integers, values (with their types where the directive has them)
/// and scalable sizes in square brackets
fn index_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let l = at(p, IndexList::of(f, args))?;
    let (open, close) = l.delims;
    p.expect(open)?;
    let (mut vs, mut ts, mut ints, mut scal) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    if !p.eat(close) {
        loop {
            let s = p.eat("[");
            if p.at(b'%') {
                vs.push(p.value()?);
                ints.push(crate::Str::Borrowed(crate::parser::SENTINEL));
                ts.push(if p.eat(":") { p.ty()? } else { Type::Index });
            } else {
                let lit = p.nonempty("a list item", |c| c.is_ascii_digit() || c == b'-')?;
                ints.push(crate::Str::Owned(lit.into()));
            }
            if s {
                p.expect("]")?;
            }
            scal.push(crate::Str::Borrowed(if s { "true" } else { "false" }));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(close)?;
    }
    r.set(l.integers, Attribute::DenseArray { ty: Type::int(64), values: ints.into() });
    if let Some(sc) = l.scalable {
        r.set(sc, Attribute::DenseArray { ty: Type::int(1), values: scal.into() });
    }
    let n = vs.len();
    r.set_values(l.values, vs);
    if let Role::Operand { ty, .. } = l.values.role
        && let Ok(t) = f.field(ty)
        && t.variadic
    {
        r.bind(t.name, ts);
    } else if let Some(t) = l.types {
        r.bind(t.name, ts.into_iter().take(n.max(1)).collect());
    }
    Ok(())
}

fn index_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let l = IndexList::of(f, args)?;
    let ints: Vec<alloc::string::String> = match v.prop(l.integers)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| x.to_string()).collect(),
        Some(Attribute::Array(a)) => a.iter().map(|x| crate::printer::Untyped(x).to_string()).collect(),
        None => Vec::new(),
        _ => return Err(Error(format!("`{}`: an integer array", l.integers.name))),
    };
    let scal: Vec<bool> = match l.scalable.map(|s| v.prop(s)).transpose()?.flatten().as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| &**x == "true" || &**x == "1").collect(),
        _ => Vec::new(),
    };
    let ts = match l.types {
        Some(t) => v.types(t)?.to_vec(),
        None => Vec::new(),
    };
    let mut ops = v.values(l.values)?.iter().enumerate();
    p.write_str(l.delims.0).map_err(io)?;
    for (k, item) in ints.iter().enumerate() {
        if k > 0 {
            p.write_str(", ").map_err(io)?;
        }
        let s = scal.get(k).copied().unwrap_or(false);
        if s {
            p.write_char('[').map_err(io)?;
        }
        if item == crate::parser::SENTINEL {
            let (i, d) = ops.next().ok_or_else(|| Error(format!("`{}`: too few values for `{}`", l.values.name, l.integers.name)))?;
            p.value(*d).map_err(io)?;
            if let Some(t) = ts.get(i).or(ts.first()) {
                write!(p, " : {t}").map_err(io)?;
            }
        } else {
            p.write_str(item).map_err(io)?;
        }
        if s {
            p.write_char(']').map_err(io)?;
        }
    }
    p.write_str(l.delims.1).map_err(io)
}

/// `*(%packed)`, the sizes in one value, or a list as `custom<DynamicIndexList>`'s
fn packed_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [packed, values, integers] = at(p, fields::<3>(f, "PackedOrDynamicIndexList", args))?;
    if p.eat("*") {
        p.expect("(")?;
        let v = p.value()?;
        p.expect(")")?;
        r.set_values(packed, alloc::vec![v]);
        r.set_values(values, Vec::new());
        r.set(integers, i64s(&[]));
        return Ok(());
    }
    r.set_values(packed, Vec::new());
    f.read(&index_list(values.name, integers.name), None, r, p)
}

fn packed_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [packed, values, integers] = fields::<3>(f, "PackedOrDynamicIndexList", args)?;
    if let &[x] = v.values(packed)? {
        p.write_str("*(").map_err(io)?;
        p.value(x).map_err(io)?;
        return p.write_char(')').map_err(io);
    }
    let mut s = crate::printer::Spacer { space: false, punct: true };
    f.write(&index_list(values.name, integers.name), v, &mut s, p)
}

fn i64s<'a>(ns: &[i64]) -> Attribute<'a> {
    Attribute::DenseArray { ty: Type::int(64), values: ns.iter().map(|n| crate::Str::Owned(format!("{n}"))).collect() }
}

/// The `InnerTileAlignment` cases by their value (`TilingInterface.h`)
const ALIGNMENTS: [&str; 3] = ["Unknown", "Multiple", "Equal"];

/// `[Multiple, Equal, ..]`: the alignments by their names, a dense `i64` array of their values
fn alignments_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "InnerTileAlignmentArray", args))?;
    p.expect("[")?;
    let ns = p.list("]", |p| {
        let w = p.ident()?;
        match ALIGNMENTS.iter().position(|a| *a == w) {
            Some(i) => Ok(i as i64),
            None => p.err(format!("expected one of 'Unknown', 'Multiple' or 'Equal', but got '{w}'")),
        }
    })?;
    r.set(field, i64s(&ns));
    Ok(())
}

fn alignments_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "InnerTileAlignmentArray", args)?;
    let names = ints_prop(v, field)?.into_iter().map(|i| ALIGNMENTS.get(i).copied().ok_or_else(|| Error(format!("no InnerTileAlignment {i}")))).collect::<Result<Vec<_>, _>>()?;
    write!(p, "[{}]", names.join(", ")).map_err(io)
}

/// The operand's type, `!async.value<T>` (the result `T`) or `!async.token` (no result)
fn await_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [operand, result] = at(p, fields::<2>(f, "AwaitResultType", args))?;
    let t = p.ty()?;
    let inner = match &t {
        Type::Extended(e) if e.name == "async.value" => Some(at(p, e.inner().ok_or_else(|| Error("`!async.value` without its type".into())).and_then(ty))?),
        _ => None,
    };
    r.bind(operand.name, alloc::vec![t]);
    r.bind(result.name, inner.into_iter().collect());
    Ok(())
}

fn await_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [operand, _] = fields::<2>(f, "AwaitResultType", args)?;
    let [t] = v.types(operand)? else { return Err(Error("custom<AwaitResultType>: one operand type".into())) };
    write!(p, "{t}").map_err(io)
}

/// The tensor type of a memref's shape and element type: what an initial value is of
fn tensor_of<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    match t {
        Type::Shaped(s) if s.kind == crate::common::ShapedKind::MemRef => {
            Some(Type::Shaped(alloc::boxed::Box::new(crate::common::Shaped { kind: crate::common::ShapedKind::Tensor, shape: s.shape.clone(), elem: s.elem.clone(), extras: Vec::new() })))
        }
        _ => None,
    }
}

/// `memref<..>`, then ` = dense<..>` (of the tensor type of the memref's, left out) or
/// ` = uninitialized` where the global is not external
fn global_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty_attr, initial] = at(p, fields::<2>(f, "GlobalMemrefOpTypeAndInitialValue", args))?;
    let t = p.ty()?;
    if p.eat("=") {
        if p.eat_kw("uninitialized") {
            r.set(initial, Attribute::Unit);
        } else {
            let a = match p.attr()? {
                Attribute::Builtin { name, body, ty: None } => Attribute::Builtin { name, body, ty: tensor_of(&t) },
                Attribute::Extended { ext, ty: None } => Attribute::Extended { ext, ty: tensor_of(&t) },
                a => a,
            };
            r.set(initial, a);
        }
    }
    r.set(ty_attr, Attribute::Type(t));
    Ok(())
}

fn global_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty_attr, initial] = fields::<2>(f, "GlobalMemrefOpTypeAndInitialValue", args)?;
    match v.prop(ty_attr)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<GlobalMemrefOpTypeAndInitialValue>: a type".into())),
    }
    match v.prop(initial)?.as_deref() {
        None => Ok(()),
        Some(Attribute::Unit) => p.write_str(" = uninitialized").map_err(io),
        Some(a) => write!(p, " = {}", crate::printer::Untyped(a)).map_err(io),
    }
}

/// `t`, or `(t) -> r` / `(t) -> (r1, r2)` where there are result types
fn semi_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let (Some(arg), Some(res)) = (args.first(), args.get(1)) else { return p.err("custom<SemiFunctionType> takes 2 arguments") };
    let (arg, res) = (at(p, named(arg).and_then(|n| f.type_var(n)))?, at(p, named(res).and_then(|n| f.type_var(n)))?);
    if !p.eat("(") {
        r.bind(arg.name, alloc::vec![p.ty()?]);
        r.bind(res.name, Vec::new());
        return Ok(());
    }
    r.bind(arg.name, alloc::vec![p.ty()?]);
    p.expect(")")?;
    p.expect("->")?;
    let rs = if p.eat("(") { p.list(")", Parser::ty)? } else { alloc::vec![p.ty()?] };
    r.bind(res.name, rs);
    Ok(())
}

fn semi_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let (Some(arg), Some(res)) = (args.first(), args.get(1)) else { return Err(Error("custom<SemiFunctionType> takes 2 arguments".into())) };
    let (arg, res) = (f.type_var(named(arg)?)?, f.type_var(named(res)?)?);
    let [a] = v.types(arg)? else { return Err(Error("custom<SemiFunctionType>: one argument type".into())) };
    match v.types(res)? {
        [] => write!(p, "{a}"),
        [r] => write!(p, "({a}) -> {r}"),
        rs => write!(p, "({a}) -> ({})", crate::printer::Sep(rs, ", ")),
    }
    .map_err(io)
}

/// The families of a ROCDL cache policy: `pre_gfx12<..>` is `#rocdl.pre_gfx12_cache_policy<..>`
const CACHE_FAMILIES: [&str; 4] = ["pre_gfx12", "gfx942", "gfx12", "gfx12_atomic"];

/// A 32-bit integer, or `family<bits>` of a ROCDL cache policy
fn cache_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "CachePolicy", args))?;
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_digit()) {
        let lit = p.nonempty("an integer", |c| c.is_ascii_digit())?;
        r.set(field, Attribute::Int { lit: crate::Str::Borrowed(lit), ty: Some(Type::int(32)) });
        return Ok(());
    }
    let family = p.ident()?;
    if !CACHE_FAMILIES.contains(&family) {
        return p.err("expected cache policy family 'pre_gfx12', 'gfx942', 'gfx12', 'gfx12_atomic', or a 32-bit integer");
    }
    p.expect("<")?;
    let start = p.pos();
    let Some(len) = p.rest().find('>') else { return p.err("`<` without its `>`") };
    p.seek(start + len);
    let bits = p.since(start).trim();
    p.expect(">")?;
    r.set(field, Attribute::dialect_with(&format!("rocdl.{family}_cache_policy"), bits));
    Ok(())
}

fn cache_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "CachePolicy", args)?;
    match v.prop(field)?.as_deref() {
        None => p.write_char('0'),
        Some(Attribute::Int { lit, .. }) => p.write_str(lit),
        Some(Attribute::Extended { ext, .. }) if let Some(family) = ext.name.strip_prefix("rocdl.").and_then(|n| n.strip_suffix("_cache_policy")) => {
            write!(p, "{family}<{}>", ext.inner().unwrap_or(""))
        }
        Some(a) => return Err(Error(format!("custom<CachePolicy>: `{a}` is no cache policy"))),
    }
    .map_err(io)
}

/// `[#dt, ..]`, nothing for no device types
fn write_device_types(p: &mut Printer<'_, '_>, dts: &[Attribute<'_>]) -> Result<(), Error> {
    if !dts.is_empty() {
        write!(p, "[{}]", crate::printer::Sep(dts, ", ")).map_err(io)?;
    }
    Ok(())
}

/// `@sym [#dt], "name", ..`: the names (symbols and strings apart) each with its device type
fn bind_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ids, strs, id_dts, str_dts] = at(p, fields::<4>(f, "BindName", args))?;
    let (mut is, mut ss, mut ids_dt, mut strs_dt) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        let a = p.attr()?;
        let symbol = matches!(a, Attribute::SymbolRef(_));
        let d = device_suffix(p)?;
        if symbol {
            is.push(a);
            ids_dt.push(d);
        } else {
            ss.push(a);
            strs_dt.push(d);
        }
        if !p.eat(",") {
            break;
        }
    }
    r.set(ids, Attribute::Array(is));
    r.set(strs, Attribute::Array(ss));
    r.set(id_dts, Attribute::Array(ids_dt));
    r.set(str_dts, Attribute::Array(strs_dt));
    Ok(())
}

fn bind_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ids, strs, id_dts, str_dts] = fields::<4>(f, "BindName", args)?;
    let mut pairs = Vec::new();
    for (names, dts) in [(ids, id_dts), (strs, str_dts)] {
        let dts = array_prop(v, dts)?;
        if !dts.is_empty() {
            pairs.extend(array_prop(v, names)?.into_iter().zip(dts));
        }
    }
    for (i, (n, d)) in pairs.iter().enumerate() {
        write!(p, "{}{n}", if i > 0 { ", " } else { "" }).map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// Nothing (`gang` alone, for no device type), or `([#dt, ..], dim: 1 [#dt], ..)`
fn routine_gang_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [gang, dims, dim_dts] = at(p, fields::<3>(f, "RoutineGangClause", args))?;
    if !p.eat("(") {
        r.set(gang, Attribute::Array(alloc::vec![device_none()]));
        return Ok(());
    }
    let mut gangs = Vec::new();
    let listed = p.eat("[");
    if listed {
        gangs = p.list("]", Parser::attr)?;
        p.expect(",")?;
    }
    let (mut ds, mut dts) = (Vec::new(), Vec::new());
    loop {
        p.expect_lit("dim")?;
        p.expect(":")?;
        // an `i64` in an array, held untyped as MLIR writes it there
        ds.push(match p.attr()? {
            Attribute::Int { lit, ty: Some(Type::Integer { signedness: crate::common::Signedness::Signless, width: 64 }) } => Attribute::Int { lit, ty: None },
            a => a,
        });
        dts.push(device_suffix(p)?);
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    r.set(gang, Attribute::Array(gangs));
    r.set(dims, Attribute::Array(ds));
    r.set(dim_dts, Attribute::Array(dts));
    Ok(())
}

fn routine_gang_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [gang, dims, dim_dts] = fields::<3>(f, "RoutineGangClause", args)?;
    let (gangs, ds, dts) = (array_prop(v, gang)?, array_prop(v, dims)?, array_prop(v, dim_dts)?);
    if dts.is_empty() && matches!(&gangs[..], [d] if is_none_device(d)) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    write_device_types(p, &gangs)?;
    if !gangs.is_empty() && !dts.is_empty() {
        p.write_str(", ").map_err(io)?;
    }
    for (i, (d, dt)) in ds.iter().zip(&dts).enumerate() {
        // an `i64` typed in full, as the C++ writes it
        write!(p, "{}dim: {} : i64", if i > 0 { ", " } else { "" }, d.int()?).map_err(io)?;
        write_device(p, dt)?;
    }
    p.write_char(')').map_err(io)
}

/// Nothing (the keyword alone, for no device type), or `([#dt, ..])`
fn dt_array_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "DeviceTypeArrayAttr", args))?;
    if !p.eat("(") {
        r.set(field, Attribute::Array(alloc::vec![device_none()]));
        return Ok(());
    }
    let mut dts = Vec::new();
    if p.eat("[") {
        dts = p.list("]", Parser::attr)?;
        p.expect(")")?;
    }
    r.set(field, Attribute::Array(dts));
    Ok(())
}

fn dt_array_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "DeviceTypeArrayAttr", args)?;
    let dts = array_prop(v, field)?;
    if dts.is_empty() || matches!(&dts[..], [d] if is_none_device(d)) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    write_device_types(p, &dts)?;
    p.write_char(')').map_err(io)
}

/// An enum by its case where a word is there (the case is left out where it is not)
fn optional_case_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("this directive takes 1 argument") };
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        f.read(core::slice::from_ref(arg), None, r, p)?;
    }
    Ok(())
}

fn optional_case_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("this directive takes 1 argument".into())) };
    if v.prop(f.field(named(arg)?)?)?.is_some() {
        let mut s = crate::printer::Spacer { space: false, punct: true };
        f.write(core::slice::from_ref(arg), v, &mut s, p)?;
    }
    Ok(())
}

/// An enum by its case
fn case_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("this directive takes 1 argument") };
    f.read(core::slice::from_ref(arg), None, r, p)
}

fn case_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("this directive takes 1 argument".into())) };
    let mut s = crate::printer::Spacer { space: false, punct: true };
    f.write(core::slice::from_ref(arg), v, &mut s, p)
}

/// `%allocator : t -> %var : u, ..`
fn allocate_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, var_tys, allocators, allocator_tys] = at(p, fields::<4>(f, "AllocateAndAllocator", args))?;
    let (mut vs, mut vts, mut als, mut ats) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        als.push(p.value()?);
        p.expect(":")?;
        ats.push(p.ty()?);
        p.expect("->")?;
        vs.push(p.value()?);
        p.expect(":")?;
        vts.push(p.ty()?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(vars, vs);
    r.bind(var_tys.name, vts);
    r.set_values(allocators, als);
    r.bind(allocator_tys.name, ats);
    Ok(())
}

fn allocate_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, var_tys, allocators, allocator_tys] = fields::<4>(f, "AllocateAndAllocator", args)?;
    let (vs, vts, als, ats) = (v.values(vars)?, v.types(var_tys)?, v.values(allocators)?, v.types(allocator_tys)?);
    for (i, (((a, at), x), xt)) in als.iter().zip(ats).zip(vs).zip(vts).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*a).map_err(io)?;
        write!(p, " : {at} -> ").map_err(io)?;
        p.value(*x).map_err(io)?;
        write!(p, " : {xt}").map_err(io)?;
    }
    Ok(())
}

/// The linkages of LLVM, as their keywords
const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

/// A linkage keyword, `external` where there is none
fn linkage_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "LLVMLinkage", args))?;
    let save = p.pos();
    let case = match p.ident() {
        Ok(w) if LINKAGES.contains(&w) => w,
        _ => {
            p.seek(save);
            "external"
        }
    };
    r.set(field, Attribute::dialect_with("llvm.linkage", case));
    Ok(())
}

fn linkage_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "LLVMLinkage", args)?;
    match v.prop(field)?.as_deref() {
        Some(Attribute::Extended { ext, .. }) if ext.name == "llvm.linkage" && let Some(case) = ext.inner() => p.write_str(case).map_err(io),
        None => p.write_str("external").map_err(io),
        Some(a) => Err(Error(format!("custom<LLVMLinkage>: `{a}` is no linkage"))),
    }
}

/// `{"name" = %v, ..}`: operands by the names of an array property (pdl's attributes of an op)
fn named_values_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, names] = at(p, fields::<2>(f, "OperationOpAttributes", args))?;
    let (mut vs, mut ns) = (Vec::new(), Vec::new());
    if p.eat("{") {
        loop {
            ns.push(p.attr()?);
            p.expect("=")?;
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    Ok(())
}

fn named_values_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, names] = fields::<2>(f, "OperationOpAttributes", args)?;
    let vs = v.values(values)?;
    let ns = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(ns)) => ns.clone(),
        None => Vec::new(),
        Some(a) => return Err(Error(format!("custom<OperationOpAttributes>: `{a}` is no array"))),
    };
    if ns.is_empty() {
        return Ok(());
    }
    if ns.len() != vs.len() {
        return Err(Error("custom<OperationOpAttributes>: as many names as values".into()));
    }
    // the C++ printer's own space, after the one of the format before it
    p.write_str(" {").map_err(io)?;
    for (i, (n, x)) in ns.iter().zip(vs).enumerate() {
        write!(p, "{}{n} = ", if i > 0 { ", " } else { "" }).map_err(io)?;
        p.value(*x).map_err(io)?;
    }
    p.write_char('}').map_err(io)
}

/// ` -> <inferred>` (a unit property) or ` -> (%t, .. : types)`, or nothing
fn create_results_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, tys, inferred] = at(p, fields::<3>(f, "CreateOperationOpResults", args))?;
    let (mut vs, mut ts) = (Vec::new(), Vec::new());
    if p.eat("->") {
        if p.eat("<") {
            p.expect_lit("inferred")?;
            p.expect(">")?;
            r.set(inferred, Attribute::Unit);
        } else {
            p.expect("(")?;
            loop {
                vs.push(p.value()?);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(":")?;
            loop {
                ts.push(p.ty()?);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
            if vs.len() != ts.len() {
                return p.err("as many result types as values");
            }
        }
    }
    r.set_values(values, vs);
    r.bind(tys.name, ts);
    Ok(())
}

fn create_results_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, tys, inferred] = fields::<3>(f, "CreateOperationOpResults", args)?;
    if v.prop(inferred)?.is_some() {
        return p.write_str(" -> <inferred>").map_err(io);
    }
    let (vs, ts) = (v.values(values)?, v.types(tys)?);
    if ts.is_empty() {
        return Ok(());
    }
    p.write_str(" -> (").map_err(io)?;
    p.values(vs, ", ").map_err(io)?;
    write!(p, " : {})", crate::printer::Sep(ts, ", ")).map_err(io)
}

/// `!pdl.range<T>` of the arguments' (their element type), else `: type` where there are none
fn range_type_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg_tys, result] = at(p, fields::<2>(f, "RangeType", args))?;
    let t = match r.bound(arg_tys.name).and_then(<[Type<'a>]>::first).cloned() {
        Some(first) => {
            let elem = match &first {
                Type::Extended(e) if e.name == "pdl.range" => at(p, e.inner().ok_or_else(|| Error("`!pdl.range` without its type".into())).and_then(ty))?,
                _ => first.clone(),
            };
            at(p, ty(&alloc::format!("!pdl.range<{}>", elem.to_string().trim_start_matches("!pdl."))))?
        }
        None => {
            p.expect(":")?;
            p.ty()?
        }
    };
    r.bind(result.name, alloc::vec![t]);
    Ok(())
}

fn range_type_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg_tys, result] = fields::<2>(f, "RangeType", args)?;
    if !v.types(arg_tys)?.is_empty() {
        return Ok(());
    }
    let [t] = v.types(result)? else { return Err(Error("custom<RangeType>: one result type".into())) };
    write!(p, ": {t}").map_err(io)
}

/// `ShapedType::kDynamic`, a `?` of a dimension list
const DYNAMIC: i64 = i64::MIN;

/// `custom<DimensionList>` (mlir/IR/OpImplementation.h): `[]` for none, else `1x?x3`
fn dimension_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "DimensionList", args))?;
    let mut dims: Vec<i64> = Vec::new();
    if p.eat("[") {
        if !p.eat("]") {
            return p.err("Failed parsing dimension list.");
        }
    } else {
        loop {
            p.ws();
            match p.peek() {
                Some(b'?') => {
                    p.expect("?")?;
                    dims.push(DYNAMIC);
                }
                Some(c) if c.is_ascii_digit() => dims.push(p.number()?),
                _ => return p.err(if dims.is_empty() { "Failed parsing dimension list. Did you mean an empty list? It must be denoted by \"[]\"." } else { "Failed parsing dimension list." }),
            }
            if !p.eat("x") {
                break;
            }
        }
    }
    let values = dims.iter().map(|d| crate::common::Str::Owned(d.to_string())).collect();
    r.set(field, Attribute::DenseArray { ty: Type::int(64), values });
    Ok(())
}

fn dimension_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "DimensionList", args)?;
    let values = match v.prop(field)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        Some(Attribute::Array(a)) if a.is_empty() => Vec::new(),
        a => return Err(Error(format!("`{}`: {a:?} is no dimension list", field.name))),
    };
    if values.is_empty() {
        return p.write_str("[]").map_err(io);
    }
    for (i, d) in values.iter().enumerate() {
        if i > 0 {
            p.write_char('x').map_err(io)?;
        }
        match d.parse::<i64>() {
            Ok(DYNAMIC) => p.write_char('?').map_err(io)?,
            _ => p.write_str(d).map_err(io)?,
        }
    }
    Ok(())
}

/// `custom<MNKDimensionList>($m, $n, $k)` (AMDGPUOps.cpp): `16x16x32`, each an `i32`
fn mnk_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let fs = at(p, fields::<3>(f, "MNKDimensionList", args))?;
    let mut dims: Vec<i64> = Vec::new();
    loop {
        p.ws();
        dims.push(p.number()?);
        if !p.eat("x") {
            break;
        }
    }
    if dims.len() != 3 {
        return p.err("expected 3 dimensions in MNK dimension list");
    }
    for (field, d) in fs.iter().zip(dims) {
        r.set(field, Attribute::of_int(d.into(), Type::int(32)));
    }
    Ok(())
}

fn mnk_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let fs = fields::<3>(f, "MNKDimensionList", args)?;
    for (i, field) in fs.iter().enumerate() {
        if i > 0 {
            p.write_char('x').map_err(io)?;
        }
        let n = v.prop(field)?.ok_or_else(|| Error(format!("`{}` is missing", field.name)))?.int()?;
        write!(p, "{n}").map_err(io)?;
    }
    Ok(())
}

/// `custom<LevelRange>($lo, $hi)` (SparseTensorDialect.cpp): `lo to hi`, or `lo` alone where `hi`
/// is `lo + 1`; each an `index`
fn level_range_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [lo_f, hi_f] = at(p, fields::<2>(f, "LevelRange", args))?;
    p.ws();
    let lo: u64 = p.number()?;
    let hi: u64 = if p.eat_kw("to") {
        p.ws();
        p.number()?
    } else {
        lo + 1
    };
    if hi <= lo {
        return p.err("expect larger level upper bound than lower bound");
    }
    r.set(lo_f, Attribute::of_int(lo.into(), Type::Index));
    r.set(hi_f, Attribute::of_int(hi.into(), Type::Index));
    Ok(())
}

fn level_range_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [lo_f, hi_f] = fields::<2>(f, "LevelRange", args)?;
    let int = |field: &Field| -> Result<i128, Error> { v.prop(field)?.ok_or_else(|| Error(format!("`{}` is missing", field.name)))?.int() };
    let (lo, hi) = (int(lo_f)?, int(hi_f)?);
    if lo + 1 == hi { write!(p, "{lo}") } else { write!(p, "{lo} to {hi}") }.map_err(io)
}

/// `custom<SingleBlockRegion>($body)` (IRDL.cpp): the region, left out where its one block is
/// empty
fn single_block_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "SingleBlockRegion", args))?;
    p.ws();
    let region = if p.at(b'{') {
        p.region()?
    } else {
        let region = p.empty_region();
        p.ir_mut().0.block(region, crate::BlockNode { args: Vec::new(), ops: Vec::new() });
        region
    };
    r.set(field, at(p, crate::common::Content::of(&region))?);
    Ok(())
}

fn single_block_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "SingleBlockRegion", args)?;
    let &[body] = v.regions(field)? else { return Err(Error("custom<SingleBlockRegion>: one region".into())) };
    match p.blocks_of(body).first() {
        Some(&b) if p.len_of(b) == 0 => Ok(()),
        _ => p.region(body, false).map_err(io),
    }
}

/// The field of the sizes of a `VariadicOfVariadic` operand's groups
fn group_sizes<'f>(f: &'f Format<'_>, ops: &Field) -> Result<&'f Field, Error> {
    match ops.role {
        Role::Operand { groups: Some(sizes), .. } => f.field(sizes),
        _ => Err(Error(format!("`{}` is no operand of groups", ops.name))),
    }
}

/// `custom<IndirectBrOpSucessors>(ref(type($addr)), $successors, $succOperands,
/// type($succOperands))` (LLVMDialect.cpp): `[^bb1(%a : i32), ^bb2]`, a successor a line
fn indirect_br_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [_, succs, ops, tys] = at(p, fields::<4>(f, "IndirectBrOpSucessors", args))?;
    let sizes = at(p, group_sizes(f, ops))?;
    let (mut blocks, mut vs, mut ts, mut counts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    p.expect("[")?;
    if !p.eat("]") {
        loop {
            blocks.push(p.successor()?);
            let mut n = 0;
            if p.eat("(") {
                let group = p.values()?;
                p.expect(":")?;
                let types = p.types()?;
                if types.len() != group.len() {
                    return p.err(format!("{} operands present, but expected {}", group.len(), types.len()));
                }
                n = group.len();
                vs.extend(group);
                ts.extend(types);
                p.expect(")")?;
            }
            counts.push(crate::common::Str::Owned(n.to_string()));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    at(p, r.set_successors(succs, &blocks))?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes, Attribute::DenseArray { ty: Type::int(32), values: counts.into() });
    Ok(())
}

fn indirect_br_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [_, succs, ops, tys] = fields::<4>(f, "IndirectBrOpSucessors", args)?;
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let (blocks, vs, ts) = (v.successors(succs)?, v.values(ops)?, v.types(tys)?);
    p.write_char('[').map_err(io)?;
    let mut at = 0;
    for (i, &b) in blocks.iter().enumerate() {
        if i > 0 {
            p.write_char(',').map_err(io)?;
        }
        p.nl().map_err(io)?;
        p.successor(b).map_err(io)?;
        let n = sizes.get(i).copied().unwrap_or(0);
        if n > 0 {
            let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
            p.write_char('(').map_err(io)?;
            p.values(group, ", ").map_err(io)?;
            write!(p, " : {})", crate::printer::Sep(types, ", ")).map_err(io)?;
        }
        at += n;
    }
    if !blocks.is_empty() {
        p.nl().map_err(io)?;
    }
    p.write_char(']').map_err(io)
}

/// `custom<GrainsizeClause>($mod, $x, type($x))`, `custom<NumTasksClause>(..)` (OpenMPDialect.cpp):
/// `strict, %x: i64`, the modifier a case of its enum attribute (`#omp<grainsizetype strict>`)
fn granularity_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [modifier, value, ty] = at(p, fields::<3>(f, "GrainsizeClause", args))?;
    p.ws();
    if !p.at(b'%') {
        let Some((ns, enum_name)) = modifier.keyword_dialect() else { return p.err(format!("`{}` is no enum attribute", modifier.name)) };
        let case = p.ident()?;
        let body = Some(crate::common::Str::Owned(format!("<{enum_name} {case}>")));
        r.set(modifier, Attribute::Extended { ext: alloc::boxed::Box::new(crate::common::Extended { name: crate::common::Str::Borrowed(ns), body, params: Vec::new() }), ty: None });
        p.expect(",")?;
    }
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    r.set_values(value, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn granularity_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [modifier, value, ty] = fields::<3>(f, "GrainsizeClause", args)?;
    if let Some(a) = v.prop(modifier)?
        && let Attribute::Extended { ext, .. } = &*a
    {
        let case = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>')?.split_whitespace().nth(1));
        write!(p, "{}, ", case.ok_or_else(|| Error(format!("`{a}` is no case of an enum")))?).map_err(io)?;
    }
    if let (Some(x), Some(t)) = (v.values(value)?.first(), v.types(ty)?.first()) {
        p.value(*x).map_err(io)?;
        write!(p, ": {t}").map_err(io)?;
    }
    Ok(())
}

/// `custom<NamedValueList>($args, $names)`, `custom<NamedValueListWithVariadicity>($args, $names,
/// $variadicity)` (IRDL.cpp): `(lhs: %a, rhs: variadic %b)`, a variadicity before a value
/// (`single` left out) where the op has them
fn irdl_values_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let (values, names, variadicity) = match args.len() {
        2 => {
            let [v, n] = at(p, fields::<2>(f, "NamedValueList", args))?;
            (v, n, None)
        }
        _ => {
            let [v, n, k] = at(p, fields::<3>(f, "NamedValueListWithVariadicity", args))?;
            (v, n, Some(k))
        }
    };
    let (mut vs, mut ns, mut ks) = (Vec::new(), Vec::new(), Vec::new());
    p.expect("(")?;
    if !p.eat(")") {
        loop {
            ns.push(Attribute::str(p.ident()?));
            p.expect(":")?;
            p.ws();
            if variadicity.is_some() {
                ks.push(if p.at(b'%') { "single" } else { p.ident()? });
            }
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    if let Some(k) = variadicity {
        let body = Some(crate::common::Str::Owned(format!("<variadicity_array[{}]>", ks.join(", "))));
        r.set(k, Attribute::Extended { ext: alloc::boxed::Box::new(crate::common::Extended { name: crate::common::Str::Borrowed("irdl"), body, params: Vec::new() }), ty: None });
    }
    Ok(())
}

fn irdl_values_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let (values, names, variadicity) = match args.len() {
        2 => {
            let [v, n] = fields::<2>(f, "NamedValueList", args)?;
            (v, n, None)
        }
        _ => {
            let [v, n, k] = fields::<3>(f, "NamedValueListWithVariadicity", args)?;
            (v, n, Some(k))
        }
    };
    let ns: Vec<alloc::string::String> = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(xs)) => xs
            .iter()
            .map(|x| match x {
                Attribute::Str { lit, ty: None } => Ok(lit.to_string()),
                x => Err(Error(format!("`{x}` is no name"))),
            })
            .collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let ks: Vec<alloc::string::String> = match variadicity.map(|k| v.prop(k)).transpose()?.flatten().as_deref() {
        Some(Attribute::Extended { ext, .. }) => {
            let list = ext.body.as_deref().and_then(|b| b.strip_prefix("<variadicity_array[")?.strip_suffix("]>")).ok_or_else(|| Error(format!("`{ext:?}` is no variadicity array")))?;
            list.split(',').map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect()
        }
        _ => Vec::new(),
    };
    let vs = v.values(values)?;
    p.write_char('(').map_err(io)?;
    for (i, x) in vs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        write!(p, "{}: ", ns.get(i).map_or("", |n| n.as_str())).map_err(io)?;
        if let Some(k) = ks.get(i).filter(|k| *k != "single") {
            write!(p, "{k} ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
    }
    p.write_char(')').map_err(io)
}

/// `custom<SequenceOpOperands>($root, type($root), $extra_bindings, type($extra_bindings))`
/// (TransformOps.cpp): nothing, `%root : t`, or `%root, %a, %b : (t, ta, tb)` (the parentheses
/// optional when read)
fn sequence_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [root, root_ty, extras, extras_ty] = at(p, fields::<4>(f, "SequenceOpOperands", args))?;
    p.ws();
    if !p.at(b'%') {
        r.set_values(root, Vec::new());
        r.bind(root_ty.name, Vec::new());
        r.set_values(extras, Vec::new());
        r.bind(extras_ty.name, Vec::new());
        return Ok(());
    }
    let first = p.value()?;
    let more = if p.eat(",") { p.values()? } else { Vec::new() };
    p.expect(":")?;
    let paren = p.eat("(");
    let t = p.ty()?;
    let ts = if more.is_empty() {
        Vec::new()
    } else {
        p.expect(",")?;
        p.types()?
    };
    if ts.len() != more.len() {
        return p.err("expected types to be provided for all operands");
    }
    if paren {
        p.expect(")")?;
    }
    r.set_values(root, alloc::vec![first]);
    r.bind(root_ty.name, alloc::vec![t]);
    r.set_values(extras, more);
    r.bind(extras_ty.name, ts);
    Ok(())
}

fn sequence_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [root, root_ty, extras, extras_ty] = fields::<4>(f, "SequenceOpOperands", args)?;
    let Some(&first) = v.values(root)?.first() else { return Ok(()) };
    let more = v.values(extras)?;
    p.value(first).map_err(io)?;
    if !more.is_empty() {
        p.write_str(", ").map_err(io)?;
        p.values(more, ", ").map_err(io)?;
    }
    let t = v.types(root_ty)?.first().ok_or_else(|| Error("custom<SequenceOpOperands>: no root type".into()))?;
    if more.is_empty() {
        write!(p, " : {t}").map_err(io)
    } else {
        write!(p, " : ({t}, {})", crate::printer::Sep(v.types(extras_ty)?, ", ")).map_err(io)
    }
}

/// `#transform.param_operand<index = i : i64>`: the `i`th of the dynamic options in an option's
/// place
fn param_operand(i: usize) -> Attribute<'static> {
    let body = Some(Str::Owned(format!("<index = {i} : i64>")));
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("transform.param_operand"), body, params: Vec::new() }), ty: None }
}

/// Which dynamic option `a` stands for, a `#transform.param_operand<..>`
fn param_index(a: &Attribute<'_>) -> Option<usize> {
    let Attribute::Extended { ext, .. } = a else { return None };
    if ext.name != "transform.param_operand" {
        return None;
    }
    ext.body.as_deref()?.strip_prefix("<index = ")?.strip_suffix(" : i64>")?.parse().ok()
}

/// An option's value: an attribute, a dynamic option `%p`, or a list `[..]` of them
fn pass_option<'a>(p: &mut Parser<'a, '_>, dynamic: &mut Vec<ValueId>) -> R<Attribute<'a>> {
    p.ws();
    if p.eat("[") {
        return Ok(Attribute::Array(p.list("]", |p| pass_option(p, dynamic))?));
    }
    if p.at(b'%') {
        dynamic.push(p.value()?);
        return Ok(param_operand(dynamic.len() - 1));
    }
    p.attr()
}

/// `custom<ApplyRegisteredPassOptions>($options, $dynamic_options)` (TransformOps.cpp):
/// `{key = value, "key" = %param, ..}`
fn pass_options_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [options, dynamic] = at(p, fields::<2>(f, "ApplyRegisteredPassOptions", args))?;
    let mut vs = Vec::new();
    p.expect("{")?;
    let mut kvs = p.list("}", |p| {
        p.ws();
        // a key as a dictionary holds it: quoted unless a bare identifier
        let key: Str<'a> = if p.at(b'"') {
            let quoted = p.skip_string()?;
            let inner = &quoted[1..quoted.len() - 1];
            let bare = inner.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && inner.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'));
            Str::Borrowed(if bare { inner } else { quoted })
        } else {
            Str::Borrowed(p.ident()?)
        };
        p.expect("=")?;
        let value = pass_option(p, &mut vs)?;
        Ok(NamedAttr { name: key, value: Some(value) })
    })?;
    kvs.sort_by(|a, b| a.name.cmp(&b.name));
    if kvs.windows(2).any(|w| w[0].name == w[1].name) {
        return p.err("duplicate keys found in options dictionary");
    }
    r.set(options, Attribute::Dict(kvs));
    r.set_values(dynamic, vs);
    Ok(())
}

fn pass_options_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [options, dynamic] = fields::<2>(f, "ApplyRegisteredPassOptions", args)?;
    let opts = v.prop(options)?;
    let Some(Attribute::Dict(kvs)) = opts.as_deref() else { return Ok(()) };
    if kvs.is_empty() {
        return Ok(());
    }
    let vs = v.values(dynamic)?;
    fn value(a: &Attribute<'_>, vs: &[ValueId], p: &mut Printer<'_, '_>) -> Result<(), Error> {
        if let Some(i) = param_index(a) {
            let x = vs.get(i).ok_or_else(|| Error(format!("no dynamic option {i}")))?;
            return p.value(*x).map_err(io);
        }
        if let Attribute::Array(xs) = a {
            p.write_char('[').map_err(io)?;
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    p.write_str(", ").map_err(io)?;
                }
                value(x, vs, p)?;
            }
            return p.write_char(']').map_err(io);
        }
        write!(p, "{a}").map_err(io)
    }
    p.write_char('{').map_err(io)?;
    for (i, kv) in kvs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        if kv.name.starts_with('"') {
            write!(p, "{} = ", kv.name).map_err(io)?;
        } else {
            write!(p, "\"{}\" = ", kv.name).map_err(io)?;
        }
        match &kv.value {
            Some(a) => value(a, vs, p)?,
            None => p.write_str("unit").map_err(io)?,
        }
    }
    p.write_char('}').map_err(io)
}

/// `custom<LoopTransformClis>($generatees, $applyees)` (OpenMPDialect.cpp): `(%g, ..) <- (%a, ..)`,
/// the generatees and their parentheses left out where there are none
fn clis_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [generatees, applyees] = at(p, fields::<2>(f, "LoopTransformClis", args))?;
    let gs = if p.eat("(") { p.list(")", Parser::value)? } else { Vec::new() };
    p.expect("<")?;
    p.expect("-")?;
    p.expect("(")?;
    let applied = p.list(")", Parser::value)?;
    r.set_values(generatees, gs);
    r.set_values(applyees, applied);
    Ok(())
}

fn clis_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [generatees, applyees] = fields::<2>(f, "LoopTransformClis", args)?;
    let (gs, applied) = (v.values(generatees)?, v.values(applyees)?);
    if !gs.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(gs, ", ").map_err(io)?;
        p.write_char(')').map_err(io)?;
    }
    if !applied.is_empty() {
        p.write_str(" <- (").map_err(io)?;
        p.values(applied, ", ").map_err(io)?;
        p.write_char(')').map_err(io)?;
    }
    Ok(())
}

/// `custom<SymbolVisibility>($sym_visibility)` (MLProgramOps.cpp): `public`, `private` or
/// `nested`, `public` for none
fn visibility_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vis] = at(p, fields::<1>(f, "SymbolVisibility", args))?;
    let word = p.ident()?;
    if !matches!(word, "public" | "private" | "nested") {
        return p.err("expected 'public', 'private', or 'nested'");
    }
    r.set(vis, Attribute::Str { lit: Str::Borrowed(word), ty: None });
    Ok(())
}

fn visibility_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vis] = fields::<1>(f, "SymbolVisibility", args)?;
    match v.prop(vis)?.as_deref() {
        Some(Attribute::Str { lit, .. }) => p.write_str(lit).map_err(io),
        None => p.write_str("public").map_err(io),
        Some(a) => Err(Error(format!("`{a}` is no visibility"))),
    }
}

/// `custom<TypedInitialValue>($type, $value)` (MLProgramOps.cpp): `(value) : type`, `: type`
/// for no value
fn initial_value_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty, value] = at(p, fields::<2>(f, "TypedInitialValue", args))?;
    if p.eat("(") {
        let a = p.attr()?;
        p.expect(")")?;
        r.set(value, a);
    }
    p.expect(":")?;
    let t = p.ty()?;
    r.set(ty, Attribute::Type(t));
    Ok(())
}

fn initial_value_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty, value] = fields::<2>(f, "TypedInitialValue", args)?;
    if let Some(a) = v.prop(value)? {
        write!(p, "({a})").map_err(io)?;
    }
    match v.prop(ty)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, " : {t}").map_err(io),
        Some(a) => write!(p, " : {a}").map_err(io),
        None => Err(Error("custom<TypedInitialValue>: no type".into())),
    }
}

/// `custom<TokenOrdering>($consumeTokens, type($produceToken))` (MLProgramOps.cpp):
/// ` ordering(%a, %b -> !ml_program.token)`, `ordering(() -> t)`; nothing for no tokens
fn token_ordering_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [consume, produce] = at(p, fields::<2>(f, "TokenOrdering", args))?;
    if !p.eat_kw("ordering") {
        r.set_values(consume, Vec::new());
        r.bind(produce.name, Vec::new());
        return Ok(());
    }
    p.expect("(")?;
    let tokens = if p.eat("(") {
        p.expect(")")?;
        Vec::new()
    } else {
        p.values()?
    };
    p.expect("->")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(consume, tokens);
    r.bind(produce.name, alloc::vec![t]);
    Ok(())
}

fn token_ordering_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [consume, produce] = fields::<2>(f, "TokenOrdering", args)?;
    let (tokens, ts) = (v.values(consume)?, v.types(produce)?);
    if tokens.is_empty() && ts.is_empty() {
        return Ok(());
    }
    p.write_str(" ordering(").map_err(io)?;
    if tokens.is_empty() {
        p.write_str("()").map_err(io)?;
    } else {
        p.values(tokens, ", ").map_err(io)?;
    }
    if let Some(t) = ts.first() {
        write!(p, " -> {t}").map_err(io)?;
    }
    p.write_char(')').map_err(io)
}

/// `#gpu.select_object`, the offloading handler of a `gpu.binary` that writes none
fn select_object() -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("gpu.select_object"), body: None, params: Vec::new() }), ty: None }
}

/// `custom<OffloadingHandler>($offloadingHandler)` (GPUDialect.cpp): `<#handler>`, nothing for
/// `#gpu.select_object`
fn offloading_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [handler] = at(p, fields::<1>(f, "OffloadingHandler", args))?;
    let a = if p.eat("<") {
        let a = p.attr()?;
        p.expect(">")?;
        a
    } else {
        select_object()
    };
    r.set(handler, a);
    Ok(())
}

fn offloading_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [handler] = fields::<1>(f, "OffloadingHandler", args)?;
    match v.prop(handler)?.as_deref() {
        Some(a) if *a != select_object() => write!(p, "<{a}>").map_err(io),
        _ => Ok(()),
    }
}

/// `custom<TransformMatchDims>($raw, $is_inverted, $is_all)` (MatchInterfaces.cpp): `all`,
/// `except(1, 2)` or `1, 2`
fn match_dims_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [raw, inverted, all] = at(p, fields::<3>(f, "TransformMatchDims", args))?;
    let dense = |values: Vec<Str<'a>>| Attribute::DenseArray { ty: Type::int(64), values: values.into() };
    if p.eat_kw("all") {
        r.set(raw, dense(Vec::new()));
        r.set(all, Attribute::Unit);
        return Ok(());
    }
    let except = p.eat_kw("except");
    if except {
        p.expect("(")?;
        r.set(inverted, Attribute::Unit);
    }
    let mut values = Vec::new();
    loop {
        p.ws();
        let neg = p.eat("-");
        let n: i64 = p.number()?;
        values.push(Str::Owned(format!("{}", if neg { -n } else { n })));
        if !p.eat(",") {
            break;
        }
    }
    if except {
        p.expect(")")?;
    }
    r.set(raw, dense(values));
    Ok(())
}

fn match_dims_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [raw, inverted, all] = fields::<3>(f, "TransformMatchDims", args)?;
    let set = |x: Option<_>| matches!(x.as_deref(), Some(Attribute::Unit));
    if set(v.prop(all)?) {
        return p.write_str("all").map_err(io);
    }
    let inverted = set(v.prop(inverted)?);
    if inverted {
        p.write_str("except(").map_err(io)?;
    }
    match v.prop(raw)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => write!(p, "{}", Sep(values, ", ")).map_err(io)?,
        None => {}
        Some(a) => return Err(Error(format!("`{a}` is no dimension list"))),
    }
    if inverted {
        p.write_char(')').map_err(io)?;
    }
    Ok(())
}

/// `custom<VariableOpTypeOrInitialValue>($var_shape, $type, $initial_value)` (TosaOps.cpp):
/// `= value` typed, else `: tensor<..>`; held as the shape (`?` as `-1`) in an index tensor and
/// the element type
fn tosa_variable_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [shape_f, ty_f, init_f] = at(p, fields::<3>(f, "VariableOpTypeOrInitialValue", args))?;
    let t = if p.eat("=") {
        let a = p.attr()?;
        let t = match &a {
            Attribute::Builtin { ty: Some(t), .. } | Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } | Attribute::Extended { ty: Some(t), .. } => t.clone(),
            _ => return p.err("expected Typed attr"),
        };
        r.set(init_f, a);
        t
    } else {
        p.expect(":")?;
        p.ty()?
    };
    let Some(Some(dims)) = t.shaped().map(|s| s.shape.as_ref()) else { return p.err("expected ranked type") };
    let dims: Vec<i64> = dims.iter().map(|d| match d {
        Dim::Static(n) | Dim::Scalable(n) => *n,
        Dim::Dynamic => -1,
    }).collect();
    let n = dims.len();
    let body = match dims.as_slice() {
        [] => alloc::string::String::new(),
        [d, rest @ ..] if rest.iter().all(|x| x == d) => format!("{d}"),
        ds => format!("[{}]", Sep(ds, ", ")),
    };
    let text = format!("dense<{body}> : tensor<{n}xindex>");
    let shape = match Parser::read(&text, |q| q.attr()) {
        Ok(a) => a.owned(),
        Err(e) => return p.err(format!("{e:?}")),
    };
    r.set(shape_f, shape);
    let elem = t.shaped().map(|s| (*s.elem).clone()).unwrap_or_default();
    r.set(ty_f, Attribute::Type(elem));
    Ok(())
}

fn tosa_variable_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [shape_f, ty_f, init_f] = fields::<3>(f, "VariableOpTypeOrInitialValue", args)?;
    let init = v.prop(init_f)?;
    let typed = matches!(init.as_deref(), Some(Attribute::Builtin { ty: Some(_), .. } | Attribute::Int { ty: Some(_), .. } | Attribute::Float { ty: Some(_), .. } | Attribute::Extended { ty: Some(_), .. }));
    let mut space = false;
    if !typed {
        let bad = || Error("`var_shape` is no index tensor".into());
        let Some(Attribute::Builtin { body, ty: Some(t), .. }) = v.prop(shape_f)?.as_deref().cloned() else { return Err(bad()) };
        let n = match t.shape() {
            Some([Dim::Static(n)]) => usize::try_from(*n).map_err(|_| bad())?,
            _ => return Err(bad()),
        };
        let inner: alloc::string::String = body.chars().filter(|c| !matches!(c, '<' | '>' | '[' | ']')).collect();
        let mut dims: Vec<&str> = inner.split(',').map(str::trim).filter(|d| !d.is_empty()).collect();
        if dims.len() == 1 && n > 1 {
            dims = alloc::vec![dims[0]; n];
        }
        let Some(Attribute::Type(elem)) = v.prop(ty_f)?.as_deref().cloned() else { return Err(Error("`type` is missing".into())) };
        p.write_str(": tensor<").map_err(io)?;
        for d in &dims {
            let d = if *d == "-1" { "?" } else { d };
            write!(p, "{d}x").map_err(io)?;
        }
        write!(p, "{elem}>").map_err(io)?;
        space = true;
    }
    if let Some(a) = init {
        write!(p, "{}= {a}", if space { " " } else { "" }).map_err(io)?;
    }
    Ok(())
}

/// `custom<IteratorHeader>(region, lbs, ubs, steps, types..)` (OpenMPDialect.cpp), after `(`:
/// `%i : t, %j) = (%lb to %ub step %s, ..) {..}`, each variable's type `index` unless written
/// and that of its bounds
fn iterator_header_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [region, lb, ub, step, lb_ty, ub_ty, step_ty] = at(p, fields::<7>(f, "IteratorHeader", args))?;
    let mut ivs = Vec::new();
    loop {
        let name = p.sigil('%')?;
        let ty = if p.eat(":") { p.ty()? } else { Type::Index };
        ivs.push((name, ty));
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    p.expect("=")?;
    p.expect("(")?;
    let mut bounds: [Vec<ValueId>; 3] = Default::default();
    loop {
        bounds[0].push(p.value()?);
        p.expect_lit("to")?;
        bounds[1].push(p.value()?);
        p.expect_lit("step")?;
        bounds[2].push(p.value()?);
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    if ivs.len() != bounds[0].len() {
        return p.err(format!("mismatch: {} variables but {} ranges", ivs.len(), bounds[0].len()));
    }
    let tys: Vec<Type<'a>> = ivs.iter().map(|(_, t)| t.clone()).collect();
    let body = p.region()?;
    let args = ivs.into_iter().map(|(n, t)| p.new_arg(n, t, None)).collect();
    p.set_entry_args(body, args);
    r.set(region, at(p, crate::common::Content::of(&body))?);
    for ((ops, ty), vs) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().zip(bounds) {
        r.set_values(ops, vs);
        r.bind(ty.name, tys.clone());
    }
    Ok(())
}

fn iterator_header_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [region, lb, ub, step, ..] = fields::<7>(f, "IteratorHeader", args)?;
    let &[body] = v.regions(region)? else { return Err(Error("custom<IteratorHeader>: one region".into())) };
    let ivs = p.entry_args(body).unwrap_or_default();
    for (i, a) in ivs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(a.value).map_err(io)?;
        write!(p, " : {}", a.ty).map_err(io)?;
    }
    p.write_str(") = (").map_err(io)?;
    let (lbs, ubs, steps) = (v.values(lb)?, v.values(ub)?, v.values(step)?);
    for (i, ((l, u), s)) in lbs.iter().zip(ubs).zip(steps).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*l).map_err(io)?;
        p.write_str(" to ").map_err(io)?;
        p.value(*u).map_err(io)?;
        p.write_str(" step ").map_err(io)?;
        p.value(*s).map_err(io)?;
    }
    p.write_str(") ").map_err(io)?;
    p.region(body, false).map_err(io)
}

/// `custom<EmitCGlobalOpTypeAndInitialValue>($type, $initial_value)` (EmitC.cpp): `t`, then
/// ` = value` written without its type: that of `t`, a tensor of an `!emitc.array`'s
fn emitc_global_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty_attr, initial] = at(p, fields::<2>(f, "EmitCGlobalOpTypeAndInitialValue", args))?;
    let t = p.ty()?;
    if p.eat("=") {
        let implied = match &t {
            Type::Extended(e) if e.name == "emitc.array" => {
                let text = format!("tensor<{}>", e.inner().unwrap_or(""));
                match Parser::read(&text, |q| q.ty()) {
                    Ok(t) => t.owned(),
                    Err(e) => return p.err(format!("{e:?}")),
                }
            }
            t => t.clone(),
        };
        let a = match p.attr()? {
            Attribute::Builtin { name, body, ty: None } => Attribute::Builtin { name, body, ty: Some(implied) },
            Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(implied) },
            Attribute::Float { lit, ty: None } => Attribute::Float { lit, ty: Some(implied) },
            a => a,
        };
        r.set(initial, a);
    }
    r.set(ty_attr, Attribute::Type(t));
    Ok(())
}

fn emitc_global_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty_attr, initial] = fields::<2>(f, "EmitCGlobalOpTypeAndInitialValue", args)?;
    match v.prop(ty_attr)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<EmitCGlobalOpTypeAndInitialValue>: a type".into())),
    }
    match v.prop(initial)?.as_deref() {
        None => Ok(()),
        Some(a) => write!(p, " = {}", crate::printer::Untyped(a)).map_err(io),
    }
}

/// `custom<DependVarList>(vars, types, kinds, iterated, types, kinds)` (OpenMPDialect.cpp):
/// `kind -> %v : t, ..`, a `!omp.iterated` one among the iterated
fn depend_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, tys, kinds, it_vars, it_tys, it_kinds] = at(p, fields::<6>(f, "DependVarList", args))?;
    let mut out: [(Vec<ValueId>, Vec<Type<'a>>, Vec<Attribute<'a>>); 2] = Default::default();
    loop {
        let kw = p.ident()?;
        p.expect("->")?;
        let v = p.value()?;
        p.expect(":")?;
        let t = p.ty()?;
        let kind = match Parser::read(&format!("#omp<clause_task_depend({kw})>"), |q| q.attr()) {
            Ok(a) => a.owned(),
            Err(e) => return p.err(format!("{e:?}")),
        };
        let o = &mut out[usize::from(matches!(&t, Type::Extended(e) if e.name == "omp.iterated"))];
        o.0.push(v);
        o.1.push(t);
        o.2.push(kind);
        if !p.eat(",") {
            break;
        }
    }
    let [(vs, ts, ks), (ivs, its, iks)] = out;
    r.set_values(vars, vs);
    r.bind(tys.name, ts);
    r.set(kinds, Attribute::Array(ks));
    r.set_values(it_vars, ivs);
    r.bind(it_tys.name, its);
    r.set(it_kinds, Attribute::Array(iks));
    Ok(())
}

fn depend_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, tys, kinds, it_vars, it_tys, it_kinds] = fields::<6>(f, "DependVarList", args)?;
    let mut first = true;
    for (vars, tys, kinds) in [(vars, tys, kinds), (it_vars, it_tys, it_kinds)] {
        let (vs, ts) = (v.values(vars)?, v.types(tys)?);
        let ks = match v.prop(kinds)?.as_deref() {
            Some(Attribute::Array(ks)) => ks.clone(),
            _ => Vec::new(),
        };
        if ks.len() != vs.len() {
            return Err(Error("custom<DependVarList>: as many kinds as variables".into()));
        }
        for ((x, t), k) in vs.iter().zip(ts).zip(&ks) {
            let k = alloc::format!("{k}");
            let kw = k.split_once('(').and_then(|(_, r)| r.split_once(')')).map(|(w, _)| w).ok_or_else(|| Error(format!("`{k}` is no depend kind")))?;
            if !first {
                p.write_str(", ").map_err(io)?;
            }
            first = false;
            write!(p, "{kw} -> ").map_err(io)?;
            p.value(*x).map_err(io)?;
            write!(p, " : {t}").map_err(io)?;
        }
    }
    Ok(())
}

/// `^bb(%a, %b : t, u)`, the parenthesized part optional
fn switch_dest<'a>(p: &mut Parser<'a, '_>) -> R<(crate::BlockId, Vec<ValueId>, Vec<Type<'a>>)> {
    let b = p.successor()?;
    if !p.eat("(") {
        return Ok((b, Vec::new(), Vec::new()));
    }
    let vs = p.values()?;
    p.expect(":")?;
    let ts = p.types()?;
    p.expect(")")?;
    Ok((b, vs, ts))
}

fn print_switch_dest(p: &mut Printer<'_, '_>, b: crate::BlockId, vs: &[ValueId], ts: &[Type<'_>]) -> Result<(), Error> {
    p.successor(b).map_err(io)?;
    if !vs.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(vs, ", ").map_err(io)?;
        write!(p, " : {})", Sep(ts, ", ")).map_err(io)?;
    }
    Ok(())
}

/// The width of integer type `t`
fn int_width(t: &Type<'_>) -> u32 {
    match t {
        Type::Integer { width, .. } => *width,
        _ => 64,
    }
}

/// `dense<..> : vector<Nxt>` of case values `vs`, signed as `t` wide
fn switch_dense<'a>(vs: &[i128], t: &Type<'a>) -> Attribute<'a> {
    let w = int_width(t);
    let vs: Vec<i128> = vs.iter().map(|v| if w >= 128 { *v } else {
        let m = v.rem_euclid(1i128 << w);
        if m >= 1i128 << (w - 1) { m - (1i128 << w) } else { m }
    }).collect();
    let body = match vs.as_slice() {
        [first, rest @ ..] if rest.iter().all(|v| v == first) => format!("<{first}>"),
        _ => format!("<[{}]>", Sep(&vs, ", ")),
    };
    let n = i64::try_from(vs.len()).unwrap_or(i64::MAX);
    let ty = Type::Shaped(alloc::boxed::Box::new(crate::common::Shaped { kind: crate::common::ShapedKind::Vector, shape: Some(alloc::vec![Dim::Static(n)]), elem: alloc::boxed::Box::new(t.clone()), extras: Vec::new() }));
    Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(ty) }
}

/// The case values of `dense<..> : vector<N x t>`
fn switch_values(a: Option<&Attribute<'_>>) -> Result<Vec<i128>, Error> {
    let bad = || Error("custom<SwitchOpCases>: case values no dense vector".into());
    let Some(a) = a else { return Ok(Vec::new()) };
    let Attribute::Builtin { name, body, ty: Some(t) } = a else { return Err(bad()) };
    let (true, Some([Dim::Static(n)])) = (name == "dense", t.shape()) else { return Err(bad()) };
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or_else(bad)?;
    let numbers: Vec<i128> = body.trim_matches(['[', ']']).split(',').map(str::trim).filter(|v| !v.is_empty()).map(|v| v.parse().map_err(|_| bad())).collect::<Result<_, _>>()?;
    match numbers[..] {
        [v] if !body.starts_with('[') => Ok(alloc::vec![v; usize::try_from(*n).map_err(|_| bad())?]),
        _ => Ok(numbers),
    }
}

/// `custom<SwitchOpCases>`: LLVM's (LLVMDialect.cpp; flag type, values, destinations, operands,
/// types) `[` then a case a line `v: ^bb(..)`, `]`; SPIR-V's (SPIRVOpDefinition.cpp; flag type,
/// default, its operands and types, then the cases') `default: ^bb, v: ^bb(..)` a line each
fn switch_cases_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let spirv = args.len() == 8;
    let (flag, default, values, dests, ops, tys) = if spirv {
        let [flag, d, dops, dtys, values, dests, ops, tys] = at(p, fields::<8>(f, "SwitchOpCases", args))?;
        (flag, Some((d, dops, dtys)), values, dests, ops, tys)
    } else {
        let [flag, values, dests, ops, tys] = at(p, fields::<5>(f, "SwitchOpCases", args))?;
        (flag, None, values, dests, ops, tys)
    };
    let flag_ty = r.bound(flag.name).and_then(|t| t.first()).cloned().unwrap_or(Type::int(64));
    if !matches!(flag_ty, Type::Integer { .. }) {
        return p.err(format!("expected builtin.integer, but found '{flag_ty}'"));
    }
    let sizes = at(p, group_sizes(f, ops))?;
    let mut blocks = Vec::new();
    if let Some((d, dops, dtys)) = default {
        p.expect_lit("default")?;
        p.expect(":")?;
        let (b, vs, ts) = switch_dest(p)?;
        r.set(d, at(p, crate::common::Content::of(&b))?);
        r.set_values(dops, vs);
        r.bind(dtys.name, ts);
    } else {
        p.expect("[")?;
    }
    let (mut vals, mut vs, mut ts, mut counts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let more = |p: &mut Parser<'a, '_>, first: bool| if spirv || !first { p.eat(",") } else { !p.at(b']') };
    let mut first = true;
    while more(p, first) {
        first = false;
        p.ws();
        let neg = p.eat("-");
        let n: i128 = p.number()?;
        vals.push(if neg { -n } else { n });
        p.expect(":")?;
        let (b, group, types) = switch_dest(p)?;
        blocks.push(b);
        counts.push(Str::Owned(group.len().to_string()));
        vs.extend(group);
        ts.extend(types);
    }
    if !spirv {
        p.expect("]")?;
    }
    if !vals.is_empty() {
        r.set(values, switch_dense(&vals, &flag_ty));
    }
    at(p, r.set_successors(dests, &blocks))?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes, Attribute::DenseArray { ty: Type::int(32), values: counts.into() });
    Ok(())
}

fn switch_cases_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let spirv = args.len() == 8;
    let (flag, default, values, dests, ops, tys) = if spirv {
        let [flag, d, dops, dtys, values, dests, ops, tys] = fields::<8>(f, "SwitchOpCases", args)?;
        (flag, Some((d, dops, dtys)), values, dests, ops, tys)
    } else {
        let [flag, values, dests, ops, tys] = fields::<5>(f, "SwitchOpCases", args)?;
        (flag, None, values, dests, ops, tys)
    };
    let w = v.types(flag)?.first().map_or(64, int_width);
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let vals = switch_values(v.prop(values)?.as_deref())?;
    let (blocks, vs, ts) = (v.successors(dests)?, v.values(ops)?, v.types(tys)?);
    if vals.len() != blocks.len() || sizes.len() != blocks.len() {
        return Err(Error("custom<SwitchOpCases>: as many values as destinations".into()));
    }
    if let Some((d, dops, dtys)) = default {
        let &[b] = v.successors(d)? else { return Err(Error("custom<SwitchOpCases>: one default".into())) };
        p.write_str("  default: ").map_err(io)?;
        print_switch_dest(p, b, v.values(dops)?, v.types(dtys)?)?;
    } else {
        p.write_char('[').map_err(io)?;
        p.nl().map_err(io)?;
    }
    let mut at = 0;
    for (i, ((val, &b), n)) in vals.iter().zip(blocks).zip(&sizes).enumerate() {
        if spirv || i > 0 {
            p.write_char(',').map_err(io)?;
            p.nl().map_err(io)?;
        }
        // LLVM's signed, SPIR-V's the unsigned of the width
        let shown = if spirv && w < 128 { val.rem_euclid(1i128 << w) } else { *val };
        write!(p, "  {shown}: ").map_err(io)?;
        let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
        print_switch_dest(p, b, group, types)?;
        at += n;
    }
    if spirv || !blocks.is_empty() {
        p.nl().map_err(io)?;
    }
    if !spirv {
        p.write_char(']').map_err(io)?;
    }
    Ok(())
}

/// The fields the type arguments of a directive name, each a type variable
fn type_fields<'f>(f: &'f Format<'_>, args: &[Elem<'_>]) -> Result<Vec<&'f Field>, Error> {
    args.iter().map(|a| f.type_var(named(a)?)).collect()
}

/// `custom<MultitileSizesTypes>`, `custom<ContinuousTileSizeTypes>` (LinalgTransformOps.cpp):
/// `(target) -> t`, every type but the first `t`
fn one_to_all_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let fs = at(p, type_fields(f, args))?;
    let Some((target, rest)) = fs.split_first() else { return p.err("a directive of types takes one at least") };
    let Type::Function(ft) = p.ty()? else { return p.err("expects a trailing functional type with one argument and one result") };
    let ([a], [res]) = (&ft.inputs[..], &ft.results[..]) else { return p.err("expects a trailing functional type with one argument and one result") };
    r.bind(target.name, alloc::vec![a.clone()]);
    for t in rest {
        r.bind(t.name, alloc::vec![res.clone()]);
    }
    Ok(())
}

fn one_to_all_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let fs = type_fields(f, args)?;
    let (Some(target), Some(first)) = (fs.first(), fs.get(1)) else { return Err(Error("a directive of two types at least".into())) };
    let ([a], [res]) = (v.types(target)?, v.types(first)?) else { return Err(Error("one type each".into())) };
    match res {
        Type::Function(_) => write!(p, "({a}) -> ({res})"),
        _ => write!(p, "({a}) -> {res}"),
    }
    .map_err(io)
}

/// `custom<OpBundles>($operands, type($operands), $tags)` (LLVMDialect.cpp): `["tag"(%a : t),
/// "other"()]`, nothing for no bundles
fn bundles_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, tags_f] = at(p, fields::<3>(f, "OpBundles", args))?;
    let sizes_f = at(p, group_sizes(f, ops))?;
    if !p.eat("[") {
        r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: alloc::boxed::Box::new([]) });
        return Ok(());
    }
    let (mut vs, mut ts, mut sizes, mut tags) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // `[]`: no tags, as MLIR's parser has it
    if p.eat("]") {
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: alloc::boxed::Box::new([]) });
        return Ok(());
    }
    {
        loop {
            p.ws();
            if !p.at(b'"') {
                return p.err("expect operand bundle tag");
            }
            let tag = p.string()?;
            p.expect("(")?;
            let (group, types) = if p.eat(")") {
                (Vec::new(), Vec::new())
            } else {
                let group = p.values()?;
                p.expect(":")?;
                let types = p.types()?;
                p.expect(")")?;
                (group, types)
            };
            if group.len() != types.len() {
                return p.err("operand bundle: as many types as operands");
            }
            sizes.push(Str::Owned(group.len().to_string()));
            tags.push(Attribute::Str { lit: tag.into(), ty: None });
            vs.extend(group);
            ts.extend(types);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: sizes.into() });
    r.set(tags_f, Attribute::Array(tags));
    Ok(())
}

fn bundles_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, tags_f] = fields::<3>(f, "OpBundles", args)?;
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    if sizes.is_empty() {
        return Ok(());
    }
    let tags = match v.prop(tags_f)?.as_deref() {
        Some(Attribute::Array(ts)) => ts.clone(),
        _ => return Err(Error("custom<OpBundles>: the tags missing".into())),
    };
    if tags.len() != sizes.len() {
        return Err(Error("custom<OpBundles>: as many tags as bundles".into()));
    }
    let (vs, ts) = (v.values(ops)?, v.types(tys)?);
    p.write_char('[').map_err(io)?;
    let mut at = 0;
    for (i, (tag, n)) in tags.iter().zip(&sizes).enumerate() {
        let Attribute::Str { lit, .. } = tag else { return Err(Error(format!("`{tag}` is no bundle tag"))) };
        write!(p, "{}\"{lit}\"(", if i > 0 { ", " } else { "" }).map_err(io)?;
        if *n > 0 {
            let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
            p.values(group, ", ").map_err(io)?;
            write!(p, " : {}", Sep(types, ", ")).map_err(io)?;
        }
        p.write_char(')').map_err(io)?;
        at += n;
    }
    p.write_char(']').map_err(io)
}

fn bundles_ahead(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'_, '_>) -> bool {
    p.at(b'[')
}

/// `custom<ImageOperands>($image_operands)` (SPIRVOpDefinition.cpp): `["Bias|Lod"]`, nothing for
/// none
fn image_operands_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "ImageOperands", args))?;
    if !p.eat("[") {
        return Ok(());
    }
    let case = p.string()?;
    p.expect("]")?;
    let case: alloc::string::String = case.split('|').map(str::trim).collect::<Vec<_>>().join("|");
    match Parser::read(&format!("#spirv.image_operands<{case}>"), |q| q.attr()) {
        Ok(a) => r.set(field, a.owned()),
        Err(e) => return p.err(format!("{e:?}")),
    }
    Ok(())
}

fn image_operands_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "ImageOperands", args)?;
    match v.prop(field)?.as_deref() {
        None => Ok(()),
        Some(Attribute::Extended { ext, .. }) if let Some(case) = ext.inner() => write!(p, "[\"{case}\"]").map_err(io),
        Some(a) => Err(Error(format!("`{a}` is no image operands"))),
    }
}

/// `custom<ForeachMatchSymbols>($matchers, $actions)` (TransformOps.cpp): `@matcher -> @action`
/// pairs, `,` between, each on a line of its own indented twice
fn foreach_match_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [matchers, actions] = at(p, fields::<2>(f, "ForeachMatchSymbols", args))?;
    let (mut ms, mut as_) = (Vec::new(), Vec::new());
    loop {
        ms.push(Attribute::SymbolRef(alloc::vec![p.symbol()?.into()]));
        p.expect("->")?;
        as_.push(Attribute::SymbolRef(alloc::vec![p.symbol()?.into()]));
        if !p.eat(",") {
            break;
        }
    }
    r.set(matchers, Attribute::Array(ms));
    r.set(actions, Attribute::Array(as_));
    Ok(())
}

fn foreach_match_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [matchers, actions] = fields::<2>(f, "ForeachMatchSymbols", args)?;
    let (ms, as_) = (v.prop(matchers)?, v.prop(actions)?);
    let (Some(Attribute::Array(ms)), Some(Attribute::Array(as_))) = (ms.as_deref(), as_.as_deref()) else {
        return Err(Error("custom<ForeachMatchSymbols>: two arrays".into()));
    };
    if ms.len() != as_.len() {
        return Err(Error("custom<ForeachMatchSymbols>: as many actions as matchers".into()));
    }
    p.nested(|p| {
        p.nested(|p| {
            for (i, (m, a)) in ms.iter().zip(as_).enumerate() {
                p.nl()?;
                write!(p, "{m} -> {a}")?;
                if i + 1 < ms.len() {
                    p.write_str(", ")?;
                }
            }
            Ok(())
        })
    })
    .map_err(io)
}

/// `custom<SwitchCases>($cases, $caseRegions)` (SCF.cpp, EmitC.cpp): `case 2 { .. }`, each on a
/// line of its own
fn case_regions_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [cases, regions] = at(p, fields::<2>(f, "SwitchCases", args))?;
    let (mut values, mut rs) = (Vec::new(), Vec::new());
    while p.eat_kw("case") {
        let n: i128 = {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            if neg { -n } else { n }
        };
        values.push(Str::Owned(format!("{n}")));
        rs.push(p.region()?);
    }
    r.set(cases, Attribute::DenseArray { ty: Type::int(64), values: values.into() });
    at(p, r.set_regions(regions, &rs))
}

fn case_regions_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [cases, regions] = fields::<2>(f, "SwitchCases", args)?;
    let values = match v.prop(cases)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.to_vec(),
        _ => Vec::new(),
    };
    let rs = v.regions(regions)?;
    if values.len() != rs.len() {
        return Err(Error("custom<SwitchCases>: a value for each case region".into()));
    }
    for (n, r) in values.iter().zip(rs) {
        p.nl().map_err(io)?;
        write!(p, "case {n} ").map_err(io)?;
        p.region(*r, false).map_err(io)?;
    }
    Ok(())
}

/// `custom<AlternativesOpSelectedRegion>($attr, $param)` (TuneExtensionOps.cpp): an index or a
/// param operand
fn selected_region_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [attr, param] = at(p, fields::<2>(f, "AlternativesOpSelectedRegion", args))?;
    p.ws();
    if p.at(b'%') {
        let v = p.value()?;
        r.set_values(param, alloc::vec![v]);
        return Ok(());
    }
    if !p.peek().is_some_and(|c| c.is_ascii_digit()) {
        return p.err("expected either an integer attribute or a transform.param operand");
    }
    let n: u64 = p.number()?;
    r.set(attr, Attribute::Int { lit: Str::Owned(format!("{n}")), ty: Some(Type::Index) });
    r.set_values(param, Vec::new());
    Ok(())
}

fn selected_region_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [attr, param] = fields::<2>(f, "AlternativesOpSelectedRegion", args)?;
    if let Some(a) = v.prop(attr)?.as_deref() {
        write!(p, "{}", a.int()?).map_err(io)?;
    }
    if let &[x] = v.values(param)? {
        p.value(x).map_err(io)?;
    }
    Ok(())
}

fn selected_region_ahead(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'_, '_>) -> bool {
    p.ws();
    p.at(b'%') || p.peek().is_some_and(|c| c.is_ascii_digit())
}

/// `custom<HeapAllocClause>($in_type, $typeparams, type($typeparams), $shape, type($shape))`
/// (OpenMPDialect.cpp): `t(%p : u), %d0, %d1`, the shape's types `index`
fn heap_alloc_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [in_type, params, params_ty, shape, shape_ty] = at(p, fields::<5>(f, "HeapAllocClause", args))?;
    r.set(in_type, Attribute::Type(p.ty()?));
    let (mut ps, mut pts) = (Vec::new(), Vec::new());
    if p.eat("(") {
        ps = p.values()?;
        p.expect(":")?;
        pts = p.types()?;
        p.expect(")")?;
    }
    let mut dims = Vec::new();
    if p.eat(",") {
        dims = p.values()?;
        if dims.is_empty() {
            return p.err("expected SSA operand");
        }
    }
    r.set_values(params, ps);
    r.bind(params_ty.name, pts);
    r.bind(shape_ty.name, dims.iter().map(|_| Type::Index).collect());
    r.set_values(shape, dims);
    Ok(())
}

fn heap_alloc_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [in_type, params, params_ty, shape, _] = fields::<5>(f, "HeapAllocClause", args)?;
    match v.prop(in_type)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<HeapAllocClause>: a type".into())),
    }
    let ps = v.values(params)?;
    if !ps.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(ps, ", ").map_err(io)?;
        write!(p, " : {})", Sep(v.types(params_ty)?, ", ")).map_err(io)?;
    }
    for d in v.values(shape)? {
        p.write_str(", ").map_err(io)?;
        p.value(*d).map_err(io)?;
    }
    Ok(())
}

/// `custom<AttributesOp>($attributeValues, $attributeValueNames)` (IRDL.cpp): `{"a" = %v, ..}`,
/// nothing where there are none
fn irdl_attributes_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, names] = at(p, fields::<2>(f, "AttributesOp", args))?;
    let (mut vs, mut ns) = (Vec::new(), Vec::new());
    if p.at(b'{') {
        p.expect("{")?;
        loop {
            ns.push(p.attr()?);
            p.expect("=")?;
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    Ok(())
}

fn irdl_attributes_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, names] = fields::<2>(f, "AttributesOp", args)?;
    let ns = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(xs)) => xs.to_vec(),
        _ => Vec::new(),
    };
    if ns.is_empty() {
        return Ok(());
    }
    let vs = v.values(values)?;
    if vs.len() != ns.len() {
        return Err(Error("custom<AttributesOp>: a value for each name".into()));
    }
    p.write_char('{').map_err(io)?;
    for (i, (n, x)) in ns.iter().zip(vs).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        write!(p, "{n} = ").map_err(io)?;
        p.value(*x).map_err(io)?;
    }
    p.write_char('}').map_err(io)
}
