#!/usr/bin/env bash
# Local CI entry point for Lintel.
#
# Cargo commands run sequentially to respect the "one Cargo process per
# checkout/target" rule. Use `quick` for the fast PR gate and `full` for the
# complete local workspace/independent-crate regression set.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

mode=${1:-quick}
export CARGO_TERM_COLOR=${CARGO_TERM_COLOR:-always}

if [[ -n "${CI:-}" ]]; then
  export CI=true
fi

step_start=$(date +%s)
step_name=""

note() {
  printf '\n\033[1;36m==> %s\033[0m\n' "$*"
}

finish_step() {
  local elapsed=$(( $(date +%s) - step_start ))
  printf '    completed in %ss\n' "$elapsed"
  step_name=""
}

run() {
  step_name=$1
  shift
  note "$step_name"
  step_start=$(date +%s)
  "$@"
  finish_step
}

run_cargo() {
  local name=$1
  shift
  run "$name" cargo "$@"
}

check_fmt() {
  note "rustfmt: changed first-party Rust files"
  step_start=$(date +%s)

  local files=()
  local file
  if [[ -n "${LINTEL_FMT_BASE:-}" ]]; then
    while IFS= read -r file; do
      if [[ "$file" == *.rs && -f "$file" ]]; then
        files+=("$file")
      fi
    done < <(git diff --name-only "$LINTEL_FMT_BASE"...HEAD -- '*.rs')
  else
    while IFS= read -r file; do
      if [[ "$file" == *.rs && -f "$file" ]]; then
        files+=("$file")
      fi
    done < <(
      {
        git diff --name-only HEAD -- '*.rs'
        git ls-files --others --exclude-standard -- '*.rs'
      } | sort -u
    )
  fi

  if ((${#files[@]} == 0)); then
    echo "No changed Rust files to format-check."
  else
    # Each changed file is already listed. Don't descend into unchanged sibling modules.
    rustfmt --edition 2024 --config skip_children=true --check "${files[@]}"
  fi
  finish_step
}

find_python() {
  local major=$1
  local minor=$2
  local candidate
  for candidate in \
    python3.13 python3.12 python3.11 python3.10 python3 \
    "$HOME"/.local/share/uv/python/cpython-3.13*/bin/python3.13 \
    "$HOME"/.local/share/uv/python/cpython-3.12*/bin/python3.12 \
    "$HOME"/.local/share/uv/python/cpython-3.11*/bin/python3.11 \
    "$HOME"/.local/share/uv/python/cpython-3.10*/bin/python3.10; do
    if command -v "$candidate" >/dev/null 2>&1 || [[ -x "$candidate" ]]; then
      if "$candidate" -c "import sys; raise SystemExit(0 if sys.version_info >= ($major, $minor) else 1)" 2>/dev/null; then
        printf '%s\n' "$candidate"
        return 0
      fi
    fi
  done
  return 1
}

check_docs() {
  run "documentation links" python3 -I scripts/check-docs-links.py
}

check_tools() {
  run "metrics analyzer self-test" python3 -I scripts/analyze-metrics.py --self-test

  if command -v node >/dev/null 2>&1; then
    run "JavaScript bridge tests" node scripts/test-bridge.mjs
  else
    echo "SKIP node bridge tests (node is not installed)"
  fi

  local py=""
  if py=$(find_python 3 11); then
    :
  fi

  if [[ -n "$py" ]]; then
    run "registry release script self-test" "$py" -I scripts/registry-release.py --self-test
  else
    echo "SKIP registry-release self-test (requires Python 3.11+; use python3.11)"
  fi
}

check_boundaries() {
  run "dependency feature boundaries" scripts/check-dependencies.sh
}

test_root() {
  run_cargo "first-party workspace default tests" \
    test --locked --workspace --exclude lintel-iced-widgets
  run_cargo "root agent feature tests" test --locked --lib --features agent
  run_cargo "root services tests and performance smoke example build" \
    test --locked --lib --example performance_smoke --features services
}

test_root_platform() {
  case "$(uname -s)" in
    Darwin*|MINGW*|MSYS*|CYGWIN*)
      run_cargo "root desktop feature tests" test --locked --lib --features desktop
      ;;
    Linux*)
      run_cargo "root linux-desktop feature tests" test --locked --lib --features linux-desktop
      ;;
    *)
      echo "SKIP platform desktop tests on $(uname -s)"
      ;;
  esac
}

test_cli() {
  run_cargo "lintel-cli tests" \
    test --manifest-path crates/lintel-cli/Cargo.toml --locked --all-targets
}

test_build() {
  run_cargo "lintel-build project generator tests" \
    test --manifest-path crates/lintel-build/Cargo.toml --locked --features portable --lib project::
}

test_crash() {
  run_cargo "lintel-crash unit tests" \
    test --manifest-path crates/lintel-crash/Cargo.toml --locked
}

