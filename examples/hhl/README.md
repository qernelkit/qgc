# HHL Algorithm Examples

This directory contains example recipes for compiling the Harrow-Hassidim-Lloyd (HHL) quantum algorithm using QGC.

## Files

- `hhl_4q.qasm` - 4-qubit HHL circuit template with gadget placeholders
- `recipe.hhl_4q.json` - Recipe for compiling the 4-qubit version
- `recipe.hhl_12q.json` - Recipe for compiling a larger 12-qubit version

## Usage

### Compile 4-qubit HHL

```bash
qgc compile \
  --initial-qasm examples/hhl/hhl_4q.qasm \
  --recipe examples/hhl/recipe.hhl_4q.json \
  --out compiled_hhl_4q.qasm \
  --report hhl_4q_metrics.json
```

### Compile with custom gadget override

```bash
qgc compile \
  --initial-qasm examples/hhl/hhl_4q.qasm \
  --gadget-to-use qpe=qpe-iterative@1.0.0 \
  --gadget-to-use controlled_rotation=crot-decomposed@1.0.0 \
  --out compiled_hhl_4q.qasm \
  --mode optimize
```

### Compile with inline QASM override

```bash
qgc compile \
  --initial-qasm examples/hhl/hhl_4q.qasm \
  --gadget-to-use-qasm qpe=my_custom_qpe.qasm \
  --out compiled_hhl_4q.qasm
```

## About HHL

The HHL algorithm solves systems of linear equations on a quantum computer. Key components:

1. **Quantum Phase Estimation (QPE)** - Estimates eigenvalues of the matrix A
2. **Controlled Rotation** - Applies rotation based on eigenvalues
3. **Inverse QPE** - Uncomputes the phase estimation

By using QGC gadgets, you can swap different implementations of these components to optimize for specific hardware constraints or metric targets.
