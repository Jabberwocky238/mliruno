//! The `custom<X>` directives of MLIR's `test` dialect (mlir/test/lib/Dialect/Test of llvm-project
//! 23.1.5), which its declaration names (`directives = [..]`, `test.rs`): functions generic over the
//! registry, written with mlirformat's public interface alone, as any dialect outside it would.

use core::fmt::Write;
use mlirformat::{Elem, Format, Parser, Printer, Registry, Slots, View, R};
use mlircontext::{Attribute, Str, Type, Error};


/// `custom<CustomOptionalOperand>($x)` (TestOpsSyntax.cpp): `(%x)` where there is one
pub(super) fn optional_operand_parse<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_, O>) -> R<()> {
    let [arg] = args else { return p.err("custom<CustomOptionalOperand> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    let mut vs = Vec::new();
    if p.eat("(") {
        vs.push(p.value()?);
        p.expect(")")?;
    }
    r.set_values(field, vs);
    Ok(())
}

pub(super) fn optional_operand_print<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, 'a>, p: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<CustomOptionalOperand> takes 1 argument".into())) };
    let io = |_| Error("write failed".into());
    if let Some(x) = v.values(f.arg_field(arg)?)?.first() {
        p.write_char('(').map_err(io)?;
        p.value(*x).map_err(io)?;
        p.write_str(") ").map_err(io)?;
    }
    Ok(())
}

/// `custom<DummyRegionRef>(ref($r))` (TestFormatUtils.cpp): reads and prints nothing
pub(super) fn nothing_parse<'a, O: Registry<'a>>(_: &Format<'_>, _: &[Elem<'_>], _: &mut Slots<'a>, _: &mut Parser<'a, '_, O>) -> R<()> {
    Ok(())
}

pub(super) fn nothing_print<'a, O: Registry<'a>>(_: &Format<'_>, _: &[Elem<'_>], _: &View<'_, 'a>, _: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    Ok(())
}

/// `custom<OptionalCustomParser>($a)` (TestFormatUtils.cpp): `foo <attr>`, an optional group's
/// anchor
pub(super) fn foo_parse<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_, O>) -> R<()> {
    let [arg] = args else { return p.err("custom<OptionalCustomParser> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    if p.eat_kw("foo") {
        let a = p.attr()?;
        r.set_attr(field, a);
    }
    Ok(())
}

pub(super) fn foo_print<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, 'a>, p: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<OptionalCustomParser> takes 1 argument".into())) };
    let io = |_| Error("write failed".into());
    let a: Option<Attribute<'_>> = v.prop(f.arg_field(arg)?)?.map(|a| a.into_owned());
    if let Some(a) = a {
        write!(p, "foo {a}").map_err(io)?;
    }
    Ok(())
}

pub(super) fn foo_ahead<'a, O: Registry<'a>>(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'a, '_, O>) -> bool {
    p.eat_kw("foo")
}

/// `custom<UsingPropertyInCustom>($p)` (TestFormatUtils.cpp): `[1, 4, 20]`, an `IntArrayProp<I64Prop>`
pub(super) fn int_list_parse<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_, O>) -> R<()> {
    let [arg] = args else { return p.err("custom<UsingPropertyInCustom> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: i64 = p.number()?;
        Ok(Str::Owned(format!("{}", if neg { -n } else { n })))
    })?;
    r.set_attr(field, Attribute::DenseArray { ty: Type::int(64), values: values.into() });
    Ok(())
}

pub(super) fn int_list_print<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, 'a>, p: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<UsingPropertyInCustom> takes 1 argument".into())) };
    let io = |_| Error("write failed".into());
    let values: Vec<String> = match v.prop(f.arg_field(arg)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|s| s.to_string()).collect(),
        _ => Vec::new(),
    };
    write!(p, "[{}]", values.join(", ")).map_err(io)
}

/// An integer, `-` before it or not
fn integer<'a, O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<i64> {
    let neg = p.eat("-");
    let n: i64 = p.number()?;
    Ok(if neg { -n } else { n })
}

/// The `i64` of an attribute
fn int_of(a: &Attribute<'_>) -> Result<i64, Error> {
    i64::try_from(a.int()?).map_err(|_| Error("an integer out of range".into()))
}

/// `custom<IntProperty>($p)` (TestFormatUtils.cpp): an `int64_t`
pub(super) fn int_parse<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_, O>) -> R<()> {
    let [arg] = args else { return p.err("custom<IntProperty> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    let n = integer(p)?;
    r.set_attr(field, Attribute::of_int(n.into(), Type::int(64)));
    Ok(())
}

pub(super) fn int_print<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, 'a>, p: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<IntProperty> takes 1 argument".into())) };
    let n = v.prop(f.arg_field(arg)?)?.map(|a| int_of(&a)).transpose()?.unwrap_or(0);
    write!(p, "{n}").map_err(|_| Error("write failed".into()))
}

/// `custom<SumProperty>($second, ref($first))` (TestFormatUtils.cpp): `second = first + second`
pub(super) fn sum_parse<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_, O>) -> R<()> {
    let [second, first] = args else { return p.err("custom<SumProperty> takes 2 arguments") };
    let (second, first) = (f.arg_field(second).or_else(|e| p.err(e.0))?, f.arg_field(first).or_else(|e| p.err(e.0))?);
    let base = match r.attr(first) {
        Some(a) => int_of(a).or_else(|e| p.err(e.0))?,
        None => return p.err("custom<SumProperty>: the first is not read yet"),
    };
    let n = integer(p)?;
    p.expect("=")?;
    let sum = integer(p)?;
    if sum != n + base {
        return p.err("Expected sum to equal first + second");
    }
    r.set_attr(second, Attribute::of_int(n.into(), Type::int(64)));
    Ok(())
}

pub(super) fn sum_print<'a, O: Registry<'a>>(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, 'a>, p: &mut Printer<'_, '_, 'a, O>) -> Result<(), Error> {
    let [second, first] = args else { return Err(Error("custom<SumProperty> takes 2 arguments".into())) };
    let get = |a: &Elem<'_>| -> Result<i64, Error> { v.prop(f.arg_field(a)?)?.map(|a| int_of(&a)).transpose().map(|n| n.unwrap_or(0)) };
    let (n, base) = (get(second)?, get(first)?);
    write!(p, "{n} = {}", n + base).map_err(|_| Error("write failed".into()))
}
