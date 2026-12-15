# Adaptive desktop changes based on v0.0.553

The base commit is `0368707af09db9c66ffb7804200ab369e562da1c`. The Mac drag
and user request parsers are already upstream in [#805](https://github.com/andrewtheguy/zdesk/pull/805).
The stream test in `src/vnc.rs` sends both messages before a two-rectangle update.

- `src/encode.rs` and `src/ws.rs` use recent paint acknowledgements for Adaptive
  flow control. A short probe after sparse updates keeps outstanding tickets
  charged. Each attachment starts with its own estimate.
- `src/vnc.rs` bounds the Adaptive receive buffer. The display channel reports
  `ardFrameStats` with `frames` and `elapsedMs`. Each complete pixel-bearing
  framebuffer update counts once. This cannot measure physical display FPS.
- `frontend/wasm/apple-adaptive/src/decoder.rs` caches decoded opaque pixels,
  invalidates them on quantization changes and slot replacement, and shortens
  full-block copies and constant chroma decoding.
- Optional display socket messages let an embedding client control visibility
  and request fresh Mac clipboard text. Send a separate `paintAck` with the last
  sequence, zero timings and `background: true` when hidden, then `false` on
  return. Keep sending ordinary acknowledgements without this field. The Mac
  polls at 250 ms while hidden. RDP uses negotiated output suppression with a
  timed resume. The display socket's `clipboardRequest` coalesces pending Mac
  reads. The session socket retains its clipboard panel behavior.

The stock UI does not send these extra visibility messages. Only send them when
the client knows the visibility of the whole session.

For the next upstream release, fetch its tag, branch from the new tag and
cherry-pick the fork commit. Check the heartbeat and output timers together in
`src/rdp_client/session.rs`. Recheck control message handling, run
`cargo test --locked --lib`, and separately run
`cargo test --locked --manifest-path frontend/wasm/apple-adaptive/Cargo.toml`.
