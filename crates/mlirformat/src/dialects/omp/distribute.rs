#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.distribute`: distribute construct
///
/// The distribute construct specifies that the iterations of one or more loops
/// (optionally specified using collapse clause) will be executed by the
/// initial teams in the context of their implicit tasks. The loops that the
/// distribute op is associated with starts with the outermost loop enclosed by
/// the distribute op region and going down the loop nest toward the innermost
/// loop. The iterations are distributed across the initial threads of all
/// initial teams that execute the teams region to which the distribute region
/// binds.
///
/// The distribute loop construct specifies that the iterations of the loop(s)
/// will be executed in parallel by threads in the current context. These
/// iterations are spread across threads that already exist in the enclosing
/// region.
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```mlir
/// omp.distribute <clauses> {
///   omp.loop_nest (%i1, %i2) : index = (%c0, %c0) to (%c10, %c10) step (%c1, %c1) {
///     %a = load %arrA[%i1, %i2] : memref<?x?xf32>
///     %b = load %arrB[%i1, %i2] : memref<?x?xf32>
///     %sum = arith.addf %a, %b : f32
///     store %sum, %arrC[%i1, %i2] : memref<?x?xf32>
///     omp.yield
///   }
/// }
/// ```
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `dist_schedule_static` attribute specifies the schedule for this loop,
/// determining how the loop is distributed across the various teams. The
/// optional `dist_schedule_chunk_size` associated with this determines further
/// controls this distribution.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
/// Generic form only (directive `custom<OrderClause>`).
#[mlir::op("omp.distribute", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), ods("dist_schedule_static" = C::Unit, "order" = C::DialectCases("omp.orderkind", Pick::OneOf(&["concurrent"])), "order_mod" = C::DialectCases("omp.order_mod", Pick::OneOf(&["reproducible", "unconstrained"])), "private_needs_barrier" = C::Unit))]
pub struct DistributeOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(dist_schedule_chunk_size_ty)]
    pub dist_schedule_chunk_size: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    pub dist_schedule_static: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub dist_schedule_chunk_size_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
}
