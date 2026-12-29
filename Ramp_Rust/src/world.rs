//! Il mondo di gioco: oggetti, tempo, regole di tutto quello che non è un giocatore.
use crate::data::*;
use crate::gui::Gui;
use crate::math::*;
use crate::physics::STEP;
use crate::player::Player;
use crate::stage::{self, Dream};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role { Menu, Server, Client }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx { Click, Drinking, Pissing, Roar, DrinkBoom, Explosion, Ice, EndLevel }
/// Suoni continui.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loop { Steps, Flashing, Music, Aliens, Birds }
#[derive(Clone, Copy, Debug)]
pub struct Sound { pub sfx: Sfx, pub at: V2, pub reach: f32, pub volume: f32 }

#[derive(Clone, Copy, Default, Debug)]
pub struct Input { pub left: bool, pub right: bool, pub up: bool, pub down: bool, pub jump: bool, pub fire: bool, pub switch: bool, pub overview: bool, pub digit: Option<usize> }

/// Messaggi fra i due giocatori.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rpc {
	PlayerSound(i32), PlayerState { state: i32, x: f32, y: f32, s: f32, v: f32 },
	RobSound(i32), RobState { state: i32, x: f32, y: f32, s: f32, ex: f32, ey: f32 },
	CrateRestart, CrateState(i32), Destroy, Boom, BaloonTaken,
	CubeMoved, CubeSolved, CubeMove(i32), CubeDestroy, EndServer(i32), End(i32, i32, i32),
	/// quadri dopo il primo: varco aperto, stato e mosse dei minigiochi, orologio
	Open, Vars([i32; 6]), Act(i32), Clock(f32),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum To { Server, Others, All }
#[derive(Clone, Debug)]
pub enum Out { Rpc(u32, Rpc), Spawn { id: u32, prefab: i32, at: V2 } }

pub struct Rob { state: i32, prev: i32, vel: V2, prev_vel: f32, scale_x: f32, prev_scale: f32, t: f64, cry: f32, quake: f32, earth: V2, last: u32 }
pub struct Cube { pub obj: usize, pub color: i32, pub x: i32, pub y: i32, origin: V2, pub on: bool }
#[derive(Default)]
pub struct Rc_ { speed: f32, pub act: bool, pub near: bool, pub opac: f32, pub ship: V2, pub user: Option<usize> }

/// Prefab creati durante la partita, in ordine di numero di rete.
pub const PREFABS: [&str; 7] = ["Arrow", "Blue", "Green", "Red", "Yellow", "Grog Can", "Rock"];
const ARROW: usize = 0;
const BLUE: usize = 1;
const GREEN: usize = 2;
const RED: usize = 3;
const YELLOW: usize = 4;
pub const GROG: usize = 5;
pub const ROCK: usize = 6;

const SMOOTH: f32 = 0.08;
/// Al posto dei punti dell'altro, quando sta giocando in un altro quadro.
const ELSEWHERE: i32 = i32::MIN;
const VIEW: f32 = 22.0;
/// Velocità massima del missile: a ogni passo deve avanzare meno dello spessore di alieni, piattaforme e bordo in alto, se no li salta.
const MISSILE: f32 = 70.0;

pub struct World {
	pub o: Vec<Obj>,
	pub prefabs: Vec<Obj>,
	pub scene_count: usize,
	next_uid: u32,
	pub masks: [u32; 32],
	pub touching: Vec<(u32, u32)>,
	pub now: f64,
	pub fixed: f64,
	pub acc: f32,
	pub me: usize, // 0 nessuno, 1 John, 2 Jack
	pub role: Role,
	pub players: [Player; 2],
	pub gui: Gui,
	pub input: Input,
	pub gunning: bool,
	pub rng: Rng,
	pub out: Vec<Out>,
	pub linked: bool, // c'è una rete a cui mandare i messaggi
	/// l'altro giocatore sta giocando in un altro quadro
	pub away: bool,
	pub next_net: u32,
	pub sounds: Vec<Sound>,
	pub loops: [bool; 5],
	pub music_volume: f32,
	pub cam: V2,
	pub ortho: f32,
	pub focus: V2,
	/// inquadratura ferma, per le prove
	pub fixed_camera: bool,
	/// Tasto M: si vede tutto il quadro. `zoom` va da 0 (vista del personaggio) a 1.
	pub map: bool,
	pub zoom: f32,
	pub eye: V2,
	/// larghezza della finestra divisa per l'altezza
	pub aspect: f32,
	pub debug: bool,
	/// Con il debug: elenco dei tasti in sovraimpressione.
	pub help: bool,
	/// La riga scelta, quando l'elenco si scorre con le frecce.
	pub pick: Option<usize>,
	rob: Rob,
	/// i due punti di svolta più lontani di Mr ROB
	rob_road: (f32, f32),
	pub cubes: Vec<Cube>,
	rnd_cube: bool,
	pub rc: Rc_,
	aliens: i32,
	pig_max: f32, pig_arrow: i32, pig_acc: f32,
	arcade_near: bool, arcade_opac: f32,
	pub ended: bool,
	/// da quale libreria nasce, che quadro è e quale partita è
	pub lib: Rc<Library>,
	pub d: Dream,
	pub birth: u32,
	pub points0: i32,
	pub i_rob: usize, pub i_earth: usize, pub i_pengo: usize, pub i_pig: usize, pub i_ship: usize, pub i_laser: usize, pub i_rc: usize, pub i_arcade: usize, pub i_aliens: usize, pub i_gui: usize, pub i_birds: usize,
}

