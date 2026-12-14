# weft

An async runtime for Rust written from scratch — no tokio, no async-std, no async crates — with an HTTP/1.1 and HTTP/2 server built on top of it.

> Status: **early scaffold.** The crates and module layout are in place; the runtime itself is not implemented yet. See the roadmap below.

## Goals

- **Runtime (`weft-runtime`)**: multi-threaded work-stealing scheduler, epoll-based reactor for non-blocking sockets, timers, and its own sync primitives and channels (mutex, semaphore, oneshot, mpsc).
- **HTTP (`weft-http`)**: HTTP/1.1 (keep-alive, pipelining, chunked encoding) and HTTP/2 (framing, HPACK, stream multiplexing, flow control).
- **Benchmarks (`weft-bench`)**: a load generator and a tokio + hyper baseline built the same way, for apples-to-apples comparison.

## Success criteria

- 100k+ concurrent tasks under stress tests with no lost wakeups, deadlocks or leaks; Miri-clean where possible; loom tests for core sync primitives.
- Interop with standard clients (Python `httpx` / `h2`) for both HTTP/1.1 and HTTP/2.
- HTTP/2 conformance tests written from RFC 9113 and RFC 7541, including the RFC's HPACK example vectors.
- Requests/sec and p50/p99 latency at 1k and 10k concurrent connections, targeting ≥70% of the tokio + hyper baseline.

## Roadmap

| # | Milestone | Status |
|---|-----------|--------|
| 0 | Workspace scaffold, CI, license | ✅ |
| 1 | Single-threaded executor, `Waker`, `JoinHandle` | ⬜ |
| 2 | epoll reactor, non-blocking TCP, timers | ⬜ |
| 3 | Multi-threaded work-stealing scheduler (Chase-Lev deque) | ⬜ |
| 4 | Sync primitives and channels + loom tests | ⬜ |
| 5 | HTTP/1.1 parser and server | ⬜ |
| 6 | Load generator + benchmark harness vs tokio/hyper | ⬜ |
| 7 | HTTP/2 framing and connection state machine | ⬜ |
| 8 | HPACK encoder/decoder + RFC test vectors | ⬜ |
| 9 | Stream multiplexing, flow control, interop tests | ⬜ |
| 10 | Profiling and optimisation | ⬜ |
| 11 | Graceful shutdown, backpressure, local metrics dashboard | ⬜ |

## Layout

```
crates/
  weft-runtime/   executor, scheduler, reactor, timers, sync, net
  weft-http/      http1, http2 (frames, hpack, streams)
  weft-bench/     load generator and baseline comparison
interop/          Python interop tests (httpx, h2)
docs/             design notes
```

## Building

```sh
cargo build --workspace
cargo test --workspace
```

Linux only (the reactor uses epoll).

## License

MIT — see [LICENSE](LICENSE).
