#!/usr/bin/env bash
# M0 gate: the environment and the corpus. Every corpus program builds with each target's own
# compiler and runs (Mach-O here, ELF in the container under qemu-user), giving the references;
# COFF links with MinGW; qemu-user starts for every architecture.
set -u
. "$(dirname "$0")/lib.sh"
fail=0
command -v docker > /dev/null && docker info > /dev/null 2>&1 || { echo "FAIL: docker is not running (colima start)"; exit 1; }
docker image inspect "$IMAGE" > /dev/null 2>&1 || { echo "FAIL: no $IMAGE image: docker build -t $IMAGE scripts/accept/docker"; exit 1; }
arch -x86_64 /usr/bin/true 2> /dev/null || { echo "FAIL: Rosetta is not installed (softwareupdate --install-rosetta)"; fail=1; }

bash "$ROOT/scripts/accept/ref.sh" $TARGETS_HOST || fail=1
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/ref.sh $TARGETS_DOCKER $TARGETS_LINK_ONLY || fail=1
docker run --rm -v "$ROOT:/work" "$IMAGE" bash -c '
    for q in qemu-x86_64 qemu-i386 qemu-mipsel qemu-mips64el qemu-riscv32 qemu-aarch64; do
        $q -version > /dev/null || { echo "FAIL: $q"; exit 1; }
        echo "ok   $q"
    done' || fail=1

# Every reference ran to its end: a program that crashed or did not exit is a broken corpus.
for f in "$E2E"/expected/*.out; do
    want=0; case $(basename "$f") in exitcode.*) want=42 ;; esac
    tail -1 "$f" | grep -qx "exit=$want" || { echo "FAIL: $(basename "$f") ended with $(tail -1 "$f")"; fail=1; }
done
bash "$ROOT/scripts/accept/r.sh" || fail=1
n=$(ls "$E2E"/expected/*.out | wc -l | tr -d ' ')
[ $fail = 0 ] && echo "M0 PASS: $n reference runs" || echo "M0 FAIL"
exit $fail
