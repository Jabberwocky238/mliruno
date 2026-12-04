//! MLIR's `test` dialect (mlir/test/lib/Dialect/Test of llvm-project 23.1.5) as an outside crate
//! brings a dialect to mliruno: its ops (`test.rs`, after upstream's `TestOps.td` and
//! `TestOpsSyntax.td`, each with its traits and effects), its ops of C++ syntax written by hand
//! (`test_ops.rs`), handed over as a [`Plugin`]. It uses mlirformat's
//! public interface alone: what it cannot do with it, a plugin cannot.

use core::fmt::Write;
use mlirformat::{never_ahead, Directive, Elem, Format, Invalid, MlirOpt, Op, Parser, Plugin, Printer, Slots, VerifyCx, VerifyGroup, View, R};
use mlircontext::{Attribute, Str, Type, Error};

use super::{test, test_ops};

/// The `test` dialect for an [`MlirOpt`]
pub struct TestPlugin;

impl Plugin for TestPlugin {
    fn name(&self) -> &str {
        "test"
    }

    fn register(&self, opt: &mut MlirOpt) {
        opt.directive("CustomOptionalOperand", Directive { parse: optional_operand_parse, print: optional_operand_print, ahead: never_ahead });
        opt.directive("OptionalCustomParser", Directive { parse: foo_parse, print: foo_print, ahead: foo_ahead });
        opt.directive("UsingPropertyInCustom", Directive { parse: int_list_parse, print: int_list_print, ahead: never_ahead });
        opt.directive("IntProperty", Directive { parse: int_parse, print: int_print, ahead: never_ahead });
        opt.directive("SumProperty", Directive { parse: sum_parse, print: sum_print, ahead: never_ahead });
        opt.directive("DummyRegionRef", Directive { parse: nothing_parse, print: nothing_print, ahead: never_ahead });
        opt.load(test::TestDialect);
        opt.verify_group(VerifyGroup::new("test-func").depends::<test::TestDialect>().depends::<mlirformat::func::FuncDialect>().verify_op(group_forbidden));
        for t in test_ops::templates() {
            opt.inject(t);
        }
    }
}

/// The check of the group `test-func`, which runs only where `test` and `func` are both loaded:
/// an op carrying the discardable attribute `test.group_forbidden` is refused
fn group_forbidden(_: &VerifyCx<'_, '_>, op: &dyn Op<'_>) -> Result<(), Invalid> {
    match op.attr("test.group_forbidden") {
        Some(_) => Err(Invalid::DialectOp { op: op.name().into(), why: "carries `test.group_forbidden` where `func` is loaded".into() }),
        None => Ok(()),
    }
}

/// `custom<CustomOptionalOperand>($x)` (TestOpsSyntax.cpp): `(%x)` where there is one
fn optional_operand_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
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

fn optional_operand_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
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
fn nothing_parse<'a>(_: &Format<'_>, _: &[Elem<'_>], _: &mut Slots<'a>, _: &mut Parser<'a, '_>) -> R<()> {
    Ok(())
}

fn nothing_print(_: &Format<'_>, _: &[Elem<'_>], _: &View<'_, '_>, _: &mut Printer<'_, '_>) -> Result<(), Error> {
    Ok(())
}

/// `custom<OptionalCustomParser>($a)` (TestFormatUtils.cpp): `foo <attr>`, an optional group's
/// anchor
fn foo_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("custom<OptionalCustomParser> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    if p.eat_kw("foo") {
        let a = p.attr()?;
        r.set_attr(field, a);
    }
    Ok(())
}

fn foo_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<OptionalCustomParser> takes 1 argument".into())) };
    let io = |_| Error("write failed".into());
    let a: Option<Attribute<'_>> = v.prop(f.arg_field(arg)?)?.map(|a| a.into_owned());
    if let Some(a) = a {
        write!(p, "foo {a}").map_err(io)?;
    }
    Ok(())
}

fn foo_ahead(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'_, '_>) -> bool {
    p.eat_kw("foo")
}

/// `custom<UsingPropertyInCustom>($p)` (TestFormatUtils.cpp): `[1, 4, 20]`, an `IntArrayProp<I64Prop>`
fn int_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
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

fn int_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<UsingPropertyInCustom> takes 1 argument".into())) };
    let io = |_| Error("write failed".into());
    let values: Vec<String> = match v.prop(f.arg_field(arg)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|s| s.to_string()).collect(),
        _ => Vec::new(),
    };
    write!(p, "[{}]", values.join(", ")).map_err(io)
}

/// An integer, `-` before it or not
fn integer(p: &mut Parser<'_, '_>) -> R<i64> {
    let neg = p.eat("-");
    let n: i64 = p.number()?;
    Ok(if neg { -n } else { n })
}

/// The `i64` of an attribute
fn int_of(a: &Attribute<'_>) -> Result<i64, Error> {
    i64::try_from(a.int()?).map_err(|_| Error("an integer out of range".into()))
}

/// `custom<IntProperty>($p)` (TestFormatUtils.cpp): an `int64_t`
fn int_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("custom<IntProperty> takes 1 argument") };
    let field = f.arg_field(arg).or_else(|e| p.err(e.0))?;
    let n = integer(p)?;
    r.set_attr(field, Attribute::of_int(n.into(), Type::int(64)));
    Ok(())
}

fn int_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("custom<IntProperty> takes 1 argument".into())) };
    let n = v.prop(f.arg_field(arg)?)?.map(|a| int_of(&a)).transpose()?.unwrap_or(0);
    write!(p, "{n}").map_err(|_| Error("write failed".into()))
}

/// `custom<SumProperty>($second, ref($first))` (TestFormatUtils.cpp): `second = first + second`
fn sum_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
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

fn sum_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [second, first] = args else { return Err(Error("custom<SumProperty> takes 2 arguments".into())) };
    let get = |a: &Elem<'_>| -> Result<i64, Error> { v.prop(f.arg_field(a)?)?.map(|a| int_of(&a)).transpose().map(|n| n.unwrap_or(0)) };
    let (n, base) = (get(second)?, get(first)?);
    write!(p, "{n} = {}", n + base).map_err(|_| Error("write failed".into()))
}
