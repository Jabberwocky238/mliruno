#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.barrier`: Synchronizes work items within an execution scope.
///
/// The `barrier` op synchronizes work items within the specified execution
/// scope. By default, the scope is `workgroup`, synchronizing all work items
/// in a workgroup.
///
/// ```mlir
/// // Synchronize all work items in the workgroup, making all prior
/// // memory accesses visible.
/// gpu.barrier
/// ```
///
/// waits until all work items in the workgroup have reached the operation
/// and all memory accesses made by these work items prior to the op are
/// visible to all work items in the workgroup. Data hazards between work items
/// accessing the same memory can be avoided by synchronizing work items
/// in-between these accesses.
///
/// The `scope` attribute controls the execution scope of the barrier:
///
/// ```mlir
/// // Synchronize within a subgroup (warp/wavefront).
/// gpu.barrier scope <subgroup>
/// // Synchronize within a cluster.
/// gpu.barrier scope <cluster>
/// ```
///
/// A `named` barrier allows synchronizing a specific subset of subgroups
/// that have been associated with a named barrier handle. Named barriers
/// require workgroup scope.
///
/// ```mlir
/// // Initialize a named barrier for 4 participating members.
/// %nb = gpu.initialize_named_barrier %c4 : i32 -> !gpu.named_barrier
/// // Wait on the named barrier.
/// gpu.barrier named(%nb : !gpu.named_barrier)
/// ```
///
/// If the `memfence` attribute is specified, the set of memory accesses that
/// must be completed after the barrier resolves is limited to only those
/// accesses that read from or write to the specified address spaces. In
/// particular, specifying `memfence []` creates a barrier that is not required
/// to affect the visibility of any memory operations and is purely used for
/// synchronizing work items.
///
/// ```mlir
/// // Only workgroup address space accesses required to be visible.
/// gpu.barrier memfence [#gpu.address_space<workgroup>]
/// // No memory accesses required to be visible.
/// gpu.barrier memfence []
/// // All memory accesses required to be visible.
/// gpu.barrier
/// ```
///
/// The three clauses can be combined in any order, but not all combinations may
/// be supported on a given target:
///
/// ```mlir
/// // Named barrier with a workgroup-only memory fence.
/// gpu.barrier named(%nb : !gpu.named_barrier) memfence [#gpu.address_space<workgroup>]
/// // Subgroup barrier with a global fence.
/// gpu.barrier memfence [#gpu.address_space<global>] scope <subgroup>
/// ```
///
/// Once one thread of execution in a given scope (say, thread in a workgroup)
/// has executed a particular dynamic instance of `gpu.barrier`, all other threads
/// in that scope are required to execute the same dynamic instance of `gpu.barrier`
/// before any thread executes any other instance of it. That is, you cannot, for
/// example, have the two subgroups of a workgroup arrive at `gpu.barrier` ops in
/// different branches of an if statement and have this work.
#[mlir::op("gpu.barrier", format = "oilist( `named` `(` $named_barrier `:` type($named_barrier) `)` | `memfence` $address_spaces | `scope` $scope ) attr-dict", ods("scope" = C::Dialect("gpu.barrier_scope")))]
pub struct BarrierOp<'a> {
    #[slot(named_barrier_ty)]
    pub named_barrier: Vec<ValueId>,
    pub address_spaces: Option<Attribute<'a>>,
    #[attr(dialect = "gpu.barrier_scope", default = "<workgroup>")]
    pub scope: Option<Attribute<'a>>,
    pub named_barrier_ty: Vec<Type<'a>>,
}
