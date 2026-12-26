//! Quello che cambia fra PC e browser e non sta negli altri moduli.
pub const WEB: bool = cfg!(target_arch = "wasm32");

#[cfg(target_arch = "wasm32")]
mod js {
	#[link(wasm_import_module = "env")]
	unsafe extern "C" { fn ramp_touch() -> i32; fn ramp_ready(); fn ramp_scale(k: f32); }
	/// Il caricatore controlla che pagina e programma vadano d'accordo.
	#[unsafe(no_mangle)]
	pub extern "C" fn ramp_crate_version() -> u32 { 1 }
	pub fn touch_device() -> bool { unsafe { ramp_touch() != 0 } }
	/// Il primo fotogramma è pronto: la pagina può togliere la schermata di caricamento.
	pub fn ready() { unsafe { ramp_ready() } }
	/// Quanti punti disegnare rispetto allo schermo (1 = tutti).
	pub fn scale(k: f32) { unsafe { ramp_scale(k) } }
}
#[cfg(not(target_arch = "wasm32"))]
mod js {
	pub fn touch_device() -> bool { false }
	pub fn ready() {}
	pub fn scale(_: f32) {}
}
pub use js::*;

/// La versione web che il PC consegna al telefono, chiusa dentro il programma da `costruisci.ps1`.
#[cfg(not(target_arch = "wasm32"))]
pub static PAGES: &[crate::net::Page] = {
	use crate::net::Page;
	macro_rules! snd { ($($n:literal),+) => { &[
		Page { path: "/index.html", kind: "text/html; charset=utf-8", gzip: false, data: include_bytes!("../web/index.html") },
		Page { path: "/ramp.js", kind: "application/javascript", gzip: false, data: include_bytes!("../web/ramp.js") },
		Page { path: "/gl.js", kind: "application/javascript", gzip: false, data: include_bytes!("../web/gl.js") },
		Page { path: "/ramp.wasm", kind: "application/wasm", gzip: true, data: include_bytes!("../web/ramp.wasm.gz") },
		Page { path: "/logo.png", kind: "image/png", gzip: false, data: include_bytes!("../assets/tex/Logo.png") },
		Page { path: "/icon.png", kind: "image/png", gzip: false, data: include_bytes!("../assets/tex/Icon.png") },
		$(Page { path: concat!("/snd/", $n, ".mp3"), kind: "audio/mpeg", gzip: false, data: include_bytes!(concat!("../web/snd/", $n, ".mp3")) }),+
	] } }
	snd!("click", "drinkingbeer", "pissipissi", "roar", "drinkboom", "explosion", "iceclick", "endlevel", "step", "ping", "sottofondo", "sistep", "sunnyday")
};
