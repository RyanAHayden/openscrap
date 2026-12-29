//! The first copies to and from the graphics card. A graphics driver makes shaders of its own for
//! them, one for each kind of copy, and reads and writes the files it keeps those in. That takes up to
//! seconds when the disk is slow or another program has the files, and the driver holds the whole
//! device meanwhile: a window on it waits, whichever thread copies. So each kind is done once before
//! the window is seen. See `research/performance.md`.

use vello::wgpu;

/// How many bytes are written to a buffer, and cleared in one. Mesa's driver for AMD has some 50
/// shaders for these. Which one it takes depends on how many bytes there are, how many are left over of
/// 16, and where within 256 they start, in the card's memory: that is another place for each buffer.
/// These, each from everywhere, get it to make them all: no other size or place found one more.
const WRITTEN: [u64; 13] =
    [4, 1024, 1028, 1032, 1036, 2052, 2056, 2060, 2064, 8992, 8996, 9000, 9004];
const CLEARED: [u64; 9] = [4, 8, 12, 16, 2052, 2056, 2060, 2064, 9000];
/// The size of the pictures and buffers.
const SIDE: u32 = 256;
const BYTES: usize = SIDE as usize * SIDE as usize * 4;

/// Do once what vello and [`super::Gpu`] do with buffers and pictures, and wait for it.
pub(crate) fn copy_once(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    use wgpu::{BufferUsages as Buffers, TextureUsages as Textures};
    let buffer = |usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("first copies"),
            size: BYTES as u64,
            usage,
            mapped_at_creation: false,
        })
    };
    // Written from the window's own memory, as wgpu's `write_buffer` does.
    let from = buffer(Buffers::MAP_WRITE | Buffers::COPY_SRC);
    let work = buffer(Buffers::STORAGE | Buffers::COPY_DST);
    let back = buffer(Buffers::MAP_READ | Buffers::COPY_DST);
    let size = wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 };
    let texture = |usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("first copies"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: usage | Textures::TEXTURE_BINDING | Textures::COPY_SRC,
            view_formats: &[],
        })
    };
    // vello's room for pictures, a larger one it moves them to, and what a page is drawn into.
    let (room, larger) = (texture(Textures::COPY_DST), texture(Textures::COPY_DST));
    let page = texture(Textures::STORAGE_BINDING);
    let rows = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(SIDE * 4),
        rows_per_image: Some(SIDE),
    };

    queue.write_texture(room.as_image_copy(), &vec![0; BYTES], rows, size);
    let mut encoder = device.create_command_encoder(&Default::default());
    for bytes in WRITTEN {
        for place in (0..256).step_by(16) {
            encoder.copy_buffer_to_buffer(&from, place, &work, 0, bytes);
            encoder.copy_buffer_to_buffer(&from, 0, &work, place, bytes);
        }
    }
    for bytes in CLEARED {
        for place in (0..256).step_by(4) {
            encoder.clear_buffer(&work, place, Some(bytes));
        }
    }
    encoder.copy_texture_to_texture(room.as_image_copy(), larger.as_image_copy(), size);
    let back = wgpu::TexelCopyBufferInfo { buffer: &back, layout: rows };
    encoder.copy_texture_to_buffer(page.as_image_copy(), back, size);
    queue.submit([encoder.finish()]);
    device.poll(wgpu::PollType::wait_indefinitely()).map(drop).map_err(|e| e.to_string())
}
