//! A virtual mouse for a wlroots compositor (zwlr_virtual_pointer_v1), driven from stdin. T4 uses it to
//! drive the editor prototype's real window inside a private headless sway.
//!
//! Usage: `WAYLAND_DISPLAY=<headless socket> vpointer <output width> <output height> < script`
//! Script lines: `move X Y` (absolute, output pixels), `down`, `up`, `sleep MS`, `# comment`.
use std::io::BufRead;
use std::time::{Duration, Instant};

use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

const BTN_LEFT: u32 = 0x110;

#[derive(Default)]
struct State {
    seat: Option<wl_seat::WlSeat>,
    manager: Option<ZwlrVirtualPointerManagerV1>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(s: &mut Self, reg: &wl_registry::WlRegistry, ev: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, version } = ev {
            match interface.as_str() {
                "wl_seat" if s.seat.is_none() => s.seat = Some(reg.bind(name, version.min(7), qh, ())),
                "zwlr_virtual_pointer_manager_v1" => s.manager = Some(reg.bind(name, version.min(2), qh, ())),
                _ => {}
            }
        }
    }
}

macro_rules! ignore {
    ($t:ty) => {
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    };
}
ignore!(wl_seat::WlSeat);
ignore!(ZwlrVirtualPointerManagerV1);
ignore!(ZwlrVirtualPointerV1);

fn main() {
    let args: Vec<u32> = std::env::args().skip(1).map(|a| a.parse().expect("number")).collect();
    let (w, h) = (args[0], args[1]);
    let conn = Connection::connect_to_env().expect("wayland");
    let mut q = conn.new_event_queue();
    let qh = q.handle();
    conn.display().get_registry(&qh, ());
    let mut st = State::default();
    q.roundtrip(&mut st).unwrap();
    let mgr = st.manager.clone().expect("compositor has no zwlr_virtual_pointer_manager_v1");
    let ptr = mgr.create_virtual_pointer(st.seat.as_ref(), &qh, ());
    q.roundtrip(&mut st).unwrap();
    let t0 = Instant::now();
    let now = || t0.elapsed().as_millis() as u32;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["move", x, y] => {
                ptr.motion_absolute(now(), x.parse().unwrap(), y.parse().unwrap(), w, h);
                ptr.frame();
            }
            ["down"] => {
                ptr.button(now(), BTN_LEFT, wl_pointer::ButtonState::Pressed);
                ptr.frame();
            }
            ["up"] => {
                ptr.button(now(), BTN_LEFT, wl_pointer::ButtonState::Released);
                ptr.frame();
            }
            ["sleep", ms] => std::thread::sleep(Duration::from_millis(ms.parse().unwrap())),
            [] => {}
            [c, ..] if c.starts_with('#') => {}
            _ => panic!("bad line: {line}"),
        }
        q.roundtrip(&mut st).unwrap();
        std::thread::sleep(Duration::from_millis(30));
    }
    ptr.destroy();
    q.roundtrip(&mut st).unwrap();
}
