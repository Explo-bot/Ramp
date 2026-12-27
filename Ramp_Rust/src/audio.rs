//! Suoni. Sul PC li riproduce quad-snd, nel browser quello del browser: qui si decide quanto si sentono.
use crate::math::*;
use crate::world::{Sfx, World};

/// Suoni singoli (nell'ordine di Sfx) e poi continui (nell'ordine di Loop).
macro_rules! sounds { ($m:ident) => { $m!["click", "drinkingbeer", "pissipissi", "roar", "drinkboom", "explosion", "iceclick", "endlevel", "step", "ping", "sottofondo", "sistep", "sunnyday", "quadro1", "quadro2", "quadro3", "quadro4", "quadro5", "quadro6", "quadro7", "quadro8", "quadro9", "quadro10"] } }
/// Da qui in poi ci sono le musiche dei quadri dei libri: si caricano solo quando servono.
const TUNES: usize = 13;

#[cfg(target_arch = "wasm32")]
mod out {
	#[link(wasm_import_module = "env")]
	unsafe extern "C" { fn ramp_snd_play(i: i32, v: f32); fn ramp_snd_loop(i: i32, v: f32); fn ramp_snd_load(p: *const u8, n: usize, now: usize); }
	pub struct Out;
	impl Out {
		pub fn new() -> Out { macro_rules! names { ($($n:literal),+) => { concat!($($n, " "),+) } } let s: &str = sounds!(names); unsafe { ramp_snd_load(s.as_ptr(), s.len(), super::TUNES) }; Out }
		pub fn play(&mut self, i: usize, v: f32) { unsafe { ramp_snd_play(i as i32, v) } }
		/// Volume negativo: fermo.
		pub fn set_loop(&mut self, i: usize, v: f32) { unsafe { ramp_snd_loop(i as i32, v) } }
	}
}
#[cfg(not(target_arch = "wasm32"))]
mod out {
	use quad_snd::*;
	use std::sync::mpsc::{Receiver, Sender, channel};
	macro_rules! files { ($($n:literal),+) => { [$(include_bytes!(concat!("../assets/snd/", $n, ".ogg")) as &[u8]),+] } }
	/// Un filo a parte legge i suoni e li suona: cambiare musica non ferma il gioco.
	pub struct Out(Sender<(usize, f32, bool)>);
	impl Out {
		pub fn new() -> Out { let (tx, rx) = channel(); std::thread::spawn(move || run(rx)); Out(tx) }
		pub fn play(&mut self, i: usize, v: f32) { _ = self.0.send((i, v, false)); }
		pub fn set_loop(&mut self, i: usize, v: f32) { _ = self.0.send((i, v, true)); }
	}
	fn run(rx: Receiver<(usize, f32, bool)>) {
		let ctx = AudioContext::new();
		let files = sounds!(files);
		let mut list: Vec<Option<Sound>> = files.iter().enumerate().map(|(i, d)| (i < super::TUNES).then(|| Sound::load(&ctx, d))).collect();
		let mut loops: Vec<Option<Playback>> = files.iter().map(|_| None).collect();
		while let Ok((i, v, looped)) = rx.recv() {
			if looped && v < 0.0 {
				if let Some(p) = loops[i].take() { p.stop(&ctx); }
				if i >= super::TUNES { if let Some(s) = list[i].take() { s.delete(&ctx); } }
			} else if let (true, Some(p)) = (looped, &loops[i]) { p.set_volume(&ctx, v); }
			else {
				let p = list[i].get_or_insert_with(|| Sound::load(&ctx, files[i])).play(&ctx, PlaySoundParams { looped, volume: v });
				if looped { loops[i] = Some(p); }
			}
		}
	}
}

pub struct Audio { out: out::Out, last: [f32; 5], tune: usize }
impl Audio {
	pub fn new() -> Audio { Audio { out: out::Out::new(), last: [-1.0; 5], tune: 10 } }
	/// Ferma i suoni continui: ripartono al prossimo aggiornamento.
	pub fn silence(&mut self) { for i in 0..self.last.len() { self.last[i] = -1.0; let k = self.at(i); self.out.set_loop(k, -1.0); } }
	fn at(&self, i: usize) -> usize { if i == 2 { self.tune } else { 8 + i } }
	pub fn update(&mut self, w: &mut World) {
		// ogni quadro dei libri ha la sua musica; il risveglio tiene quella del Paese dei Sogni
		let tune = if w.dream() { TUNES - 1 + w.d.n.min(10) } else { 10 };
		if tune != self.tune { self.out.set_loop(self.tune, -1.0); self.tune = tune; self.last[2] = -1.0; }
		// chi ascolta è la telecamera del gioco 2D, dieci unità davanti alla scena
		let cam = w.cam;
		let far = (w.ortho / 22.0).powi(2); // tutto il quadro in vista: ci si allontana, ma si sente ancora
		let gain = |at: V2, reach: f32, v: f32| { let reach = reach * far.max(1.0); let d = at - cam; v * (reach / (d.dot(d) + 100.0).sqrt()).min(1.0) };
		for s in std::mem::take(&mut w.sounds) {
			let i = match s.sfx { Sfx::Click => 0, Sfx::Drinking => 1, Sfx::Pissing => 2, Sfx::Roar => 3, Sfx::DrinkBoom => 4, Sfx::Explosion => 5, Sfx::Ice => 6, Sfx::EndLevel => 7 };
			self.out.play(i, gain(s.at, s.reach, s.volume));
		}
		let me = w.o[w.players[w.me.max(1) - 1].obj].pos;
		let from = [(me, 2.0, 1.0), (me, 2.0, 1.0), if w.dream() { (cam, 19.9, w.music_volume * 0.6) } else { (w.o[w.i_arcade].pos, 19.9, w.music_volume) }, (w.o[w.i_aliens].pos, 4.52, 1.0), (w.o[w.i_birds].pos, 23.53, 0.103)];
		for (i, (at, reach, v)) in from.into_iter().enumerate() {
			let v = if w.loops[i] { gain(at, reach, v) } else { -1.0 };
			if (v - self.last[i]).abs() < 0.002 && (v < 0.0) == (self.last[i] < 0.0) { continue; }
			self.last[i] = v;
			let k = self.at(i);
			self.out.set_loop(k, v);
		}
	}
}
