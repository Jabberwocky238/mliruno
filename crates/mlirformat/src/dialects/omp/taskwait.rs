#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskwait`: taskwait construct
///
/// The taskwait construct specifies a wait on the completion of child tasks
/// of the current task.
///
/// The `depend_kinds` and `depend_vars` arguments are variadic lists of values
/// that specify the dependencies of this particular task in relation to other
/// tasks.
///
/// The `depend_iterated_kinds` and `depend_iterated` arguments are variadic
/// lists of iterator-produced handles (from `omp.iterator`) that specify
/// dependencies expanded at runtime via an iterator modifier.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
#[mlir::op("omp.taskwait", format = "oilist( `depend` `(` custom<DependVarList>($depend_vars, type($depend_vars), $depend_kinds, $depend_iterated, type($depend_iterated), $depend_iterated_kinds) `)` | `nowait` $nowait ) attr-dict", traits(AttrSizedOperandSegments), ods("nowait" = C::Unit))]
pub struct TaskwaitOp<'a> {
    #[slot(depend_vars_ty)]
    pub depend_vars: Vec<ValueId>,
    #[slot(depend_iterated_ty)]
    pub depend_iterated: Vec<ValueId>,
    pub depend_kinds: Option<Attribute<'a>>,
    pub depend_iterated_kinds: Option<Attribute<'a>>,
    pub nowait: bool,
    pub depend_vars_ty: Vec<Type<'a>>,
    pub depend_iterated_ty: Vec<Type<'a>>,
}
