//! Suoni. Sul PC li riproduce quad-snd, nel browser quello del browser: qui si decide quanto si sentono.
use crate::math::*;
use crate::world::{Sfx, World};

/// Suoni singoli (nell'ordine di Sfx) e poi continui (nell'ordine di Loop).
macro_rules! sounds { ($m:ident) => { $m!["click", "drinkingbeer", "pissipissi", "roar", "drinkboom", "explosion", "iceclick", "endlevel", "step", "ping", "sottofondo", "sistep", "sunnyday"] } }

#[cfg(target_arch = "wasm32")]
mod out {
	#[link(wasm_import_module = "env")]
	unsafe extern "C" { fn ramp_snd_play(i: i32, v: f32); fn ramp_snd_loop(i: i32, v: f32); fn ramp_snd_load(p: *const u8, n: usize); }
	pub struct Out;
	impl Out {
		pub fn new() -> Out { macro_rules! names { ($($n:literal),+) => { concat!($($n, " "),+) } } let s: &str = sounds!(names); unsafe { ramp_snd_load(s.as_ptr(), s.len()) }; Out }
		pub fn play(&mut self, i: usize, v: f32) { unsafe { ramp_snd_play(i as i32, v) } }
		/// Volume negativo: fermo.
		pub fn set_loop(&mut self, i: usize, v: f32) { unsafe { ramp_snd_loop(i as i32, v) } }
	}
}
#[cfg(not(target_arch = "wasm32"))]
mod out {
	use quad_snd::*;
	macro_rules! files { ($($n:literal),+) => { [$(include_bytes!(concat!("../assets/snd/", $n, ".ogg")) as &[u8]),+] } }
	pub struct Out { ctx: AudioContext, list: Vec<Sound>, loops: Vec<Option<Playback>> }
	impl Out {
		pub fn new() -> Out {
			let ctx = AudioContext::new();
			let list: Vec<Sound> = sounds!(files).iter().map(|d| Sound::load(&ctx, d)).collect();
			Out { loops: list.iter().map(|_| None).collect(), ctx, list }
		}
		pub fn play(&mut self, i: usize, v: f32) { self.list[i].play(&self.ctx, PlaySoundParams { looped: false, volume: v }); }
		pub fn set_loop(&mut self, i: usize, v: f32) {
			if v < 0.0 { if let Some(p) = self.loops[i].take() { p.stop(&self.ctx); } return; }
			match &self.loops[i] { Some(p) => p.set_volume(&self.ctx, v), None => self.loops[i] = Some(self.list[i].play(&self.ctx, PlaySoundParams { looped: true, volume: v })) }
		}
	}
}

pub struct Audio { out: out::Out, last: [f32; 5] }
impl Audio {
	pub fn new() -> Audio { Audio { out: out::Out::new(), last: [-1.0; 5] } }
	/// Ferma i suoni continui: ripartono al prossimo aggiornamento.
	pub fn silence(&mut self) { for i in 0..self.last.len() { self.last[i] = -1.0; self.out.set_loop(8 + i, -1.0); } }
	pub fn update(&mut self, w: &mut World) {
		// chi ascolta è la telecamera del gioco 2D, dieci unità davanti alla scena
		let cam = w.cam;
		let gain = |at: V2, reach: f32, v: f32| { let d = at - cam; v * (reach / (d.dot(d) + 100.0).sqrt()).min(1.0) };
		for s in std::mem::take(&mut w.sounds) {
			let i = match s.sfx { Sfx::Click => 0, Sfx::Drinking => 1, Sfx::Pissing => 2, Sfx::Roar => 3, Sfx::DrinkBoom => 4, Sfx::Explosion => 5, Sfx::Ice => 6, Sfx::EndLevel => 7 };
			self.out.play(i, gain(s.at, s.reach, s.volume));
		}
		let me = w.o[w.players[w.me.max(1) - 1].obj].pos;
		let from = [(me, 2.0, 1.0), (me, 2.0, 1.0), (w.o[w.i_arcade].pos, 19.9, w.music_volume), (w.o[w.i_aliens].pos, 4.52, 1.0), (w.o[w.i_birds].pos, 23.53, 0.103)];
		for (i, (at, reach, v)) in from.into_iter().enumerate() {
			let v = if w.loops[i] { gain(at, reach, v) } else { -1.0 };
			if (v - self.last[i]).abs() < 0.002 && (v < 0.0) == (self.last[i] < 0.0) { continue; }
			self.last[i] = v;
			self.out.set_loop(8 + i, v);
		}
	}
}
