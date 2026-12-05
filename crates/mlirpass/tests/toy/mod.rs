//! A small op set for mlirpass's tests: a module, functions, constants, arithmetic, branches and
//! an op with an effect (dialect `toy`), declared as a user declares a dialect

// each test file uses a part of it
#![allow(dead_code)]

use mlircontext::{Attribute, Contains, OpId, OperationState, Registry, Type, ValueId, SSA, Effect, EffectKind, EffectOn, Effects, Group, Op, OpSpec, Str, TraitSet, Traits};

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
    const SPEC: &'static OpSpec = &OpSpec {
        results: &[Group::one("result")],
        traits: Traits { set: TraitSet { constant_like: true, ..TraitSet::EMPTY }, effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.const")
    };
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("lhs"), Group::one("rhs")],
        results: &[Group::one("result")],
        traits: Traits { set: TraitSet { is_commutative: true, ..TraitSet::EMPTY }, effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.add")
    };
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
    /// Dialect `toy`: its enum (mlirformat's `#[mlir::dialect]` writes one)
    ToyDialect<'a> { Module(Module), Func(Func<'a>), Const(Const), Add(Add), Print(Print), Br(Br), CondBr(CondBr), Ret(Ret) }
}

/// A registry of one dialect (mlirformat's `#[mlir::registry]` writes one), by hand
#[derive(Debug, Clone, PartialEq)]
pub enum Toy<'a> {
    Toy(ToyDialect<'a>),
}

impl<'a> Registry for Toy<'a> {
    fn spec(&self) -> &'static OpSpec {
        match self {
            Self::Toy(d) => d.spec(),
        }
    }

    fn specs() -> Vec<&'static OpSpec> {
        ToyDialect::specs()
    }
}

/// No memory effect of toy's computes its own: each is as declared
impl<'a> mlirformat::MemoryEffectOpInterfaceOps<'a> for Toy<'a> {
    fn visit_memory_effect_op_interface<V: mlirformat::MemoryEffectOpInterfaceVisitor<'a>>(&self, _: V) -> Option<V::Out> {
        None
    }
}

/// Toy has no text of its own, nor properties: its ops are built, run and checked, not read or
/// written
impl<'a> mlirformat::Registry<'a> for Toy<'a> {
    /// Its one dialect: mlirpass's `Rewrites` of it walks this
    type Dialects = (ToyDialect<'a>, ());

    fn format_of(_: &str) -> Option<&'static mlirformat::FormatSpec> {
        None
    }
    fn parse_custom<O: mlirformat::Registry<'a>>(_: &str, _: &mut mlirformat::Parser<'a, '_, O>) -> Option<mlirformat::R<(Self, OperationState<'a>)>> {
        None
    }
    fn from_props(_: &str, _: &mut mlirformat::Fields) -> Option<Result<Self, mlircontext::Error>> {
        None
    }
    fn props(&self) -> Result<Vec<(&'static str, mlirformat::Content)>, mlircontext::Error> {
        Ok(Vec::new())
    }
    fn prop(&self, _: &str) -> Option<Attribute<'a>> {
        None
    }
    fn set_prop(&mut self, _: &str, _: Option<Attribute<'a>>) -> Result<bool, mlircontext::Error> {
        Ok(false)
    }
    fn print<O: mlirformat::Registry<'a>>(&self, _: OpId, _: &mut mlirformat::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        Err(core::fmt::Error)
    }
    fn result_names<O: mlirformat::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId) -> mlirformat::AsmNamed {
        Vec::new()
    }
    fn arg_names<O: mlirformat::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: usize, _: usize) -> mlirformat::AsmNamed {
        Vec::new()
    }
    fn verify<O: mlirformat::Registry<'a>>(&self, _: &mlirformat::VerifyCx<'_, 'a, O>, _: OpId) -> Result<(), mlirformat::Invalid> {
        Ok(())
    }
    fn verify_regions<O: mlirformat::Registry<'a>>(&self, _: &mlirformat::VerifyCx<'_, 'a, O>, _: OpId) -> Result<(), mlirformat::Invalid> {
        Ok(())
    }
    fn verify_type<O: mlirformat::Registry<'a>>(_: &mlirformat::VerifyCx<'_, 'a, O>, _: &Type<'_>) -> Option<Result<(), mlirformat::Invalid>> {
        None
    }
    fn verify_attr<O: mlirformat::Registry<'a>>(_: &mlirformat::VerifyCx<'_, 'a, O>, _: &Attribute<'_>) -> Option<Result<(), mlirformat::Invalid>> {
        None
    }
}

