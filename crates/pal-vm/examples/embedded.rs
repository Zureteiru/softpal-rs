//! Drive one PAL frame without a window or audio device.
use pal_vm::{scene::rasterize_scene_rgba, Engine, EngineConfig, InputEvent, PalEvent};
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    let mut engine = Engine::new(EngineConfig {
        game_root: std::env::args_os().nth(1).map(Into::into),
        ..Default::default()
    })?;
    let sink = engine.audio().host_sink();
    engine.input_begin_frame();
    engine.handle_event(PalEvent::Input(InputEvent::CursorMoved {
        x: 40.0,
        y: 30.0,
    }));
    let frame = engine.update_with_delta(Duration::from_millis(16))?;
    let pixels = rasterize_scene_rgba(&frame.scene);
    let mut pcm = [[0.0; 2]; 768];
    sink.render_stereo(&mut pcm);
    println!("{} RGBA bytes, {} stereo frames", pixels.len(), pcm.len());
    Ok(())
}
