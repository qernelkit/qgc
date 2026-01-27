#!/usr/bin/env python3
"""
QGC to FTCircuitBench Bridge

This script converts QGC compilation reports to FTCircuitBench format,
enabling integration with the FTCircuitBench benchmarking suite.

Usage:
    python run_ftcircuitbench.py --report qgc_report.json --output ftcb_result.json
    python run_ftcircuitbench.py --report qgc_report.json --run-benchmark
"""

import argparse
import json
import sys
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Optional


@dataclass
class QGCMetrics:
    """Metrics from QGC compilation report."""
    t_count: Optional[int] = None
    cnot_count: Optional[int] = None
    depth: Optional[int] = None


@dataclass
class FTCBResult:
    """FTCircuitBench result format."""
    circuit_name: str
    t_count: int
    two_qubit_count: int
    depth: int
    source: str
    timestamp: str
    metadata: dict


def load_qgc_report(report_path: str) -> dict:
    """Load a QGC compilation report."""
    with open(report_path, 'r') as f:
        return json.load(f)


def extract_metrics(report: dict) -> QGCMetrics:
    """Extract metrics from QGC report."""
    metrics = report.get('metrics', {})
    return QGCMetrics(
        t_count=metrics.get('t_count'),
        cnot_count=metrics.get('cnot_count'),
        depth=metrics.get('depth'),
    )


def convert_to_ftcb(report: dict, circuit_name: str) -> FTCBResult:
    """Convert QGC report to FTCircuitBench format."""
    metrics = extract_metrics(report)

    return FTCBResult(
        circuit_name=circuit_name,
        t_count=metrics.t_count or 0,
        two_qubit_count=metrics.cnot_count or 0,
        depth=metrics.depth or 0,
        source="qgc",
        timestamp=datetime.utcnow().isoformat() + "Z",
        metadata={
            "warnings": report.get('warnings', []),
            "gadgets_used": report.get('gadgets_used', []),
        }
    )


def save_ftcb_result(result: FTCBResult, output_path: str) -> None:
    """Save FTCircuitBench result to JSON file."""
    data = {
        "circuit_name": result.circuit_name,
        "metrics": {
            "t_count": result.t_count,
            "two_qubit_count": result.two_qubit_count,
            "depth": result.depth,
        },
        "source": result.source,
        "timestamp": result.timestamp,
        "metadata": result.metadata,
    }

    with open(output_path, 'w') as f:
        json.dump(data, f, indent=2)


def run_ftcircuitbench(result: FTCBResult) -> None:
    """
    Run FTCircuitBench comparison (placeholder).

    In a real implementation, this would call the FTCircuitBench library
    to compare against reference implementations.
    """
    print(f"FTCircuitBench Results for: {result.circuit_name}")
    print("=" * 50)
    print(f"  T-count:         {result.t_count}")
    print(f"  Two-qubit count: {result.two_qubit_count}")
    print(f"  Depth:           {result.depth}")
    print()
    print("Comparison with reference implementations:")
    print("  (FTCircuitBench integration placeholder)")
    print()
    if result.metadata.get('gadgets_used'):
        print("Gadgets used:")
        for gadget in result.metadata['gadgets_used']:
            print(f"  - {gadget}")


def main():
    parser = argparse.ArgumentParser(
        description="Convert QGC reports to FTCircuitBench format"
    )
    parser.add_argument(
        "--report", "-r",
        required=True,
        help="Path to QGC compilation report JSON"
    )
    parser.add_argument(
        "--output", "-o",
        help="Output path for FTCircuitBench result JSON"
    )
    parser.add_argument(
        "--circuit-name", "-n",
        default="unnamed_circuit",
        help="Name for the circuit (default: unnamed_circuit)"
    )
    parser.add_argument(
        "--run-benchmark",
        action="store_true",
        help="Run FTCircuitBench comparison"
    )

    args = parser.parse_args()

    # Load and convert report
    try:
        report = load_qgc_report(args.report)
    except FileNotFoundError:
        print(f"Error: Report file not found: {args.report}", file=sys.stderr)
        sys.exit(1)
    except json.JSONDecodeError as e:
        print(f"Error: Invalid JSON in report: {e}", file=sys.stderr)
        sys.exit(1)

    result = convert_to_ftcb(report, args.circuit_name)

    # Save output if requested
    if args.output:
        save_ftcb_result(result, args.output)
        print(f"Saved FTCircuitBench result to: {args.output}")

    # Run benchmark if requested
    if args.run_benchmark:
        run_ftcircuitbench(result)

    # If neither output nor benchmark, print summary
    if not args.output and not args.run_benchmark:
        print(json.dumps({
            "circuit_name": result.circuit_name,
            "t_count": result.t_count,
            "two_qubit_count": result.two_qubit_count,
            "depth": result.depth,
        }, indent=2))


if __name__ == "__main__":
    main()