/// Its one dialect (mlirformat's `#[mlir::registry]` writes it)
impl<'a> mlirformat::Embed<ToyDialect<'a>> for Toy<'a> {
    fn from_dialect(d: ToyDialect<'a>) -> Self {
        Self::Toy(d)
    }

    fn as_dialect(&self) -> Option<&ToyDialect<'a>> {
        match self {
            Self::Toy(d) => Some(d),
        }
    }

    fn as_dialect_mut(&mut self) -> Option<&mut ToyDialect<'a>> {
        match self {
            Self::Toy(d) => Some(d),
        }
    }

    fn into_dialect(self) -> Result<ToyDialect<'a>, Self> {
        match self {
            Self::Toy(d) => Ok(d),
        }
    }
}

impl<'a, T> Contains<T> for Toy<'a>
where
    ToyDialect<'a>: Contains<T>,
{
    fn from_op(op: T) -> Self {
        Self::Toy(ToyDialect::from_op(op))
    }

    fn as_op(&self) -> Option<&T> {
        match self {
            Self::Toy(d) => d.as_op(),
        }
    }

    fn as_op_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Toy(d) => d.as_op_mut(),
        }
    }

    fn into_op(self) -> Result<T, Self> {
        match self {
            Self::Toy(d) => d.into_op().map_err(Self::Toy),
        }
    }
}

// ---- mlirpass's side of dialect `toy`, as a dialect's `mod.rs` of mlirpass writes it ----

impl<'a, O: Registry + Contains<Const> + Contains<Add>> mlirpass::DialectRewrites<'a, O> for ToyDialect<'a> {
    type Folds = (Const, (Add, ()));
    type Canonicalizations = <Add as mlirpass::Canonicalize<'a, O>>::Patterns;
    type Constants = ToyConstants;
}

pub fn int<'a>(v: i64) -> Attribute<'a> {
    Attribute::Int { lit: Str::from(v.to_string()), ty: Some(Type::int(64)) }
}

/// `toy.const` folds to its value (it is constant-like)
impl<'a, O: Registry + Contains<Const>> mlirpass::Fold<'a, O> for Const {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: mlirpass::Operands<'_, 'a>) -> mlirpass::FoldResult<'a> {
        ssa.get::<Const>(op).map(|c| mlirpass::Folded::Attr(int(c.value))).into()
    }
}

/// `toy.add` of two constants folds to their sum; `x + 0` to `x`
impl<'a, O: Registry> mlirpass::Fold<'a, O> for Add {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: mlirpass::Operands<'_, 'a>) -> mlirpass::FoldResult<'a> {
        let value = |a: &Option<Attribute<'a>>| a.as_ref().and_then(|a| a.int().ok());
        match (value(&operands[0]), value(&operands[1])) {
            (Some(a), Some(b)) => mlirpass::Folded::Attr(int((a + b) as i64)).into(),
            (_, Some(0)) => mlirpass::Folded::Value(ssa.operand(op, 0)).into(),
            _ => mlirpass::FoldResult::Failed,
        }
    }
}

/// `toy.add` with a constant on the left and none on the right swaps them (as upstream's
/// commutative ops)
pub struct AddConstantRight;

impl<'a, O: Registry + Contains<Add> + Contains<Const>> mlirpass::Pattern<'a, O> for AddConstantRight {
    const NAME: &'static str = "toy-add-constant-right";

    fn matches(op: &O) -> bool {
        Contains::<Add>::as_op(op).is_some()
    }

    fn apply(r: &mut mlirpass::Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (a, b) = (r.ssa().operand(op, 0), r.ssa().operand(op, 1));
        let is_const = |v| r.ssa().defining_op(v).is_some_and(|d| r.get::<Const>(d).is_some());
        if !is_const(a) || is_const(b) {
            return false;
        }
        r.set_operand(op, 0, b);
        r.set_operand(op, 1, a);
        true
    }
}

impl<'a, O: Registry + Contains<Add> + Contains<Const>> mlirpass::Canonicalize<'a, O> for Add {
    type Patterns = (AddConstantRight, ());
}

/// Constants of dialect `toy`
pub struct ToyConstants;

impl<'a, O: Registry + Contains<Const>> mlirpass::Materialize<'a, O> for ToyConstants {
    fn materialize(r: &mut mlirpass::Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let value = i64::try_from(value.int().ok()?).ok()?;
        Some(r.put(Const { value }, OperationState::default().result(ty.clone())))
    }
}
