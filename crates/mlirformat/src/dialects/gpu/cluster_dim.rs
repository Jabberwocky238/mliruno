#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the number of cluster identifiers per grid along
/// the x, y, or z `dimension`.
///
/// Example:
///
/// ```mlir
/// %cDimX = gpu.cluster_dim x
/// ```
///
/// If `upper_bound` is set, then executing (a lowering of) this operation in an
/// environment where the clusters per grid is greater than `upper_bound` causes
/// undefined behavior.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op(
    "gpu.cluster_dim",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "dimension" = C::DialectCases(
            "gpu.dim",
            Pick::OneOf(&[
                "x",
                "y",
                "z"
            ])
        ),
        "upper_bound" = C::Index
    ),
    kinds(results = [K::Index])
)]
pub struct ClusterDimOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &ClusterDimOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_dim_doc {
            input: r#"%cDimX = gpu.cluster_dim x
"#,
            custom: r#"module {
  %cluster_dim_x = gpu.cluster_dim x
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "gpu.cluster_dim"() <{dimension = #gpu<dim x>}> : () -> index
}) : () -> ()

"#,
        }
        accept cluster_dim_cover_0 {
            input: r#""builtin.module"() ({
  %0 = "gpu.cluster_dim"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
}) : () -> ()

"#,
            custom: r#"module {
  %cluster_dim_x = gpu.cluster_dim x upper_bound 0
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "gpu.cluster_dim"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
}) : () -> ()

"#,
        }
    }
}
