# Embedding SoftPAL

```toml
[dependencies]
pal-vm = { git = "https://github.com/xmoezzz/softpal-rs", default-features = false, features = ["embedded"] }
```

Keep default features disabled on every dependency path to this crate.
Standalone launchers enable `ffi` for the C API. Cargo unifies features
across dependencies, so enabling `ffi` anywhere in the same build also
exports those symbols in the host. The Rust WMV and WMA decoders work
without `ffi`. To build the standalone decoder C API, run
`cargo build -p wmv-decoder --lib --features ffi`.

Commit the host's `Cargo.lock`. Run `cargo update -p pal-vm` to
advance this dependency and rerun the [host tests](tests/embedded.rs).
For a multi-engine workspace, keep distinct Git sources for repositories
that contain packages with the same name and version. A local Git URL
also works for testing committed changes.

For CPU output use `host-audio` alone. Add `host-storage` for a file
provider and `host-gpu` for direct wgpu rendering. The standalone player
retains its desktop and device audio defaults.

1. Use `Engine::new` with an `EngineConfig` for local files. For host
   resources call `storage::Directory::from_provider` with a
   `storage::RemoteStorage` implementation and pass the directory and
   a separate writable local save root to `Engine::new_with_resources`.
   This supports random access without a network client.
2. Set `font_file` or supply fallback bytes with `install_host_font`
   after loading a game. Restore a parked checkpoint with
   `load_checkpoint(slot)` before the first step.
3. Call `input_begin_frame()`, forward `PalEvent` values through
   `handle_event`, then call `update_with_delta`. The result owns a
   `FrameScene`. Use `scene::rasterize_scene_rgba` for CPU output.
4. For GPU output call `set_host_gpu_renderer(true)` and create one
   `HostRenderer::for_host` with the wgpu 30.0.1 device, queue, target
   format and scaling filter choice. Use `render_to` with the scene,
   fallback clear color, single-sample target view, dimensions and host
   encoder. Submit before encoding the next scene. The host presents.
5. Clone `engine.audio().host_sink()` for the audio callback. Pull
   48 kHz stereo with `render_stereo` for f32 pairs or `render_i16` for
   interleaved samples. Pause by stopping updates and audio pulls.
6. Use `save_checkpoint(slot)` at a parked ADV checkpoint when needed.
   Stop the audio consumer before dropping the engine and sink.

Run the [example](examples/embedded.rs) without game data for a boot
frame or pass a writable game copy after `--`.

```sh
cargo run --locked -p pal-vm --no-default-features --features host-audio --example embedded
```
