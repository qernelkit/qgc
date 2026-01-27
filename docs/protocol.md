# QGC Protocol Specification

This document describes the protocol used by QGC (Quantum Gadget Compiler) to interact with gadget registries.

## Overview

QGC communicates with gadget registries using a REST API over HTTPS. The protocol supports:

- **Gadget Discovery**: Search and browse available gadgets
- **Manifest Retrieval**: Get detailed information about specific gadgets
- **Artifact Download**: Download OpenQASM 3 implementations
- **Compilation**: Compile circuits with gadget overrides
- **Dependency Resolution**: Resolve gadget dependencies to exact versions

## Base URL

The default registry is `https://zoo.qernel.co`. All API endpoints are relative to this base URL.

## Endpoints

### GET /gadgets

Search for gadgets in the registry.

**Query Parameters:**
- `q` (optional): Search query string
- `tags` (optional): Comma-separated list of tags to filter by
- `limit` (optional): Maximum results (default: 100)
- `offset` (optional): Pagination offset (default: 0)

**Response:** Array of `GadgetSummary` objects

### GET /gadgets/{name}

Get the manifest for the latest version of a gadget.

**Path Parameters:**
- `name`: Gadget name (kebab-case)

**Response:** `Manifest` object

### GET /gadgets/{name}/{version}

Get the manifest for a specific version of a gadget.

**Path Parameters:**
- `name`: Gadget name
- `version`: Semantic version (e.g., "1.0.0")

**Response:** `Manifest` object

### GET /gadgets/{name}/{version}/artifact

Download the OpenQASM 3 artifact.

**Response:** `text/plain` OpenQASM 3 source code

### POST /compile

Compile a circuit with gadget overrides.

**Request Body:** `CompileRequest` object

**Response:** `CompileResponse` object

### POST /resolve

Resolve gadget dependencies to exact versions.

**Request Body:** `ResolveRequest` object

**Response:** `ResolveResponse` object

## Data Types

### GadgetSummary

```json
{
  "name": "string",
  "version": "string",
  "description": "string (optional)",
  "tags": ["string"]
}
```

### Manifest

```json
{
  "name": "string",
  "version": "string",
  "ir": "openqasm3",
  "description": "string (optional)",
  "interface": {
    "input_qubits": 2,
    "output_qubits": 2,
    "classical_bits": 0
  },
  "depends_on": [
    { "gadget": "string", "version_req": "string" }
  ],
  "metrics_hints": {
    "t_count": 10,
    "cnot_count": 20,
    "depth": 15
  },
  "hashes": {
    "sha256": "abc123..."
  },
  "tags": ["string"]
}
```

### CompileRequest

```json
{
  "initial_qasm": "OPENQASM 3.0; ...",
  "gadget_overrides": [
    {
      "target": "gadget_placeholder",
      "replacement": {
        "name": "gadget-name",
        "version": "1.0.0"
      }
    }
  ],
  "mode": "baseline",
  "metrics": ["t_count", "cnot_count", "depth"]
}
```

### CompileResponse

```json
{
  "compiled_qasm": "OPENQASM 3.0; ...",
  "report": {
    "metrics": {
      "t_count": 42,
      "cnot_count": 128,
      "depth": 256
    },
    "warnings": [],
    "gadgets_used": ["gadget-name@1.0.0"]
  },
  "provenance": {
    "registry_url": "https://zoo.qernel.co/gadgets",
    "compiled_at": "2025-01-27T12:00:00Z",
    "compiler_version": "0.1.0"
  }
}
```

## Authentication

Currently, the public registry does not require authentication. Future versions may support:

- API key authentication
- OAuth 2.0 for private registries

## Rate Limiting

The public registry implements rate limiting:

- 100 requests per minute for unauthenticated requests
- 1000 requests per minute for authenticated requests

Rate limit headers are included in responses:
- `X-RateLimit-Limit`
- `X-RateLimit-Remaining`
- `X-RateLimit-Reset`

## Error Handling

Errors are returned as JSON objects:

```json
{
  "error": "not_found",
  "message": "Gadget 'foo' not found"
}
```

Common HTTP status codes:
- `400`: Invalid request
- `404`: Resource not found
- `429`: Rate limited
- `500`: Internal server error

## Versioning

The API is versioned via the URL path. The current version is `v1` (implicit in the base URL). Future versions will be accessible at `/v2/gadgets`, etc.