impl World {
	pub fn new(lib: &Rc<Library>, seed: u64) -> World { World::at(lib, seed, 0) }
	/// Il quadro `n`: 0 è quello originale, gli altri nascono dalle mappe di maps.rs.
	pub fn at(lib: &Rc<Library>, seed: u64, n: usize) -> World {
		static BIRTHS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
		let (o, d) = if n == 0 { (lib.scene.clone(), Dream::default()) } else { stage::build(lib, n) };
		// quello che c'è solo nel primo quadro negli altri è un segnaposto spento, il primo della lista
		let find = |name: &str| o.iter().position(|x| &*x.name == name).unwrap_or_else(|| if n > 0 { 0 } else { panic!("manca {name}") });
		let mut masks = [0u32; 32];
		for &(a, b) in &lib.ignored { masks[a as usize] |= 1 << b; masks[b as usize] |= 1 << a; }
		let (john, jack, rob, earth) = (find("John"), find("Jack"), find("ROB"), find("EarthquakeArea"));
		let i_ship = find("Galaxians");
		let mut w = World {
			scene_count: o.len(), next_uid: o.len() as u32 + 1, prefabs: lib.prefabs.clone(), masks, touching: Vec::new(), now: 0.0, fixed: 0.0, acc: 0.0,
			me: 0, role: Role::Menu, players: [Player::new(john, 1, o[john].pos), Player::new(jack, 2, o[jack].pos)], gui: Gui::default(), input: Input::default(), gunning: false,
			rng: Rng(seed | 1), out: Vec::new(), linked: false, away: false, next_net: 0, sounds: Vec::new(), loops: [false, false, false, n == 0, n == 0], music_volume: 0.15,
			cam: v2(67.37668, 83.38639), ortho: VIEW, focus: V2::default(), fixed_camera: false, map: false, zoom: 0.0, eye: v2(67.37668, 83.38639), aspect: 16.0 / 9.0, debug: false, help: false, pick: None,
			rob_road: o.iter().filter(|o| matches!(o.kind, Kind::Options(_))).fold((f32::MAX, f32::MIN), |r, o| (r.0.min(o.pos.x - 0.6), r.1.max(o.pos.x + 0.6))),
			rob: Rob { state: 1, prev: 1, vel: v2(-2.0, 0.0), prev_vel: 2.5, scale_x: -0.9, prev_scale: 1.0, t: 0.0, cry: 0.0, quake: 0.0, earth: o[earth].pos, last: 0 },
			cubes: Vec::new(), rnd_cube: false, rc: Rc_::default(), aliens: 20, pig_max: -1000.0, pig_arrow: 0, pig_acc: 0.0, arcade_near: false, arcade_opac: 0.0, ended: false, lib: lib.clone(), d, points0: 0,
			birth: BIRTHS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
			i_rob: rob, i_earth: earth, i_pengo: find("Pengo"), i_pig: find("MrPig"), i_ship, i_laser: find("Laser"), i_rc: find("RC"), i_arcade: find("Arcade"),
			i_aliens: find("Space Invaders"), i_gui: find("GUI Manager"), i_birds: find("Tree_1"), o,
		};
		w.o[jack].active = false; // compare quando qualcuno lo comanda
		w.next_net = w.o.iter().filter_map(|o| o.net.as_ref()).map(|n| n.id).max().unwrap_or(0) + 1;
		// il robot si muove insieme alla zona del terremoto
		if n == 0 {
			w.o[rob].parent = Some(earth);
			w.o[earth].kids.push(rob);
		} else { w.eye = w.d.begin; w.cam = w.eye; w.focus = w.eye; }
		if let Some(b) = &mut w.o[w.i_aliens].body { b.vel = v2(2.0, 0.0); }
		w
	}
	pub fn is_server(&self) -> bool { self.role == Role::Server }
	pub fn is_client(&self) -> bool { self.role == Role::Client }
	/// 0/1 sposta la riga in basso a destra/sinistra, 2..4 fa scendere una colonna.
	fn cube_step(&mut self, d: i32) {
		for k in 0..self.cubes.len() {
			let c = &mut self.cubes[k];
			match d {
				0 if c.y == 2 => c.x += 1,
				1 if c.y == 2 => c.x -= 1,
				2..=4 if c.x == d - 2 => c.y += 1,
				_ => {}
			}
			(c.x, c.y) = ((c.x + 3) % 3, (c.y + 3) % 3);
			if c.on { let (o, p) = (c.obj, c.pos()); self.set_pos(o, p); }
		}
	}
	/// Quante righe sono di un colore solo.
	pub fn rows_done(&self) -> usize {
		(0..3).filter(|&y| { let mut r = self.cubes.iter().filter(|c| c.y == y).map(|c| c.color); let f = r.next(); r.all(|c| Some(c) == f) }).count()
	}
	/// Mischia i cubi con le stesse mosse del giocatore, così si possono sempre rimettere a posto.
	/// (Nell'originale la riga che li mischiava era rimasta commentata.)
	fn cube_shuffle(&mut self) {
		let mut last = -1;
		let mut n = 0;
		while n < 6 || self.rows_done() > 0 {
			let d = (self.rng.unit() * 5.0) as i32;
			if d == last || d + last == 1 { continue; }
			self.cube_step(d);
			(last, n) = (d, n + 1);
		}
	}

