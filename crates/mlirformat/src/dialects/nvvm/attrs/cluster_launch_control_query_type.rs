use crate::mlir;

/// 上游 `ClusterLaunchControlQueryType`：`#nvvm<cluster_launch_control_query_type is_canceled>`
#[mlir::attr(
    "nvvm.cluster_launch_control_query_type",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ClusterLaunchControlQueryType {
    is_canceled,
    get_first_cta_id_x,
    get_first_cta_id_y,
    get_first_cta_id_z,
}
