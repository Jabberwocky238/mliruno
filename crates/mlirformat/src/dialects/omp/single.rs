#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.single`: single directive
///
/// The single construct specifies that the associated structured block is
/// executed by only one of the threads in the team (not necessarily the
/// master thread), in the context of its implicit task. The other threads
/// in the team, which do not execute the block, wait at an implicit barrier
/// at the end of the single construct.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// If `copyprivate` variables and functions are specified, then each thread
/// variable is updated with the variable value of the thread that executed
/// the single region, using the specified copy functions.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
///
/// Generic form only (directive `custom<Copyprivate>`).
#[mlir::op("omp.single", traits(AttrSizedOperandSegments), ods("nowait" = C::Unit, "private_needs_barrier" = C::Unit))]
pub struct SingleOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(copyprivate_vars_ty)]
    pub copyprivate_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    pub copyprivate_syms: Option<Attribute<'a>>,
    pub nowait: bool,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub copyprivate_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
}