	/// Comincia la partita come John (1), che comanda il mondo, o come Jack (2), che lo segue.
	pub fn play(&mut self, me: usize) { self.play_as(me, if me == 1 { Role::Server } else { Role::Client }); }
	/// Il mondo lo comanda chi c'è: Server se ci sono arrivato per primo, Client se c'è già l'altro.
	pub fn play_as(&mut self, me: usize, role: Role) {
		self.me = me;
		self.role = role;
		self.players[me - 1].present = true;
		// John si vede subito; l'altro quando si sa dov'è
		if me == 1 { self.players[0].shown = 1.0; } else { let john = self.players[0].obj; self.o[john].active = false; }
		self.gui.start();
		self.loops[Loop::Music as usize] = true;
		if self.dream() && self.d.n < stage::EPILOGUE { let t = format!("Level {}\n{}", self.d.n + 1, crate::maps::MAPS[self.d.n - 1].title); self.gui.fading(&t, 3.5, self.now); }
		if self.dream() || !self.cubes.is_empty() { return; } // già in gioco: Jack è entrato dopo
		for x in 0..3 {
			for y in 0..3 {
				let name = format!("Pengo_{y}{x}");
				let obj = self.o.iter().position(|o| *o.name == *name).unwrap();
				let c = Cube { obj, color: y, x, y, origin: self.o[obj].pos, on: true };
				self.set_pos(obj, c.pos());
				self.cubes.push(c);
			}
		}
		self.rnd_cube = true;
		if self.is_server() { self.cube_shuffle(); } // chi arriva dopo riceve le posizioni
	}
	/// Chi comandava questo mondo se n'è andato: da adesso lo mando avanti io, da come è rimasto.
	pub fn take_charge(&mut self) {
		for i in 0..self.o.len() {
			let Some(n) = self.o[i].net.as_mut().filter(|n| n.spawned && !n.mine) else { continue };
			n.mine = true;
			if n.sync { self.set_kinematic(i, false); }
		}
		if self.role != Role::Client { return; }
		self.role = Role::Server;
		for i in 0..self.o.len() {
			if !self.o[i].alive { continue; }
			if let Some(n) = &mut self.o[i].net { (n.elapsed, n.hold) = (SMOOTH, 0.0); }
			let (p, now) = (self.o[i].pos, self.now);
			let mut falls = false;
			match &mut self.o[i].kind {
				// una cassa è a terra, a mezz'aria o in cielo che aspetta il suo turno
				Kind::Acme { start, landed, parked, at, .. } => {
					*parked = !*landed && (p - *start).len() < 0.1;
					*at = -1.0;
					falls = !*landed && !*parked;
				}
				Kind::Baloon { at, .. } if p.x < -150.0 => *at = now + 30.0,
				Kind::Invaders => self.o[i].body.as_mut().unwrap().vel = v2(if p.x > 10.0 { -2.0 } else { 2.0 }, 0.0),
				Kind::Rob => {
					let side = if self.o[i].scale.x < 0.0 { -1.0 } else { 1.0 };
					let r = &mut self.rob;
					(r.state, r.prev, r.vel.x, r.prev_vel, r.scale_x, r.prev_scale, r.quake, r.cry) = (1, 1, side * 2.5, side * 2.5, side, side, 0.0, 0.0); // cammina senza peso: se no cadrebbe dalla piattaforma
				}
				_ => {}
			}
			if falls { self.set_kinematic(i, false); }
		}
		// i cubi: la casella si ricava da dove si trovano
		for k in 0..self.cubes.len() {
			let d = self.o[self.cubes[k].obj].pos - self.cubes[k].origin;
			let c = &mut self.cubes[k];
			(c.x, c.y) = (((d.x / 4.0).round() as i32).clamp(0, 2), (2 - (d.y / 4.0).round() as i32).clamp(0, 2));
		}
		if !self.cubes.is_empty() && self.cubes.iter().all(|c| c.on) && self.rows_done() == 3 { self.cube_shuffle(); }
	}

	// ---- tempo ----
	pub fn update(&mut self, dt: f32, input: Input) {
		self.input = input;
		let dt = dt.min(1.0 / 3.0);
		self.now += dt as f64;
		self.acc += dt;
		while self.acc >= STEP {
			self.acc -= STEP;
			self.fixed += STEP as f64;
			let frame = std::mem::replace(&mut self.now, self.fixed);
			for o in &mut self.o { o.before = o.pos; o.stepped = false; }
			self.fixed_update();
			self.step_physics();
			self.now = frame;
		}
		self.net_smooth(dt);
		self.frame_update(dt);
		self.animate(dt);
		self.camera(dt);
	}
	/// Quanto manca al prossimo passo di fisica, da 0 a 1: serve a disegnare il movimento fluido.
	pub fn alpha(&self) -> f32 { self.acc / STEP }
	pub fn draw_pos(&self, i: usize) -> V2 {
		let o = &self.o[i];
		if o.stepped && (o.pos - o.before).len() < 5.0 { o.before.lerp(o.pos, self.alpha()) } else { o.pos }
	}

