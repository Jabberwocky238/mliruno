#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "gpu.launch_func",
    custom,
    results(async_token),
    traits(AttrSizedOperandSegments),
    ods(
        "kernel" = C::SymbolRef,
        "cooperative" = C::Unit
    ),
    types(
        "gridSizeX" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "gridSizeY" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "gridSizeZ" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "blockSizeX" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "blockSizeY" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "blockSizeZ" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "clusterSizeX" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "clusterSizeY" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "clusterSizeZ" = Tp::Or(&[
            Tp::Index,
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "dynamicSharedMemorySize" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "kernelOperands" = Tp::Not(&Tp::Token),
        "asyncObject" = Tp::Not(&Tp::Token)
    ),
    matches("all of {gridSizeX, gridSizeY, gridSizeZ, blockSizeX, blockSizeY, blockSizeZ} have same type" = Same(
        What::Type,
        &[
            "gridSizeX",
            "gridSizeY",
            "gridSizeZ",
            "blockSizeX",
            "blockSizeY",
            "blockSizeZ"
        ]
    ))
)]
pub struct LaunchFunc<'a> {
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
    pub kernel: Attribute<'a>,
    pub cooperative: bool,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'a>>,
    #[dtype(name = "gridSizeX_ty")]
    pub grid_size_x_ty: Type<'a>,
    #[dtype(name = "clusterSizeX_ty")]
    pub cluster_size_x_ty: Vec<Type<'a>>,
    #[dtype(name = "clusterSizeY_ty")]
    pub cluster_size_y_ty: Vec<Type<'a>>,
    #[dtype(name = "clusterSizeZ_ty")]
    pub cluster_size_z_ty: Vec<Type<'a>>,
    #[dtype(name = "dynamicSharedMemorySize_ty", is = i32)]
    pub dynamic_shared_memory_size_ty: Type<'a>,
    #[dtype(name = "kernelOperands_ty")]
    pub kernel_operands_ty: Vec<Type<'a>>,
    #[dtype(name = "asyncObject_ty")]
    pub async_object_ty: Vec<Type<'a>>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'a>>,
}

