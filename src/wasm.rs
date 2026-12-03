//! WebAssembly-gränssnitt för redigeraren. Samma kärna som CLI:t.
//! Protokoll (genereras på JS-sidan av gen/redigerare.rs från samma tabell):
//!   alloc(n) -> ptr         reservera n byte för manus
//!   rita(ptr, n) -> ptr     ritar; svaret = [u32 längd][utf8: sidor \x01 varningar]
//!   frigor(ptr, n)          släpp manusbufferten
use std::cell::RefCell;

static LITE: &[u8] = include_bytes!("../lib/lite.bin");
thread_local! {
    static BIB: crate::pack::Bibliotek = crate::pack::las(LITE).expect("lite-paket");
    static SVAR: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n.max(1)); let p = v.as_mut_ptr(); std::mem::forget(v); p }

#[no_mangle]
pub unsafe extern "C" fn frigor(p: *mut u8, n: usize) { drop(Vec::from_raw_parts(p, 0, n.max(1))); }

#[no_mangle]
pub unsafe extern "C" fn rita(p: *const u8, n: usize) -> *const u8 {
    let manus = String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned();
    let serie = BIB.with(|b| crate::rendera(&manus, b));
    let text = format!("{}\u{1}{}", serie.sidor.join(""), serie.varningar.join("\n"));
    SVAR.with(|s| {
        let mut s = s.borrow_mut();
        s.clear();
        s.extend((text.len() as u32).to_le_bytes());
        s.extend(text.as_bytes());
        s.as_ptr()
    })
}
