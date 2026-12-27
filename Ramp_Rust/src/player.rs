//! John e Jack.
use crate::data::*;
use crate::math::*;
use crate::world::*;

const GROUND: u32 = 8946432;
const LADDERS: u32 = 53248;
const QUAKE: u32 = 1 << EARTHQUAKE;
const CLIMB: f32 = 4.0;
const SPEED: f32 = 20.0;
const JUMP_X: f32 = 10.0;
const JUMP_Y: f32 = 400.0;
const FOOT: f32 = -4.03;
const FORE: i32 = 4;
const BACK: i32 = 2;
/// Jack compare e scompare in questo tempo.
const FADE: f32 = 1.2;
/// Dopo essere svanito Jack ricompare alla partenza.
const RETURN: f64 = 2.0;
const GONE: i32 = -3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Mode { #[default] None, Standing, Walking, Jumping, Climbing, Falling, Falled, Gone }

/// Stati: 0 fermo, 1 cammina, 2 salta, 3 si arrampica, 4 fermo sulla scala, 5 beve, 6 fa pipì, 7 cubo, 8 non ancora fatto, 9 telecomando, 10 vola, -1 cade, -2 svenuto,
/// -3 svanisce (solo Jack)
/// Tasti della modalità debug, da 1 in poi: i posti dove andare e gli oggetti (con il loro numero). Ombrello, botte e bomba
/// mancano perché in questo livello non fanno nulla; la lattina si ottiene con la moneta.
pub const CHEATS: [(&str, Option<i32>); 8] = [
	("Cubes", None), ("Before Mr Pig", None), ("Space invaders", None), ("Final door", None),
	("Coin", Some(2)), ("Spaceship", Some(0)), ("Stone", Some(1)), ("Invulnerability", Some(5)),
];

#[derive(Default, Clone, Debug)]
pub struct Player {
	pub obj: usize,
	who: usize,
	ready: bool,
	remote: bool,
	pub state: i32,
	dir: i32,
	mode: Mode,
	vx: f32, vy: f32,
	scale_x: f32,
	t: f64, wait: f64, inv_t: f64, gun_t: f64,
	pub laddered: bool, pub top: bool, pub grounded: bool,
	released: bool,
	pub inv: bool,
	drunk: bool, vm: bool, rc_on: bool, flying: bool, cubed: bool, in_cube: bool, cur: bool,
	pub pigging: bool,
	landing: V2,
	home: V2,
	/// Jack c'è solo quando qualcuno lo comanda; quanto si vede va da 0 a 1.
	pub present: bool,
	pub shown: f32,
	leave_at: f64,
}
impl Player { pub fn new(obj: usize, who: usize, home: V2) -> Player { Player { obj, who, home, mode: Mode::Standing, released: true, scale_x: 1.0, ..Default::default() } } }

impl World {
	pub fn local(&self, k: usize) -> bool { self.me != 0 && self.players[k].who == self.me }
	fn pos(&self, k: usize) -> V2 { self.o[self.players[k].obj].pos }
	fn order(&mut self, k: usize, n: i32) { let i = self.players[k].obj; self.o[i].spr.as_mut().unwrap().order = n; }
	pub fn behind(&self, k: usize) -> bool { self.o[self.players[k].obj].spr.as_ref().unwrap().order == 0 }
	/// Toglie (o rimette) la fisica al giocatore.
	fn physic_off(&mut self, k: usize, off: bool) {
		let (i, off) = (self.players[k].obj, off || self.players[k].remote);
		self.o[i].hits[0].trigger = off;
		self.set_kinematic(i, off);
	}

	pub fn player_fixed(&mut self, k: usize) {
		if self.me == 0 { return; }
		let i = self.players[k].obj;
		if !self.players[k].ready {
			self.players[k].ready = true;
			self.players[k].remote = !self.local(k);
			self.set_kinematic(i, !self.local(k));
			self.players[k].landing = self.o[self.i_pengo].pos + v2(0.0, 24.0);
		}
		if self.local(k) {
			let pos = self.pos(k);
			let state = self.players[k].state;
			if self.players[k].flying {
				let l = self.players[k].landing;
				let vx = if l.x.floor() == pos.x.floor() { 0.0 } else { 8.0 * sign(l.x - pos.x) };
				let vy = if l.y.floor() == pos.y.floor() { 0.0 } else { 10.0 * sign(l.y - pos.y) };
				*self.vel(i) = v2(vx, vy);
				if pos.x >= l.x && pos.y >= l.y { self.set_flying(k, false); }
			} else if matches!(state, 7..=9) {
			} else if matches!(state, 5 | 6) {
				if self.fixed - self.players[k].t > self.players[k].wait { self.idle(k); }
			} else { self.moving(k, i, pos); }
			let (p, q) = (&self.players[k], self.pos(k));
			let r = Rpc::PlayerState { state: p.state, x: q.x, y: q.y, s: p.scale_x, v: p.vx };
			self.rpc(i, r, To::Others);
		}
		let (state, vx) = (self.players[k].state, self.players[k].vx);
		let a = self.o[i].anim.as_mut().unwrap();
		a.value = if state == GONE { -2 } else { state };
		a.speed = vx.abs();
	}

	/// Jack appena entrato, visto da John: compare quando arriva la sua prima posizione.
	pub fn jack_joined(&mut self) { let p = &mut self.players[1]; (p.present, p.shown, p.leave_at) = (false, 0.0, 0.0); }
	/// Nessuno comanda più Jack: resta lì qualche secondo e poi svanisce.
	pub fn jack_left(&mut self) {
		let at = self.now + 2.0;
		let p = &mut self.players[1];
		if !p.present { return; }
		(p.leave_at, p.vx) = (at, 0.0);
		p.state = match p.state { 1 => 0, 3 => 4, s => s }; // non cammina sul posto
	}
	fn fade_jack(&mut self, dt: f32) {
		let (now, i) = (self.now, self.players[1].obj);
		let p = &mut self.players[1];
		if p.leave_at > 0.0 && now > p.leave_at { (p.present, p.leave_at) = (false, 0.0); }
		p.shown = toward(p.shown, if p.present && p.state != GONE { 1.0 } else { 0.0 }, dt / FADE);
		// spento non tocca nulla, e nulla lo tocca
		self.o[i].active = p.shown > 0.0;
		self.o[i].spr.as_mut().unwrap().alpha = p.shown * if p.inv { 0.5 } else { 1.0 };
	}
	fn vanish(&mut self, k: usize) {
		let p = &mut self.players[k];
		(p.mode, p.state, p.t) = (Mode::Gone, GONE, self.fixed);
	}

	fn moving(&mut self, k: usize, i: usize, pos: V2) {
		let on_ladder = |w: &World, y: f32| w.point_hits(v2(pos.x - 1.5, y), LADDERS) && w.point_hits(v2(pos.x + 1.5, y), LADDERS);
		let grounded = self.area_hits(v2(pos.x - 3.0, pos.y + FOOT - 0.1), v2(pos.x + 3.0, pos.y + FOOT), GROUND);
		let (laddered, top) = (on_ladder(self, pos.y + FOOT), on_ladder(self, pos.y));
		(self.players[k].grounded, self.players[k].laddered, self.players[k].top) = (grounded, laddered, top);
		if (self.players[k].mode == Mode::Climbing || grounded) && !self.players[k].inv && self.point_hits(pos, QUAKE) { self.falling(k); }
		if self.players[k].mode == Mode::Gone {
			if self.fixed - self.players[k].t > RETURN {
				let home = self.players[k].home;
				self.set_pos(i, home);
				self.idle(k);
			}
			return;
		}
		if matches!(self.players[k].mode, Mode::Falling | Mode::Falled) {
			if pos.y < -12.8 {
				if self.players[k].mode == Mode::Falling { self.falled(k); } else if self.fixed - self.players[k].t > 3.0 { if k == 1 { self.vanish(k); } else { self.idle(k); } }
			}
			return;
		}
		let input = self.input;
		let mut force = V2::default();
		self.players[k].vy = self.vel(i).y;
		self.players[k].vx = 0.0;
		if grounded {
			if self.players[k].vy <= 0.0 && self.players[k].mode == Mode::Jumping { self.idle(k); }
			else if input.jump {
				if self.players[k].mode != Mode::Jumping && self.players[k].released { self.jumping(k); force.y = JUMP_Y; }
			} else { self.players[k].released = true; }
		}
		if self.players[k].mode == Mode::Jumping {
			if !input.jump || self.players[k].vy < 0.0 { force.y = -JUMP_Y / 40.0; }
		} else {
			if (laddered && input.down && !top) || (top && input.up && !laddered) { self.climbing(k); }
			if (!laddered && input.down && top) || (!top && input.up && laddered) { self.idle(k); }
		}
		if self.players[k].mode == Mode::Climbing {
			let p = &mut self.players[k];
			if input.up { (p.vy, p.state) = (CLIMB, 3); } else if input.down { (p.vy, p.state) = (-CLIMB, 3); } else if p.state != 4 { (p.vy, p.state) = (0.0, 4); }
		} else {
			let dir = if input.left { -1 } else if input.right { 1 } else { 0 };
			self.players[k].dir = dir;
			if self.players[k].mode == Mode::Standing && grounded && dir != 0 { self.walking(k, dir); }
			if self.players[k].mode == Mode::Walking { if !grounded || dir == 0 { self.idle(k); } else { self.walking(k, dir); } }
			if self.players[k].mode == Mode::Jumping { force.x = JUMP_X * self.players[k].dir as f32; }
		}
		if self.players[k].mode == Mode::Jumping {
			let v = self.vel(i).x;
			let p = &mut self.players[k];
			p.vx = v;
			if v != 0.0 { p.scale_x = sign(v); p.state = 2; } else if p.dir == 0 { p.state = 0; }
			p.vx += p.dir as f32 / (p.vx + 1.0);
			if !p.vx.is_finite() { p.vx = v; }
			self.o[i].body.as_mut().unwrap().force += force;
		}
		*self.vel(i) = v2(self.players[k].vx, self.players[k].vy);
		self.o[i].scale.x = self.players[k].scale_x;
	}

	pub fn player_update(&mut self, k: usize, dt: f32) {
		if self.me == 0 { return; }
		if k == 1 { self.fade_jack(dt); }
		let i = self.players[k].obj;
		if self.local(k) {
			let input = self.input;
			if self.players[k].in_cube && self.players[k].state != 7 { self.push_cube(k, input); }
			let now = self.now;
			if self.gunning {
				let t = now - self.players[k].gun_t;
				if t > 40.0 { self.set_gunning(k, false); } else if t > 35.0 { self.loops[Loop::Flashing as usize] = true; self.gui.flash(true, now); }
			} else if self.players[k].inv {
				let t = now - self.players[k].inv_t;
				if t > 40.0 { self.set_invulnerable(k, false); } else if t > 35.0 { self.loops[Loop::Flashing as usize] = true; self.gui.flash(true, now); }
			} else {
				if input.switch { self.gui.next(); if self.gui.weapon() == Some(2) { let vm = self.players[k].vm; self.gui.activate(vm); } }
				if let (true, Some(w)) = (input.fire, self.gui.weapon()) { self.use_weapon(k, w); }
			}
			if self.debug {
				if input.overview { self.fixed_camera = !self.fixed_camera; }
				if let Some(d) = input.digit { self.cheat(k, d); }
			}
			if self.fixed_camera {
				self.focus = v2(25.0, 27.0);
				self.ortho = 75.0;
				return;
			}
			self.ortho = 22.0;
			self.focus = if self.gunning { self.rc.ship + v2(0.0, 16.0) } else { self.pos(k) };
		}
		// i personaggi stanno su una griglia fine, e al centro delle scale
		if self.players[k].mode != Mode::Jumping {
			let p = self.pos(k);
			let x = if self.players[k].laddered { round_even(p.x) } else { round_even(p.x * 8.0) / 8.0 };
			if x != p.x { let s = self.o[i].stepped; self.set_pos(i, v2(x, p.y)); self.o[i].stepped = s; }
		}
	}
	/// Tasti della modalità debug: 0 mostra o toglie l'elenco, gli altri sono quelli di `CHEATS`.
	fn cheat(&mut self, k: usize, digit: usize) {
		let door = self.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
		match digit {
			0 => self.help = !self.help,
			1 => self.teleport(k, self.o[self.i_pengo].pos + v2(0.0, 24.0)), // dove arriva la mongolfiera
			2 => self.teleport(k, v2(-46.0, 18.0)), // l'ultima piattaforma fuori dal tiro di Mr Pig
			3 => self.teleport(k, self.o[self.i_rc].pos), // il telecomando dell'astronave
			4 => self.teleport(k, self.o[door].pos + v2(-8.0, -2.0)), // accanto: toccarla finisce il livello
			_ => if let (Some((_, Some(w))), true) = (CHEATS.get(digit - 1), self.gui.weapons.len() < 8) { self.gui.add_weapon(*w); },
		}
	}
	/// Sposta il giocatore interrompendo quello che stava facendo.
	fn teleport(&mut self, k: usize, at: V2) {
		self.set_gunning(k, false);
		self.set_flying(k, false);
		self.ignore(PLAYER, PLATFORM, false);
		self.ignore(LADDER_GROUND, PLAYER, false);
		let i = self.players[k].obj;
		self.players[k].mode = Mode::None;
		self.idle(k);
		let p = &mut self.players[k];
		(p.drunk, p.vx, p.vy) = (false, 0.0, 0.0);
		self.order(k, BACK);
		*self.vel(i) = V2::default();
		self.set_pos(i, at);
		self.cam = at; // anche l'inquadratura, che altrimenti lo rincorre
	}
	fn push_cube(&mut self, k: usize, i: Input) {
		if self.players[k].cur && !(i.down || i.up || i.left || i.right) { self.players[k].cur = false; }
		if self.players[k].cur { return; }
		let p = self.pos(k);
		let mv = if p.y < 55.0 {
			if i.right && p.x < 114.0 { Some(0) } else if i.left && p.x > 114.0 { Some(1) } else { None }
		} else if i.down { Some(if p.x < 112.0 { 2 } else if p.x > 116.0 { 4 } else { 3 }) } else { None };
		if let Some(d) = mv { self.players[k].cur = true; self.cube_move(d); }
	}
	fn use_weapon(&mut self, k: usize, w: i32) {
		let i = self.players[k].obj;
		let ahead = self.pos(k) + v2(self.o[i].scale.x * 5.0, 0.0);
		match w {
			0 => if self.players[k].rc_on && self.o[self.i_rc].alive { self.set_gunning(k, true); },
			1 => { self.gui.delete(); self.spawn(ROCK, ahead); }
			3 => { self.gui.delete(); let g = self.spawn(GROG, ahead); self.set_kinematic(g, false); }
			2 => if self.players[k].vm { self.gui.delete(); self.gui.add_weapon(3); },
			5 => self.set_invulnerable(k, true),
			_ => { self.face_right(k); self.gui.delete(); self.players[k].state = 8; }
		}
	}
	fn face_right(&mut self, k: usize) {
		let i = self.players[k].obj;
		(self.players[k].scale_x, self.players[k].dir) = (1.0, 1);
		self.o[i].scale.x = 1.0;
	}

	pub fn player_enter(&mut self, k: usize, b: usize) {
		let tag = self.o[b].tag;
		if tag == Tag::PigArea { self.players[k].pigging = true; }
		if !self.local(k) { return; }
		let i = self.players[k].obj;
		match tag {
			Tag::RC => self.players[k].rc_on = true,
			// chi passa dietro il muro (ubriaco) i diamanti li ha davanti: non li prende
			Tag::Diamond => {
				if self.behind(k) { return; }
				let Kind::Diamond { points, .. } = self.o[b].kind else { return };
				self.caught(b);
				self.o[b].kind = Kind::Diamond { points, dead: self.now };
				self.add_points(points);
				self.click(i);
			}
			Tag::AcmeBox if self.gui.weapons.len() < 8 => { let w = self.crate_caught(b); self.gui.add_weapon(w); self.click(i); }
			Tag::Beer => if self.players[k].state != 5 { self.drinking(k, b); },
			Tag::Pissi => if self.players[k].drunk { self.pissing(k); },
			Tag::WallArea => if self.players[k].drunk { self.order(k, 0); },
			Tag::Enemy => self.falling(k),
			Tag::GrogVM => { self.players[k].vm = true; if self.gui.weapon() == Some(2) { self.gui.activate(true); } }
			Tag::Cube => { self.players[k].in_cube = true; self.cubing(k); }
			_ => {}
		}
	}
	pub fn player_exit(&mut self, k: usize, tag: Tag) {
		if tag == Tag::PigArea { self.players[k].pigging = false; }
		if !self.local(k) { return; }
		match tag {
			Tag::WallArea => self.order(k, BACK),
			Tag::GrogVM => { self.players[k].vm = false; if self.gui.weapon() == Some(2) { self.gui.activate(false); } }
			Tag::RC => self.players[k].rc_on = false,
			Tag::Cube => self.players[k].in_cube = false,
			_ => {}
		}
	}
	fn click(&mut self, i: usize) { self.sound(Sfx::Click, i, 2.0, 1.0); self.rpc(i, Rpc::PlayerSound(1), To::Others); }
	/// Diamanti e birra presi salgono verso l'alto e svaniscono.
	fn caught(&mut self, b: usize) {
		self.rpc(b, Rpc::Destroy, To::Others);
		let o = &mut self.o[b];
		(o.layer, o.tag) = (UI, Tag::None);
		o.body.as_mut().unwrap().vel = v2(0.0, 8.0);
		o.spr.as_mut().unwrap().order = FORE;
	}
	pub fn player_state(&mut self, k: usize, state: i32, at: V2, s: f32, v: f32) {
		let i = self.players[k].obj;
		self.players[k].present = true;
		(self.players[k].state, self.players[k].vx) = (state, v);
		self.o[i].layer = if state == -1 { FALLING } else { PLAYER };
		match state { -1 | 10 => self.order(k, FORE), -2 | GONE => self.order(k, BACK), _ => {} }
		self.move_to(i, at);
		self.o[i].scale.x = s;
	}

	fn steps(&mut self, on: bool) { self.loops[Loop::Steps as usize] = on; }
	fn falling(&mut self, k: usize) {
		if self.players[k].mode == Mode::Falling { return; }
		self.ignore(PLAYER, PLATFORM, true);
		let i = self.players[k].obj;
		let p = &mut self.players[k];
		(p.pigging, p.mode, p.state, p.dir) = (false, Mode::Falling, -1, 0);
		self.steps(false);
		self.o[i].layer = FALLING;
		self.order(k, FORE);
		self.set_kinematic(i, false);
	}
	fn falled(&mut self, k: usize) {
		self.ignore(PLAYER, PLATFORM, false);
		self.physic_off(k, false);
		let p = &mut self.players[k];
		(p.mode, p.state, p.t) = (Mode::Falled, -2, self.fixed);
		self.order(k, BACK);
		*self.vel(self.players[k].obj) = V2::default();
	}
	fn idle(&mut self, k: usize) {
		if self.players[k].mode == Mode::Standing { return; }
		if self.players[k].mode == Mode::Jumping { self.ignore(LADDER_GROUND, PLAYER, false); }
		self.physic_off(k, false);
		let p = &mut self.players[k];
		(p.mode, p.state, p.dir) = (Mode::Standing, 0, 0);
		self.steps(false);
		self.o[self.players[k].obj].layer = PLAYER;
	}
	fn walking(&mut self, k: usize, dir: i32) {
		if self.players[k].mode != Mode::Walking {
			self.physic_off(k, false);
			self.steps(true);
			self.players[k].mode = Mode::Walking;
			self.players[k].state = 1;
		}
		let p = &mut self.players[k];
		(p.vx, p.scale_x, p.dir) = (SPEED * dir as f32, dir as f32, dir);
	}
	fn jumping(&mut self, k: usize) {
		self.ignore(LADDER_GROUND, PLAYER, true);
		self.physic_off(k, false);
		self.steps(false);
		let p = &mut self.players[k];
		(p.mode, p.state, p.released) = (Mode::Jumping, 2, false);
	}
	fn climbing(&mut self, k: usize) {
		if self.players[k].mode == Mode::Climbing { return; }
		self.physic_off(k, true);
		self.steps(false);
		let p = &mut self.players[k];
		(p.mode, p.state, p.vx, p.released) = (Mode::Climbing, 3, 0.0, false);
	}
	fn drinking(&mut self, k: usize, b: usize) {
		let i = self.players[k].obj;
		self.caught(b);
		self.o[b].kind = Kind::Beer { dead: self.now };
		for c in self.o[b].kids.clone() { self.destroy(c); } // il cartello "Drink me"
		self.add_points(-500);
		self.sound(Sfx::Drinking, i, 2.0, 1.0);
		self.rpc(i, Rpc::PlayerSound(2), To::Others);
		self.steps(false);
		let p = &mut self.players[k];
		(p.mode, p.released, p.drunk, p.vx, p.t, p.wait, p.state) = (Mode::None, false, true, 0.0, self.fixed, 4.0, 5);
		*self.vel(i) = v2(0.0, self.players[k].vy);
		self.set_pos(i, v2(87.0, 3.0));
		for x in [35.0, 40.0, 56.0, 61.0] { self.spawn_red_diamond(x); }
	}
	fn pissing(&mut self, k: usize) {
		if self.players[k].state == 6 { return; }
		let i = self.players[k].obj;
		self.steps(false);
		self.sound(Sfx::Pissing, i, 2.0, 1.0);
		self.rpc(i, Rpc::PlayerSound(3), To::Others);
		let p = &mut self.players[k];
		if p.mode == Mode::Standing { p.mode = Mode::None; }
		(p.drunk, p.vx, p.t, p.wait, p.state) = (false, 0.0, self.fixed, 7.0, 6);
		*self.vel(i) = v2(0.0, self.players[k].vy);
	}
	fn cubing(&mut self, k: usize) {
		if self.players[k].state == 7 || self.players[k].cubed { return; }
		let i = self.players[k].obj;
		self.steps(false);
		self.players[k].cubed = true;
		self.players[k].vx = 0.0;
		*self.vel(i) = v2(0.0, self.players[k].vy);
		self.face_right(k);
		self.players[k].state = 7;
	}
	fn set_invulnerable(&mut self, k: usize, on: bool) {
		if self.players[k].inv == on { return; }
		let i = self.players[k].obj;
		self.players[k].inv = on;
		self.o[i].spr.as_mut().unwrap().alpha = if on { 0.5 } else { 1.0 };
		self.ignore(ENEMY, PLAYER, on);
		self.ignore(LASER, PLAYER, on);
		if on { self.players[k].inv_t = self.now; } else { self.weapon_over(); }
		self.gui.activate(on);
	}
	fn weapon_over(&mut self) {
		self.gui.flash(false, self.now);
		self.loops[Loop::Flashing as usize] = false;
		self.gui.delete();
	}
	pub fn set_gunning(&mut self, k: usize, on: bool) {
		if self.gunning == on { return; }
		self.gunning = on;
		self.rc_activate(k, on);
		if on {
			self.face_right(k);
			self.steps(false);
			let p = &mut self.players[k];
			(p.mode, p.gun_t, p.state) = (Mode::None, self.now, 9);
		} else {
			self.weapon_over();
			self.idle(k);
		}
		self.gui.activate(on);
	}
	pub fn set_flying(&mut self, k: usize, on: bool) {
		if self.players[k].flying == on { return; }
		let i = self.players[k].obj;
		self.players[k].flying = on;
		self.ignore(PLAYER, PLATFORM, on);
		self.o[i].body.as_mut().unwrap().gravity = if on { 0.0 } else { 1.0 };
		if on {
			let p = self.pos(k);
			self.set_pos(i, p + v2(0.0, 5.0));
			self.o[i].layer = FALLING;
			self.order(k, FORE);
			self.face_right(k);
			self.steps(false);
			(self.players[k].mode, self.players[k].state) = (Mode::None, 10);
		} else {
			self.o[i].layer = PLAYER;
			self.idle(k);
		}
	}
	pub fn player_end_event(&mut self, k: usize) { self.players[k].mode = Mode::None; self.idle(k); }
}
