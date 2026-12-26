//! Files dropped on the window on Wayland, where winit tells nothing of them: a data device of our
//! own on the window's connection, listened to on a thread of its own.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use eframe::egui_wgpu::wgpu::rwh::{HasDisplayHandle, RawDisplayHandle};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::pipe::{PipeFlags, pipe_with};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_data_device::{self, WlDataDevice};
use wayland_client::protocol::wl_data_device_manager::{DndAction, WlDataDeviceManager};
use wayland_client::protocol::wl_data_offer::{self, WlDataOffer};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};

use super::Drop as Files;

/// The form files are handed over in: a line for each, as an address.
const FILES: &str = "text/uri-list";
/// How long the other program may take to hand them over.
const HANDOVER: Timespec = Timespec { tv_sec: 3, tv_nsec: 0 };

/// Listens until it is dropped.
#[derive(Debug)]
pub(super) struct Listener {
    /// Closed to end the thread.
    stop: Option<OwnedFd>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        // The connection closes after this: nothing may still use it.
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Listen on the window's connection; `None` when it is no Wayland one. The files dropped are put
/// in `told`.
pub(super) fn listen(
    frame: &eframe::Frame,
    ctx: &egui::Context,
    told: Arc<Mutex<VecDeque<Files>>>,
) -> Option<Listener> {
    let RawDisplayHandle::Wayland(handle) = frame.display_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: the pointer is the open connection of the window `frame` is of. The app, and in it
    // the listener, goes before the window's connection does, and the listener's drop waits for
    // the thread that uses it.
    let backend = unsafe { Backend::from_foreign_display(handle.display.as_ptr().cast()) };
    let connection = Connection::from_backend(backend);
    let (stopped, stop) = pipe_with(PipeFlags::CLOEXEC).ok()?;
    let ctx = ctx.clone();
    let thread = std::thread::spawn(move || {
        if let Err(why) = run(&connection, &stopped, State::new(ctx, told)) {
            eprintln!("files dropped on the window are not heard of: {why}");
        }
    });
    Some(Listener { stop: Some(stop), thread: Some(thread) })
}

struct State {
    ctx: egui::Context,
    told: Arc<Mutex<VecDeque<Files>>>,
    /// The offers made, and whether each has files.
    offers: HashMap<ObjectId, bool>,
    /// The one dragged over the window, and where, in points.
    over: Option<(WlDataOffer, egui::Pos2)>,
}

impl State {
    fn new(ctx: egui::Context, told: Arc<Mutex<VecDeque<Files>>>) -> State {
        State { ctx, told, offers: HashMap::new(), over: None }
    }

