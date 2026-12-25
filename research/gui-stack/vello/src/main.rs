//! vello prototype: draw a procedural image rotated 30 degrees on a paper-coloured page,
//! render offscreen on the GPU (wgpu) and save out.png.
use vello::kurbo::{Affine, Rect};
use vello::peniko::{Blob, Color, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat};
use vello::wgpu;
use vello::{AaConfig, RenderParams, Renderer, RendererOptions, Scene};

const W: u32 = 400;
const H: u32 = 280;

fn test_image() -> ImageData {
    let (w, h) = (160u32, 100u32);
    let mut px = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let edge = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            let c: [u8; 4] = if edge {
                [0, 0, 0, 255]
            } else if ((x / 20) + (y / 20)) % 2 == 0 {
                [220, 60, 60, 255]
            } else {
                [250, 230, 120, 255]
            };
            px.extend_from_slice(&c);
        }
    }
    ImageData {
        data: Blob::from(px),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width: w,
        height: h,
    }
}

fn main() {
    pollster::block_on(async {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .expect("adapter");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: adapter.features() & wgpu::Features::CLEAR_TEXTURE,
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .expect("device");
        let mut renderer = Renderer::new(
            &device,
            RendererOptions { antialiasing_support: vello::AaSupport::area_only(), ..Default::default() },
        )
        .expect("renderer");

        let mut scene = Scene::new();
        // page (paper)
        scene.fill(Fill::NonZero, Affine::IDENTITY, Color::from_rgb8(240, 235, 220), None, &Rect::new(0.0, 0.0, W as f64, H as f64));
        // rotate 30 degrees about the image centre, placed at (200,140)
        let t = Affine::translate((200.0, 140.0)) * Affine::rotate(30f64.to_radians()) * Affine::translate((-80.0, -50.0));
        scene.draw_image(&ImageBrush::new(test_image()), t);

        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        renderer
            .render_to_texture(&device, &queue, &scene, &view, &RenderParams {
                base_color: Color::WHITE,
                width: W,
                height: H,
                antialiasing_method: AaConfig::Area,
            })
            .expect("render");

        let bpr = (W * 4).next_multiple_of(256);
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (bpr * H) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(H) },
            },
            wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        );
        queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = slice.get_mapped_range().unwrap();
        let mut out = Vec::with_capacity((W * H * 4) as usize);
        for row in 0..H as usize {
            out.extend_from_slice(&data[row * bpr as usize..row * bpr as usize + (W * 4) as usize]);
        }
        image::RgbaImage::from_raw(W, H, out).unwrap().save("out.png").unwrap();
        println!("wrote out.png {W}x{H}");
    });
}
