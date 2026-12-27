#![cfg(feature = "host-audio")]

use pal_vm::{Engine, EngineConfig, InputEvent, PalEvent};
use std::time::Duration;

#[test]
fn sessions_keep_time_input_and_audio_separate() {
    let mut first = Engine::new(EngineConfig::default()).unwrap();
    let mut second = Engine::new(EngineConfig::default()).unwrap();
    let sink = first.audio().host_sink();
    first.input_begin_frame();
    first.handle_event(PalEvent::Input(InputEvent::CursorMoved {
        x: 100.0,
        y: 20.0,
    }));
    assert_ne!(
        first.input_state().mouse_position(),
        second.input_state().mouse_position()
    );
    let frame = first.update_with_delta(Duration::from_millis(16)).unwrap();
    let other = second.update_with_delta(Duration::from_millis(7)).unwrap();
    assert_eq!(frame.timing.delta, Duration::from_millis(16));
    assert_eq!(other.timing.delta, Duration::from_millis(7));
    let image = pal_vm::scene::rasterize_scene_rgba(&frame.scene);
    assert_eq!(
        image.len(),
        (frame.scene.logical_width * frame.scene.logical_height * 4) as usize
    );
    drop(first);
    let mut out = [[1.0; 2]; 768];
    sink.render_stereo(&mut out);
    assert!(out.iter().all(|p| *p == [0.0; 2]));
    second.update_with_delta(Duration::from_millis(8)).unwrap();
}

#[cfg(feature = "host-gpu")]
#[test]
fn render_to_host_texture() -> anyhow::Result<()> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("host output"),
        size: wgpu::Extent3d {
            width: 320,
            height: 180,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let mut renderer = pal_vm::HostRenderer::for_host(&device, &queue, format, false)?;
    let mut engine = Engine::new(Default::default())?;
    engine.set_host_gpu_renderer(true);
    let frame = engine.update_with_delta(Duration::from_millis(16))?;
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.render_to(
        &frame.scene,
        wgpu::Color::BLACK,
        &view,
        [320, 180],
        &mut encoder,
    )?;
    queue.submit([encoder.finish()]);
    Ok(())
}