	fn fixed_update(&mut self) {
		self.dream_fixed();
		for k in 0..2 { self.player_fixed(k); }
		self.gui.fixed(self.now);
		for i in 0..self.o.len() {
			if !self.o[i].alive || !self.o[i].active { continue; }
			match self.o[i].kind {
				Kind::Rob => match self.role {
					Role::Server => self.o[i].body.as_mut().unwrap().vel.x = self.rob.vel.x,
					Role::Client => self.set_kinematic(i, true),
					Role::Menu => {}
				},
				Kind::Butterfly { nest, .. } if self.is_server() => self.butterfly(i, nest),
				Kind::Eyes(p) => { let x = ((self.focus.x - p.x) / 80.0).clamp(-0.3, 0.3); self.set_pos(i, v2(p.x + x, p.y)); }
				Kind::Arcade => {
					if self.arcade_near {
						if self.input.down { self.music_volume = (self.music_volume - 0.004).max(0.0); }
						if self.input.up { self.music_volume = (self.music_volume + 0.004).min(1.0); }
					}
					self.arcade_opac = toward(self.arcade_opac, if self.arcade_near { 1.0 } else { 0.0 }, 0.04);
				}
				Kind::Rc => self.rc_fixed(),
				Kind::Invaders => {
					let x = self.o[i].pos.x;
					let client = self.is_client();
					let b = self.o[i].body.as_mut().unwrap();
					if client { b.vel = V2::default(); } else if x >= 53.0 { b.vel = v2(-2.0, 0.0); } else if x <= -34.0 { b.vel = v2(2.0, 0.0); }
				}
				_ => {}
			}
		}
	}
	fn frame_update(&mut self, dt: f32) {
		for k in 0..2 { self.player_update(k, dt); }
		if self.dream() { self.dream_update(); } else { self.pig(dt); }
		for i in 0..self.o.len() {
			if !self.o[i].alive || !self.o[i].active { continue; }
			match self.o[i].kind {
				Kind::Rob if self.is_server() => self.rob_update(i),
				Kind::Acme { .. } if self.is_server() => self.crate_update(i),
				Kind::Diamond { dead, .. } | Kind::Beer { dead } if dead > 0.0 => {
					let t = (self.now - dead) as f32;
					if t > 4.0 { self.destroy(i); } else if t > 2.0 { self.o[i].spr.as_mut().unwrap().alpha = (4.0 - t) / 2.0; }
				}
				Kind::Baloon { start, at } if self.is_server() && at != 0.0 && self.now > at => {
					self.set_pos(i, start);
					self.o[i].kind = Kind::Baloon { start, at: 0.0 };
				}
				Kind::Rock { top } => self.rock(i, top),
				Kind::Grog => { let b = self.o[i].body.as_mut().unwrap(); if b.vel.y != 0.0 { b.vel.x *= 0.3; } }
				Kind::Arcade => self.label(i, "Volume", self.arcade_opac),
				Kind::Rc => self.label(i, "HowToDestroyAliens", self.rc.opac),
				_ => {}
			}
		}
	}
	fn label(&mut self, i: usize, name: &str, a: f32) {
		for k in self.o[i].kids.clone() { if &*self.o[k].name == name { if let Some(s) = &mut self.o[k].spr { s.alpha = a.clamp(0.0, 1.0); } } }
	}
	fn animate(&mut self, dt: f32) {
		for i in 0..self.o.len() {
			if !self.o[i].alive || !self.o[i].active || self.o[i].anim.is_none() { continue; }
			let o = &mut self.o[i];
			let a = o.anim.as_mut().unwrap();
			if let Kind::Diamond { dead, .. } | Kind::Beer { dead } = o.kind { a.flag = dead > 0.0; }
			let event = a.step(dt);
			if let (Some(f), Some(s)) = (a.frame(), &mut o.spr) { s.sheet = f.1.clone(); s.frame = f.2; }
			let st = a.st();
			if a.ctrl.sizes { if let Some(h) = o.hits.first_mut() { h.size = v2(st.size.0.unwrap_or(h.base.x), st.size.1.unwrap_or(h.base.y)); } }
			if a.ctrl.triggers { if let Some(h) = o.hits.first_mut() { h.trigger = st.trigger; } }
			if let Some(r) = a.turn() { o.rot = r; }
			let (path, parent) = (a.path(), o.parent);
			if let (Some(p), Some(q)) = (path, parent) { let at = self.o[q].pos + p.mul_each(self.o[q].scale); self.set_pos(i, at); }
			match event {
				Some(Event::End) => { if let Kind::Player(k) = self.o[i].kind { if self.local(k) { self.player_end_event(k); } } }
				Some(Event::Drunk) | Some(Event::Fired) => self.destroy(i),
				None => {}
			}
		}
	}
	fn camera(&mut self, dt: f32) {
		if self.me == 0 || self.fixed_camera || self.d.n == stage::EPILOGUE { return; }
		let max = 60.0 * dt;
		let go = |d: f32, free: f32| if d < -free { (d + free).max(-max) } else if d > free { (d - free).min(max) } else { 0.0 };
		let d = self.focus - self.eye;
		self.eye += v2(go(d.x, 10.0), go(d.y, 4.0));
		self.zoom = toward(self.zoom, if self.map { 1.0 } else { 0.0 }, dt * 2.5);
		let k = self.zoom * self.zoom * (3.0 - 2.0 * self.zoom);
		let (center, half) = self.whole();
		self.cam = self.eye.lerp(center, k);
		self.ortho = lerp(VIEW, (half.x / self.aspect).max(half.y).max(VIEW), k);
	}

	/// Centro e mezze misure di tutto il quadro, con un margine in alto per punti e oggetti.
	pub fn whole(&self) -> (V2, V2) {
		if !self.dream() { return (v2(14.0, 46.0), v2(122.0, 74.0)); }
		let (w, top) = (self.d.width, self.d.top);
		(stage::ZERO + v2(w / 2.0, (top - 8.0) / 2.0), v2(w / 2.0 + 4.0, (top + 8.0) / 2.0 + 3.0))
	}

	// ---- oggetti ----
	pub fn set_pos(&mut self, i: usize, p: V2) {
		let d = p - self.o[i].pos;
		if d != V2::default() { self.shift(i, d); self.o[i].stepped = false; }
	}
	/// Sposta l'oggetto con tutto quello che contiene.
	pub fn shift(&mut self, i: usize, d: V2) {
		self.o[i].pos += d;
		self.o[i].stepped = true;
		for k in 0..self.o[i].kids.len() { let c = self.o[i].kids[k]; self.shift(c, d); }
	}
	pub fn set_kinematic(&mut self, i: usize, k: bool) { if let Some(b) = &mut self.o[i].body { b.dynamic = !k; } }
	pub fn kinematic(&self, i: usize) -> bool { self.o[i].body.is_some_and(|b| !b.dynamic) }
	pub fn vel(&mut self, i: usize) -> &mut V2 { &mut self.o[i].body.as_mut().unwrap().vel }
	pub fn destroy(&mut self, i: usize) {
		if !self.o[i].alive { return; }
		self.o[i].alive = false;
		for k in self.o[i].kids.clone() { self.destroy(k); }
	}
	/// Crea una copia di un prefab solo su questo computer.
	pub fn instance(&mut self, prefab: usize, at: V2) -> usize {
		let mut o = self.prefabs.iter().find(|p| &*p.name == PREFABS[prefab]).unwrap().clone();
		o.pos = at;
		o.before = at;
		o.uid = self.next_uid;
		self.next_uid += 1;
		if matches!(o.kind, Kind::Arrow) { o.body.as_mut().unwrap().vel = v2(20.0, 0.0); }
		match (self.scene_count..self.o.len()).find(|&i| !self.o[i].alive) {
			Some(i) => { self.o[i] = o; i }
			None => { self.o.push(o); self.o.len() - 1 }
		}
	}
	/// Crea un oggetto per tutti e due i giocatori.
	pub fn spawn(&mut self, prefab: usize, at: V2) -> usize {
		let i = self.instance(prefab, at);
		let mut id = 0; // rocce e frecce non hanno numero: ognuno muove la propria copia
		if let Some(n) = &mut self.o[i].net {
			id = self.next_net;
			self.next_net += 1;
			(n.id, n.prefab, n.spawned, n.mine) = (id, prefab as i32, true, true);
		}
		if self.linked { self.out.push(Out::Spawn { id, prefab: prefab as i32, at }); }
		i
	}
	pub fn spawn_copy(&mut self, id: u32, prefab: i32, at: V2) {
		if prefab < 0 || prefab as usize >= PREFABS.len() { return; }
		let i = self.instance(prefab as usize, at);
		let sync = self.o[i].net.as_ref().is_some_and(|n| n.sync);
		self.o[i].net = Some(NetId { id, sync, prefab, spawned: true, mine: false, last: v2(f32::NAN, 0.0), from: at, to: at, elapsed: 1.0, hold: 0.0 });
	}
	/// Decide questo computer dove si trova l'oggetto?
	pub fn is_mine(&self, i: usize) -> bool { self.o[i].net.as_ref().is_none_or(|n| if n.spawned { n.mine } else { !self.is_client() }) }
	pub fn by_net(&self, id: u32) -> Option<usize> { if id == 0 { None } else { self.o.iter().position(|o| o.alive && o.net.as_ref().is_some_and(|n| n.id == id)) } }
	pub fn sound(&mut self, sfx: Sfx, i: usize, reach: f32, volume: f32) { let at = self.o[i].pos; self.sounds.push(Sound { sfx, at, reach, volume }); }

