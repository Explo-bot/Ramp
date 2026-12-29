//! Quello che cambia fra PC, browser e televisore e non sta negli altri moduli.
pub const WEB: bool = cfg!(web);
/// La Switch: è il programma del browser tradotto in C, con sotto switch/main.c al posto del JavaScript.
pub const NX: bool = cfg!(switch);
/// Televisore (o Switch): telecomando o controller, niente tastiera. Per provarlo sul PC: RUSTFLAGS="--cfg tv".
pub const TV: bool = cfg!(any(target_os = "android", tv, switch));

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
	#[cfg(web)]
	pub fn leave() {}
	#[cfg(switch)]
	pub fn leave() { #[link(wasm_import_module = "env")] unsafe extern "C" { fn ramp_quit(); } unsafe { ramp_quit() } }
}
#[cfg(target_os = "android")]
mod js {
	use miniquad::native::android::{ACTIVITY, attach_jni_env};
	/// Chiama un metodo senza argomenti o con un numero dell'attività Java.
	macro_rules! java { ($name:literal, $sig:literal $(, $a:expr)?) => { unsafe { let env = attach_jni_env(); miniquad::call_void_method!(env, ACTIVITY, $name, $sig $(, $a)?); } } }
	pub fn touch_device() -> bool { false }
	/// Il primo fotogramma è pronto: si può togliere la schermata di caricamento.
	pub fn ready() { java!("ready", "()V") }
	/// Quanti punti disegnare rispetto a 1280 x 720 (1 = tutti); poi il televisore ingrandisce.
	pub fn scale(k: f32) { java!("scale", "(I)V", (k * 720.0) as i32) }
	pub fn leave() { java!("leave", "()V") }
	#[unsafe(no_mangle)]
	pub extern "C" fn quad_main() { crate::app::run(); }
}
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod js {
	pub fn leave() { miniquad::window::quit() }
	pub fn touch_device() -> bool { false }
	pub fn ready() {}
	pub fn scale(_: f32) {}
}
pub use js::*;

#[cfg(switch)]
pub static PAGES: &[crate::net::Page] = &[];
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
	snd!("click", "drinkingbeer", "pissipissi", "roar", "drinkboom", "explosion", "iceclick", "endlevel", "step", "ping", "sottofondo", "sistep", "sunnyday", "quadro1", "quadro2", "quadro3", "quadro4", "quadro5", "quadro6", "quadro7", "quadro8", "quadro9", "quadro10")
};
