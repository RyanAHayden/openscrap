//! Windows' printing functions.

use std::ffi::c_void;

use image::RgbImage;
use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_PRINT_CANCELLED};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDCW, DEVMODEW, DIB_RGB_COLORS, DM_COLLATE,
    DM_COLOR, DM_COPIES, DM_DEFAULTSOURCE, DM_DUPLEX, DM_FORMNAME, DM_IN_BUFFER, DM_ORIENTATION,
    DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, DM_PRINTQUALITY, DM_YRESOLUTION,
    DMCOLLATE_TRUE, DMCOLOR_COLOR, DMCOLOR_MONOCHROME, DMDUP_HORIZONTAL, DMDUP_SIMPLEX,
    DMDUP_VERTICAL, DMORIENT_LANDSCAPE, DMORIENT_PORTRAIT, DMRES_DRAFT, DMRES_HIGH, DMRES_MEDIUM,
    DeleteDC, GetDeviceCaps, HALFTONE, HDC, LOGPIXELSX, LOGPIXELSY, PHYSICALOFFSETX,
    PHYSICALOFFSETY, SRCCOPY, SetBrushOrgEx, SetStretchBltMode, StretchDIBits,
};
use windows::Win32::Graphics::Printing::{
    ClosePrinter, DocumentPropertiesW, EnumPrintersW, GetDefaultPrinterW, GetPrinterW,
    OpenPrinterW, PRINTER_ATTRIBUTE_WORK_OFFLINE, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL,
    PRINTER_HANDLE, PRINTER_INFO_2W, PRINTER_INFO_4W,
};
use windows::Win32::Storage::Xps::{
    AbortDoc, DC_BINNAMES, DC_BINS, DC_COLLATE, DC_COPIES, DC_PAPERNAMES, DC_PAPERS, DC_PAPERSIZE,
    DOCINFOW, DeviceCapabilitiesW, EndDoc, EndPage, PRINTER_DEVICE_CAPABILITIES, StartDocW,
    StartPage,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{Error, HSTRING, PCWSTR, PWSTR, w};

use super::{AskedPaper, Dots, Printout, Settings, ToldPaper, ToldPrinter, WindowsCalls};
use crate::publish::PublishError;
use crate::publish::print::system::{Colour, Quality, Sides};

/// `DMPAPER_USER`: a paper of a size of its own.
const OWN_SIZE: i16 = 256;

/// Windows itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Windows;

impl WindowsCalls for Windows {
    fn names(&self) -> Result<Vec<String>, String> {
        let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
        let mut count = 0;
        let told = filled(|buffer, needed| {
            // SAFETY: the buffer is as long as is said, and both numbers outlive the call.
            unsafe { EnumPrintersW(flags, PCWSTR::null(), 4, buffer, needed, &mut count) }
        })
        .map_err(|why| format!("Windows could not list the printers: {why}"))?;
        let first = told.as_ptr().cast::<PRINTER_INFO_4W>();
        // SAFETY: Windows has put `count` of these at the start of the buffer, which is aligned for
        // them, and the names they point to are in it too.
        Ok((0..count as usize).map(|at| unsafe { text((*first.add(at)).pPrinterName) }).collect())
    }

    fn default_name(&self) -> Option<String> {
        let mut length = 0;
        // SAFETY: without a buffer only the length is told.
        let _ = unsafe { GetDefaultPrinterW(None, &mut length) };
        let mut name = vec![0u16; length as usize];
        // SAFETY: the buffer is as long as is said.
        let told = unsafe { GetDefaultPrinterW(Some(PWSTR(name.as_mut_ptr())), &mut length) };
        (told.as_bool() && !name.is_empty()).then(|| until_zero(&name))
    }

    fn printer(&self, name: &str) -> Result<ToldPrinter, String> {
        let _com = Com::start();
        let open = Open::new(name)?;
        let told = filled(|buffer, needed| {
            // SAFETY: the printer is open, and the buffer is as long as is said.
            unsafe { GetPrinterW(open.handle, 2, buffer, needed) }
        })
        .map_err(|why| format!("{name}: {why}"))?;
        // SAFETY: Windows has put one of these at the start of the buffer, which is aligned for it.
        let info = unsafe { &*told.as_ptr().cast::<PRINTER_INFO_2W>() };
        let device = Device { name: &open.name, port: info.pPortName };
        let mode = open.mode()?;
        let mode = mode.get();
        // SAFETY: a printer's mode has this side of the union.
        let own_paper = unsafe { mode.Anonymous1.Anonymous1.dmPaperSize };
        let papers = device.list::<u16>(DC_PAPERS, 1);
        let paper_names = device.list::<u16>(DC_PAPERNAMES, 64);
        let sizes = device.list::<i32>(DC_PAPERSIZE, 2);
        let papers = papers.iter().zip(paper_names.chunks_exact(64)).zip(sizes.chunks_exact(2));
        let trays = device.list::<u16>(DC_BINS, 1);
        let tray_names = device.list::<u16>(DC_BINNAMES, 24);
        // SAFETY: the texts are in `told`.
        let [driver, place, comment] =
            [info.pDriverName, info.pLocation, info.pComment].map(|one| unsafe { text(one) });
        Ok(ToldPrinter {
            driver,
            place,
            comment,
            status: info.Status,
            offline: info.Attributes & PRINTER_ATTRIBUTE_WORK_OFFLINE != 0,
            papers: papers
                .map(|((id, name), size)| ToldPaper {
                    id: *id,
                    name: until_zero(name),
                    size: [size[0], size[1]],
                })
                .collect(),
            paper: mode.dmFields.contains(DM_PAPERSIZE).then_some(own_paper as u16),
            trays: trays
                .iter()
                .zip(tray_names.chunks_exact(24))
                .map(|(id, name)| (*id, until_zero(name)))
                .collect(),
            two_sided: mode.dmFields.contains(DM_DUPLEX)
                && [DMDUP_VERTICAL, DMDUP_HORIZONTAL].contains(&mode.dmDuplex),
            most_copies: device.number(DC_COPIES).max(1) as u32,
            collates: device.number(DC_COLLATE) == 1,
        })
    }

    fn start(
        &self,
        printer: &str,
        title: &str,
        settings: &Settings,
    ) -> Result<Box<dyn Printout>, PublishError> {
        let com = Com::start();
        let open = Open::new(printer)?;
        let mut mode = open.mode()?;
        set(mode.get_mut(), settings);
        open.check(&mut mode)?;
        let failed = |why: Error| PublishError::Failed(format!("{printer}: {why}"));
        // SAFETY: the name and the mode, which is this printer's, outlive the call.
        let dc = unsafe { CreateDCW(w!("WINSPOOL"), &open.name, None, Some(mode.get())) };
        if dc.is_invalid() {
            return Err(failed(Error::from_thread()));
        }
        // From here on it is let go of whatever happens.
        let mut paper = PaperDc { dc, started: false, _com: com };
        let title = HSTRING::from(title);
        let info = DOCINFOW {
            cbSize: size_of::<DOCINFOW>() as i32,
            lpszDocName: PCWSTR(title.as_ptr()),
            ..Default::default()
        };
        // SAFETY: `info` and the title it points to outlive the call.
        if unsafe { StartDocW(dc, &info) } <= 0 {
            let why = Error::from_thread();
            // Some printers ask for a file first, which can be cancelled.
            let cancelled = [ERROR_CANCELLED, ERROR_PRINT_CANCELLED].map(|one| one.to_hresult());
            return Err(if cancelled.contains(&why.code()) {
                PublishError::Stopped
            } else {
                failed(why)
            });
        }
        paper.started = true;
        Ok(Box::new(paper))
    }
}

/// Set what is asked in the printer's mode. What is not asked stays the printer's own.
fn set(mode: &mut DEVMODEW, settings: &Settings) {
    let mut fields = mode.dmFields | DM_ORIENTATION | DM_PAPERSIZE | DM_COPIES;
    // A form's name or a size would win over the paper that is asked.
    fields &= !(DM_FORMNAME | DM_PAPERLENGTH | DM_PAPERWIDTH);
    // SAFETY: a printer's mode has this side of the union.
    let page = unsafe { &mut mode.Anonymous1.Anonymous1 };
    page.dmOrientation =
        if settings.landscape { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT } as i16;
    match settings.paper {
        AskedPaper::Id(id) => page.dmPaperSize = id as i16,
        AskedPaper::Size([width, height]) => {
            page.dmPaperSize = OWN_SIZE;
            (page.dmPaperWidth, page.dmPaperLength) = (width, height);
            fields |= DM_PAPERLENGTH | DM_PAPERWIDTH;
        }
    }
    page.dmCopies = i16::try_from(settings.copies).unwrap_or(i16::MAX);
    if let Some(tray) = settings.tray {
        page.dmDefaultSource = tray as i16;
        fields |= DM_DEFAULTSOURCE;
    }
    let quality = match settings.properties.quality {
        Quality::PrinterDefault => None,
        Quality::Draft => Some(DMRES_DRAFT),
        Quality::Normal => Some(DMRES_MEDIUM),
        Quality::Best => Some(DMRES_HIGH),
    };
    if let Some(quality) = quality {
        page.dmPrintQuality = quality as i16;
        fields |= DM_PRINTQUALITY;
        // With this one the quality would be read as dots per inch.
        fields &= !DM_YRESOLUTION;
    }
    if settings.copies > 1 {
        mode.dmCollate = DMCOLLATE_TRUE;
        fields |= DM_COLLATE;
    }
    let sides = match settings.properties.sides {
        Sides::PrinterDefault => None,
        Sides::One => Some(DMDUP_SIMPLEX),
        Sides::LongEdge => Some(DMDUP_VERTICAL),
        Sides::ShortEdge => Some(DMDUP_HORIZONTAL),
    };
    if let Some(sides) = sides {
        mode.dmDuplex = sides;
        fields |= DM_DUPLEX;
    }
    let colour = match settings.properties.colour {
        Colour::PrinterDefault => None,
        Colour::Colour => Some(DMCOLOR_COLOR),
        Colour::Grey => Some(DMCOLOR_MONOCHROME),
    };
    if let Some(colour) = colour {
        mode.dmColor = colour;
        fields |= DM_COLOR;
    }
    mode.dmFields = fields;
}

/// The paper in the printer, to draw on.
struct PaperDc {
    dc: HDC,
    /// Whether there is something to take back when it is not finished.
    started: bool,
    _com: Com,
}

impl Printout for PaperDc {
    fn dots(&self) -> Dots {
        // SAFETY: the DC is open as long as `self`.
        let told = |what| f64::from(unsafe { GetDeviceCaps(Some(self.dc), what) });
        Dots {
            per_inch: [told(LOGPIXELSX), told(LOGPIXELSY)],
            cut: [told(PHYSICALOFFSETX), told(PHYSICALOFFSETY)],
        }
    }

    fn side(&mut self, picture: Option<(&RgbImage, [i32; 4])>) -> Result<(), String> {
        // SAFETY: the DC is open as long as `self`.
        if unsafe { StartPage(self.dc) } <= 0 {
            return Err(not_taken());
        }
        if let Some((picture, place)) = picture {
            self.draw(picture, place)?;
        }
        // SAFETY: as above.
        if unsafe { EndPage(self.dc) } <= 0 { Err(not_taken()) } else { Ok(()) }
    }

    fn finish(mut self: Box<Self>) -> Result<(), String> {
        // SAFETY: the DC is open as long as `self`.
        if unsafe { EndDoc(self.dc) } <= 0 {
            return Err(not_taken());
        }
        self.started = false;
        Ok(())
    }
}

impl PaperDc {
    fn draw(&self, picture: &RgbImage, [x, y, width, height]: [i32; 4]) -> Result<(), String> {
        let (wide, high) = picture.dimensions();
        // Windows wants the lowest row first, blue before red, and rows of whole fours of bytes.
        let row = (wide as usize * 3).next_multiple_of(4);
        let mut bits = Vec::with_capacity(row * high as usize);
        for line in picture.rows().rev() {
            bits.extend(line.flat_map(|dot| [dot[2], dot[1], dot[0]]));
            bits.resize(bits.len().next_multiple_of(row), 0);
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: wide as i32,
                biHeight: high as i32,
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let bits = bits.as_ptr().cast::<c_void>();
        // SAFETY: the DC is open as long as `self`; `bits` holds the rows `info` tells of, and both
        // outlive the call.
        let drawn = unsafe {
            SetStretchBltMode(self.dc, HALFTONE);
            let _ = SetBrushOrgEx(self.dc, 0, 0, None);
            let (wide, high) = (wide as i32, high as i32);
            let (from, how) = (Some(bits), DIB_RGB_COLORS);
            StretchDIBits(self.dc, x, y, width, height, 0, 0, wide, high, from, &info, how, SRCCOPY)
        };
        if drawn <= 0 { Err(not_taken()) } else { Ok(()) }
    }
}

impl Drop for PaperDc {
    fn drop(&mut self) {
        // SAFETY: the DC is open, and not used after this.
        unsafe {
            if self.started {
                AbortDoc(self.dc);
            }
            let _ = DeleteDC(self.dc);
        }
    }
}

fn not_taken() -> String {
    let why = Error::from_thread();
    if why.code().is_ok() {
        "The printer did not take the pages.".to_string()
    } else {
        format!("The printer did not take the pages: {why}")
    }
}

/// COM on this thread, which some printers' own programs need.
struct Com(bool);

impl Com {
    fn start() -> Com {
        // SAFETY: it is ended on the same thread, as `Com` cannot leave it with the DC it is kept with.
        Com(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: it was started on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// An open printer.
struct Open {
    name: HSTRING,
    handle: PRINTER_HANDLE,
}

impl Open {
    fn new(name: &str) -> Result<Open, String> {
        let (wide, mut handle) = (HSTRING::from(name), PRINTER_HANDLE::default());
        // SAFETY: the name and the handle outlive the call.
        unsafe { OpenPrinterW(&wide, &mut handle, None) }
            .map_err(|why| format!("{name}: {why}"))?;
        Ok(Open { name: wide, handle })
    }

    /// What the printer is set to for this person.
    fn mode(&self) -> Result<Mode, String> {
        // SAFETY: without a buffer only its length is told.
        let length = unsafe { DocumentPropertiesW(None, self.handle, &self.name, None, None, 0) };
        let length = usize::try_from(length).unwrap_or(0);
        if length < size_of::<DEVMODEW>() {
            return Err(self.no_mode());
        }
        let mut mode = Mode(vec![0; length.div_ceil(8)]);
        let to = Some(mode.get_mut() as *mut DEVMODEW);
        // SAFETY: the buffer is as long as the printer said.
        let told = unsafe {
            DocumentPropertiesW(None, self.handle, &self.name, to, None, DM_OUT_BUFFER.0)
        };
        if told < 0 { Err(self.no_mode()) } else { Ok(mode) }
    }

    /// Let the printer make what is set fit together.
    fn check(&self, mode: &mut Mode) -> Result<(), String> {
        let from = Mode(mode.0.clone());
        let (to, from) = (Some(mode.get_mut() as *mut DEVMODEW), Some(from.get() as *const _));
        let how = (DM_IN_BUFFER | DM_OUT_BUFFER).0;
        // SAFETY: both buffers are as long as the printer said, and outlive the call.
        let told = unsafe { DocumentPropertiesW(None, self.handle, &self.name, to, from, how) };
        if told < 0 { Err(self.no_mode()) } else { Ok(()) }
    }

    fn no_mode(&self) -> String {
        format!("The settings of {} could not be read.", self.name)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: it is open, and not used after this.
        let _ = unsafe { ClosePrinter(self.handle) };
    }
}

/// A printer's settings, with what its own program keeps after them. Eights of bytes, to be aligned.
struct Mode(Vec<u64>);

impl Mode {
    fn get(&self) -> &DEVMODEW {
        // SAFETY: the buffer is at least as long (see `Open::mode`), aligned, and all bytes are valid.
        unsafe { &*self.0.as_ptr().cast() }
    }

    fn get_mut(&mut self) -> &mut DEVMODEW {
        // SAFETY: as in `get`.
        unsafe { &mut *self.0.as_mut_ptr().cast() }
    }
}

/// A printer to ask what it can do.
struct Device<'a> {
    name: &'a HSTRING,
    port: PWSTR,
}

impl Device<'_> {
    fn number(&self, what: PRINTER_DEVICE_CAPABILITIES) -> i32 {
        let port = PCWSTR(self.port.0);
        // SAFETY: the texts outlive the call, and without a buffer nothing is written.
        unsafe { DeviceCapabilitiesW(self.name, port, what, None, None) }
    }

    /// A list of which each entry has `each` of `T`; empty when there is none.
    fn list<T: Copy + Default>(&self, what: PRINTER_DEVICE_CAPABILITIES, each: usize) -> Vec<T> {
        let count = usize::try_from(self.number(what)).unwrap_or(0);
        if count == 0 {
            return Vec::new();
        }
        let mut list = vec![T::default(); count * each];
        let (port, to) = (PCWSTR(self.port.0), Some(PWSTR(list.as_mut_ptr().cast())));
        // SAFETY: there is room for as many as it said there are.
        let told = unsafe { DeviceCapabilitiesW(self.name, port, what, to, None) };
        list.truncate(usize::try_from(told).unwrap_or(0) * each);
        list
    }
}

/// What Windows puts in a buffer, after it is asked how long that is to be. It is in eights of
/// bytes, to be aligned for what is in it.
fn filled(
    mut ask: impl FnMut(Option<&mut [u8]>, &mut u32) -> windows::core::Result<()>,
) -> windows::core::Result<Vec<u64>> {
    let mut needed = 0;
    let first = ask(None, &mut needed);
    if needed == 0 {
        return first.map(|()| Vec::new());
    }
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
    // SAFETY: these are the buffer's own bytes, and any byte is valid in it.
    let bytes = unsafe {
        std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), buffer.len() * 8)
    };
    ask(Some(bytes), &mut needed)?;
    Ok(buffer)
}

/// The text up to the first zero, or all of it, without the spaces around it: some printers' papers
/// have them.
fn until_zero(text: &[u16]) -> String {
    let end = text.iter().position(|one| *one == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end]).trim().to_string()
}

/// # Safety
/// It is null, or points to a text that ends in a zero.
unsafe fn text(from: PWSTR) -> String {
    // SAFETY: as above.
    if from.is_null() { String::new() } else { String::from_utf16_lossy(unsafe { from.as_wide() }) }
}
