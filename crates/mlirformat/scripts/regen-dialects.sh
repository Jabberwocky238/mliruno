#!/bin/sh
# Regenerates every tblgen dialect in src/dialects from LLVM 23.1.5's ODS.
#   scripts/regen-dialects.sh [out dir]
# `td/` is `mlir/include` as llvm-project 23.1.5 has it, cut down to what these dialects include:
# the upstream files, unchanged, at their own paths, and `-I td` is the root their
# `include "mlir/..."` lines read from. `LinalgNamedStructuredOps.yamlgen.td` is the one file a
# 23.1.5 build generates (from the OpDSL YAML) instead of keeping in the source tree.
# A dialect whose ops upstream splits over several files is one run over those files.
set -e
cd "$(dirname "$0")/.."
OUT=${1:-src/dialects}
mkdir -p "$OUT"
cargo build -q --release --bin mlirformat
# The workspace's target directory, wherever cargo puts it.
MLIRFORMAT=$(cargo metadata -q --no-deps --format-version 1 | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/mlirformat
D=td/mlir/Dialect
while read -r ns files; do
    # The ops of src/dialects/<ns>_ops.rs are written by hand: those are not generated.
    HAND=
    [ -f "src/dialects/${ns}_ops.rs" ] && HAND="--hand src/dialects/${ns}_ops.rs"
    # shellcheck disable=SC2086
    "$MLIRFORMAT" tblgen --dialect "$ns" -I td -o "$OUT" $HAND $files
done <<EOF
affine $D/Affine/IR/AffineOps.td
amdgpu $D/AMDGPU/IR/AMDGPU.td
arm_neon $D/ArmNeon/ArmNeon.td
arm_sme $D/ArmSME/IR/ArmSMEOps.td $D/ArmSME/IR/ArmSMEIntrinsicOps.td
arm_sve $D/ArmSVE/IR/ArmSVE.td
async $D/Async/IR/AsyncOps.td
bufferization $D/Bufferization/IR/BufferizationOps.td
emitc $D/EmitC/IR/EmitC.td
gpu $D/GPU/IR/GPUOps.td
linalg $D/Linalg/IR/LinalgOps.td $D/Linalg/IR/LinalgStructuredOps.td $D/Linalg/IR/LinalgRelayoutOps.td
llvm $D/LLVMIR/LLVMOps.td $D/LLVMIR/LLVMIntrinsicOps.td
memref $D/MemRef/IR/MemRefOps.td
nvgpu $D/NVGPU/IR/NVGPUOps.td
nvvm $D/LLVMIR/NVVMOps.td $D/LLVMIR/LLVMTypes.td
pdl $D/PDL/IR/PDLOps.td
rocdl $D/LLVMIR/ROCDLOps.td $D/LLVMIR/LLVMTypes.td
scf $D/SCF/IR/SCFOps.td
shape $D/Shape/IR/ShapeOps.td
spirv $D/SPIRV/IR/SPIRVOps.td
tensor $D/Tensor/IR/TensorOps.td
tosa $D/Tosa/IR/TosaOps.td
vector $D/Vector/IR/VectorOps.td
x86 $D/X86/X86.td
xegpu $D/XeGPU/IR/XeGPUOps.td
xevm $D/LLVMIR/XeVMOps.td $D/LLVMIR/LLVMTypes.td
acc $D/OpenACC/OpenACCOps.td
irdl $D/IRDL/IR/IRDLOps.td
ml_program $D/MLProgram/IR/MLProgramOps.td
mpi $D/MPI/IR/MPIOps.td
omp $D/OpenMP/OpenMPOps.td
pdl_interp $D/PDLInterp/IR/PDLInterpOps.td
ptr $D/Ptr/IR/PtrOps.td
quant $D/Quant/IR/QuantOps.td
shard $D/Shard/IR/ShardOps.td
smt $D/SMT/IR/SMT.td
sparse_tensor $D/SparseTensor/IR/SparseTensorOps.td
vcix $D/LLVMIR/VCIXOps.td $D/LLVMIR/LLVMTypes.td
wasmssa $D/WasmSSA/IR/WasmSSAOps.td
EOF

# transform: the ops of the dialect itself, of its extensions and of each dialect's TransformOps. They
# include shared files that have no include guard, so one TableGen run cannot read them all: each file
# is generated on its own (TransformOps.td first, whose enums the others repeat) and the parts merged.
PARTS=$(mktemp -d)
i=0
for f in $D/Transform/IR/TransformOps.td $D/*/TransformOps/*Ops.td $D/Transform/*Extension/*Ops.td; do
    i=$((i + 1))
    part=$PARTS/$(printf %02d $i)-$(basename "$f" .td)
    mkdir -p "$part"
    "$MLIRFORMAT" tblgen --dialect transform -I td -o "$part" --hand src/dialects/transform_ops.rs "$f"
done
python3 scripts/merge_dialect.py --dialect transform -o "$OUT/transform.gen.rs" --prefix TuneExtensionOps=Tune "$PARTS"/*/transform.gen.rs
rm -rf "$PARTS"
