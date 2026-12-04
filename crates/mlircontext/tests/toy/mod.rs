//! A small op set for the tests: dialect `toy` (constants, arithmetic, calls, functions,
//! branches), dialect `other`, a set of both and a dialect of its own (`Mine`), the way a user adds
//! a dialect to upstream's, and a set of `toy` alone (`Small`)

// each test file uses a part of it
#![allow(dead_code)]

use mliruno_macros::{dialect, DialectSet};
use mlircontext::{Group, Op, OpSpec, Str, Traits, TraitSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Const {
    pub value: i64,
}

impl Op for Const {
    const SPEC: &'static OpSpec = &OpSpec { results: &[Group::one("result")], ..OpSpec::new("toy.const") };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::one("lhs"), Group::one("rhs")], results: &[Group::one("result")], ..OpSpec::new("toy.add") };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call<'a> {
    pub callee: Str<'a>,
}

impl Op for Call<'_> {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::variadic("args")], results: &[Group::variadic("results")], ..OpSpec::new("toy.call") };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Func<'a> {
    pub name: Str<'a>,
}

impl Op for Func<'_> {
    const SPEC: &'static OpSpec = &OpSpec {
        regions: &[Group::one("body")],
        traits: Traits { set: TraitSet { is_isolated_from_above: true, ..TraitSet::EMPTY }, ..Traits::NONE },
        ..OpSpec::new("toy.func")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Br;

impl Op for Br {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::variadic("args")], successors: &[Group::one("dest")], ..OpSpec::new("toy.br") };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CondBr;

impl Op for CondBr {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("condition"), Group::variadic("trueArgs"), Group::variadic("falseArgs")],
        successors: &[Group::one("trueDest"), Group::one("falseDest")],
        ..OpSpec::new("toy.cond_br")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ret;

impl Op for Ret {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::variadic("values")], ..OpSpec::new("toy.ret") };
}

#[dialect("toy", ops = [Const, Add, Call<'a>, Func<'a>, Br, CondBr, Ret])]
pub enum ToyDialect<'a> {}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Noop;

impl Op for Noop {
    const SPEC: &'static OpSpec = &OpSpec::new("other.noop");
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Maybe;

impl Op for Maybe {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::optional("x")], ..OpSpec::new("other.maybe") };
}

#[dialect("other", ops = [Noop, Maybe])]
pub enum OtherDialect {}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mark {
    pub tag: u32,
}

impl Op for Mark {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::variadic("values")], ..OpSpec::new("mine.mark") };
}

#[dialect("mine", ops = [Mark])]
pub enum MineDialect {}

/// A user's set: two upstream dialects (a convenience macro writes these variants), and a
/// dialect of its own
#[derive(Debug, Clone, PartialEq, DialectSet)]
pub enum Mine<'a> {
    Toy(ToyDialect<'a>),
    Other(OtherDialect),
    Own(MineDialect),
}

/// Another set, of fewer dialects
#[derive(Debug, Clone, PartialEq, DialectSet)]
pub enum Small<'a> {
    Toy(ToyDialect<'a>),
}