test_crash_reports() {
  run_cargo "lintel-crash-reports tests" \
    test --manifest-path crates/lintel-crash-reports/Cargo.toml --locked
}

test_desktop() {
  case "$(uname -s)" in
    Darwin*|MINGW*|MSYS*|CYGWIN*)
      run_cargo "lintel-desktop native tests" \
        test --manifest-path crates/lintel-desktop/Cargo.toml --locked --features native
      ;;
    Linux*)
      run_cargo "lintel-desktop linux library tests" \
        test --manifest-path crates/lintel-desktop/Cargo.toml --locked --features linux --lib
      run_cargo "lintel-desktop D-Bus fixture" \
        test --manifest-path crates/lintel-desktop/Cargo.toml --locked --features linux --test linux_dbus
      ;;
    *)
      run_cargo "lintel-desktop no-default tests" \
        test --manifest-path crates/lintel-desktop/Cargo.toml --locked --no-default-features
      ;;
  esac
}

test_process() {
  if [[ -z "${MOJOM_PYTHON:-}" ]]; then
    if mojom_python=$(find_python 3 10); then
      export MOJOM_PYTHON="$mojom_python"
    else
      echo "SKIP lintel-process tests: Mojom generator requires Python 3.10+ (set MOJOM_PYTHON)"
      return 0
    fi
  fi
  run_cargo "lintel-process tests" \
    test --manifest-path crates/lintel-process/Cargo.toml --locked --features crash-reporting
}

test_updater() {
  run_cargo "lintel-updater tests" \
    test --manifest-path crates/lintel-updater/Cargo.toml --locked
}

test_native_platform() {
  run_cargo "lintel-desktop native-platform tests" \
    test --manifest-path crates/lintel-desktop/native-platform/Cargo.toml --locked
}

perf_smoke() {
  local output="/tmp/lintel-perf-smoke-$(date +%s)"
  run_cargo "native performance smoke" \
    run --locked --features services --example performance_smoke -- "$output"
  run "analyze performance manifest" python3 -I scripts/analyze-metrics.py "$output/manifest.json"
}

test_cef_bridge() {
  case "$(uname -s)" in
    Darwin*)
      run_cargo "CEF bridge contract tests" \
        test --locked --features public-cef --lib webview_bridge -- --test-threads=1
      ;;
    MINGW*|MSYS*|CYGWIN*)
      # The SDK-independent HWND tests run in test_root with the other integration tests.
      run_cargo "Windows CEF pilot DLL API check (no native link)" \
        check --locked --example windows_cef_entry --features public-cef,cef/dox --target x86_64-pc-windows-msvc
      ;;
    *)
      echo "SKIP CEF bridge tests on $(uname -s); only the macOS lane is accepted for this contract"
      ;;
  esac
}

test_independent() {
  case "$(uname -s)" in
    Darwin*|Linux*)
      # 显式目标使桌面 workspace 的目标端编译参数不影响宿主 proc-macro。
      local host
      host=$(rustc -vV | sed -n 's/^host: //p')
      run_cargo "lintel-observe server and protocol tests" test --locked --manifest-path crates/lintel-observe/Cargo.toml --all-targets --target "$host"
      ;;
  esac
  test_build
  test_cli
  test_crash
  test_crash_reports
  test_desktop
  test_process
  test_updater
  test_native_platform
}

case "$mode" in
  quick)
    check_fmt
    check_docs
    check_tools
    check_boundaries
    test_root
    ;;
  root)
    test_root
    ;;
  platform)
    test_root_platform
    test_desktop
    ;;
  ci-matrix)
    test_root
    test_root_platform
    test_independent
    test_cef_bridge
    ;;
  independent)
    test_independent
    ;;
  full)
    check_fmt
    check_docs
    check_tools
    check_boundaries
    test_root
    test_root_platform
    test_independent
    ;;
  fmt)
    check_fmt
    ;;
  docs)
    check_docs
    ;;
  tools)
    check_tools
    ;;
  boundary)
    check_boundaries
    ;;
  cli)
    test_cli
    ;;
  build)
    test_build
    ;;
  crash)
    test_crash
    ;;
  crash-reports)
    test_crash_reports
    ;;
  desktop)
    test_desktop
    ;;
  process)
    test_process
    ;;
  cef)
    test_cef_bridge
    ;;
  perf-smoke)
    perf_smoke
    ;;
  updater)
    test_updater
    ;;
  native-platform)
    test_native_platform
    ;;
  *)
    echo "Usage: $0 [quick|ci-matrix|full|perf-smoke|fmt|docs|tools|boundary|root|platform|independent|cef|cli|build|crash|crash-reports|desktop|process|updater|native-platform]" >&2
    exit 2
    ;;
esac

printf '\n\033[1;32mCI checks passed for mode: %s\033[0m\n' "$mode"
