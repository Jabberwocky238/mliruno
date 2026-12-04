//! An op, and the registries that hold them
//!
//! An op is a struct of its attributes and properties ([`Op`]); its operands, results, successors
//! and regions are in the [`SSA`](crate::SSA) that holds it, as the groups its [`OpSpec`]
//! declares. A registry is an enum of every op a program knows ([`Registry`]): which dialects there
//! are and what each op can do is its type, fixed when the program compiles. mlirformat's
//! `#[mlir::dialect]` and `#[mlir::registry]` write them.

use alloc::vec::Vec;
use core::fmt;

use crate::Traits;

/// How many of a group an op has
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    /// Exactly one
    One,
    /// None or one
    Optional,
    /// Any number
    Variadic,
}

impl Arity {
    /// Whether a group of `n` fits
    #[inline]
    pub const fn admits(self, n: usize) -> bool {
        match self {
            Arity::One => n == 1,
            Arity::Optional => n <= 1,
            Arity::Variadic => true,
        }
    }
}

/// A group of an op's operands, results, successors or regions, as ODS declares it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    pub name: &'static str,
    pub arity: Arity,
}

impl Group {
    #[inline]
    pub const fn one(name: &'static str) -> Self {
        Self { name, arity: Arity::One }
    }

    #[inline]
    pub const fn optional(name: &'static str) -> Self {
        Self { name, arity: Arity::Optional }
    }

    #[inline]
    pub const fn variadic(name: &'static str) -> Self {
        Self { name, arity: Arity::Variadic }
    }
}

/// What an op is, the same for each of its values: its name, its groups, its traits and effects
#[derive(Debug, Clone, Copy)]
pub struct OpSpec {
    pub name: &'static str,
    pub operands: &'static [Group],
    pub results: &'static [Group],
    pub successors: &'static [Group],
    pub regions: &'static [Group],
    pub traits: Traits,
}

impl OpSpec {
    /// An op of no group and no trait, its effects unknown
    pub const fn new(name: &'static str) -> Self {
        Self { name, operands: &[], results: &[], successors: &[], regions: &[], traits: Traits::NONE }
    }

    /// The dialect of the op: its name up to the first `.`
    pub fn dialect(&self) -> &'static str {
        self.name.split_once('.').map_or(self.name, |(d, _)| d)
    }
}

/// An op: a struct of its attributes and properties, nothing of the IR around it. Static: a
/// constant and plain methods, never a trait object.
pub trait Op: Clone + PartialEq + fmt::Debug + Send + Sync + Sized {
    const SPEC: &'static OpSpec;
}

/// A registry: an enum of the ops a program knows (a dialect's, or several dialects'), each leaf
/// boxed, so it stays a few machine words however large its ops are. The `O` of `SSA<'a, O>`.
pub trait Registry: Clone + PartialEq + fmt::Debug + Send + Sync + Sized {
    /// The spec of the op it holds
    fn spec(&self) -> &'static OpSpec;

    /// The spec of each op of the set, in the order it declares them
    fn specs() -> Vec<&'static OpSpec>;

    /// The name of the op it holds
    #[inline]
    fn name(&self) -> &'static str {
        self.spec().name
    }

    /// The spec of the op of `name`, if the set has it. It looks through every op: a reader that
    /// asks often keeps an index of [`specs`](Self::specs) of its own.
    fn spec_of(name: &str) -> Option<&'static OpSpec> {
        Self::specs().into_iter().find(|s| s.name == name)
    }
}

/// The registry has op `T`. Code that uses `T` asks for it (`O: Contains<T>`): a registry without
/// `T` does not compile with it.
pub trait Contains<T>: Registry {
    fn from_op(op: T) -> Self;
    fn as_op(&self) -> Option<&T>;
    fn as_op_mut(&mut self) -> Option<&mut T>;
    fn into_op(self) -> Result<T, Self>;
}
