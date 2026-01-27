# FTCircuitBench Bridge

This directory contains tools for integrating QGC with FTCircuitBench, a benchmarking suite for fault-tolerant quantum circuits.

## Overview

The bridge converts QGC compilation reports (metrics JSON) into FTCircuitBench format, enabling comparison with reference implementations and other compilation tools.

## Files

- `run_ftcircuitbench.py` - Python script for conversion and benchmark execution

## Usage

### Convert QGC report to FTCircuitBench format

```bash
python run_ftcircuitbench.py \
  --report .qgc/work/reports/compile-20250127-120000.json \
  --output ftcb_result.json \
  --circuit-name "hhl_4q"
```

### Run FTCircuitBench comparison

```bash
python run_ftcircuitbench.py \
  --report hhl_metrics.json \
  --run-benchmark \
  --circuit-name "hhl_4q"
```

### Full workflow with QGC

```bash
# 1. Compile circuit with QGC
qgc compile \
  --initial-qasm circuit.qasm \
  --out compiled.qasm \
  --report metrics.json

# 2. Convert to FTCircuitBench format
python examples/ftcircuitbench_bridge/run_ftcircuitbench.py \
  --report metrics.json \
  --output ftcb_result.json \
  --circuit-name "my_circuit"

# 3. (Optional) Run benchmark comparison
python examples/ftcircuitbench_bridge/run_ftcircuitbench.py \
  --report metrics.json \
  --run-benchmark
```

## Output Format

The FTCircuitBench result JSON contains:

```json
{
  "circuit_name": "hhl_4q",
  "metrics": {
    "t_count": 42,
    "two_qubit_count": 128,
    "depth": 256
  },
  "source": "qgc",
  "timestamp": "2025-01-27T12:00:00Z",
  "metadata": {
    "warnings": [],
    "gadgets_used": ["qpe-iterative@1.0.0", "crot-decomposed@1.0.0"]
  }
}
```

## Requirements

- Python 3.8+
- No external dependencies (standard library only)

## Integration with FTCircuitBench

To fully integrate with FTCircuitBench:

1. Install FTCircuitBench: `pip install ftcircuitbench`
2. Modify `run_ftcircuitbench.py` to import and call FTCircuitBench APIs
3. Configure benchmark parameters in a config file

See the FTCircuitBench documentation for more details on benchmark configuration.
