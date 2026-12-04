#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.wsloop`: worksharing-loop construct
///
/// The worksharing-loop construct specifies that the iterations of the loop(s)
/// will be executed in parallel by threads in the current context. These
/// iterations are spread across threads that already exist in the enclosing
/// parallel region.
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```text
/// omp.wsloop <clauses> {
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
/// The `linear_step_vars` operand additionally specifies the step for each
/// associated linear operand. Note that the `linear_vars` and
/// `linear_step_vars` variadic lists should contain the same number of
/// elements.
///
/// The `linear_modifiers` attribute optionally specifies a per-variable
/// linear-modifier: `val`, `ref`, or `uval`. When omitted, the default
/// modifier is determined by the language semantics.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
/// The optional `ordered` attribute specifies how many loops are associated
/// with the worksharing-loop construct. The value of zero refers to the ordered
/// clause specified without parameter.
///
/// Reductions can be performed by specifying the reduction modifer
/// (`default`, `inscan` or `task`) in `reduction_mod`, reduction accumulator
/// variables in `reduction_vars`, symbols referring to reduction declarations
/// in the `reduction_syms` attribute, and whether the reduction variable
/// should be passed into the reduction region by value or by reference in
/// `reduction_byref`. Each reduction is identified by the accumulator it uses
/// and accumulators must not be repeated in the same reduction. A private
/// variable corresponding to the accumulator is used in place of the
/// accumulator inside the body of the operation. The reduction declaration
/// specifies how to combine the values from each iteration, section, team,
/// thread or simd lane defined by the operation's region into the final value,
/// which is available in the accumulator after they all complete.
///
/// The optional `schedule_kind` attribute specifies the loop schedule for this
/// loop, determining how the loop is distributed across the parallel threads.
/// The optional `schedule_chunk` associated with this determines further
/// controls this distribution.
///
/// Generic form only (directive `custom<LinearClause>`).
#[mlir::op("omp.wsloop", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), ods("nowait" = C::Unit, "order" = C::DialectCases("omp.orderkind", Pick::OneOf(&["concurrent"])), "order_mod" = C::DialectCases("omp.order_mod", Pick::OneOf(&["reproducible", "unconstrained"])), "private_needs_barrier" = C::Unit, "reduction_mod" = C::DialectCases("omp.reduction_modifier", Pick::OneOf(&["defaultmod", "inscan", "task"])), "reduction_byref" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }, "schedule_kind" = C::DialectCases("omp.schedulekind", Pick::OneOf(&["static", "dynamic", "guided", "auto", "runtime", "distribute"])), "schedule_mod" = C::DialectCases("omp.sched_mod", Pick::OneOf(&["none", "monotonic", "nonmonotonic", "simd"])), "schedule_simd" = C::Unit))]
pub struct WsloopOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(linear_vars_ty)]
    pub linear_vars: Vec<ValueId>,
    #[slot(linear_step_vars_ty)]
    pub linear_step_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    #[slot(schedule_chunk_ty)]
    pub schedule_chunk: Vec<ValueId>,
    pub linear_var_types: Option<Attribute<'a>>,
    pub linear_modifiers: Option<Attribute<'a>>,
    pub nowait: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub ordered: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    #[attr(dialect = "omp<schedulekind")]
    pub schedule_kind: Option<Attribute<'a>>,
    #[attr(dialect = "omp<sched_mod")]
    pub schedule_mod: Option<Attribute<'a>>,
    pub schedule_simd: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub linear_vars_ty: Vec<Type<'a>>,
    pub linear_step_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
    pub schedule_chunk_ty: Vec<Type<'a>>,
}
