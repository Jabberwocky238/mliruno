#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.clusterlaunchcontrol.query.cancel`: Query the response of a clusterlaunchcontrol.try.cancel operation
///
/// `clusterlaunchcontrol.query.cancel` queries the response of a
/// `clusterlaunchcontrol.try.cancel` operation specified by operand
/// `try_cancel_response`.
///
/// Operand `query_type` specifies the type of query to perform and can be one
/// of the following:
/// - `is_canceled` : Returns true if the try cancel request succeeded,
/// and false otherwise.
/// - `get_first_cta_id_{x/y/z}` : Returns the x, y, or z coordinate of the
/// first CTA in the canceled cluster. Behaviour is defined only if the try
/// cancel request succeeded.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-clusterlaunchcontrol-query-cancel)
#[mlir::op("nvvm.clusterlaunchcontrol.query.cancel", format = "`query` `=` $query_type `,` $try_cancel_response attr-dict `:` type($res)", results(res), traits(NVVMRequiresSM = [1000]), ods("query_type" = C::Dialect("nvvm.cluster_launch_control_query_type")), kinds(operands = [K::Integer]))]
pub struct ClusterLaunchControlQueryCancelOp<'a> {
    #[slot(try_cancel_response_ty)]
    pub try_cancel_response: ValueId,
    #[attr(dialect = "nvvm<cluster_launch_control_query_type")]
    pub query_type: Attribute<'a>,
    #[dtype(is = i128)]
    pub try_cancel_response_ty: Type<'a>,
    pub res: Type<'a>,
}
