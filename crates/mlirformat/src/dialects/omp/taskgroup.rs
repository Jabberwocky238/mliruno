#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskgroup`: taskgroup construct
///
/// The taskgroup construct specifies a wait on completion of child tasks of the
/// current task and their descendent tasks.
///
/// When a thread encounters a taskgroup construct, it starts executing the
/// region. All child tasks generated in the taskgroup region and all of their
/// descendants that bind to the same parallel region as the taskgroup region
/// are part of the taskgroup set associated with the taskgroup region. There is
/// an implicit task scheduling point at the end of the taskgroup region. The
/// current task is suspended at the task scheduling point until all tasks in
/// the taskgroup set complete execution.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `task_reduction` clause specifies a reduction among tasks. For each list
/// item, the number of copies is unspecified. Any copies associated with the
/// reduction are initialized before they are accessed by the tasks
/// participating in the reduction. After the end of the region, the original
/// list item contains the result of the reduction. Similarly to the `reduction`
/// clause, accumulator variables must be passed in `task_reduction_vars`,
/// symbols referring to reduction declarations in the `task_reduction_syms`
/// attribute, and whether the reduction variable should be passed into the
/// reduction region by value or by reference in `task_reduction_byref`.
///
/// Generic form only (directive `custom<TaskReductionRegion>`).
#[mlir::op("omp.taskgroup", traits(AttrSizedOperandSegments, AutomaticAllocationScope), ods("task_reduction_byref" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }))]
pub struct TaskgroupOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(task_reduction_vars_ty)]
    pub task_reduction_vars: Vec<ValueId>,
    #[attr(dense = "i1")]
    pub task_reduction_byref: Option<Attribute<'a>>,
    pub task_reduction_syms: Option<Attribute<'a>>,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub task_reduction_vars_ty: Vec<Type<'a>>,
}
