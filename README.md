# SearXNG MCP Server (Rust)

A high-performance Model Context Protocol (MCP) server that enables LLMs to leverage [SearXNG](https://github.com/searxng/searxng)—a privacy-respecting metasearch engine. By aggregating results from multiple engines while masking your digital fingerprint, this server provides superior search quality without compromising privacy.

Built with **Rust** for maximum efficiency and future scalability, the project is designed with a minimal footprint, utilizing Distroless containers to keep the production image extremely small and secure.

## Key Features

- **Search Tool**: Perform privacy-respecting searches across multiple engines via SearXNG.
- **Dual-Transport Support**:
  - **StdIO**: Standard pipe communication, ideal for local LLMs and tools like LM Studio.
  - **HTTP (SSE)**: Streamable HTTP transport for remote access and easier debugging with the MCP Inspector.
- **Docker Ready**: Includes `Dockerfile` and `docker-compose.yml` for quick deployment alongside a SearXNG instance.
- **Lightweight & Secure**: Optimized Docker image (~55MB) using Google's [Distroless](https://github.com/GoogleContainerTools/distroless) base for a minimal attack surface.
- **Privacy First**: Leverages SearXNG's multi-engine aggregation without tracking.

## Prerequisites

- [Docker](https://docs.docker.com/get-docker/) and [Docker Compose](https://docs.docker.com/compose/install/) (recommended)
- Or [Rust](https://rustup.rs/) (if running natively)

## Quick Start with Docker

1. **Clone the repository**:
   ```bash
   git clone <repo-url>
   cd searxng-mcp-server-rust
   ```

2. **Run with Docker Compose**:

   **StdIO Mode (Default)**:
   ```bash
   docker compose up -d
   ```

   **HTTP Mode**:
   ```bash
   MCP_TRANSPORT=http docker compose up -d
   ```
   This will start both the SearXNG instance and the MCP server.

## Configuration

The server is configured via environment variables:

| Variable | Description | Default |
|----------|-------------|---------|
| `MCP_TRANSPORT` | Transport mode: `stdio` or `http` | `stdio` |
| `SEARXNG_URL` | URL of the SearXNG instance | `http://localhost:8080` |
| `PORT` | HTTP port (only used in `http` mode) | `3000` |

## Usage

### Transport Modes

#### StdIO Mode (Default)
Ideal for connecting to local AI clients (e.g., LM Studio, Claude Desktop).
```bash
export MCP_TRANSPORT=stdio
cargo run
```

#### HTTP Mode
Useful for debugging or remote deployments.
```bash
export MCP_TRANSPORT=http
cargo run
```

### Tools Provided

#### `searxng_search`
Performs a search and returns the top results.
- **Arguments**:
  - `query` (string, required): The search query.
  - `category` (string, optional): Search category (e.g., `general`, `news`, `science`).

## Debugging

You can use the [MCP Inspector](https://github.com/modelcontextprotocol/inspector) to test the server:

**StdIO**:
```bash
npx @modelcontextprotocol/inspector cargo run
```

**HTTP**:
1. Start the server in http mode.
2. Run the inspector:
   ```bash
   npx @modelcontextprotocol/inspector http://localhost:3000/sse
   ```

