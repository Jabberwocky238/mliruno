#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.simd`: simd construct
///
/// The simd construct can be applied to a loop to indicate that the loop can be
/// transformed into a SIMD loop (that is, multiple iterations of the loop can
/// be executed concurrently using SIMD instructions).
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```text
/// omp.simd <clauses> {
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
/// When an if clause is present and evaluates to false, the preferred number of
/// iterations to be executed concurrently is one, regardless of whether
/// a simdlen clause is specified.
///
/// The `alignments` attribute additionally specifies alignment of each
/// corresponding aligned operand. Note that `aligned_vars` and `alignments`
/// must contain the same number of elements.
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
/// The optional `nontemporal` attribute specifies variables which have low
/// temporal locality across the iterations where they are accessed.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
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
/// The `safelen` clause specifies that no two concurrent iterations within a
/// SIMD chunk can have a distance in the logical iteration space that is
/// greater than or equal to the value given in the clause.
///
/// When a `simdlen` clause is present, the preferred number of iterations to be
/// executed concurrently is the value provided to the `simdlen` clause.
///
/// Generic form only (directive `custom<AlignedClause>`).
#[mlir::op("omp.simd", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), ods("order" = C::DialectCases("omp.orderkind", Pick::OneOf(&["concurrent"])), "order_mod" = C::DialectCases("omp.order_mod", Pick::OneOf(&["reproducible", "unconstrained"])), "private_needs_barrier" = C::Unit, "reduction_mod" = C::DialectCases("omp.reduction_modifier", Pick::OneOf(&["defaultmod", "inscan", "task"])), "reduction_byref" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }, "safelen" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }, "simdlen" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }))]
pub struct SimdOp<'a> {
    #[slot(aligned_vars_ty)]
    pub aligned_vars: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(linear_vars_ty)]
    pub linear_vars: Vec<ValueId>,
    #[slot(linear_step_vars_ty)]
    pub linear_step_vars: Vec<ValueId>,
    #[slot(nontemporal_vars_ty)]
    pub nontemporal_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    pub alignments: Option<Attribute<'a>>,
    pub linear_var_types: Option<Attribute<'a>>,
    pub linear_modifiers: Option<Attribute<'a>>,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub safelen: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub simdlen: Option<Attribute<'a>>,
    pub region: RegionId,
    pub aligned_vars_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub linear_vars_ty: Vec<Type<'a>>,
    pub linear_step_vars_ty: Vec<Type<'a>>,
    pub nontemporal_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
}
