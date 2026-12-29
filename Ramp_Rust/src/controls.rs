//! Comandi: tastiera, gamepad, joystick e schermo a tocco.
//!
//! Gamepad: levetta sinistra o croce, A salta, X spara, Y cambia arma (anche i grilletti destro e sinistro).
//! Joystick semplici: leva, pulsante 1 salta, 2 spara, 3 cambia arma.
//! Televisore: gamepad come sopra; telecomando: anello, OK o play salta, avanti veloce spara, indietro veloce
//! cambia arma, menu mostra tutto il quadro. I tasti li traduce `MainActivity.java`.
//! M (Start sul gamepad, MAP sullo schermo a tocco) mostra tutto il quadro o torna al personaggio.
//! Le cifre servono solo con l'opzione debug (`cheat` in player.rs).
use crate::hud::*;
use crate::math::*;
use crate::render::Renderer;
use crate::world::Input;
use miniquad::KeyCode;
use std::collections::{HashMap, HashSet};

pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;
pub const UP: u32 = 4;
pub const DOWN: u32 = 8;
pub const JUMP: u32 = 16;
pub const FIRE: u32 = 32;
pub const SWITCH: u32 = 64;
pub const START: u32 = 128;
/// Uscita: Indietro sul telecomando, Select sul gamepad (dalla tastiera ci pensa Esc, in app.rs).
pub const BACK: u32 = 256;
/// Solo televisore: OK al centro dell'anello del telecomando.
pub const OK: u32 = 512;
/// Il pulsante B del gamepad: torna indietro, ma solo nei menu.
pub const CANCEL: u32 = 1024;

#[cfg(target_arch = "wasm32")]
mod pad {
	#[link(wasm_import_module = "env")]
	unsafe extern "C" { fn ramp_pad() -> u32; }
	pub struct Pad;
	impl Pad { pub fn new() -> Pad { Pad } pub fn read(&mut self) -> u32 { unsafe { ramp_pad() } } }
}
#[cfg(any(target_os = "android", tv))]
pub mod pad {
	use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
	static NOW: AtomicU32 = AtomicU32::new(0);
	static HIT: AtomicU32 = AtomicU32::new(0); // premuti dall'ultimo fotogramma, anche se già lasciati
	pub fn signal(m: u32) { let before = NOW.swap(m, Relaxed); HIT.fetch_or(m & !before, Relaxed); }
	#[unsafe(no_mangle)]
	pub extern "C" fn Java_io_github_explobot_ramp_MainActivity_pad(_: *mut std::ffi::c_void, _: *mut std::ffi::c_void, m: i32) { signal(m as u32); }
	pub struct Pad(super::Remote);
	impl Pad {
		pub fn new() -> Pad { Pad(Default::default()) }
		pub fn read(&mut self) -> u32 { let m = NOW.load(Relaxed) | HIT.swap(0, Relaxed); self.0.read(m, miniquad::date::now()) }
	}
}
#[cfg(not(any(target_arch = "wasm32", target_os = "android", tv)))]
mod pad {
	use super::*;
	use gilrs::*;
	pub struct Pad { g: Option<Gilrs>, raw: HashMap<(GamepadId, u32), u32> }
	impl Pad {
		pub fn new() -> Pad { Pad { g: Gilrs::new().ok(), raw: HashMap::new() } }
		pub fn read(&mut self) -> u32 {
			let Some(g) = &mut self.g else { return 0 };
			while let Some(e) = g.next_event() {
				// i joystick senza schema noto danno solo il numero del pulsante
				match e.event {
					EventType::ButtonPressed(Button::Unknown, c) => if let Some(b) = [JUMP, FIRE, SWITCH].get((c.into_u32() & 0xFF) as usize) { self.raw.insert((e.id, c.into_u32()), *b); },
					EventType::ButtonReleased(Button::Unknown, c) => { self.raw.remove(&(e.id, c.into_u32())); }
					EventType::Disconnected => self.raw.retain(|k, _| k.0 != e.id),
					_ => {}
				}
			}
			let mut m = self.raw.values().fold(0, |a, b| a | b);
			for (_, p) in g.gamepads() {
				let mut on = |b: bool, k: u32| if b { m |= k; };
				let (x, y) = (p.value(Axis::LeftStickX), p.value(Axis::LeftStickY));
				let (dx, dy) = (p.value(Axis::DPadX), p.value(Axis::DPadY));
				on(x < -0.5 || dx < -0.5 || p.is_pressed(Button::DPadLeft), LEFT);
				on(x > 0.5 || dx > 0.5 || p.is_pressed(Button::DPadRight), RIGHT);
				on(y > 0.5 || dy > 0.5 || p.is_pressed(Button::DPadUp), UP);
				on(y < -0.5 || dy < -0.5 || p.is_pressed(Button::DPadDown), DOWN);
				on(p.is_pressed(Button::South), JUMP);
				on(p.is_pressed(Button::West) || p.is_pressed(Button::RightTrigger2), FIRE);
				on(p.is_pressed(Button::North) || p.is_pressed(Button::LeftTrigger2), SWITCH);
				on(p.is_pressed(Button::Start), START);
				on(p.is_pressed(Button::Select), BACK);
			}
			m
		}
	}
}