	// ---- rete ----
	pub fn rpc(&mut self, i: usize, r: Rpc, to: To) {
		let here = to == To::All || (to == To::Server && !self.is_client());
		let there = if to == To::Server { self.is_client() } else { self.linked };
		if there { if let Some(id) = self.o[i].net.as_ref().map(|n| n.id).filter(|&id| id != 0) { self.out.push(Out::Rpc(id, r)); } }
		if here { self.receive(i, r); }
	}
	pub fn move_to(&mut self, i: usize, p: V2) {
		if self.gunning && (i == self.i_ship || i == self.i_laser) { return; } // l'astronave la guida chi ha il telecomando
		let from = self.o[i].pos;
		let now = self.now;
		let Some(n) = &mut self.o[i].net else { self.set_pos(i, p); return };
		if now < n.hold { return; }
		(n.from, n.to) = (from, p);
		n.elapsed = if (p - from).len() > 5.0 { SMOOTH } else { 0.0 };
		if n.elapsed > 0.0 { self.set_pos(i, p); }
	}
	fn hold_sync(&mut self, i: usize) { let t = self.now + 1.0; if let Some(n) = &mut self.o[i].net { n.hold = t; n.elapsed = SMOOTH; } }
	fn net_smooth(&mut self, dt: f32) {
		for i in 0..self.o.len() {
			if !self.o[i].alive { continue; }
			let Some(n) = &mut self.o[i].net else { continue };
			if n.elapsed >= SMOOTH { continue; }
			n.elapsed += dt;
			let p = n.from.lerp(n.to, n.elapsed / SMOOTH);
			self.set_pos(i, p);
		}
	}
	/// Un messaggio arrivato dall'altro giocatore (o mandato a se stessi).
	pub fn receive(&mut self, i: usize, r: Rpc) {
		match (r, self.o[i].kind.clone()) {
			(Rpc::Open, Kind::Gate { .. }) => self.opened(i),
			(r @ (Rpc::Vars(_) | Rpc::Act(_) | Rpc::Clock(_)), Kind::Director) => self.director_says(r),
			(Rpc::PlayerSound(s), Kind::Player(k)) if !self.local(k) => {
				self.sound(match s { 1 => Sfx::Click, 2 => Sfx::Drinking, _ => Sfx::Pissing }, i, 2.0, 1.0);
			}
			(Rpc::PlayerState { state, x, y, s, v }, Kind::Player(k)) if !self.local(k) => self.player_state(k, state, v2(x, y), s, v),
			(Rpc::RobSound(s), Kind::Rob) if self.is_client() => self.sound(if s == 0 { Sfx::Roar } else { Sfx::DrinkBoom }, i, 24.33, 0.58),
			(Rpc::RobState { state, x, y, s, ex, ey }, Kind::Rob) if self.is_client() => {
				self.o[i].anim.as_mut().unwrap().value = state;
				self.set_pos(self.i_earth, v2(ex, ey)); // prima del robot, che si sposta insieme alla zona del terremoto
				self.move_to(i, v2(x, y));
				self.o[i].scale = v2(s, 0.9);
				self.o[self.i_earth].layer = if state == 3 { EARTHQUAKE } else { DEFAULT };
			}
			(Rpc::CrateRestart, Kind::Acme { .. }) => self.crate_restart(i),
			(Rpc::CrateState(s), Kind::Acme { .. }) => self.crate_change(i, s),
			(Rpc::Destroy, _) => self.destroy(i),
			(Rpc::Boom, Kind::Alien { hit: false, .. }) => self.boom(i),
			(Rpc::BaloonTaken, Kind::Baloon { start, .. }) => {
				self.set_pos(i, v2(-200.0, -200.0));
				self.o[i].kind = Kind::Baloon { start, at: self.now + 30.0 };
			}
			(Rpc::CubeMoved, Kind::Cube) => self.sound(Sfx::Ice, i, 10.0, 1.0),
			(Rpc::CubeSolved, Kind::Cube) => self.gui.fading("S o l v e d !", 3.0, self.now),
			(Rpc::CubeMove(d), Kind::Cube) => { self.rnd_cube = false; self.cube_move(d); }
			(Rpc::CubeDestroy, Kind::Cube) => {
				for h in &mut self.o[i].hits { h.on = false; }
				for c in 0..self.cubes.len() {
					self.cubes[c].on = false;
					let b = self.cubes[c].obj;
					self.o[b].active = false;
					if self.is_server() { let at = self.o[b].pos; self.spawn([BLUE, YELLOW, RED][c / 3], at); }
				}
			}
			(Rpc::EndServer(who), Kind::End) if !self.ended => {
				let (mine, other) = (self.gui.points, if self.away { ELSEWHERE } else { self.gui.points_other });
				let r = if self.me == 2 { Rpc::End(who, other, mine) } else { Rpc::End(who, mine, other) };
				self.rpc(i, r, To::All);
			}
			(Rpc::End(who, john, jack), Kind::End) => {
				self.ended = true;
				self.d.left_at = self.now;
				let name = if who == 1 { "John" } else { "Jack" };
				let mut t = format!("{name} finished the level\n");
				if john == ELSEWHERE || jack == ELSEWHERE { t += &format!("{} pts", if who == 1 { john } else { jack }); }
				else {
					t += &format!("John: {john} pts\nJack: {jack} pts\n");
					if john > jack { t += "The winner is John"; } else if jack > john { t += "The winner is Jack"; }
				}
				self.gui.set_text(&t);
				self.sound(Sfx::EndLevel, i, 1.0, 1.0);
			}
			_ => {}
		}
	}

