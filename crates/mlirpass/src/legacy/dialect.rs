//! What a dialect gives passes besides its ops' interfaces: folding, constants, canonical
//! patterns, bufferization and inlining (`DialectInlinerInterface`).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

use mlirformat::interfaces::{Context, Implementations, Interface};
use mlirformat::{Attribute, Type};

use crate::{BlockId, Body, InsertPoint, OpId, RegionId, Rewriter, ValueId};

/// The IR mlirpass gives the op interfaces of `mlirformat::interfaces`: a [`Body`], and a
/// [`Rewriter`] where a method builds. The interfaces mlirpass implements are `I<'a, BodyCx>`.
pub struct BodyCx;

impl Context for BodyCx {
    type Ir<'a> = Body<'a>;
    type Builder<'r, 'a: 'r> = Rewriter<'r, 'a>;
    type DataLayout = crate::DataLayout;
    type Patterns = crate::PatternSet;
    type ConversionPatterns<'a> = crate::ConversionPatterns<'a>;
    type TypeConverter<'a> = crate::TypeConverter<'a>;
    type ConversionTarget<'a> = crate::ConversionTarget<'a>;
}

/// The dialects, the interfaces each op struct implements, and the registries crates above
/// keep here (`extension`): what a pass reaches through its body's `Ctx`.
#[derive(Default)]
pub struct Interfaces<'i> {
    dialects: Vec<&'i dyn Dialect>,
    pub implementations: Implementations,
    extensions: Vec<Box<dyn Any + Send + Sync>>,
}

impl<'i> Interfaces<'i> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds dialect `d`, and the interfaces its op structs implement
    pub fn register(&mut self, d: &'i dyn Dialect) -> &mut Self {
        self.dialects.push(d);
        d.implement(&mut self.implementations);
        self
    }

    pub fn iter(&self) -> impl Iterator<Item = &'i dyn Dialect> + '_ {
        self.dialects.iter().copied()
    }

    /// The dialect of the op named `name`
    pub fn of(&self, name: &str) -> Option<&'i dyn Dialect> {
        let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
        self.dialects.iter().copied().find(|d| d.namespace() == ns)
    }

    /// The registry of type `T` a crate above keeps here (mlirllvm's lowerings into llvm), if one
    /// was made.
    pub fn extension<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.extensions.iter().find_map(|e| e.downcast_ref::<T>())
    }

    /// The registry of type `T`, made from its `Default` the first time.
    pub fn extension_mut<T: Any + Send + Sync + Default>(&mut self) -> &mut T {
        let at = match self.extensions.iter().position(|e| e.is::<T>()) {
            Some(at) => at,
            None => {
                self.extensions.push(Box::new(T::default()));
                self.extensions.len() - 1
            }
        };
        self.extensions[at].downcast_mut::<T>().expect("an extension of its own type")
    }
}

impl<'a> Body<'a> {
    /// The dialect of `op`
    pub fn dialect(&self, op: OpId) -> Option<&dyn Dialect> {
        self.ctx.interfaces.of(self[op].name())
    }

    /// `op` as the interface `I`, if its struct implements it:
    /// `body.iface::<dyn BranchOpInterface<'static, BodyCx>>(op)`
    pub fn iface<I: Interface + ?Sized>(&self, op: OpId) -> Option<&I::Dyn<'a>> {
        self.ctx.interfaces.implementations.cast::<I>(&*self[op].op)
    }

    /// Whether `a` and `b` are ops of the same struct
    pub fn same_kind(&self, a: OpId, b: OpId) -> bool {
        self[a].op.type_key() == self[b].op.type_key()
    }

    /// Whether `op`'s struct implements the interface `I`
    pub fn implements<I: Interface + ?Sized>(&self, op: OpId) -> bool {
        self.ctx.interfaces.implementations.implements::<I>(self[op].op.type_key())
    }
}

impl<'a> crate::Rewriter<'_, 'a> {
    /// Runs `f` on `op` as the interface `I` with the rewriter, for an interface method that
    /// builds: `op`'s struct is copied, so `f` may change the body
    pub fn with_iface<I: Interface + ?Sized, R>(&mut self, op: OpId, f: impl FnOnce(&I::Dyn<'a>, &mut Self) -> R) -> Option<R> {
        let interfaces = self.body.ctx.interfaces;
        let o = self.body[op].op.clone_box();
        let i = interfaces.implementations.cast::<I>(&*o)?;
        Some(f(i, self))
    }
}

pub trait Dialect: Sync {
    fn namespace(&self) -> &str;

    /// Registers the interfaces its op structs implement (with `mlirformat::implement!`)
    fn implement(&self, _: &mut Implementations) {}

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        b[op].get("value")
    }

    /// The constant op of `value` and type `ty` this dialect makes
    fn materialize<'a>(&self, _: &Attribute<'a>, _: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        None
    }

    fn canonicalization_patterns(&self, _: &mut crate::PatternSet) {}

    /// Whether the type `t` of this dialect may be a memref's element (its type implements
    /// `MemRefElementTypeInterface`)
    fn memref_element(&self, _: &mlirformat::Extended<'_>) -> bool {
        false
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, _name: &str) -> Option<&dyn crate::Bufferizable> {
        None
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        None
    }

    /// What inferring the integer ranges of op `op` of this dialect, its operands' ranges being
    /// `args`, does to the op itself: an `inferResultRanges` that changes its op
    /// (`TestReflectBoundsOp`'s records the ranges as its attributes)
    fn int_ranges_inferred<'a>(&self, _: &mut Body<'a>, _op: OpId, _args: &[mlirformat::interfaces::types::IntegerValueRange]) {}
}

pub trait DialectInliner: Sync {
    fn legal_call(&self, _: &Body<'_>, _call: OpId, _callable: OpId) -> bool {
        false
    }

    fn legal_region(&self, _: &Body<'_>, _dest: RegionId) -> bool {
        false
    }

    fn legal_op(&self, _: &Body<'_>, _op: OpId) -> bool {
        false
    }

    fn analyze_recursively(&self, _: &Body<'_>, _op: OpId) -> bool {
        true
    }

    fn branch_terminator(&self, _: &mut Body<'_>, _op: OpId, _dest: BlockId) {}

    fn replace_with_terminator(&self, _: &mut Body<'_>, _op: OpId, _results: &[ValueId]) {}

    fn call_conversion<'a>(&self, _: &mut Body<'a>, _input: ValueId, _ty: &Type<'a>, _at: InsertPoint, _loc: Option<mlirformat::Str<'a>>) -> Option<OpId> {
        None
    }

    fn handle_value<'a>(&self, _: &mut Body<'a>, _call: OpId, value: ValueId, _attrs: Option<&Attribute<'a>>, _result: bool, _at: InsertPoint) -> ValueId {
        value
    }

    fn process_inlined(&self, _: &mut Body<'_>, _call: OpId, _blocks: &[BlockId]) {}
}

pub struct InlineAll {
    pub calls: bool,
    pub regions: bool,
}

impl DialectInliner for InlineAll {
    fn legal_call(&self, _: &Body<'_>, _: OpId, _: OpId) -> bool {
        self.calls
    }

    fn legal_region(&self, _: &Body<'_>, _: RegionId) -> bool {
        self.regions
    }

    fn legal_op(&self, _: &Body<'_>, _: OpId) -> bool {
        true
    }
}
