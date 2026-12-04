#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "gpu.launch",
    custom,
    results(async_token),
    traits(
        AffineScope,
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasRecursiveMemoryEffects
    ),
    ods(
        "cooperative" = C::Unit,
        "module" = C::FlatSymbolRef,
        "function" = C::FlatSymbolRef,
        "workgroup_attributions" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        }
    ),
    types(
        "gridSizeX" = Tp::Index,
        "gridSizeY" = Tp::Index,
        "gridSizeZ" = Tp::Index,
        "blockSizeX" = Tp::Index,
        "blockSizeY" = Tp::Index,
        "blockSizeZ" = Tp::Index,
        "clusterSizeX" = Tp::Index,
        "clusterSizeY" = Tp::Index,
        "clusterSizeZ" = Tp::Index,
        "dynamicSharedMemorySize" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct LaunchOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(index_ty, name = "gridSizeX")]
    pub grid_size_x: ValueId,
    #[slot(index_ty, name = "gridSizeY")]
    pub grid_size_y: ValueId,
    #[slot(index_ty, name = "gridSizeZ")]
    pub grid_size_z: ValueId,
    #[slot(index_ty, name = "blockSizeX")]
    pub block_size_x: ValueId,
    #[slot(index_ty, name = "blockSizeY")]
    pub block_size_y: ValueId,
    #[slot(index_ty, name = "blockSizeZ")]
    pub block_size_z: ValueId,
    #[slot(index_ty, name = "clusterSizeX")]
    pub cluster_size_x: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeY")]
    pub cluster_size_y: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeZ")]
    pub cluster_size_z: Vec<ValueId>,
    #[slot(i32_ty, name = "dynamicSharedMemorySize")]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    pub cooperative: bool,
    pub module: Option<Attribute<'a>>,
    pub function: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub workgroup_attributions: Option<Attribute<'a>>,
    pub body: RegionId,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'a>>,
    #[dtype(name = "index_ty", is = index)]
    pub index_ty: Type<'a>,
    #[dtype(name = "i32_ty", is = i32)]
    pub i32_ty: Type<'a>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> LaunchOp<'a> {
    /// `(%x, %y, %z) in (%sx = %a, %sy = %b, %sz = %c)`: the ids and sizes of the body's entry
    /// block, and the sizes they are
    pub(super) fn assignment<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, ids: &[BlockArg<'_>], sizes: &[BlockArg<'_>], operands: [ValueId; 3]) -> fmt::Result {
        let v = p.ids();
        write!(p, "({}, {}, {}) in (", v.v(ids[0].value), v.v(ids[1].value), v.v(ids[2].value))?;
        for i in 0..3 {
            write!(p, "{}{} = {}", if i > 0 { ", " } else { "" }, v.v(sizes[i].value), v.v(operands[i]))?;
        }
        p.write_char(')')
    }

    pub(super) fn parse_assignment<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<([&'a str; 3], [&'a str; 3], [ValueId; 3])> {
        p.expect("(")?;
        let a = p.sigil('%')?;
        p.expect(",")?;
        let b = p.sigil('%')?;
        p.expect(",")?;
        let c = p.sigil('%')?;
        p.expect(")")?;
        p.expect_lit("in")?;
        p.expect("(")?;
        let one = |p: &mut Parser<'a, '_, O>, first: bool| -> R<(&'a str, ValueId)> {
            if !first {
                p.expect(",")?;
            }
            let size = p.sigil('%')?;
            p.expect("=")?;
            Ok((size, p.value()?))
        };
        let (x, y, z) = (one(p, true)?, one(p, false)?, one(p, false)?);
        p.expect(")")?;
        Ok(([a, b, c], [x.0, y.0, z.0], [x.1, y.1, z.1]))
    }

    pub(super) fn workgroups(&self) -> Option<usize> {
        match &self.workgroup_attributions {
            None => Some(0),
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            Some(_) => None,
        }
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for LaunchOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let clusters = [&self.cluster_size_x, &self.cluster_size_y, &self.cluster_size_z];
        let cluster = clusters.iter().all(|c| c.len() == 1);
        let config = if cluster { 18 } else { 12 };
        let args = p.entry_args(self.body).unwrap_or_default();
        let regular = (cluster || clusters.iter().all(|c| c.is_empty()))
            && self.dynamic_shared_memory_size.len() <= 1
            && (!self.async_token.is_empty() || self.async_dependencies.is_empty())
            && self.workgroups().is_some_and(|w| args.len() >= config + w)
            && args[..config.min(args.len())].iter().all(|a| a.ty == Type::Index);
        if !regular {
            return self.print_generic(p);
        }
        let workgroups = self.workgroups().unwrap_or(0);
        p.op_name(Self::spec().name)?;
        if !self.async_token.is_empty() {
            p.write_str(" async")?;
            if !self.async_dependencies.is_empty() {
                let v = p.ids();
                write!(p, " [{}]", v.vs(&self.async_dependencies, ", "))?;
            }
        }
        if cluster {
            p.write_str(" clusters")?;
            Self::assignment(p, &args[12..15], &args[15..18], [self.cluster_size_x[0], self.cluster_size_y[0], self.cluster_size_z[0]])?;
        }
        p.write_str(" blocks")?;
        Self::assignment(p, &args[0..3], &args[6..9], [self.grid_size_x, self.grid_size_y, self.grid_size_z])?;
        p.write_str(" threads")?;
        Self::assignment(p, &args[3..6], &args[9..12], [self.block_size_x, self.block_size_y, self.block_size_z])?;
        if let [s] = self.dynamic_shared_memory_size.as_slice() {
            let v = p.ids();
            write!(p, " dynamic_shared_memory_size {}", v.v(*s))?;
        }
        if let Some(m) = &self.module {
            write!(p, " module({m})")?;
        }
        if let Some(f) = &self.function {
            write!(p, " function({f})")?;
        }
        if self.cooperative {
            p.write_str(" cooperative")?;
        }
        let (workgroup, private) = args[config..].split_at(workgroups);
        Func::attributions(p, "workgroup", workgroup, &None)?;
        Func::attributions(p, "private", private, &None)?;
        p.write_char(' ')?;
        p.region(self.body, false)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for LaunchOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for LaunchOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let async_token = if p.eat_kw("async") { vec![LaunchFunc::token()] } else { Vec::new() };
        let async_dependencies = if !async_token.is_empty() && p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
        let clusters = if p.eat_kw("clusters") { Some(LaunchOp::parse_assignment(p)?) } else { None };
        p.expect_lit("blocks")?;
        let (block_ids, grid_names, grid) = LaunchOp::parse_assignment(p)?;
        p.expect_lit("threads")?;
        let (thread_ids, block_names, block) = LaunchOp::parse_assignment(p)?;
        let dynamic_shared_memory_size = if p.eat_kw("dynamic_shared_memory_size") { vec![p.value()?] } else { Vec::new() };
        let module = if p.eat_kw("module") {
            p.expect("(")?;
            let a = p.attr()?;
            p.expect(")")?;
            Some(a)
        } else {
            None
        };
        let function = if p.eat_kw("function") {
            p.expect("(")?;
            let a = p.attr()?;
            p.expect(")")?;
            Some(a)
        } else {
            None
        };
        let cooperative = p.eat_kw("cooperative");
        let mut names: Vec<&str> = Vec::new();
        names.extend(block_ids);
        names.extend(thread_ids);
        names.extend(grid_names);
        names.extend(block_names);
        if let Some((ids, sizes, _)) = &clusters {
            names.extend(ids);
            names.extend(sizes);
        }
        let mut args: Vec<(Str<'a>, Type<'a>, Option<Str<'a>>)> = names.into_iter().map(|n| (Str::from(n), Type::Index, None)).collect();
        let (workgroup, _) = Func::parse_attributions(p, "workgroup")?;
        let (private, _) = Func::parse_attributions(p, "private")?;
        let workgroup_attributions = (!workgroup.is_empty()).then(|| Attribute::Int { lit: Str::Owned(alloc::format!("{}", workgroup.len())), ty: Some(Type::int(64)) });
        args.extend(workgroup);
        args.extend(private);
        let body = p.region_with_entry(args)?;
        let attrs = p.opt_dict()?;
        let [cluster_size_x, cluster_size_y, cluster_size_z] = clusters.map_or_else(|| [Vec::new(), Vec::new(), Vec::new()], |(_, _, c)| c.map(|v| vec![v]));
        let (__async_dependencies_ty, __async_dependencies, __grid_size_x, __grid_size_y, __grid_size_z, __block_size_x, __block_size_y, __block_size_z, __cluster_size_x, __cluster_size_y, __cluster_size_z, __dynamic_shared_memory_size, __cooperative, __module, __function, __workgroup_attributions, __body, __index_ty, __i32_ty, __async_token, __attrs, __loc,) = (vec![LaunchFunc::token(); async_dependencies.len()], async_dependencies, grid[0], grid[1], grid[2], block[0], block[1], block[2], cluster_size_x, cluster_size_y, cluster_size_z, dynamic_shared_memory_size, cooperative, module, function, workgroup_attributions, body, Type::Index, Type::int(32), async_token, attrs, p.opt_loc()?,);
        let op = LaunchOp { cooperative: __cooperative, module: __module, function: __function, workgroup_attributions: __workgroup_attributions, ..Default::default() };
        let state = LaunchOp::state(LaunchOpParts { async_dependencies: __async_dependencies, grid_size_x: __grid_size_x, grid_size_y: __grid_size_y, grid_size_z: __grid_size_z, block_size_x: __block_size_x, block_size_y: __block_size_y, block_size_z: __block_size_z, cluster_size_x: __cluster_size_x, cluster_size_y: __cluster_size_y, cluster_size_z: __cluster_size_z, dynamic_shared_memory_size: __dynamic_shared_memory_size, body: __body, async_dependencies_ty: __async_dependencies_ty, index_ty: __index_ty, i32_ty: __i32_ty, async_token: __async_token }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept launch_accept_0 {
            input: r#"func.func @test_math(%arg0 : f32) {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch 
        blocks(%0, %1, %2) in (%3 = %c1, %4 = %c1, %5 = %c1) 
        threads(%6, %7, %8) in (%9 = %c2, %10 = %c1, %11 = %c1) { 
        %s1 = math.exp %arg0 : f32
        gpu.printf "%f", %s1 : f32
        gpu.terminator
    }
    return
}
"#,
            custom: r#"module {
  func.func @test_math(%arg0: f32) {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c2, %arg11 = %c1, %arg12 = %c1) {
      %0 = math.exp %arg0 : f32
      gpu.printf "%f", %0 : f32
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_accept_1 {
            input: r#"func.func private @use_index(index) -> ()

func.func @test_gpu_launch_region() {
  %c1 = arith.constant 1 : index
  %c42 = arith.constant 42 : index
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %c1, %grid_y = %c1, %grid_z = %c1)
             threads(%tx, %ty, %tz) in (%block_x = %c1, %block_y = %c1, %block_z = %c1) {
    func.call @use_index(%c42) : (index) -> ()
    gpu.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use_index(index)
  func.func @test_gpu_launch_region() {
    %c1 = arith.constant 1 : index
    %c42 = arith.constant 42 : index
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c1, %arg10 = %c1, %arg11 = %c1) {
      func.call @use_index(%c42) : (index) -> ()
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "use_index", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_gpu_launch_region"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    "gpu.launch"(%0, %0, %0, %0, %0, %0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      "func.call"(%1) <{callee = @use_index}> : (index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_accept_2 {
            input: r#"func.func @other_func(%arg0 : f32, %arg1 : memref<?xf32>) {
  %cst = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %cst2 = memref.dim %arg1, %c0 : memref<?xf32>
  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %cst, %grid_y = %cst, %grid_z = %cst)
             threads(%tx, %ty, %tz) in (%block_x = %cst2, %block_y = %cst, %block_z = %cst) {
    memref.store %arg0, %arg1[%tx] : memref<?xf32>
    gpu.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @other_func(%arg0: f32, %arg1: memref<?xf32>) {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %dim = memref.dim %arg1, %c0 : memref<?xf32>
    gpu.launch blocks(%arg2, %arg3, %arg4) in (%arg8 = %c1, %arg9 = %c1, %arg10 = %c1) threads(%arg5, %arg6, %arg7) in (%arg11 = %dim, %arg12 = %c1, %arg13 = %c1) {
      memref.store %arg0, %arg1[%arg5] : memref<?xf32>
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<?xf32>) -> (), sym_name = "other_func"}> ({
  ^bb0(%arg0: f32, %arg1: memref<?xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.dim"(%arg1, %1) : (memref<?xf32>, index) -> index
    "gpu.launch"(%0, %0, %0, %2, %0, %0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index):
      "memref.store"(%arg0, %arg1, %arg5) : (f32, memref<?xf32>, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_cover_0 {
            input: r#"func.func @launch_cooperative() {
  %cst = arith.constant 8 : index
  gpu.launch blocks(%bx, %by, %bz) in (%gx = %cst, %gy = %cst, %gz = %cst)
             threads(%tx, %ty, %tz) in (%bxs = %cst, %bys = %cst, %bzs = %cst)
             cooperative {
    gpu.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @launch_cooperative() {
    %c8 = arith.constant 8 : index
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c8, %arg7 = %c8, %arg8 = %c8) threads(%arg3, %arg4, %arg5) in (%arg9 = %c8, %arg10 = %c8, %arg11 = %c8) cooperative {
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "launch_cooperative"}> ({
    %0 = "arith.constant"() <{value = 8 : index}> : () -> index
    "gpu.launch"(%0, %0, %0, %0, %0, %0) <{cooperative, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_cover_1 {
            input: r#"func.func @gpu_func(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index) -> memref<2x32xf32> {
  %c1 = arith.constant 1 : index  
  %2 = gpu.launch async [%arg4] blocks(%arg7, %arg8, %arg9) in (%arg13 = %c1, %arg14 = %c1, %arg15 = %c1) threads(%arg10, %arg11, %arg12) in (%arg16 = %c1, %arg17 = %c1, %arg18 = %c1) {
    gpu.terminator
  } 
  return %arg1 : memref<2x32xf32> 
}
"#,
            custom: r#"module {
  func.func @gpu_func(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index) -> memref<2x32xf32> {
    %c1 = arith.constant 1 : index
    %0 = gpu.launch async [%arg4] blocks(%arg7, %arg8, %arg9) in (%arg13 = %c1, %arg14 = %c1, %arg15 = %c1) threads(%arg10, %arg11, %arg12) in (%arg16 = %c1, %arg17 = %c1, %arg18 = %c1) {
      gpu.terminator
    }
    return %arg1 : memref<2x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x32xf32>, memref<2x32xf32>, memref<32xf32>, f32, !gpu.async.token, index, index) -> memref<2x32xf32>, sym_name = "gpu_func"}> ({
  ^bb0(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "gpu.launch"(%arg4, %0, %0, %0, %0, %0, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index, %arg18: index):
      "gpu.terminator"() : () -> ()
    }) : (!gpu.async.token, index, index, index, index, index, index) -> !gpu.async.token
    "func.return"(%arg1) : (memref<2x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>, function = @f}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_math(%arg0: f32) {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c2, %arg11 = %c1, %arg12 = %c1) function(@f) {
      %0 = math.exp %arg0 : f32
      gpu.printf "%f", %0 : f32
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{function = @f, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>, module = @f}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_math(%arg0: f32) {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c2, %arg11 = %c1, %arg12 = %c1) module(@f) {
      %0 = math.exp %arg0 : f32
      gpu.printf "%f", %0 : f32
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{module = @f, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept launch_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>, workgroup_attributions = 0 : i64}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_math(%arg0: f32) {
    %c2 = arith.constant 2 : index
    %c1 = arith.constant 1 : index
    gpu.launch blocks(%arg1, %arg2, %arg3) in (%arg7 = %c1, %arg8 = %c1, %arg9 = %c1) threads(%arg4, %arg5, %arg6) in (%arg10 = %c2, %arg11 = %c1, %arg12 = %c1) {
      %0 = math.exp %arg0 : f32
      gpu.printf "%f", %0 : f32
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>, workgroup_attributions = 0 : i64}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify launch_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.launch' op operand #6 must be index, but got 'f32'"#,
        }
        reject_verify launch_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.launch' op operand #6 must be index, but got 'f32'"#,
        }
        reject_verify launch_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.launch' op operand #6 must be index, but got 'f32'"#,
        }
        reject_verify launch_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "test_math"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch"(%1, %1, %1, %0, %1, %1, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1>}> ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index):
      %2 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "gpu.printf"(%2) <{format = "%f"}> : (f32) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.launch' op operand #6 must be 32-bit signless integer, but got 'f32'"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for LaunchOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`LaunchOp`: its custom form is not read yet (phase 4 2c)")
    }
}
