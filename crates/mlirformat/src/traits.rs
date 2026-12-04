use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

macro_rules! traits {
    ($($t:ident,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[allow(non_camel_case_types)]
        pub enum Trait { $($t),* }
    };
}

#[path = "traits.gen.rs"]
mod table;

pub use table::Trait;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Read,
    Write,
    Allocate,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOn {
    Op,
    Operand(u32),
    Result(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub kind: EffectKind,
    pub on: EffectOn,
    pub resource: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effects {
    Unknown,
    Known(&'static [Effect]),
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpInfo {
    pub name: &'static str,
    pub traits: &'static [Trait],
    pub effects: Effects,
    pub inherent: &'static [&'static str],
}

impl OpInfo {
    #[inline]
    pub fn has(&self, t: Trait) -> bool {
        self.traits.contains(&t)
    }

    /// The terminator MLIR leaves out of the op's region where it is of
    /// `SingleBlockImplicitTerminator`: the `yield` of its dialect (`acc.atomic.capture`'s
    /// `acc.terminator`, as ODS names them)
    pub fn implicit_terminator(&self) -> Option<alloc::string::String> {
        if !self.has(Trait::SingleBlockImplicitTerminator) {
            return None;
        }
        if self.name == "acc.atomic.capture" {
            return Some(alloc::string::String::from("acc.terminator"));
        }
        let (ns, _) = self.name.split_once('.')?;
        Some(alloc::format!("{ns}.yield"))
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpInfos {
    ops: BTreeMap<&'static str, OpInfo>,
    dialects: BTreeSet<&'static str>,
}

impl OpInfos {
    #[inline]
    pub const fn new() -> Self {
        Self { ops: BTreeMap::new(), dialects: BTreeSet::new() }
    }

    pub fn upstream() -> Self {
        let mut infos = Self::new();
        infos.register_upstream_ops();
        for ns in [
            "acc", "affine", "amdgpu", "arith", "arm_neon", "arm_sme", "arm_sve", "async", "bufferization", "builtin", "cf", "complex", "dlti", "emitc", "func", "gpu", "index", "irdl", "linalg", "llvm", "math", "memref", "ml_program", "mpi", "nvgpu", "nvvm", "omp", "pdl", "pdl_interp", "ptr", "quant", "rocdl", "scf", "shape", "shard", "smt", "sparse_tensor", "spirv", "tensor", "tosa", "transform", "ub", "vector", "wasmssa", "x86", "xegpu", "xevm",
        ] {
            infos.dialect(ns);
        }
        infos
    }

    #[inline]
    pub fn insert(&mut self, info: OpInfo) {
        self.ops.insert(info.name, info);
    }

    #[inline]
    pub fn of_dialect(&self, ns: &str) -> Vec<OpInfo> {
        self.ops.values().filter(|i| i.name.split_once('.').is_some_and(|(d, _)| d == ns)).copied().collect()
    }

    #[inline]
    pub fn dialect(&mut self, ns: &'static str) {
        self.dialects.insert(ns);
    }

    #[inline]
    pub fn op_info(&self, name: &str) -> Option<&OpInfo> {
        self.ops.get(name)
    }

    #[inline]
    pub fn knows_dialect(&self, ns: &str) -> bool {
        self.dialects.contains(ns)
    }
}

macro_rules! trait_set {
    ($($(#[$m:meta])* $field:ident),* $(,)?) => {
        /// The traits of an op that take no parameter (ODS `NativeOpTrait`s and the structural
        /// ones), one flag each, as `#[mlir::op(.., traits(..))]` declares them
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub struct TraitSet {
            $($(#[$m])* pub $field: bool,)*
        }

        impl TraitSet {
            /// No trait
            pub const EMPTY: Self = Self { $($field: false,)* };
        }
    };
}

trait_set! {
    affine_scope,
    always_speculatable_impl_trait,
    attr_sized_operand_segments,
    attr_sized_result_segments,
    automatic_allocation_scope,
    conditionally_speculatable,
    constant_expr_op_trait,
    constant_expression_initializer_op_trait,
    constant_like,
    distinct_objects_trait,
    elementwise,
    functional_style_transform_op_trait,
    has_default_dlti_data_layout,
    has_only_graph_region,
    has_parallel_region,
    has_recursive_memory_effects,
    is_commutative,
    is_idempotent,
    is_involution,
    is_isolated_from_above,
    is_terminator,
    linalg_op,
    mem_refs_normalizable,
    navigation_transform_op_trait,
    no_region_arguments,
    no_terminator,
    param_producer_transform_op_trait,
    possible_top_level_transform_op_trait,
    recursively_speculatable_impl_trait,
    report_tracking_listener_failures_op_trait,
    results_are_float_like,
    results_broadcastable_shape,
    return_like,
    same_operands_and_result_element_type,
    same_operands_and_result_rank,
    same_operands_and_result_shape,
    same_operands_and_result_type,
    same_operands_element_type,
    same_operands_shape,
    same_type_operands,
    scalarizable,
    signed_op,
    single_block,
    single_op_matcher_op_trait,
    at_most_one_op_matcher_op_trait,
    stage_with_sort_sparse_op,
    symbol_table,
    tensorizable,
    token_consumer_trait,
    token_producer_trait,
    tosa_elementwise_operator,
    tosa_op,
    tosa_resolvable_shape_operands,
    tosa_shape_operator,
    tosa_shape_operator_with_same_ranks,
    transform_each_op_trait,
    unsigned_op,
    usable_in_spec_constant_op,
    vectorizable,
    x86_intrinsic_op,
}

/// An op struct, named by its spec: a parameter of a trait (`SingleBlockImplicitTerminator<T>`,
/// `HasParent<A, B>`), checked when the op declaring it compiles
pub type OpRef = fn() -> &'static crate::OpSpec;

/// What `#[mlir::op(.., traits(..), effects(..))]` declares of an op: its traits without a
/// parameter, those with one and their parameters, and its memory effects
#[derive(Debug, Clone, Copy)]
pub struct Traits {
    pub set: TraitSet,
    /// `SingleBlockImplicitTerminator<T>`: the terminator the op's regions leave out of the text
    pub implicit_terminator: Option<OpRef>,
    /// `HasParent<A, B, ..>`: the ops this one may be directly inside (empty: any)
    pub parents: &'static [OpRef],
    /// `HasAncestor<A>`: an op this one must be somewhere inside
    pub ancestor: Option<OpRef>,
    /// `AtMostOneChildOf<A, B, ..>`: of these, at most one may be among the op's children
    pub at_most_one_child_of: &'static [OpRef],
    /// `NVVMRequiresSM<..>`: the SM versions the op needs, one of them
    pub requires_sm: &'static [u32],
    pub effects: Effects,
}

impl Traits {
    /// No trait, effects unknown: an op that declares none
    pub const NONE: Self = Self { set: TraitSet::EMPTY, implicit_terminator: None, parents: &[], ancestor: None, at_most_one_child_of: &[], requires_sm: &[], effects: Effects::Unknown };

    /// The name of the implicit terminator, if the op has one
    #[inline]
    pub fn implicit_terminator_name(&self) -> Option<&'static str> {
        self.implicit_terminator.map(|t| t().name)
    }
}

/// The traits of an op struct, written by `#[mlir::op]`
pub trait OpTraits {
    const TRAITS: Traits;
}
