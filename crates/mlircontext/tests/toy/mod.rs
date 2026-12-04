//! A small op set for the tests: dialect `toy` (constants, arithmetic, calls, functions,
//! branches), dialect `other`, a set of both and a dialect of its own (`Mine`), the way a user adds
//! a dialect to upstream's, and a set of `toy` alone (`Small`)

// each test file uses a part of it
#![allow(dead_code)]

use mlircontext::{Contains, Group, Registry, Op, OpSpec, Str, Traits, TraitSet};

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

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mark {
    pub tag: u32,
}

impl Op for Mark {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::variadic("values")], ..OpSpec::new("mine.mark") };
}

/// A registry by hand (mlirformat's `#[mlir::dialect]` / `#[mlir::registry]` write them): the enum,
/// `Registry`, and `Contains` for each op. `registry!` writes plain impls (no proc macro in it).
macro_rules! registry {
    ($(#[$m:meta])* $name:ident<$lt:lifetime> { $($v:ident($t:ty)),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, PartialEq)]
        pub enum $name<$lt> { $($v(Box<$t>),)* }

        impl<$lt> Registry for $name<$lt> {
            fn spec(&self) -> &'static OpSpec {
                match self { $(Self::$v(_) => <$t as Op>::SPEC,)* }
            }

            fn specs() -> Vec<&'static OpSpec> {
                vec![$(<$t as Op>::SPEC),*]
            }
        }

        $(
            #[allow(unreachable_patterns)]
            impl<$lt> Contains<$t> for $name<$lt> {
                fn from_op(op: $t) -> Self { Self::$v(Box::new(op)) }
                fn as_op(&self) -> Option<&$t> { match self { Self::$v(x) => Some(x), _ => None } }
                fn as_op_mut(&mut self) -> Option<&mut $t> { match self { Self::$v(x) => Some(x), _ => None } }
                fn into_op(self) -> Result<$t, Self> { match self { Self::$v(x) => Ok(*x), other => Err(other) } }
            }
        )*
    };
}

registry! {
    /// A user's registry: dialects `toy`, `other` and one of its own (`mine`)
    Mine<'a> {
        Const(Const), Add(Add), Call(Call<'a>), Func(Func<'a>), Br(Br), CondBr(CondBr), Ret(Ret),
        Noop(Noop), Maybe(Maybe),
        Mark(Mark),
    }
}

registry! {
    /// Another registry, of fewer ops (`toy` alone)
    Small<'a> {
        Const(Const), Add(Add), Call(Call<'a>), Func(Func<'a>), Br(Br), CondBr(CondBr), Ret(Ret),
    }
}
