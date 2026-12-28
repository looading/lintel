#!/usr/bin/env python3
"""Analyze Lintel diagnostics manifests locally.

The script only reads a diagnostics export and prints a bounded summary. It
does not access the network and does not print log payloads or credentials.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path
from typing import Any

# These match the framework's current slow-sample thresholds in milliseconds.
THRESHOLDS_MS = {
    "update": 48.0,
    "view": 32.0,
    "event_loop_gap": 100.0,
    "event_loop_task": 48.0,
    "cef_pump": 50.0,
    "cef_frame_arrival": 32.0,
    "cef_foreground_frame_arrival": 32.0,
    "cef_frame_consume": 32.0,
    "webview_interaction_frame_to_present": 32.0,
    "webview_paint": 16.0,
    "webview_gpu_poll": 16.0,
    "business_stage": 48.0,
}

QUEUE_WARN_RATIO = 0.8
REGRESSION_RATIO = 1.20
REGRESSION_MIN_DELTA_MS = 1.0


def load_manifest(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as handle:
        value = json.load(handle)
    if not isinstance(value, dict):
        raise ValueError(f"{path}: manifest root must be a JSON object")
    return value


def entry_key(entry: dict[str, Any]) -> tuple[str, str, Any]:
    return (
        str(entry.get("kind", "")),
        str(entry.get("name", "")),
        entry.get("browser_id"),
    )


def threshold_for(kind: str) -> float | None:
    return THRESHOLDS_MS.get(kind)


def analyze(manifest: dict[str, Any]) -> tuple[list[str], list[str]]:
    findings: list[str] = []
    warnings: list[str] = []

    entries = manifest.get("entries")
    if entries is None:
        entries = []
    if not isinstance(entries, list):
        raise ValueError("manifest.entries must be an array")

    for entry in entries:
        if not isinstance(entry, dict):
            continue
        kind = str(entry.get("kind", "unknown"))
        name = str(entry.get("name", "unknown"))
        p99 = float(entry.get("p99_ms", 0.0) or 0.0)
        threshold = threshold_for(kind)
        slow_count = int(entry.get("slow_count", 0) or 0)
        if threshold is not None and p99 > threshold:
            warnings.append(
                f"p99 {kind}/{name} is {p99:.2f} ms (threshold {threshold:.0f} ms)"
            )
        elif slow_count > 0:
            findings.append(
                f"{kind}/{name}: {slow_count} slow sample(s), p99={p99:.2f} ms"
            )

    dropped = int(manifest.get("dropped_samples", 0) or 0)
    if dropped > 0:
        warnings.append(f"{dropped} UI samples were dropped by the bounded buffer")

    queues = manifest.get("queues", [])
    if not isinstance(queues, list):
        raise ValueError("manifest.queues must be an array")
    for queue in queues:
        if not isinstance(queue, dict):
            continue
        name = str(queue.get("name", "unknown"))
        depth = int(queue.get("depth", 0) or 0)
        capacity = int(queue.get("capacity", 0) or 0)
        rejected = int(queue.get("rejected", 0) or 0)
        if capacity > 0 and depth / capacity >= QUEUE_WARN_RATIO:
            warnings.append(
                f"queue {name} depth {depth}/{capacity} is at least "
                f"{QUEUE_WARN_RATIO:.0%} full"
            )
        if rejected > 0:
            warnings.append(f"queue {name} rejected {rejected} admission(s)")

    overflows = manifest.get("queue_overflows", {})
    if isinstance(overflows, dict):
        for name, count in overflows.items():
            count = int(count or 0)
            if count > 0:
                warnings.append(f"queue {name} overflowed {count} event(s)")

    tasks = manifest.get("tasks")
    if isinstance(tasks, dict):
        spawn_failed = int(tasks.get("spawn_failed", 0) or 0)
        if spawn_failed > 0:
            warnings.append(f"{spawn_failed} task spawn(s) failed")
        cancelled = int(tasks.get("cancelled", 0) or 0)
        if cancelled > 0:
            findings.append(f"{cancelled} task(s) completed as cancelled")

    return findings, warnings


def compare_baseline(
    current: dict[str, Any], baseline: dict[str, Any]
) -> list[str]:
    old_entries = {
        entry_key(entry): entry
        for entry in baseline.get("entries", [])
        if isinstance(entry, dict)
    }
    regressions: list[str] = []
    for entry in current.get("entries", []):
        if not isinstance(entry, dict):
            continue
        key = entry_key(entry)
        old = old_entries.get(key)
        if old is None:
            continue
        current_p95 = float(entry.get("p95_ms", 0.0) or 0.0)
        old_p95 = float(old.get("p95_ms", 0.0) or 0.0)
        if old_p95 <= 0.0:
            continue
        delta = current_p95 - old_p95
        if delta >= REGRESSION_MIN_DELTA_MS and current_p95 >= old_p95 * REGRESSION_RATIO:
            regressions.append(
                f"{key[0]}/{key[1]} p95 {old_p95:.2f} -> {current_p95:.2f} ms "
                f"(+{delta:.2f} ms)"
            )
    return regressions


def print_summary(manifest: dict[str, Any]) -> None:
    print("Lintel diagnostics summary")
    print(
        f"version={manifest.get('lintel_version', '?')} "
        f"os={manifest.get('os', '?')}/{manifest.get('architecture', '?')} "
        f"uptime_ms={manifest.get('uptime_ms', '?')} "
        f"schema={manifest.get('observability_schema_version', 'missing')}"
    )

    entries = [
        entry for entry in manifest.get("entries", []) if isinstance(entry, dict)
    ]
    entries.sort(key=lambda entry: float(entry.get("max_ms", 0.0) or 0.0), reverse=True)
    if entries:
        print("\nTop latency entries (ms):")
        print(
            f"{'kind':<38} {'name':<28} {'count':>8} {'p50':>8} "
            f"{'p95':>8} {'p99':>8} {'max':>8} {'slow':>6}"
        )
        for entry in entries[:12]:
            print(
                f"{str(entry.get('kind', ''))[:38]:<38} "
                f"{str(entry.get('name', ''))[:28]:<28} "
                f"{int(entry.get('count', 0) or 0):>8} "
                f"{float(entry.get('p50_ms', 0.0) or 0.0):>8.2f} "
                f"{float(entry.get('p95_ms', 0.0) or 0.0):>8.2f} "
                f"{float(entry.get('p99_ms', 0.0) or 0.0):>8.2f} "
                f"{float(entry.get('max_ms', 0.0) or 0.0):>8.2f} "
                f"{int(entry.get('slow_count', 0) or 0):>6}"
            )

    queues = manifest.get("queues", [])
    if isinstance(queues, list) and queues:
        print("\nQueues:")
        for queue in queues:
            if isinstance(queue, dict):
                print(
                    f"  {queue.get('name', '?')}: depth={queue.get('depth', 0)} "
                    f"capacity={queue.get('capacity', 0)} "
                    f"rejected={queue.get('rejected', 0)}"
                )

    tasks = manifest.get("tasks")
    if isinstance(tasks, dict):
        print("\nTasks:")
        print(
            "  active={active_total} (app={active_application}, "
            "window={active_window}, page={active_page}); spawned={spawned}, "
            "completed={completed}, cancelled={cancelled}, "
            "spawn_failed={spawn_failed}".format(**tasks)
        )

    counters = manifest.get("counters", {})
    if isinstance(counters, dict) and counters:
        print("\nCounters:")
        for name in sorted(counters):
            print(f"  {name}: {counters[name]}")

    findings, warnings = analyze(manifest)
    if findings:
        print("\nObservations:")
        for finding in findings:
            print(f"  - {finding}")
    if warnings:
        print("\nWarnings:")
        for warning in warnings:
            print(f"  ! {warning}")
    if not findings and not warnings:
        print("\nNo threshold or backpressure warnings.")


def self_test() -> None:
    sample = {
        "observability_schema_version": 1,
        "lintel_version": "test",
        "os": "test",
        "architecture": "test",
        "uptime_ms": 1,
        "dropped_samples": 1,
        "entries": [
            {
                "kind": "update",
                "name": "demo",
                "count": 2,
                "p50_ms": 1.0,
                "p95_ms": 50.0,
                "p99_ms": 60.0,
                "max_ms": 60.0,
                "slow_count": 1,
            }
        ],
        "queues": [
            {
                "name": "program_command_pending",
                "depth": 20,
                "capacity": 256,
                "rejected": 0,
            }
        ],
        "queue_overflows": {},
        "tasks": {
            "active_total": 1,
            "active_application": 1,
            "active_window": 0,
            "active_page": 0,
            "spawned": 1,
            "completed": 0,
            "cancelled": 0,
            "spawn_failed": 0,
        },
    }
    findings, warnings = analyze(sample)
    if not any("p99 update" in item for item in warnings):
        raise AssertionError("expected p99 threshold warning")
    if not any("dropped" in item for item in warnings):
        raise AssertionError("expected dropped-sample warning")
    baseline = dict(sample)
    baseline["entries"] = [dict(sample["entries"][0], p95_ms=10.0)]
    regressions = compare_baseline(sample, baseline)
    if not regressions:
        raise AssertionError("expected p95 regression")

    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "manifest.json"
        path.write_text(json.dumps(sample), encoding="utf-8")
        loaded = load_manifest(path)
        print_summary(loaded)
    print("\nanalyze-metrics self-test passed")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", nargs="?", type=Path, help="manifest.json path")
    parser.add_argument("--baseline", type=Path, help="previous manifest.json")
    parser.add_argument(
        "--strict",
        action="store_true",
        help="exit 1 when threshold/backpressure warnings are present",
    )
    parser.add_argument("--self-test", action="store_true", help="run internal checks")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return 0

    if args.manifest is None:
        parser.error("manifest path is required unless --self-test is used")

    manifest = load_manifest(args.manifest)
    print_summary(manifest)

    regressions: list[str] = []
    if args.baseline is not None:
        baseline = load_manifest(args.baseline)
        regressions = compare_baseline(manifest, baseline)
        if regressions:
            print("\nP95 regressions vs baseline:")
            for regression in regressions:
                print(f"  + {regression}")

    _, warnings = analyze(manifest)
    if args.strict and (warnings or regressions):
        return 1
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(2)
