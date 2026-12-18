# Adaptive desktop changes rebased onto 0.0.562

The base commit is `0402c5220a4c274814280223badcefaea2fdedb7`. The Mac drag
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

The stock UI uses the upstream visibility message, which pauses a hidden
Mac desktop and requests a full refresh on return. An embedding client that
needs a low-rate stream while hidden can use the separate paint acknowledgement
path above. Choose one path per session.

For direct RDP, the shortest pong can bound the estimate of the network
round trip. On a local relay the pong ends at the relay, so the RDP window
uses bounded browser paint feedback. Both paths keep the outstanding batch
limit and require actual paint acknowledgements.

For the next update, keep this branch intact and rebase a new branch onto
the full upstream revision. Check layout, visibility, tile formats and
relay timing separately. Run `cargo test --locked --lib` and
`cargo test --locked --manifest-path frontend/wasm/apple-adaptive/Cargo.toml`.

## Experimental tile path

This branch restores the pre-#811 progressive tile format on top of the
rebased tree. Deploy the matching viewer before enabling the gateway. A
PNG-only client can reject the entire batch when it encounters JPEG.

The engine can take a tile round every 16.7 ms when the paint window and
source allow it. For a normal update spanning at least twelve tiles after
the first picture, JPEG quality is capped at 60. This is an area heuristic.
A large still photo can also look softer until the lossless refresh arrives.
The usual palette test, coarse levels and lossless refresh are retained.
Full-frame AVC and Apple Adaptive passthrough bypass this tile path.
The tile policy also affects bitmap fallback. Test those clients before
considering a rollout. This branch leaves the RDP receive buffer unchanged.