/// Con un pollice solo non si tengono premuti insieme anello e OK: se OK arriva appena lasciata una direzione, il salto
/// prosegue da quella parte.
#[cfg(any(target_os = "android", tv, test))]
#[derive(Default)]
pub struct Remote { side: u32, left_at: f64, ok: bool, until: f64 }
#[cfg(any(target_os = "android", tv, test))]
impl Remote {
	pub fn read(&mut self, m: u32, now: f64) -> u32 {
		let ok = m & OK != 0;
		let side = m & (LEFT | RIGHT);
		if ok && !self.ok && side == 0 && self.side != 0 && now - self.left_at < 0.35 { self.until = now + 0.7; }
		self.ok = ok;
		if side != 0 { (self.side, self.left_at, self.until) = (side, now, 0.0); }
		else if m & (UP | DOWN) != 0 { (self.side, self.until) = (0, 0.0); }
		(m & !OK) | if ok { JUMP } else { 0 } | if now < self.until { self.side } else { 0 }
	}
}

/// Croce a sinistra, pulsanti a destra: posizioni dall'angolo in basso, misure del pannello.
const PAD: V2 = v2(150.0, 140.0);
const ARROWS: [(u32, V2, f32); 4] = [(LEFT, v2(-82.0, 0.0), 180.0), (RIGHT, v2(82.0, 0.0), 0.0), (UP, v2(0.0, 82.0), 90.0), (DOWN, v2(0.0, -82.0), 270.0)];
const BUTTONS: [(u32, V2, f32, &str); 4] = [(START, v2(60.0, 350.0), 72.0, "MAP"), (JUMP, v2(110.0, 110.0), 140.0, "JUMP"), (FIRE, v2(255.0, 90.0), 110.0, "FIRE"), (SWITCH, v2(100.0, 250.0), 100.0, "SWITCH")];

/// Le cifre da 0 a 9, sopra le lettere e nel tastierino.
pub const DIGITS: [[KeyCode; 2]; 10] = [
	[KeyCode::Key0, KeyCode::Kp0], [KeyCode::Key1, KeyCode::Kp1], [KeyCode::Key2, KeyCode::Kp2], [KeyCode::Key3, KeyCode::Kp3],
	[KeyCode::Key4, KeyCode::Kp4], [KeyCode::Key5, KeyCode::Kp5], [KeyCode::Key6, KeyCode::Kp6],
	[KeyCode::Key7, KeyCode::Kp7], [KeyCode::Key8, KeyCode::Kp8], [KeyCode::Key9, KeyCode::Kp9],
];

/// Tenere premuto M (o Start, Menu, MAP) apre la modalità debug.
const LONG: f64 = 3.0;
#[derive(Default)]
pub struct Hold { since: Option<f64>, done: bool }
impl Hold {
	/// Vero una volta sola, quando il tasto è rimasto giù abbastanza.
	pub fn read(&mut self, down: bool, now: f64) -> bool {
		if !down { *self = Hold::default(); return false; }
		let since = *self.since.get_or_insert(now);
		if self.done || now - since < LONG { return false; }
		self.done = true;
		true
	}
}

pub struct Controls {
	pad: pad::Pad,
	keys: HashSet<KeyCode>,
	hit: Vec<KeyCode>, // premuti dall'ultimo fotogramma, anche se già lasciati
	pub touches: HashMap<u64, V2>,
	tapped: Vec<V2>,
	pub touched: bool,
	held: u32,
	screen: u32,
	pub pressed: u32,
	back: bool,
	pub back_hit: bool,
	hold: Hold,
	/// M è rimasto premuto abbastanza da aprire la modalità debug.
	pub unlocked: bool,
	/// Si ignora tutto finché non si lascia ogni tasto: quello che ha scelto una voce non fa anche saltare.
	pub quiet: bool,
}
impl Controls {
	pub fn new() -> Controls { Controls { pad: pad::Pad::new(), keys: HashSet::new(), hit: vec![], touches: HashMap::new(), tapped: vec![], touched: crate::web::touch_device(), held: 0, screen: 0, pressed: 0, back: false, back_hit: false, hold: Hold::default(), unlocked: false, quiet: false } }
	pub fn key(&mut self, k: KeyCode, down: bool) { if down { self.keys.insert(k); self.hit.push(k); } else { self.keys.remove(&k); } }
	pub fn touch(&mut self, id: u64, at: Option<V2>, start: bool) {
		self.touched = true;
		match at { Some(p) => { self.touches.insert(id, p); if start { self.tapped.push(p); } } None => { self.touches.remove(&id); } }
	}
	pub fn release(&mut self) { self.keys.clear(); self.touches.clear(); }
	/// Un gamepad viene usato in questo momento (serve al menu).
	pub fn pad_pressed(&self) -> u32 { self.pressed >> 8 }

