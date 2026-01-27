# QGC Lockfile Specification

The `qgc.lock` file pins exact versions and hashes of gadgets used in compilation, ensuring reproducible builds.

## Location

The lockfile is located at the project root as `qgc.lock`.

## Format

The lockfile uses TOML format:

```toml
# qgc.lock - Auto-generated, do not edit
version = 1

[gadgets.qpe-iterative]
version = "1.2.0"
sha256 = "a1b2c3d4e5f6..."

[gadgets.crot-decomposed]
version = "1.0.0"
sha256 = "f6e5d4c3b2a1..."
```

## Fields

### version

Schema version of the lockfile. Currently `1`.

### gadgets

A table of locked gadgets, keyed by gadget name.

Each gadget entry contains:

| Field | Type | Description |
|-------|------|-------------|
| `version` | string | Exact semantic version |
| `sha256` | string | SHA-256 hash of the artifact |

## Usage

### Creating/Updating the Lockfile

Use the `--lock` flag with the compile command:

```bash
qgc compile \
  --initial-qasm circuit.qasm \
  --out compiled.qasm \
  --lock
```

This updates `qgc.lock` with the exact versions and hashes of all gadgets used.

### Verifying Against Lockfile

When a lockfile exists, QGC can verify that resolved gadgets match:

```bash
# Future: qgc compile --verify-lock
```

### Ignoring the Lockfile

To compile without using the lockfile:

```bash
# Future: qgc compile --no-lock
```

## Best Practices

### Version Control

**DO** commit `qgc.lock` to version control:

```bash
git add qgc.lock
git commit -m "Update gadget lockfile"
```

This ensures all team members use the same gadget versions.

### CI/CD

In CI pipelines:

1. Check that `qgc.lock` exists
2. Fail the build if gadgets can't be resolved from the lockfile
3. Optionally, fail if the lockfile would change (detect dependency drift)

### Updating Dependencies

To update gadgets to newer versions:

1. Modify your recipe or CLI flags to use new versions
2. Run compile with `--lock` to update the lockfile
3. Review changes to `qgc.lock`
4. Commit the updated lockfile

### Security

The lockfile provides security benefits:

- **Hash verification**: Ensures artifacts haven't been tampered with
- **Version pinning**: Prevents supply chain attacks via version substitution
- **Reproducibility**: Same inputs produce same outputs

## Comparison with Other Ecosystems

| Ecosystem | Lockfile | Purpose |
|-----------|----------|---------|
| Rust | `Cargo.lock` | Pin crate versions |
| Node.js | `package-lock.json` | Pin npm package versions |
| Python | `poetry.lock` | Pin Python package versions |
| QGC | `qgc.lock` | Pin gadget versions |

## Future Enhancements

Planned improvements:

- Transitive dependency locking
- Lockfile integrity verification
- Automatic update detection
- Lock diff tooling
