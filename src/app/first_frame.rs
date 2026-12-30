//! The window's first frame. eframe shows the window as soon as that frame is handed to the graphics
//! card, and the window then answers nobody until the card has drawn it. Without a graphics card
//! that is seconds: Windows' software renderer also makes its programs then. So the page's drawing
//! is waited for before the window is seen. See `research/performance.md`.

use std::time::Duration;

use eframe::wgpu::{Device, PollType};

/// A graphics card that takes longer than this does not keep the window away.
const LONGEST: Duration = Duration::from_secs(20);

/// Wait until all that was handed to this graphics card is drawn.
pub fn wait_until_drawn(device: &Device) {
    let wait = PollType::Wait { submission_index: None, timeout: Some(LONGEST) };
    if let Err(e) = device.poll(wait) {
        eprintln!("the first page is not drawn yet: {e}");
    }
}