	pub fn read(&mut self, playing: bool, w: f32, h: f32) -> Input {
		let hit = std::mem::take(&mut self.hit);
		let on = |k: KeyCode| self.keys.contains(&k) || hit.contains(&k);
		let digit = hit.iter().find_map(|k| DIGITS.iter().position(|d| d.contains(k)));
		let mut keys = 0;
		for (k, b) in [(KeyCode::Left, LEFT), (KeyCode::Right, RIGHT), (KeyCode::Up, UP), (KeyCode::Down, DOWN), (KeyCode::Space, JUMP), (KeyCode::Enter, FIRE), (KeyCode::KpEnter, FIRE), (KeyCode::Tab, SWITCH), (KeyCode::M, START)] { if on(k) { keys |= b; } }
		let tapped = std::mem::take(&mut self.tapped);
		self.screen = if playing { self.touches.values().chain(&tapped).fold(0, |m, p| m | under(*p, w, h)) } else { 0 };
		let pad = self.pad.read();
		let back = pad & BACK != 0 || !playing && pad & CANCEL != 0;
		self.back_hit = back && !self.back;
		self.back = back;
		// sulla Switch si salta anche con B, che nei menu torna indietro
		let pad = (if crate::web::NX && playing && pad & CANCEL != 0 { pad | JUMP } else { pad }) & 0xFF;
		// ogni fonte per conto suo: tenere premuto un tasto non copre il pulsante del gamepad
		let now = (keys | self.screen) | pad << 8;
		self.pressed = now & !self.held;
		self.held = now;
		let all = (now | now >> 8) & 0xFF;
		let new = (self.pressed | self.pressed >> 8) & 0xFF;
		self.unlocked = self.hold.read(all & START != 0, miniquad::date::now());
		self.quiet &= all != 0;
		if self.quiet { return Input { digit, ..Input::default() }; }
		let b = |m: u32| all & m != 0;
		Input { left: b(LEFT), right: b(RIGHT), up: b(UP), down: b(DOWN), jump: b(JUMP), fire: new & FIRE != 0, switch: new & SWITCH != 0, overview: new & START != 0 && new & FIRE == 0, digit }
	}
	/// Disegna i comandi sullo schermo: solo sul telefono, o appena si tocca lo schermo.
	pub fn draw(&self, h: &mut Hud, r: &mut Renderer) {
		if !self.touched { return; }
		let (disc, arrow) = (r.texture("disco"), r.texture("freccia"));
		let tint = |b: u32| if self.screen & b != 0 { rgba(1.0, 0.8, 0.2, 0.75) } else { rgba(0.25, 0.28, 0.3, 0.4) };
		for (b, d, deg) in ARROWS {
			let p = PAD + d;
			let q = h.place(BOTTOM_LEFT, [p.x - 46.0, -p.y - 46.0, 92.0, 92.0]);
			h.image(disc, q, tint(b));
			let q = h.place(BOTTOM_LEFT, [p.x - 27.6, -p.y - 27.6, 55.2, 55.2]);
			h.turned(arrow, q, deg, WHITE);
		}
		for (b, p, size, name) in BUTTONS {
			let q = h.place(BOTTOM_RIGHT, [-p.x - size / 2.0, -p.y - size / 2.0, size, size]);
			h.image(disc, q, tint(b));
			h.text(r, name, if size < 80.0 { 19.0 } else { 24.0 }, [q[0] + q[2] / 2.0, q[1] + q[3] / 2.0], Align::Center, 0.5, WHITE);
		}
	}
}
/// Pulsanti che si trovano sotto il dito.
fn under(p: V2, w: f32, h: f32) -> u32 {
	let k = h / 576.0;
	let q = v2(p.x / k, (h - p.y) / k);
	let d = q - PAD;
	if d.len() < 190.0 {
		// la croce è un'unica superficie: il dito può scivolare da una direzione all'altra
		if d.len() < 22.0 { return 0; }
		let d = d.norm();
		return (if d.x < -0.38 { LEFT } else if d.x > 0.38 { RIGHT } else { 0 }) | if d.y > 0.38 { UP } else if d.y < -0.38 { DOWN } else { 0 };
	}
	let right = v2((w - p.x) / k, q.y);
	BUTTONS.iter().find(|b| (right - b.1).len() < b.2 * 0.55).map_or(0, |b| b.0)
}
/// Sagoma bianca con il bordo sfumato; `inside` è positivo all'interno, con x e y da -1 a 1.
pub fn shape(inside: fn(f32, f32) -> f32) -> crate::image::Image {
	const N: usize = 128;
	let at = |i: usize| (i as f32 + 0.5) * 2.0 / N as f32 - 1.0;
	let px = (0..N * N).flat_map(|i| [255, 255, 255, ((inside(at(i % N), at(i / N)) * N as f32 / 3.0).clamp(0.0, 1.0) * 255.0) as u8]).collect();
	crate::image::Image { w: N as i32, h: N as i32, px }
}
pub fn disc(x: f32, y: f32) -> f32 { 1.0 - (x * x + y * y).sqrt() }
pub fn arrow(x: f32, y: f32) -> f32 { (x + 0.5).min(0.55 - x - y.abs()) }
