//! A small op set for mlirpass's tests: a module, functions, constants, arithmetic, branches and
//! an op with an effect (dialect `toy`), declared as a user declares a dialect

// each test file uses a part of it
#![allow(dead_code)]

use mlircontext::{Contains, Registry, Effect, EffectKind, EffectOn, Effects, Group, Op, OpSpec, Str, TraitSet, Traits};

const PURE: Traits = Traits { effects: Effects::Known(&[]), ..Traits::NONE };

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Module;

impl Op for Module {
    const SPEC: &'static OpSpec = &OpSpec {
        regions: &[Group::one("body")],
        traits: Traits { set: TraitSet { is_isolated_from_above: true, no_terminator: true, symbol_table: true, ..TraitSet::EMPTY }, ..Traits::NONE },
        ..OpSpec::new("toy.module")
    };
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

#[derive(Debug, Clone, PartialEq)]
pub struct Const {
    pub value: i64,
}

impl Op for Const {
    const SPEC: &'static OpSpec = &OpSpec { results: &[Group::one("result")], traits: PURE, ..OpSpec::new("toy.const") };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec = &OpSpec { operands: &[Group::one("lhs"), Group::one("rhs")], results: &[Group::one("result")], traits: PURE, ..OpSpec::new("toy.add") };
}

/// Writes its operand somewhere: never dead
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Print;

impl Op for Print {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("value")],
        traits: Traits { effects: Effects::Known(&[Effect { kind: EffectKind::Write, on: EffectOn::Op, resource: "stdout" }]), ..Traits::NONE },
        ..OpSpec::new("toy.print")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Br;

impl Op for Br {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::variadic("args")],
        successors: &[Group::one("dest")],
        traits: Traits { set: TraitSet { is_terminator: true, ..TraitSet::EMPTY }, effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.br")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CondBr;

impl Op for CondBr {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("condition")],
        successors: &[Group::one("trueDest"), Group::one("falseDest")],
        traits: Traits { set: TraitSet { is_terminator: true, ..TraitSet::EMPTY }, effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.cond_br")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ret;

impl Op for Ret {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::variadic("values")],
        traits: Traits { set: TraitSet { is_terminator: true, return_like: true, ..TraitSet::EMPTY }, effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.ret")
    };
}

/// The registry by hand (mlirformat's `#[mlir::dialect]` / `#[mlir::registry]` write it): the enum,
/// `Registry`, and `Contains` for each op. `registry!` writes plain impls, no proc macro in it.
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
    /// Dialect `toy` alone
    Toy<'a> { Module(Module), Func(Func<'a>), Const(Const), Add(Add), Print(Print), Br(Br), CondBr(CondBr), Ret(Ret) }
}