	// ---- contatti ----
	pub fn on_enter(&mut self, a: usize, b: usize) {
		let tag = self.o[b].tag;
		match self.o[a].kind.clone() {
			Kind::Player(k) => self.player_enter(k, b),
			Kind::Rob => {
				if tag == Tag::GrogCan && !self.is_client() {
					self.sound(Sfx::DrinkBoom, a, 24.33, 0.58);
					self.rpc(a, Rpc::RobSound(1), To::Others);
					self.rob.vel.x = 0.0;
					self.rob.state = 4;
					self.rpc(b, Rpc::Destroy, To::All);
				}
				if let (true, Tag::Checkpoint, Kind::Options(op)) = (self.is_server(), tag, self.o[b].kind.clone()) {
					if self.rob.last != self.o[b].uid { self.rob.last = self.o[b].uid; self.rob_choice(a, op); }
				}
			}
			Kind::Alien { points, hit } if self.gunning && tag == Tag::Enemy && !hit => {
				self.boom(a);
				self.rpc(a, Rpc::Boom, To::Others);
				self.add_points(points);
			}
			Kind::Arcade => self.arcade_near = true,
			Kind::Arrow if tag != Tag::Player => self.destroy(a),
			Kind::Baloon { start, .. } if tag == Tag::Player => {
				let Kind::Player(k) = self.o[b].kind else { return };
				if !self.local(k) { return; }
				self.set_pos(a, v2(-200.0, -200.0));
				self.o[a].kind = Kind::Baloon { start, at: 0.0 };
				if self.is_client() { self.hold_sync(a); }
				self.set_flying(k, true);
				self.rpc(a, Rpc::BaloonTaken, To::Server);
			}
			Kind::Cube if tag == Tag::Player => self.rnd_cube = false,
			Kind::End if !self.ended => {
				let who = if let Kind::Player(k) = self.o[b].kind { Some(self.local(k)) } else { None };
				if if self.is_client() || self.dream() { who != Some(true) } else { who == Some(false) } { return; }
				let me = self.me as i32;
				self.rpc(a, Rpc::EndServer(me), To::Server);
			}
			Kind::Laser if matches!(tag, Tag::Enemy | Tag::None | Tag::Player) => self.set_kinematic(a, true),
			Kind::Rc if tag == Tag::Player => self.rc.near = true,
			Kind::Ship | Kind::Grog | Kind::Rock { .. } if tag == Tag::Player => {
				let Kind::Player(k) = self.o[b].kind else { return };
				if self.local(k) {
					self.gui.add_weapon(if matches!(self.o[a].kind, Kind::Grog) { 3 } else { 0 });
					self.rpc(a, Rpc::Destroy, To::Others);
					self.destroy(a);
				} else if self.o[a].net.as_ref().is_none_or(|n| n.id == 0) { self.destroy(a); } // le rocce non hanno messaggi
			}
			_ => {}
		}
	}
	pub fn on_exit(&mut self, a: usize, b: usize) {
		let tag = self.o[b].tag;
		match self.o[a].kind {
			Kind::Player(k) => self.player_exit(k, tag),
			Kind::Arcade => self.arcade_near = false,
			Kind::Rc if tag == Tag::Player => self.rc.near = false,
			_ => {}
		}
	}
	pub fn add_points(&mut self, p: i32) { self.gui.points += p; }

