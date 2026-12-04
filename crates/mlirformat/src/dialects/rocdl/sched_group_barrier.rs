#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a scheduling group barrier. The first parameter uses the same
/// scheduling group mask values as `rocdl.sched.barrier`.
///
/// Example:
/// ```mlir
/// // Schedule group barrier with mask, size, and group id.
/// rocdl.sched.group.barrier mfma_wmma, 1, 0
/// ```
#[mlir::op(
    "rocdl.sched.group.barrier",
    format = "$mask `,` $size `,` $groupId attr-dict",
    ods(
        "mask" = C::Dialect("rocdl.sched_group_mask"),
        "size" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "groupId" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct SchedGroupBarrier<'a> {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attribute<'a>,
    #[attr(int = "i32")]
    pub size: Attribute<'a>,
    #[attr(name = "groupId", int = "i32")]
    pub group_id: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sched_group_barrier_doc {
            input: r#"// Schedule group barrier with mask, size, and group id.
rocdl.sched.group.barrier mfma_wmma, 1, 0
"#,
            custom: r#"module {
  rocdl.sched.group.barrier mfma_wmma, 1, 0
}

"#,
            generic: r#""builtin.module"() ({
  "rocdl.sched.group.barrier"() <{groupId = 0 : i32, mask = #rocdl<sched_group_mask mfma_wmma>, size = 1 : i32}> : () -> ()
}) : () -> ()

"#,
        }
    }
}
