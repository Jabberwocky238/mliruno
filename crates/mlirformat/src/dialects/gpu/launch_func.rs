use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "gpu.launch_func",
    results(async_token),
    traits(AttrSizedOperandSegments)
)]
pub struct LaunchFunc {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(grid_size_x_ty, name = "gridSizeX")]
    pub grid_size_x: ValueId,
    #[slot(grid_size_x_ty, name = "gridSizeY")]
    pub grid_size_y: ValueId,
    #[slot(grid_size_x_ty, name = "gridSizeZ")]
    pub grid_size_z: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeX")]
    pub block_size_x: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeY")]
    pub block_size_y: ValueId,
    #[slot(grid_size_x_ty, name = "blockSizeZ")]
    pub block_size_z: ValueId,
    #[slot(cluster_size_x_ty, name = "clusterSizeX")]
    pub cluster_size_x: Vec<ValueId>,
    #[slot(cluster_size_y_ty, name = "clusterSizeY")]
    pub cluster_size_y: Vec<ValueId>,
    #[slot(cluster_size_z_ty, name = "clusterSizeZ")]
    pub cluster_size_z: Vec<ValueId>,
    #[slot(dynamic_shared_memory_size_ty, name = "dynamicSharedMemorySize")]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    #[slot(kernel_operands_ty, name = "kernelOperands")]
    pub kernel_operands: Vec<ValueId>,
    #[slot(async_object_ty, name = "asyncObject")]
    pub async_object: Vec<ValueId>,
    pub kernel: Attribute<'static>,
    pub cooperative: bool,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'static>>,
    #[dtype(name = "gridSizeX_ty")]
    pub grid_size_x_ty: Type<'static>,
    #[dtype(name = "clusterSizeX_ty")]
    pub cluster_size_x_ty: Vec<Type<'static>>,
    #[dtype(name = "clusterSizeY_ty")]
    pub cluster_size_y_ty: Vec<Type<'static>>,
    #[dtype(name = "clusterSizeZ_ty")]
    pub cluster_size_z_ty: Vec<Type<'static>>,
    #[dtype(name = "dynamicSharedMemorySize_ty", is = i32)]
    pub dynamic_shared_memory_size_ty: Type<'static>,
    #[dtype(name = "kernelOperands_ty")]
    pub kernel_operands_ty: Vec<Type<'static>>,
    #[dtype(name = "asyncObject_ty")]
    pub async_object_ty: Vec<Type<'static>>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'static>>,
}