impl<'a> LaunchFunc<'a> {
    #[inline]
    pub(super) fn token() -> Type<'a> {
        Type::Extended(alloc::boxed::Box::new(crate::Extended { name: "gpu.async.token".into(), body: None, params: Vec::new() }))
    }

    pub(super) fn triple<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<[ValueId; 3]> {
        p.expect("(")?;
        let x = p.value()?;
        p.expect(",")?;
        let y = p.value()?;
        p.expect(",")?;
        let z = p.value()?;
        p.expect(")")?;
        Ok([x, y, z])
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for LaunchFunc<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let clusters = [&self.cluster_size_x, &self.cluster_size_y, &self.cluster_size_z];
        let regular = clusters.iter().all(|c| c.len() == clusters[0].len() && c.len() <= 1)
            && self.async_object.len() <= 1
            && self.dynamic_shared_memory_size.len() <= 1
            && [&self.cluster_size_x_ty, &self.cluster_size_y_ty, &self.cluster_size_z_ty].iter().all(|t| t.iter().all(|t| *t == self.grid_size_x_ty));
        if !regular {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        if !self.async_token.is_empty() {
            p.write_str("async")?;
        }
        let ids = p.ids();
        if !self.async_dependencies.is_empty() {
            write!(p, "{}[{}]", if self.async_token.is_empty() { "" } else { " " }, ids.vs(&self.async_dependencies, ", "))?;
        }
        if let (Some(o), Some(t)) = (self.async_object.first(), self.async_object_ty.first()) {
            write!(p, "<{} : {t}>", ids.v(*o))?;
        }
        write!(p, " {}", self.kernel)?;
        if let [x] = self.cluster_size_x.as_slice() {
            write!(p, " clusters in ({}, {}, {})", ids.v(*x), ids.v(self.cluster_size_y[0]), ids.v(self.cluster_size_z[0]))?;
        }
        write!(p, " blocks in ({}, {}, {})", ids.v(self.grid_size_x), ids.v(self.grid_size_y), ids.v(self.grid_size_z))?;
        write!(p, " threads in ({}, {}, {})", ids.v(self.block_size_x), ids.v(self.block_size_y), ids.v(self.block_size_z))?;
        p.write_char(' ')?;
        if self.grid_size_x_ty != Type::Index {
            write!(p, ": {}", self.grid_size_x_ty)?;
        }
        if let [s] = self.dynamic_shared_memory_size.as_slice() {
            write!(p, " dynamic_shared_memory_size {}", ids.v(*s))?;
        }
        if self.cooperative {
            p.write_str(" cooperative")?;
        }
        p.write_char(' ')?;
        if !self.kernel_operands.is_empty() {
            p.write_str("args(")?;
            for (i, (v, t)) in self.kernel_operands.iter().zip(&self.kernel_operands_ty).enumerate() {
                write!(p, "{}{} : {t}", if i > 0 { ", " } else { "" }, ids.v(*v))?;
            }
            p.write_char(')')?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for LaunchFunc<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for LaunchFunc<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let async_token = if p.eat_kw("async") { vec![LaunchFunc::token()] } else { Vec::new() };
        let async_dependencies = if p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
        let (mut async_object, mut async_object_ty) = (Vec::new(), Vec::new());
        if p.eat("<") {
            async_object.push(p.value()?);
            p.expect(":")?;
            async_object_ty.push(p.ty()?);
            p.expect(">")?;
        }
        let kernel = p.attr()?;
        let clusters = if p.eat_kw("clusters") {
            p.expect_lit("in")?;
            Some(LaunchFunc::triple(p)?)
        } else {
            None
        };
        p.expect_lit("blocks")?;
        p.expect_lit("in")?;
        let [grid_size_x, grid_size_y, grid_size_z] = LaunchFunc::triple(p)?;
        p.expect_lit("threads")?;
        p.expect_lit("in")?;
        let [block_size_x, block_size_y, block_size_z] = LaunchFunc::triple(p)?;
        let grid_size_x_ty = if p.eat(":") { p.ty()? } else { Type::Index };
        let dynamic_shared_memory_size = if p.eat_kw("dynamic_shared_memory_size") { vec![p.value()?] } else { Vec::new() };
        let cooperative = p.eat_kw("cooperative");
        let (mut kernel_operands, mut kernel_operands_ty) = (Vec::new(), Vec::new());
        if p.eat_kw("args") {
            p.expect("(")?;
            for (v, t) in p.list(")", |p| {
                let v = p.value()?;
                p.expect(":")?;
                Ok((v, p.ty()?))
            })? {
                kernel_operands.push(v);
                kernel_operands_ty.push(t);
            }
        }
        let attrs = p.opt_dict()?;
        let cluster_ty = if clusters.is_some() { vec![grid_size_x_ty.clone()] } else { Vec::new() };
        let [cluster_size_x, cluster_size_y, cluster_size_z] = clusters.map_or_else(|| [Vec::new(), Vec::new(), Vec::new()], |c| c.map(|v| vec![v]));
        let (__async_dependencies_ty, __async_dependencies, __grid_size_x, __grid_size_y, __grid_size_z, __block_size_x, __block_size_y, __block_size_z, __cluster_size_x, __cluster_size_y, __cluster_size_z, __dynamic_shared_memory_size, __kernel_operands, __async_object, __kernel, __cooperative, __grid_size_x_ty, __cluster_size_x_ty, __cluster_size_y_ty, __cluster_size_z_ty, __dynamic_shared_memory_size_ty, __kernel_operands_ty, __async_object_ty, __async_token, __attrs, __loc,) = (vec![LaunchFunc::token(); async_dependencies.len()], async_dependencies, grid_size_x, grid_size_y, grid_size_z, block_size_x, block_size_y, block_size_z, cluster_size_x, cluster_size_y, cluster_size_z, dynamic_shared_memory_size, kernel_operands, async_object, kernel, cooperative, grid_size_x_ty, cluster_ty.clone(), cluster_ty.clone(), cluster_ty, Type::int(32), kernel_operands_ty, async_object_ty, async_token, attrs, p.opt_loc()?,);
        let op = LaunchFunc { kernel: __kernel, cooperative: __cooperative, ..Default::default() };
        let state = LaunchFunc::state(LaunchFuncParts { async_dependencies: __async_dependencies, grid_size_x: __grid_size_x, grid_size_y: __grid_size_y, grid_size_z: __grid_size_z, block_size_x: __block_size_x, block_size_y: __block_size_y, block_size_z: __block_size_z, cluster_size_x: __cluster_size_x, cluster_size_y: __cluster_size_y, cluster_size_z: __cluster_size_z, dynamic_shared_memory_size: __dynamic_shared_memory_size, kernel_operands: __kernel_operands, async_object: __async_object, async_dependencies_ty: __async_dependencies_ty, grid_size_x_ty: __grid_size_x_ty, cluster_size_x_ty: __cluster_size_x_ty, cluster_size_y_ty: __cluster_size_y_ty, cluster_size_z_ty: __cluster_size_z_ty, dynamic_shared_memory_size_ty: __dynamic_shared_memory_size_ty, kernel_operands_ty: __kernel_operands_ty, async_object_ty: __async_object_ty, async_token: __async_token }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept launch_func_accept_0 {
            input: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#rocdl.target, "BLOB">]
  llvm.func @foo(%stream : !llvm.ptr) {
    %0 = llvm.mlir.constant(8 : index) : i64
    gpu.launch_func <%stream : !llvm.ptr> @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64
    llvm.return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#rocdl.target, "BLOB">]
  llvm.func @foo(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(8 : index) : i64
    gpu.launch_func <%arg0 : !llvm.ptr> @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64 
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#rocdl.target, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_module"}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 8 : index}> : () -> i64
    "gpu.launch_func"(%0, %0, %0, %0, %0, %0, %arg0) <{kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1>}> : (i64, i64, i64, i64, i64, i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept launch_func_accept_1 {
            input: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @cooperative_no_cluster() {
    %c2 = llvm.mlir.constant(2 : index) : i64
    %c3 = llvm.mlir.constant(3 : index) : i64
    gpu.launch_func @kernel_module::@kernel
        blocks in (%c2, %c2, %c2)
        threads in (%c3, %c3, %c3) : i64
        cooperative
    llvm.return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @cooperative_no_cluster() {
    %0 = llvm.mlir.constant(2 : index) : i64
    %1 = llvm.mlir.constant(3 : index) : i64
    gpu.launch_func  @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%1, %1, %1) : i64 cooperative 
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_module"}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cooperative_no_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 2 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 3 : index}> : () -> i64
    "gpu.launch_func"(%0, %0, %0, %1, %1, %1) <{cooperative, kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (i64, i64, i64, i64, i64, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept launch_func_accept_2 {
            input: r#" 
module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @foo() {
    %0 = llvm.mlir.constant(8 : index) : i64
    %1 = llvm.mlir.constant(32 : i32) : i32
    %2 = llvm.mlir.constant(256 : i32) : i32
    gpu.launch_func @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64 dynamic_shared_memory_size %2 args(%1 : i32, %1 : i32)
    llvm.return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @foo() {
    %0 = llvm.mlir.constant(8 : index) : i64
    %1 = llvm.mlir.constant(32 : i32) : i32
    %2 = llvm.mlir.constant(256 : i32) : i32
    gpu.launch_func  @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64 dynamic_shared_memory_size %2 args(%1 : i32, %1 : i32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_module"}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 8 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 32 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 256 : i32}> : () -> i32
    "gpu.launch_func"(%0, %0, %0, %0, %0, %0, %2, %1, %1) <{kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 2, 0>}> : (i64, i64, i64, i64, i64, i64, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept launch_func_cover_0 {
            input: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @foo() {
    %c1 = llvm.mlir.constant(1 : index) : i64
    %c2 = llvm.mlir.constant(2 : index) : i64
    %c3 = llvm.mlir.constant(3 : index) : i64
    gpu.launch_func @kernel_module::@kernel
        clusters in (%c1, %c1, %c1)
        blocks in (%c2, %c2, %c2)
        threads in (%c3, %c3, %c3) : i64
    llvm.return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#nvvm.target, "BLOB">]
  llvm.func @foo() {
    %0 = llvm.mlir.constant(1 : index) : i64
    %1 = llvm.mlir.constant(2 : index) : i64
    %2 = llvm.mlir.constant(3 : index) : i64
    gpu.launch_func  @kernel_module::@kernel clusters in (%0, %0, %0) blocks in (%1, %1, %1) threads in (%2, %2, %2) : i64 
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_module"}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 2 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 3 : index}> : () -> i64
    "gpu.launch_func"(%1, %1, %1, %2, %2, %2, %0, %0, %0) <{kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0>}> : (i64, i64, i64, i64, i64, i64, i64, i64, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept launch_func_cover_1 {
            input: r#"module attributes {gpu.container_module} {
  gpu.module @kernel_module [#nvvm.target] {
    llvm.func @kernel() attributes {gpu.kernel} {
      llvm.return
    }
  }

  func.func @multi_dep_launch() {
    %c1 = arith.constant 1 : index
    %t0 = gpu.wait async
    %t1 = gpu.wait async
    // The event for the second dependency is created and recorded after
    // its defining stream, then the primary stream waits on it.
    %t2 = gpu.launch_func async [%t0, %t1] @kernel_module::@kernel
        blocks in (%c1, %c1, %c1)
        threads in (%c1, %c1, %c1)
    gpu.wait [%t2]
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.module @kernel_module [#nvvm.target] {
    llvm.func @kernel() attributes {gpu.kernel} {
      llvm.return
    }
  }
  func.func @multi_dep_launch() {
    %c1 = arith.constant 1 : index
    %0 = gpu.wait async
    %1 = gpu.wait async
    %2 = gpu.launch_func async [%0, %1] @kernel_module::@kernel blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    gpu.wait [%2]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel_module", targets = [#nvvm.target]}> ({
    "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "kernel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
      "llvm.return"() : () -> ()
    }) {gpu.kernel} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "multi_dep_launch"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "gpu.wait"() : () -> !gpu.async.token
    %2 = "gpu.wait"() : () -> !gpu.async.token
    %3 = "gpu.launch_func"(%1, %2, %0, %0, %0, %0, %0, %0) <{kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 2, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (!gpu.async.token, !gpu.async.token, index, index, index, index, index, index) -> !gpu.async.token
    "gpu.wait"(%3) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
    }
}
