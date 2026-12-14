use super::*;

/// Query the response of a clusterlaunchcontrol.try.cancel operation
#[mlir::op(
    "nvvm.clusterlaunchcontrol.query.cancel",
    format = "`query` `=` $query_type `,` $try_cancel_response attr-dict `:` type($res)",
    traits(I128(try_cancel_response), AnyTypeOf<(I1, I32)>(res), QueryCancel(query_type, res))
)]
pub struct ClusterLaunchControlQueryCancelOp {
    #[attr(dialect = "nvvm<cluster_launch_control_query_type")]
    pub query_type: Attribute<'static>,
    #[dtype(is = i128)]
    pub try_cancel_response: ValueId,
    pub res: Type<'static>,
}