    fn end(&mut self, offer: &WlDataOffer) {
        self.offers.remove(&offer.id());
        offer.destroy();
    }
}

fn run(connection: &Connection, stopped: &OwnedFd, mut state: State) -> Result<(), String> {
    let say = |e: &dyn std::fmt::Display| e.to_string();
    let (globals, mut queue) = registry_queue_init::<State>(connection).map_err(|e| say(&e))?;
    let handle = queue.handle();
    let seat: WlSeat = globals.bind(&handle, 1..=1, ()).map_err(|e| say(&e))?;
    let manager: WlDataDeviceManager = globals.bind(&handle, 1..=3, ()).map_err(|e| say(&e))?;
    let device = manager.get_data_device(&seat, &handle, ());
    loop {
        queue.dispatch_pending(&mut state).map_err(|e| say(&e))?;
        queue.flush().map_err(|e| say(&e))?;
        let Some(reading) = queue.prepare_read() else { continue };
        let ended = {
            let mut both = [
                PollFd::from_borrowed_fd(reading.connection_fd(), PollFlags::IN),
                PollFd::new(stopped, PollFlags::IN),
            ];
            match poll(&mut both, None) {
                Err(rustix::io::Errno::INTR) => continue,
                Err(why) => return Err(why.to_string()),
                Ok(_) => !both[1].revents().is_empty(),
            }
        };
        if ended {
            break;
        }
        // The window's own thread may have read them already.
        let _ = reading.read();
    }
    if device.version() >= 2 {
        device.release();
    }
    let _ = queue.flush();
    Ok(())
}

/// Ask the other program for the files, and wait for them.
fn receive(connection: &Connection, offer: &WlDataOffer) -> Option<Vec<PathBuf>> {
    let (ours, theirs) = pipe_with(PipeFlags::CLOEXEC).ok()?;
    offer.receive(FILES.to_string(), theirs.as_fd());
    connection.flush().ok()?;
    drop(theirs);
    let mut from = std::fs::File::from(ours);
    let (mut list, mut part) = (Vec::new(), [0; 4096]);
    loop {
        if poll(&mut [PollFd::new(&from, PollFlags::IN)], Some(&HANDOVER)).ok()? == 0 {
            return None;
        }
        match from.read(&mut part).ok()? {
            0 => return Some(files_in(&list)),
            read => list.extend_from_slice(&part[..read]),
        }
    }
}

/// The files of this computer in a list of addresses.
fn files_in(list: &[u8]) -> Vec<PathBuf> {
    let lines = list.split(|byte| matches!(byte, b'\r' | b'\n'));
    lines
        .filter_map(|line| {
            let after = line.strip_prefix(b"file://")?;
            // A computer's name can stand before the path.
            let path = &after[after.iter().position(|byte| *byte == b'/')?..];
            Some(PathBuf::from(std::ffi::OsString::from_vec(unescaped(path))))
        })
        .collect()
}

/// An address's `%20` and the like as the bytes they stand for.
fn unescaped(text: &[u8]) -> Vec<u8> {
    let digit = |at: usize| text.get(at).and_then(|digit| char::from(*digit).to_digit(16));
    let (mut plain, mut at) = (Vec::with_capacity(text.len()), 0);
    while at < text.len() {
        match (text[at], digit(at + 1), digit(at + 2)) {
            (b'%', Some(high), Some(low)) => {
                plain.push((high * 16 + low) as u8);
                at += 3;
            }
            (byte, ..) => {
                plain.push(byte);
                at += 1;
            }
        }
    }
    plain
}

impl Dispatch<WlDataDevice, ()> for State {
    fn event(
        state: &mut State,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        (): &(),
        connection: &Connection,
        _: &QueueHandle<State>,
    ) {
        let at = |x: f64, y: f64| egui::pos2(x as f32, y as f32) / state.ctx.zoom_factor();
        match event {
            wl_data_device::Event::Enter { serial, x, y, id: Some(offer), .. } => {
                if state.offers.get(&offer.id()).copied().unwrap_or(false) {
                    offer.accept(serial, Some(FILES.to_string()));
                    if offer.version() >= 3 {
                        offer.set_actions(DndAction::Copy, DndAction::Copy);
                    }
                    state.over = Some((offer, at(x, y)));
                } else {
                    offer.accept(serial, None);
                    state.end(&offer);
                }
            }
            wl_data_device::Event::Motion { x, y, .. } => {
                let now = at(x, y);
                if let Some((_, at)) = &mut state.over {
                    *at = now;
                }
            }
            wl_data_device::Event::Leave => {
                if let Some((offer, _)) = state.over.take() {
                    state.end(&offer);
                }
            }
            wl_data_device::Event::Drop => {
                let Some((offer, at)) = state.over.take() else { return };
                if let Some(files) = receive(connection, &offer) {
                    if offer.version() >= 3 {
                        offer.finish();
                    }
                    if !files.is_empty()
                        && let Ok(mut told) = state.told.lock()
                    {
                        told.push_back(Files { files, at: Some(at) });
                    }
                    state.ctx.request_repaint();
                }
                state.end(&offer);
            }
            // What was copied somewhere is no drop.
            wl_data_device::Event::Selection { id: Some(offer) } => state.end(&offer),
            _ => {}
        }
    }

    event_created_child!(State, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for State {
    fn event(
        state: &mut State,
        offer: &WlDataOffer,
        event: wl_data_offer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = event {
            *state.offers.entry(offer.id()).or_default() |= mime_type == FILES;
        }
    }
}

/// These tell nothing that is needed.
macro_rules! passed_over {
    ($($what:ty, $event:ty, $data:ty;)*) => {$(
        impl Dispatch<$what, $data> for State {
            fn event(
                _: &mut State,
                _: &$what,
                _: $event,
                _: &$data,
                _: &Connection,
                _: &QueueHandle<State>,
            ) {
            }
        }
    )*};
}

passed_over! {
    WlRegistry, wl_registry::Event, GlobalListContents;
    WlSeat, wl_seat::Event, ();
    WlDataDeviceManager, wayland_client::protocol::wl_data_device_manager::Event, ();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_of_addresses_gives_its_files() {
        let list = b"# from a file manager\r\nfile:///home/me/My%20Photos/caf%C3%A9.jpg\r\n\
                     http://example.org/a.png\r\nfile://here/tmp/100%.png\r\n";
        let files = files_in(list);
        assert_eq!(files, ["/home/me/My Photos/café.jpg", "/tmp/100%.png"].map(PathBuf::from));
    }
}
