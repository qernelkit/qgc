# QGC Security Model

This document describes the security model and best practices for QGC.

## Artifact Verification

### SHA-256 Hash Verification

All gadget artifacts are verified using SHA-256 hashes:

1. Each gadget manifest includes a `hashes.sha256` field
2. When downloading artifacts, QGC computes the SHA-256 hash of the downloaded content
3. If the computed hash doesn't match the manifest, the download fails

```rust
// Hash verification example
let expected_hash = manifest.hashes.sha256;
let actual_hash = compute_sha256(&artifact_bytes);
if actual_hash != expected_hash {
    return Err(QgcError::HashMismatch { expected, actual });
}
```

### Lockfile Pinning

The `qgc.lock` file pins exact versions and hashes:

```toml
[gadgets.qpe-iterative]
version = "1.0.0"
sha256 = "abc123..."
```

When `--lock` is used, QGC verifies that resolved gadgets match the lockfile.

## Transport Security

### TLS Requirements

- All registry communication uses HTTPS (TLS 1.2+)
- Certificate verification is enabled by default
- Self-signed certificates are rejected unless explicitly allowed

### Registry URL Validation

QGC validates registry URLs:
- Must use HTTPS scheme (HTTP only allowed for localhost in development)
- URL is validated before requests are made

## Local Storage Security

### Cache Directory

Artifacts are cached in `.qgc/cache/artifacts/`:
- Files are stored with hash-based names to prevent collisions
- Hash is verified on cache retrieval
- Corrupted cache entries are automatically removed

### Configuration Files

The `.qgc/config.toml` file:
- Should not contain secrets
- Is readable by the user only (mode 0600 on Unix)
- Should be committed to version control (unlike lockfiles in some ecosystems)

## Compilation Safety

### Gadget Isolation

Gadget code is:
- Pure OpenQASM 3 (no arbitrary code execution)
- Statically analyzed before compilation
- Sandboxed during circuit transformation

### Input Validation

- OpenQASM 3 inputs are validated before processing
- Invalid syntax results in clear error messages
- Malformed inputs don't cause undefined behavior

## Registry Trust

### Built-in Gadgets

QGC includes built-in gadgets for offline development:
- These are compiled into the binary
- They serve as a fallback when the registry is unavailable
- They are suitable for development but may not be optimal for production

### Registry Selection

- The default registry (`zoo.qernel.co`) is maintained by Qernel
- Custom registries can be configured in `.qgc/config.toml`
- When using custom registries, verify the registry's trustworthiness

## Best Practices

### For Users

1. **Use lockfiles**: Always commit `qgc.lock` to version control
2. **Verify hashes**: Check that lockfile hashes match expected values for critical circuits
3. **Pin versions**: Use exact versions in recipes, not "latest"
4. **Review gadgets**: Inspect gadget code with `qgc show` before use

### For CI/CD

1. **Fail on hash mismatch**: Configure builds to fail if hashes don't match
2. **Cache artifacts**: Use CI caching for `.qgc/cache` to avoid repeated downloads
3. **Offline mode**: Consider using built-in gadgets or a local mirror for reproducible builds

### For Registry Operators

1. **Sign artifacts**: Consider implementing artifact signing
2. **Audit uploads**: Review gadgets before publishing
3. **Monitor for tampering**: Implement integrity monitoring
4. **Rate limiting**: Protect against abuse

## Reporting Security Issues

Report security vulnerabilities to: security@qernel.co

Please include:
- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

We aim to respond within 48 hours and will coordinate disclosure.