	// ---- Mr ROB ----
	fn rob_choice(&mut self, i: usize, op: [i32; 6]) {
		let mut r = round_even(self.rng.range(0.0, 99.0)) as i32;
		loop {
			let old = r;
			// una scelta con probabilità zero non deve capitare mai, neanche quando il caso dice proprio 0
			r -= op[0];
			if op[0] > 0 && r <= 0 { (self.rob.prev_vel, self.rob.vel.x, self.rob.prev_scale, self.rob.scale_x, self.rob.prev, self.rob.state) = (-2.5, -2.5, -1.0, -1.0, 1, 1); return; }
			r -= op[1];
			if op[1] > 0 && r <= 0 { (self.rob.prev_vel, self.rob.vel.x, self.rob.prev_scale, self.rob.scale_x, self.rob.prev, self.rob.state) = (2.5, 2.5, 1.0, 1.0, 1, 1); return; }
			r -= op[2];
			if op[2] > 0 && r <= 0 { return; }
			r -= op[3] + op[4];
			if op[3] + op[4] > 0 && r <= 0 { (self.rob.vel.x, self.rob.scale_x, self.rob.state) = (0.0, 1.0, 3); return; }
			r -= op[5];
			if op[5] > 0 && r <= 0 {
				self.sound(Sfx::Roar, i, 24.33, 0.58);
				self.rpc(i, Rpc::RobSound(0), To::Others);
				self.rob.t = self.fixed;
				self.rob.cry = self.rng.range(0.5, 1.5);
				self.rob.quake = self.rob.cry + 2.0 * self.rng.range(0.5, 1.5);
				(self.rob.vel.x, self.rob.scale_x, self.rob.state) = (0.0, 1.0, 2);
				return;
			}
			if r == old { (self.rob.vel.x, self.rob.scale_x, self.rob.state) = (0.0, 1.0, 0); return; }
		}
	}
	fn rob_update(&mut self, i: usize) {
		let p = self.o[i].pos;
		if self.rob.vel.x == 0.0 { self.set_pos(i, v2(round_even(p.x * 32.0) / 32.0, p.y)); }
		if self.rob.state != 4 {
			if self.fixed - self.rob.t > self.rob.quake as f64 {
				self.rob.state = self.rob.prev;
				self.rob.vel.x = self.rob.prev_vel;
				self.rob.scale_x = self.rob.prev_scale;
				self.set_pos(self.i_earth, self.rob.earth);
				self.o[self.i_earth].layer = DEFAULT;
			} else if self.now - self.rob.t > self.rob.cry as f64 {
				self.rob.state = 3;
				let e = self.rob.earth + v2(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
				self.set_pos(self.i_earth, e);
				self.o[self.i_earth].layer = EARTHQUAKE;
			}
		}
		// e se un punto di svolta gli fosse sfuggito, ai capi della sua strada torna indietro lo stesso
		let (a, b) = self.rob_road;
		let x = self.o[i].pos.x;
		let back = if x < a { 1.0 } else if x > b { -1.0 } else { 0.0 };
		if back != 0.0 && self.rob.vel.x * back < 0.0 {
			(self.rob.prev_vel, self.rob.vel.x, self.rob.prev_scale, self.rob.scale_x, self.rob.prev) = (2.5 * back, 2.5 * back, back, back, 1);
			if self.rob.state == 0 { self.rob.state = 1; }
		}
		self.o[i].scale = v2(self.rob.scale_x, 0.9);
		self.o[i].anim.as_mut().unwrap().value = self.rob.state;
		let (p, e) = (self.o[i].pos, self.o[self.i_earth].pos);
		self.rpc(i, Rpc::RobState { state: self.rob.state, x: p.x, y: p.y, s: self.rob.scale_x, ex: e.x, ey: e.y }, To::Others);
	}

	// ---- casse ----
	fn crate_update(&mut self, i: usize) {
		let half = self.rng.range(0.5, 1.0);
		let now = self.now;
		let o = &mut self.o[i];
		let Kind::Acme { level, delay_s, landing, landed, parked, at, .. } = &mut o.kind else { return };
		if *at == -1.0 { *at = now + (*delay_s * half).floor() as f64; }
		let still = o.body.unwrap().vel.y == 0.0;
		let (touch, stop) = (!*landed && o.pos.y < *level && *landing, !*landed && o.pos.y < *level && still);
		let go = *parked && now > *at && *at > 0.0;
		if go { *parked = false; }
		if touch { self.crate_tell(i, -1); }
		if stop { self.crate_tell(i, 1); }
		if go { self.set_kinematic(i, false); }
	}
	fn crate_tell(&mut self, i: usize, s: i32) { self.crate_change(i, s); self.rpc(i, Rpc::CrateState(s), To::Others); }
	fn crate_change(&mut self, i: usize, s: i32) {
		let o = &mut self.o[i];
		let Kind::Acme { landing, landed, .. } = &mut o.kind else { return };
		match s {
			-1 => { *landing = false; o.hits[0].trigger = false; }
			0 => { *landed = false; o.anim.as_mut().unwrap().value = 0; }
			_ => { *landing = true; *landed = true; o.hits[0].trigger = true; o.body.as_mut().unwrap().dynamic = false; o.anim.as_mut().unwrap().value = 1; }
		}
	}
	/// Una cassa presa da un giocatore: restituisce l'arma che contiene.
	pub fn crate_caught(&mut self, i: usize) -> i32 {
		self.crate_restart(i);
		self.rpc(i, Rpc::CrateRestart, To::Others);
		if self.is_client() { self.hold_sync(i); }
		if self.dream() { return self.crate_gift(); }
		let Kind::Acme { perc, .. } = self.o[i].kind else { return -1 };
		let mut r = round_even(self.rng.range(0.0, 99.0)) as i32;
		loop {
			let old = r;
			for (w, p) in perc.iter().enumerate() { r -= p; if r <= 0 { return w as i32; } }
			if r == old { return -1; }
		}
	}
	fn crate_restart(&mut self, i: usize) {
		let half = self.rng.range(0.5, 1.0);
		let Kind::Acme { start, .. } = self.o[i].kind else { return };
		self.set_pos(i, start);
		if self.is_server() { self.crate_tell(i, 0); } else { self.crate_change(i, 0); }
		let (server, now) = (self.is_server(), self.now);
		let o = &mut self.o[i];
		let b = o.body.as_mut().unwrap();
		(b.vel, b.dynamic) = (V2::default(), false);
		if let Kind::Acme { parked, at, delay, .. } = &mut o.kind { *parked = true; if server { *at = now + (*delay * half).floor() as f64; } }
	}

	// ---- alieni e telecomando ----
	fn boom(&mut self, i: usize) {
		let Kind::Alien { points, .. } = self.o[i].kind else { return };
		self.o[i].kind = Kind::Alien { points, hit: true };
		self.o[i].anim.as_mut().unwrap().flag = true;
		self.sound(Sfx::Explosion, i, 1.0, 1.0);
		self.alien_fired();
	}
	fn alien_fired(&mut self) {
		self.aliens -= 1;
		if self.aliens == 0 {
			self.loops[Loop::Aliens as usize] = false;
			if let Some(k) = self.rc.user { self.set_gunning(k, false); }
			self.destroy(self.i_rc);
		}
	}
	/// Oggetti già tolti dalla partita quando Jack entra.
	pub fn net_removed(&mut self, id: u32) {
		let Some(i) = self.by_net(id) else { return };
		if matches!(self.o[i].kind, Kind::Alien { hit: false, .. }) { self.alien_fired(); }
		self.destroy(i);
	}
	fn rc_fixed(&mut self) {
		if self.rc.act && self.gunning {
			let mut p = self.o[self.i_ship].pos;
			if self.input.left && p.x > -46.0 { p.x -= 0.4; }
			if self.input.right && p.x < 46.0 { p.x += 0.4; }
			self.rc.ship = p;
			let d = p - self.o[self.i_ship].pos;
			self.shift(self.i_ship, d);
			if self.kinematic(self.i_laser) {
				// il colpo dopo riparte dalla velocità di quello prima; sulla punta però sta fermo, se no si stacca dall'astronave
				let v = std::mem::take(self.vel(self.i_laser)).y;
				if v != 0.0 { self.rc.speed = v; }
				if self.input.jump { self.set_kinematic(self.i_laser, false); self.vel(self.i_laser).y = self.rc.speed; }
				self.set_pos(self.i_laser, p);
			}
			// senza un limite, colpo dopo colpo, il missile usciva dal mondo e non tornava più
			let l = self.i_laser;
			self.vel(l).y = self.vel(l).y.min(MISSILE);
			if self.o[l].pos.y > 120.0 { self.set_kinematic(l, true); }
		}
		self.rc.opac = toward(self.rc.opac, if self.rc.near && !self.rc.act { 1.0 } else { 0.0 }, 0.04);
	}
	pub fn rc_activate(&mut self, k: usize, on: bool) {
		self.rc.user = Some(k);
		self.rc.act = on;
		for i in [self.i_ship, self.i_laser] { self.set_pos(i, v2(0.0, 56.0)); self.o[i].spr.as_mut().unwrap().on = on; }
		self.rc.ship = v2(0.0, 56.0);
		self.set_kinematic(self.i_laser, true);
		*self.vel(self.i_laser) = V2::default();
		self.rc.speed = 0.0;
		self.o[self.i_rc].spr.as_mut().unwrap().on = !on;
	}

	// ---- cubo ----
	pub fn cube_move(&mut self, d: i32) {
		if !self.is_server() { self.rpc(self.i_pengo, Rpc::CubeMove(d), To::Server); return; }
		self.sound(Sfx::Ice, self.i_pengo, 10.0, 1.0);
		self.rpc(self.i_pengo, Rpc::CubeMoved, To::Others);
		self.cube_step(d);
		if !self.rnd_cube && self.cubes.iter().all(|c| c.on) && self.rows_done() == 3 {
			self.rpc(self.i_pengo, Rpc::CubeSolved, To::All);
			self.rpc(self.i_pengo, Rpc::CubeDestroy, To::All);
		}
	}

	// ---- altri ----
	fn butterfly(&mut self, i: usize, nest: V2) {
		let Kind::Butterfly { mut ok, mut v, .. } = self.o[i].kind else { return };
		let p = self.o[i].pos;
		let s = v2(sign(p.x - nest.x), sign(p.y - nest.y));
		if ok {
			if (self.now * 25.0).floor() as i64 % 4 == 0 { v += v2(self.rng.range(s.x / 64.0, s.x / 32.0), self.rng.range(s.y / 64.0, s.y / 32.0)); }
			self.shift(i, -v);
		} else {
			let d = v2(self.rng.range(s.x / 8.0, s.x / 2.0), self.rng.range(s.y / 8.0, s.y / 2.0));
			self.shift(i, -d);
			let p = self.o[i].pos;
			ok = (p.x - nest.x + p.y - nest.y).abs() < 1.0;
		}
		self.o[i].kind = Kind::Butterfly { nest, ok, v };
	}
	fn rock(&mut self, i: usize, mut top: f32) {
		let o = &mut self.o[i];
		let b = o.body.as_mut().unwrap();
		b.vel.x = 0.0;
		if b.vel.y == 0.0 {
			o.tag = Tag::None;
			if o.pos.y <= -15.0 {
				top += o.pos.y;
				let at = v2(o.pos.x, o.pos.y + 1.0);
				if self.is_mine(i) { self.spawn(if top > 9.0 { RED } else if top > 1.0 { BLUE } else if top > -7.0 { YELLOW } else { GREEN }, at); }
				self.destroy(i);
				return;
			}
			top = 1000.0;
		} else {
			o.tag = Tag::Enemy;
			if top == 1000.0 { top = o.pos.y; }
		}
		o.kind = Kind::Rock { top };
	}
	/// Mr Pig insegue in altezza chi è nella sua zona e scocca frecce. Il gioco originale faceva questi conti 60 volte al secondo.
	fn pig(&mut self, dt: f32) {
		self.set_kinematic(self.i_pig, self.is_client());
		self.pig_acc = (self.pig_acc + dt).min(0.25);
		while self.pig_acc >= 1.0 / 60.0 {
			self.pig_acc -= 1.0 / 60.0;
			if !self.is_server() { continue; }
			self.pig_max = (0..2).map(|k| if self.players[k].pigging { self.o[self.players[k].obj].pos.y } else { -1000.0 }).fold(-1000.0, f32::max);
			let p = self.o[self.i_pig].pos;
			let vy = self.vel(self.i_pig).y;
			let force = if self.pig_max == -1000.0 { if vy != 0.0 { -sign(vy) } else { 0.0 } } else { sign(self.pig_max - p.y) * if sign(self.pig_max - p.y) == sign(vy) { 1.0 } else { 2.0 } };
			self.o[self.i_pig].body.as_mut().unwrap().force.y += force;
			if self.pig_max != -1000.0 {
				self.pig_arrow -= 1;
				if self.pig_arrow < -1 {
					self.pig_arrow = 20 + (self.rng.range(0.0, 100.0) + self.pig_max).ceil() as i32;
					self.spawn(ARROW, p);
				}
			}
		}
	}
	pub fn spawn_red_diamond(&mut self, x: f32) { let i = self.instance(RED, v2(x, -14.0)); self.o[i].spr.as_mut().unwrap().order = 0; self.o[i].net = None; }
	pub fn cubes_colors(&self) -> Vec<(i32, i32)> { self.cubes.iter().map(|c| (c.color, c.y)).collect() }
}
impl Cube {
	fn pos(&self) -> V2 { self.origin + v2(self.x as f32 * 4.0, (2 - self.y) as f32 * 4.0) }
}
