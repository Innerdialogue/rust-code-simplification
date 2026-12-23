#!/bin/sh
# Verifies the rust-code-simplification fixtures. POSIX sh + cargo only.
# Exit 0 if every fixture check matches expectations, 1 otherwise.
# - Isolates CARGO_TARGET_DIR per crate inside a private mktemp -d root.
# - Records pre-existing Cargo.lock files and removes ONLY newly generated
#   Cargo.lock files on exit/interrupt/termination, leaving no target/ or
#   stray Cargo.lock artifacts behind.
set -u
cd "$(dirname "$0")" || exit 1
fails=0

CRATE_DIRS="
a-nested-control-flow/before
a-nested-control-flow/after
b-manual-loop-to-iter/before
b-manual-loop-to-iter/after
c-redundant-alloc-and-helpers/before
c-redundant-alloc-and-helpers/after
"

tmp_root=$(mktemp -d "${TMPDIR:-/tmp}/rcs-verify.XXXXXX") || exit 1
preexisting_locks="$tmp_root/preexisting_locks"
: > "$preexisting_locks"

for dir in $CRATE_DIRS; do
  if [ -f "$dir/Cargo.lock" ]; then
    printf '%s\n' "$dir/Cargo.lock" >> "$preexisting_locks"
  fi
done

cleanup() {
  for dir in $CRATE_DIRS; do
    lock="$dir/Cargo.lock"
    if [ -f "$lock" ] && ! grep -qxF "$lock" "$preexisting_locks" 2>/dev/null; then
      rm -f "$lock"
    fi
  done
  rm -rf "$tmp_root"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

has_clippy=0
if cargo clippy --version >/dev/null 2>&1; then
  has_clippy=1
fi

has_fmt=0
if cargo fmt --version >/dev/null 2>&1; then
  has_fmt=1
fi

target_for() {
  printf '%s/%s' "$tmp_root" "$(printf '%s' "$1" | tr '/: ' '___')"
}

check_parity() { # pair_dir label
  before_test="$1/before/tests/behaviour.rs"
  after_test="$1/after/tests/behaviour.rs"
  if [ -f "$before_test" ] && [ -f "$after_test" ] && cmp -s "$before_test" "$after_test"; then
    echo "OK    $2 test parity (identical behaviour.rs)"
  else
    echo "BAD   $2 test parity (behaviour.rs differs or missing)"
    fails=$((fails + 1))
  fi
}

check_test() { # dir expected_text label
  dir=$1
  expected_text=$2
  label=$3
  crate_target=$(target_for "$dir")
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" cargo test 2>&1)
  code=$?
  if [ "$code" -eq 0 ] && printf '%s' "$out" | grep -qF "$expected_text"; then
    echo "OK    $label test (exit $code)"
  else
    echo "BAD   $label test (exit $code)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
  if printf '%s' "$out" | grep -q '^warning'; then
    echo "WARN  $label produced compiler warnings"
    fails=$((fails + 1))
  fi
}

check_clippy() { # dir label
  dir=$1
  label=$2
  if [ "$has_clippy" -eq 0 ]; then
    echo "SKIP  $label clippy (cargo clippy not installed)"
    return 0
  fi
  crate_target=$(target_for "$dir")
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" cargo clippy --all-targets -- -D warnings 2>&1)
  code=$?
  if [ "$code" -eq 0 ]; then
    echo "OK    $label clippy"
  else
    echo "BAD   $label clippy (exit $code)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
}

check_fmt() { # dir label
  dir=$1
  label=$2
  if [ "$has_fmt" -eq 0 ]; then
    echo "SKIP  $label fmt (cargo fmt not installed)"
    return 0
  fi
  out=$(cd "$dir" && cargo fmt --check 2>&1)
  code=$?
  if [ "$code" -eq 0 ]; then
    echo "OK    $label fmt"
  else
    echo "BAD   $label fmt (exit $code)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
}

check_parity a-nested-control-flow         "A"
check_parity b-manual-loop-to-iter         "B"
check_parity c-redundant-alloc-and-helpers "C"

check_test a-nested-control-flow/before         "4 passed" "A before (nested_guard_before)"
check_test a-nested-control-flow/after          "4 passed" "A after (nested_guard_after)"
check_test b-manual-loop-to-iter/before         "3 passed" "B before (loop_iter_before)"
check_test b-manual-loop-to-iter/after          "3 passed" "B after (loop_iter_after)"
check_test c-redundant-alloc-and-helpers/before "2 passed" "C before (alloc_cleanup_before)"
check_test c-redundant-alloc-and-helpers/after  "2 passed" "C after (alloc_cleanup_after)"

# Clippy runs on all after/ crates (before/ intentionally contains verbosity
# patterns such as needless_bool and redundant_clone).
check_clippy a-nested-control-flow/after         "A after"
check_clippy b-manual-loop-to-iter/after         "B after"
check_clippy c-redundant-alloc-and-helpers/after "C after"

check_fmt a-nested-control-flow/before         "A before"
check_fmt a-nested-control-flow/after          "A after"
check_fmt b-manual-loop-to-iter/before         "B before"
check_fmt b-manual-loop-to-iter/after          "B after"
check_fmt c-redundant-alloc-and-helpers/before "C before"
check_fmt c-redundant-alloc-and-helpers/after  "C after"

if find . -type d -name target | grep -q .; then
  echo "BAD   found leftover target/ directory under fixtures/"
  fails=$((fails + 1))
fi

if [ "$fails" -eq 0 ]; then
  echo "All fixture checks matched expectations."
  exit 0
fi
echo "$fails fixture check(s) did not match expectations."
exit 1
