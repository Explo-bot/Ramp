//! Gli abitanti dei quadri dopo il primo: persone, bestie, uccelli e il modo in cui si muovono.
//! Un modello è fatto di pezzi attaccati uno all'altro; a ogni pezzo si può dare un moto.
use crate::data::{Kind, Obj};
use crate::gait::Gait;
use crate::math::*;
use crate::meshkit::*;
use crate::model::*;
use crate::props;
use crate::toys::{self, SKIN};
use crate::world::World;

/// Come si muove un pezzo.
pub enum Motion {
	/// oscilla col passo: gradi, fase (braccia)
	Step(f32, f32),
	/// una gamba intera: sta sulla coscia e muove anche stinco e piede
	Leg(Leg),
	/// il gomito: gradi da fermo, gradi in più camminando, fase
	Elbow(f32, f32, f32),
	/// il corpo di chi cammina: si abbassa quanto serve e molleggia; grandezza e abbassamento
	Stride(f32, f32),
	/// il bacino si gira nella direzione in cui si va
	Hips(f32),
	/// una zampa che nel salto si allunga: gradi salendo
	Leap(f32),
	/// ala: gradi, battiti al secondo, lato
	Flap(f32, f32, f32),
	/// la punta dell'ala, che segue in ritardo
	Tip(f32, f32, f32),
	/// il corpo che sale quando le ali spingono in giù
	Lift(f32, f32),
	/// gira attorno a un asse: gradi al secondo
	Spin(V3, f32),
	/// su e giù: quanto, velocità
	Bob(f32, f32),
	/// dondola: gradi, velocità
	Rock(f32, f32),
	/// dondola con una fase sua: gradi, velocità, fase; le punte seguono in ritardo
	Sway(f32, f32, f32),
	/// si allarga e si stringe
	Pulse(f32, f32),
	/// rotola con la strada fatta: raggio
	Roll(f32),
	/// le palpebre: si vedono un attimo ogni tanto
	Blink,
	/// guarda chi gioca, se è vicino; il corpo è girato di tanti gradi
	Look(f32),
	/// saluta con la mano chi si avvicina; gradi da fermo
	Wave(f32),
	/// tutto il resto: riceve i pezzi, il pezzo, il gioco, l'oggetto e l'ora
	Own(fn(&mut [Node], usize, &World, usize, f32)),
}
/// Misure di una gamba: pezzi che seguono, lunghezze, altezza dell'anca sulla caviglia, passo, fase.  `yaw`: di quanto è girato il corpo, che la gamba non deve seguire.
#[derive(Clone, Copy)]
pub struct Leg { shin: usize, foot: usize, l1: f32, l2: f32, high: f32, gait: Gait, phase: f32, back: bool, yaw: f32 }
#[derive(Default)]
pub struct Toy { list: Vec<(usize, V3, Q, Motion)>, last: Option<V2>, gait: f32, pace: f32, u: f32, cycle: f32, rise: f32 }
#[cfg(test)]
impl Toy {
	/// Tutti i piedi e se in questo momento poggiano.
	pub fn soles(&self) -> Vec<(usize, bool)> { self.list.iter().filter_map(|q| if let Motion::Leg(l) = &q.3 { let u = (self.u + l.phase).fract(); Some((l.foot, u > 0.03 && u < l.gait.down - 0.03 && self.pace > 0.97)) } else { None }).collect() }
}
fn soft(q: f32) -> f32 { let q = q.clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }
impl Toy {
	pub fn play(&mut self, n: &mut [Node], w: &World, i: usize, dt: f32, t: f32) {
		let at = w.draw_pos(i);
		let step = self.last.map_or(v2(0.0, 0.0), |l| at - l);
		let d = step.len().min(2.0);
		self.last = Some(at);
		self.gait += d;
		// i piedi seguono la strada fatta di lato, non il tempo: così non scivolano
		let side = step.x.abs().min(2.0);
		self.u = (self.u + side / if self.cycle > 0.0 { self.cycle } else { 5.0 }).fract();
		// chi vola, salta o pende da un filo non muove i passi
		let walks = !matches!(w.o[i].kind, Kind::Mover { ref path, .. } | Kind::Hurdle { ref path, .. } if !matches!(path, crate::stage::Path::Walk(..)));
		let pace = if !walks { 0.0 } else if dt > 0.0 { (side / dt / 1.5).min(1.0) } else { self.pace };
		self.pace = lerp(self.pace, pace, 1.0 - (-dt * 12.0).exp());
		if dt > 0.0 { self.rise = lerp(self.rise, (step.y / dt / 14.0).clamp(-1.0, 1.0), 1.0 - (-dt * 14.0).exp()); }
		let (u, pace, rise) = (self.u, self.pace, if walks { 0.0 } else { self.rise });
		let o = &w.o[i];
		let phase = o.uid as f32 * 1.7;
		// chi gioca su questo apparecchio, visto da qui
		let near = w.o[w.players[w.me.max(1) - 1].obj].pos.x - at.x;
		let dx = near * if o.scale.x < 0.0 { -1.0 } else { 1.0 };
		for (k, pos, rot, m) in &self.list {
			let k = *k;
			match m {
				Motion::Step(deg, ph) => n[k].rot = *rot * Q::rot_z(deg * (u * PI * 2.0 + ph).cos() * pace + 2.5 * (t * 1.6 + phase + ph).sin() * (1.0 - pace)),
				Motion::Leg(l) => {
					let (x, y, tilt) = l.gait.foot(u + l.phase);
					let drop = crate::gait::drop(l.gait.reach, l.high, l.l1, l.l2);
					let (a, b) = crate::gait::bend(x * pace, l.high - (drop + bounce(u)) * pace - y * pace, l.l1, l.l2, l.back);
					// in aria le zampe davanti si allungano e quelle dietro spingono
					let (a, b) = (a + rise * if l.back { 34.0 } else { -30.0 }, b - rise.abs() * 26.0 * if l.back { -1.0 } else { 1.0 });
					n[k].rot = *rot * Q::rot_y(-l.yaw * pace) * Q::rot_z(a);
					n[l.shin].rot = Q::rot_z(b);
					n[l.foot].rot = Q::rot_z(tilt * pace - a - b);
				}
				Motion::Elbow(rest, more, ph) => n[k].rot = *rot * Q::rot_z(rest + pace * more * (0.6 + 0.4 * (u * PI * 2.0 + ph).cos()) + 2.0 * (t * 1.6 + phase).sin()),
				Motion::Stride(size, drop) => n[k].pos = *pos - V3::UP * (size * (drop + bounce(u)) * pace),
				Motion::Hips(deg) => n[k].rot = *rot * Q::rot_y(-deg * pace),
				Motion::Leap(deg) => n[k].rot = *rot * Q::rot_z(deg * rise),
				Motion::Flap(deg, hz, side) => n[k].rot = Q::axis(V3::RIGHT, side * deg * (t * hz * PI * 2.0 + phase).sin()) * *rot,
				Motion::Tip(deg, hz, side) => n[k].rot = Q::axis(V3::RIGHT, side * deg * (t * hz * PI * 2.0 + phase - 1.1).sin()) * *rot,
				Motion::Lift(h, hz) => n[k].pos = *pos - V3::UP * (h * (t * hz * PI * 2.0 + phase - 0.5).sin()),
				Motion::Spin(a, v) => n[k].rot = *rot * Q::axis(*a, (t * v + phase * 30.0) % 360.0),
				Motion::Bob(h, v) => n[k].pos = *pos + V3::UP * (h * (t * v + phase).sin()),
				Motion::Sway(deg, v, own) => n[k].rot = *rot * Q::rot_z(deg * (t * v + phase + own).sin()),
				Motion::Rock(deg, v) => n[k].rot = *rot * Q::rot_z(deg * (t * v + phase).sin()),
				Motion::Pulse(q, v) => { let s = 1.0 + q * (t * v + phase).sin(); n[k].scale = v3(s, 2.0 - s, s); }
				Motion::Roll(r) => n[k].rot = *rot * Q::rot_z(-(self.gait / r / DEG) % 360.0),
				Motion::Blink => { let q = ((t + phase * 2.3) / 3.4).fract(); n[k].on = q > 0.965 || (q > 0.9 && q < 0.925 && phase as i32 % 2 == 0); }
				Motion::Look(yaw) => {
					let q = soft((30.0 - dx.abs()) / 10.0);
					let a = (5.0f32.atan2(dx).to_degrees() - yaw).clamp(-55.0, 55.0);
					n[k].rot = *rot * Q::rot_y(a * q) * Q::rot_z(2.5 * (t * 2.3 + phase).sin());
				}
				Motion::Wave(rest) => {
					let q = soft((24.0 - dx.abs()) / 4.0) * soft((dx.abs() - 8.0) / 3.0);
					n[k].rot = Q::axis(V3::RIGHT, -lerp(*rest, 142.0 + 16.0 * (t * 9.0).sin(), q)) * Q::rot_z(6.0 + 2.5 * (t * 1.6 + phase).sin());
				}
				Motion::Own(f) => { n[k].pos = *pos; n[k].rot = *rot; f(n, k, w, i, t); }
			}
		}
	}
}
/// Il molleggio: più in basso quando il peso passa da un piede all'altro.
fn bounce(u: f32) -> f32 { 0.045 * (u * PI * 4.0).cos() }

/// Una persona: testa, cappello, colori, che cosa tiene in mano.
#[derive(Clone, Copy)]
pub struct Man { pub head: &'static str, pub hat: &'static str, pub coat: i32, pub legs: i32, pub shoe: i32, pub skirt: bool, pub hold: &'static str, pub card: i32, pub wear: &'static str }
pub const MAN: Man = Man { head: "man", hat: "", coat: 0x5E94DB, legs: 0x3B4A6B, shoe: 0x2B2836, skirt: false, hold: "", card: 0, wear: "" };

/// Il colore delle mani, che è quello del muso o della pelle.
fn hand_of(head: &str) -> i32 {
	match head { "fox" => 0x3A2A28, "wolf" => 0x8B8F9C, "weasel" => 0xA8662F, "stoat" => 0xD9C19A, "rat" => 0xE8B4AC, "blackrat" => 0xC98A90, "mouse" => 0xF0B8A8, "mole" => 0xF0A8A0, "bear" => 0x6B4426, "rabbit" => 0xC89B6C, "whiterabbit" | "clown" => 0xFFFFFF, "blackcat" => 0x4A4654, "monkey" => 0xF0C79A, "toad" => 0x7FA84A, "cricket" => 0x8DBB4A, "tin" => 0x8E9AA6, "wood" => 0xE8B87A, "straw" => 0xF0D9A0, "witch" => 0x9CCB6A, "ogre" => 0xE59A6A, "moonman" => 0xB7E07A, "blackbeard" => 0xE8B07E, "hook" => 0xF3C79C, _ => SKIN }
}
/// Una mano mezza chiusa: palmo, quattro dita e pollice. Il polso è nell'origine, le dita vanno in giù e si piegano verso +x.
pub fn hand(k: &mut MeshKit, c: i32, side: f32) {
	k.paint(c).ell(p(0.02, -0.22, 0.0), p(0.24, 0.28, 0.3), 3.0);
	for i in to(0.0, 4.0) { let z = (i - 1.5) * 0.145; let l = if i == 0.0 || i == 3.0 { 0.85 } else { 1.0 }; k.tube(&[p(0.04, -0.36, z), p(0.12, -0.36 - 0.24 * l, z), p(0.3, -0.38 - 0.26 * l, z)], 0.1, 0.075, 6.0); }
	k.tube(&[p(0.1, -0.12, -side * 0.24), p(0.28, -0.26, -side * 0.34), p(0.36, -0.42, -side * 0.24)], 0.11, 0.08, 6.0);
}
/// Un piede con la caviglia nell'origine e la suola a -0,3: scarpa, o zampa se è dello stesso colore della gamba.
fn foot(k: &mut MeshKit, leg: i32, shoe: i32) {
	if shoe == leg || shoe == 0xF0C79A || shoe == SKIN { // a piedi nudi
		k.paint(shoe).ell(p(0.2, -0.12, 0.0), p(0.62, 0.2, 0.36), 4.0).ball(-0.08, -0.08, 0.0, 0.25, 3.0);
		for i in to(0.0, 4.0) { let z = (i - 1.5) * 0.17; k.ell(p(0.8 - abs(i - 1.5) * 0.07, -0.16, z), p(0.17, 0.12, 0.1), 2.0); }
		return;
	}
	k.shiny(shoe, 0.45).bx(p(0.2, -0.08, 0.0), p(1.16, 0.34, 0.72), 0.17, 3.0).ell(p(0.62, -0.08, 0.0), p(0.42, 0.25, 0.42), 4.0).cone(p(-0.02, -0.02, 0.0), p(-0.04, 0.26, 0.0), 0.37, 0.35, 14.0);
	k.paint(tone(shoe, 0.55)).ell(p(0.5, -0.24, 0.0), p(0.6, 0.06, 0.47), 4.0).ell(p(-0.02, -0.24, 0.0), p(0.45, 0.06, 0.4), 4.0);
	k.paint(0xF4EBDD); for i in to(0.0, 3.0) { k.rod(p(0.26 + i * 0.13, 0.13 - i * 0.03, -0.2), p(0.32 + i * 0.13, 0.12 - i * 0.03, 0.2), 0.035, 4.0); }
}

/// Monta un modello.
pub struct Maker<'a> { pub m: Model, pub sh: &'a mut Shapes, toy: Toy, pub friend: bool, pub legs: [usize; 2], pub arms: [usize; 2], pub elbows: [usize; 2] }
impl<'a> Maker<'a> {
	pub fn new(o: &Obj, sh: &'a mut Shapes, depth: f32) -> Maker<'a> { Maker { m: Model::new(o, depth), sh, toy: Toy::default(), friend: matches!(o.kind, Kind::Npc(_)), legs: [0; 2], arms: [0; 2], elbows: [0; 2] } }
	pub fn joint(&mut self, parent: usize, pos: V3) -> usize { self.m.joint(parent, pos) }
	pub fn part(&mut self, key: &str, parent: usize, pos: V3, f: impl FnOnce(&mut MeshKit)) -> usize { self.m.add(self.sh, &format!("t:{key}"), parent, pos, Mat::Toon, f) }
	pub fn glow(&mut self, key: &str, parent: usize, pos: V3, f: impl FnOnce(&mut MeshKit)) -> usize { self.m.add(self.sh, &format!("t:{key}"), parent, pos, Mat::Glow, f) }
	/// Un pezzo che c'è solo se `f` disegna qualcosa.
	pub fn part_if(&mut self, key: &str, parent: usize, f: impl Fn(&mut MeshKit) -> bool) { if f(&mut MeshKit::new()) { self.part(key, parent, V3::ZERO, |k| { f(k); }); } }
	/// Un pezzo con gli occhi: gli mette anche le palpebre, che ogni tanto si chiudono.
	pub fn alive(&mut self, key: &str, parent: usize, pos: V3, f: impl Fn(&mut MeshKit)) -> usize {
		let k = self.part(key, parent, pos, &f);
		let lids = self.part(&format!("palpebre {key}"), k, V3::ZERO, |k| { let mut q = MeshKit::new(); f(&mut q); let m = std::mem::take(&mut q.marks); toys::lids(k, &m); });
		self.act(lids, Motion::Blink);
		k
	}
	pub fn turn(&mut self, k: usize, r: Q) -> &mut Self { self.m.nodes[k].rot = r; self }
	pub fn size(&mut self, k: usize, s: f32) -> &mut Self { self.m.nodes[k].scale = V3::all(s); self }
	/// Il moto parte dalla posizione che il pezzo ha adesso.
	pub fn act(&mut self, k: usize, a: Motion) -> &mut Self { let n = &self.m.nodes[k]; self.toy.list.push((k, n.pos, n.rot, a)); self }
	/// Per fare una cosa sua, un pezzo smette di fare quella di tutti.
	pub fn still(&mut self, k: usize) -> &mut Self { self.toy.list.retain(|q| q.0 != k); self }
	pub fn done(mut self) -> Model { if !self.toy.list.is_empty() { self.m.tick = Tick::Toy(self.toy); } self.m }
	/// Quanta strada si fa in un ciclo di passi.
	fn pace(&mut self, g: Gait, size: f32) { if self.toy.cycle == 0.0 { self.toy.cycle = g.cycle() * size; } }

	/// Una persona alta `h`, girata di `yaw` gradi verso chi guarda. Restituisce il corpo e la testa.
	pub fn man(&mut self, parent: usize, q: Man, h: f32, yaw: f32) -> (usize, usize) {
		const G: Gait = Gait { reach: 1.8, down: 0.56, lift: 0.42 };
		const L: f32 = 1.02;
		let body = self.joint(parent, V3::ZERO);
		let s = h / 7.6;
		self.size(body, s).turn(body, Q::rot_y(yaw)).act(body, Motion::Stride(s, crate::gait::drop(G.reach, 2.0, L, L)));
		self.pace(G, s);
		let flesh = hand_of(q.head);
		let hips = self.joint(body, p(0.0, 2.3, 0.0));
		self.act(hips, Motion::Hips(yaw));
		for (i, z) in [-1.0f32, 1.0].into_iter().enumerate() {
			let front = z < 0.0;
			let bare = q.legs == q.shoe;
			let leg = self.part(&format!("coscia {:x}", q.legs), hips, p(0.0, 0.0, z * 0.48), |k| { k.paint(q.legs).limb(V3::ZERO, p(0.0, -L, 0.0), 0.47, 0.36, 11.0); });
			let shin = self.part(&format!("stinco {:x} {bare}", q.legs), leg, p(0.0, -L, 0.0), |k| {
				if bare { k.paint(q.legs).ell(p(0.05, 0.0, 0.0), p(0.38, 0.33, 0.33), 3.0).limb(p(-0.03, -0.3, 0.0), p(0.0, -L + 0.05, 0.0), 0.34, 0.22, 10.0); }
				else { k.paint(q.legs).limb(V3::ZERO, p(0.0, -L + 0.2, 0.0), 0.36, 0.34, 11.0).paint(tone(q.legs, 0.78)).lathe(&[v(0.36, -L + 0.12), v(0.42, -L + 0.14), v(0.42, -L + 0.34), v(0.37, -L + 0.36)], 14.0); }
			});
			let sole = self.part(&format!("piede {:x} {:x}", q.legs, q.shoe), shin, p(0.0, -L, 0.0), |k| foot(k, q.legs, q.shoe));
			self.act(leg, Motion::Leg(Leg { shin, foot: sole, l1: L, l2: L, high: 2.0, gait: G, phase: if front { 0.0 } else { 0.5 }, back: false, yaw: 0.0 }));

			let arm = self.part(&format!("spalla {:x}", q.coat), body, p(0.0, 4.15, z * if q.card != 0 { 0.4 } else { 0.95 }), |k| { k.paint(q.coat).limb(V3::ZERO, p(0.0, -0.85, 0.0), 0.41, 0.33, 11.0); });
			let elbow = self.part(&format!("avambraccio {:x} {flesh:x} {z} {}", q.coat, q.wear), arm, p(0.0, -0.85, 0.0), |k| {
				k.paint(q.coat).limb(V3::ZERO, p(0.0, -0.62, 0.0), 0.34, 0.3, 11.0);
				k.paint(if q.wear == "captain" || q.wear == "uniform" { 0xF7C52E } else if q.wear == "tails" { 0xFFFFFF } else { tone(q.coat, 0.75) }).lathe(&[v(0.31, -0.84), v(0.37, -0.82), v(0.38, -0.62), v(0.32, -0.58)], 14.0);
				if q.wear == "patch" { k.paint(0xE0B040); for a in to(0.0, 7.0) { let a = a * 0.9; k.cone(p(0.2 * cos(a), -0.8, 0.2 * sin(a)), p(0.42 * cos(a), -1.25, 0.42 * sin(a)), 0.07, 0.01, 4.0); } }
				k.att(p(0.0, -0.8, 0.0), Q::ID); hand(k, flesh, z); k.origin();
			});
			let holds = front && !q.hold.is_empty();
			let open = if holds { 14.0 } else { 20.0 };
			self.turn(arm, Q::axis(V3::RIGHT, -z * open) * Q::rot_z(if holds { 24.0 } else { 4.0 }));
			if self.friend && !front && !matches!(q.hold, "brush") { self.act(arm, Motion::Wave(open)); } else { self.act(arm, Motion::Step(if holds { 8.0 } else { 34.0 }, if front { PI } else { 0.0 })); }
			self.act(elbow, Motion::Elbow(if holds { 56.0 } else { 12.0 }, if holds { 4.0 } else { 38.0 }, if front { PI } else { 0.0 }));
			if holds { let x = self.part(&format!("in mano {}", q.hold), elbow, p(0.2, -1.16, 0.0), |k| held(k, q.hold)); self.turn(x, Q::rot_z(-80.0)); }
			(self.legs[i], self.arms[i], self.elbows[i]) = (leg, arm, elbow);
		}
		self.part(&format!("busto {:x} {:x} {} {:x} {}", q.coat, q.legs, q.skirt, q.card, q.wear), body, V3::ZERO, |k| if q.card != 0 { card(k, q.card) } else { dress(k, &q, flesh) });
		let head = self.joint(body, p(0.0, 5.95, 0.0));
		let kind = if q.head == "boy" && !q.hat.is_empty() { "boyhat" } else { q.head };
		self.alive(&format!("testa {kind}"), head, V3::ZERO, |k| toys::head(k, kind));
		if !q.hat.is_empty() { self.part(&format!("cappello {}", q.hat), head, V3::ZERO, |k| toys::hat(k, q.hat)); }
		self.act(head, if self.friend { Motion::Look(yaw) } else { Motion::Rock(3.0, 2.3) });
		(body, head)
	}
	/// Una bestia a quattro zampe lunga `len`.
	pub fn beast(&mut self, parent: usize, head: &'static str, color: i32, len: f32, yaw: f32) -> usize {
		const G: Gait = Gait { reach: 1.5, down: 0.5, lift: 0.42 };
		const L: (f32, f32) = (0.98, 0.95);
		let s = len / 6.4;
		let body = self.joint(parent, V3::ZERO);
		self.size(body, s).turn(body, Q::rot_y(yaw)).act(body, Motion::Stride(s, crate::gait::drop(G.reach, 1.9, L.0, L.1)));
		self.pace(G, s);
		let (sock, light) = match head { "fox" => (0x3A2A28, 0xFFF1DE), "wolf" => (0x6B6E7C, 0xD5D7DF), "tiger" => (0xF39A2B, 0xFFF1DE), "donkey" => (0x6E687A, 0xD5CFDB), _ => (tone(color, 0.86), tone(color, 1.18)) };
		for (i, (x, z)) in [(1.35f32, -0.6f32), (1.35, 0.6), (-1.35, -0.6), (-1.35, 0.6)].into_iter().enumerate() {
			let hind = i > 1;
			let leg = self.part(&format!("coscia di bestia {color:x} {hind}"), body, p(x, 2.1, z), |k| { k.paint(color).limb(V3::ZERO, p(0.0, -L.0, 0.0), if hind { 0.58 } else { 0.48 }, 0.3, 10.0); });
			let shin = self.part(&format!("stinco di bestia {color:x}"), leg, p(0.0, -L.0, 0.0), |k| { k.paint(color).ball(0.0, 0.0, 0.0, 0.31, 3.0).paint(sock).limb(p(0.0, -0.12, 0.0), p(0.0, -L.1, 0.0), 0.29, 0.21, 9.0); });
			let paw = self.part(&format!("zampa {color:x}"), shin, p(0.0, -L.1, 0.0), |k| {
				if head == "donkey" { k.shiny(0x3A3440, 0.4).cone(p(0.1, -0.2, 0.0), p(0.0, 0.12, 0.0), 0.36, 0.24, 12.0); return; }
				k.paint(sock).ell(p(0.14, -0.02, 0.0), p(0.4, 0.18, 0.32), 3.0); for q in [-0.18f32, 0.0, 0.18] { k.ell(p(0.46, -0.06, q), p(0.17, 0.14, 0.1), 2.0); } k.paint(0x2B2836); for q in [-0.18f32, 0.0, 0.18] { k.cone(p(0.58, -0.06, q), p(0.7, -0.13, q), 0.045, 0.01, 4.0); }
			});
			// trotto: le zampe in diagonale vanno insieme; i gomiti piegano indietro, le ginocchia avanti
			self.act(leg, Motion::Leg(Leg { shin, foot: paw, l1: L.0, l2: L.1, high: 1.9, gait: G, phase: if i == 0 || i == 3 { 0.0 } else { 0.5 }, back: !hind, yaw }));
		}
		self.part(&format!("tronco {color:x}"), body, V3::ZERO, |k| {
			k.paint(color).ell(p(0.0, 2.65, 0.0), p(2.15, 1.15, 1.05), 6.0).limb(p(1.3, 2.9, 0.0), p(2.2, 3.8, 0.0), 0.84, 0.62, 11.0).ell(p(1.25, 2.6, 0.0), p(1.0, 1.05, 1.0), 4.0).ell(p(-1.35, 2.6, 0.0), p(0.95, 1.05, 1.06), 4.0);
			k.paint(light).ell(p(0.2, 2.2, 0.0), p(1.75, 0.82, 0.86), 4.0).ell(p(1.85, 2.75, 0.0), p(0.62, 0.95, 0.72), 4.0);
			for i in upto(-2.0, 2.0) { k.cone(p(2.15, 2.9 - abs(i) * 0.1, i * 0.22), p(2.55, 2.25 - abs(i) * 0.12, i * 0.26), 0.24, 0.02, 5.0); }
			if head == "donkey" { k.paint(0x4A4654); for i in to(0.0, 7.0) { let q = i / 6.0; k.limb(p(lerp(2.0, 0.7, q), lerp(4.5, 3.75, q), 0.0), p(lerp(1.6, 0.2, q), lerp(4.75, 3.95, q), 0.0), 0.24, 0.1, 6.0); } }
			else { k.paint(tone(color, 0.86)); for i in to(0.0, 6.0) { k.cone(p(1.3 - i * 0.5, 3.6 + 0.12 * (i - 2.0), 0.0), p(0.75 - i * 0.5, 4.0 + 0.1 * (i - 2.0) - i * 0.06, 0.0), 0.26, 0.02, 5.0); } }
		});
		let bushy = matches!(head, "fox" | "wolf");
		let tail = self.part(&format!("coda {color:x}"), body, p(-1.95, 3.0, 0.0), |k| { k.paint(color).limb(V3::ZERO, p(-0.95, 0.25, 0.0), if bushy { 0.32 } else { 0.18 }, if bushy { 0.46 } else { 0.15 }, 9.0); });
		self.act(tail, Motion::Rock(12.0, 5.0));
		let tip = self.part(&format!("punta di coda {color:x}"), tail, p(-0.95, 0.25, 0.0), |k| {
			if bushy { k.paint(color).limb(V3::ZERO, p(-0.55, 0.45, 0.0), 0.46, 0.42, 9.0).paint(light).limb(p(-0.62, 0.5, 0.0), p(-1.1, 1.0, 0.0), 0.4, 0.06, 9.0); }
			else { k.paint(color).tube(&[V3::ZERO, p(-0.4, 0.35, 0.0), p(-0.6, 0.9, 0.0)], 0.15, 0.13, 7.0).paint(if color == 0xF39A2B { 0x2B2430 } else { tone(color, 0.55) }).ell(p(-0.66, 1.1, 0.0), p(0.22, 0.34, 0.22), 3.0); }
		});
		self.act(tip, Motion::Rock(16.0, 5.0));
		let h = self.alive(&format!("testa {head}"), body, p(2.35, 4.0, 0.0), |k| toys::head(k, head));
		self.size(h, 0.88).act(h, Motion::Rock(4.0, 3.1));
		body
	}
	/// Un uccello (o pipistrello) lungo `len`, col centro all'altezza `y`.
	pub fn bird(&mut self, parent: usize, y: f32, color: i32, belly: i32, beak: i32, len: f32, hz: f32) -> usize {
		let body = self.joint(parent, p(0.0, y, 0.0));
		let bat = beak == 0;
		let crown = if color == 0x7A5230 { 0xFFFFFF } else { color }; // l'aquila ha la testa bianca
		self.size(body, len / 5.0).turn(body, Q::rot_y(28.0));
		self.act(body, Motion::Lift(0.28, hz));
		self.alive(&format!("uccello {color:x} {beak:x}"), body, V3::ZERO, |k| {
			k.paint(color).ell(V3::ZERO, p(1.6, 0.95, 0.9), 6.0).limb(p(0.8, 0.25, 0.0), p(1.5, 0.75, 0.0), 0.72, 0.6, 9.0).paint(crown).ball(1.5, 0.75, 0.0, 0.85, 5.0);
			k.paint(belly).ell(p(0.25, -0.35, 0.0), p(1.2, 0.72, 0.75), 5.0);
			if bat {
				k.paint(color); for z in [-1.0f32, 1.0] { k.cone(p(1.4, 1.3, z * 0.45), p(1.3, 2.3, z * 0.6), 0.38, 0.03, 8.0).paint(0xD98AB0).cone(p(1.5, 1.32, z * 0.45), p(1.42, 2.05, z * 0.58), 0.22, 0.02, 6.0).paint(0xFFFFFF).cone(p(2.22, 0.45, z * 0.14), p(2.26, 0.12, z * 0.14), 0.07, 0.01, 4.0).paint(color); }
				k.paint(0x3A3050).ball(2.36, 0.72, 0.0, 0.14, 2.0);
			} else {
				k.shiny(beak, 0.4).cone(p(2.1, 0.78, 0.0), p(3.1, 0.52, 0.0), 0.3, 0.04, 9.0).cone(p(2.05, 0.55, 0.0), p(2.8, 0.42, 0.0), 0.22, 0.03, 8.0);
				// coda a ventaglio, ciuffo, zampe raccolte
				for i in upto(-2.0, 2.0) { k.paint(tone(color, if i as i32 % 2 == 0 { 0.8 } else { 0.92 })).att(p(-1.3, 0.12, 0.0), Q::rot_y(180.0 + i * 13.0) * Q::rot_z(8.0)).ell(p(0.75, 0.0, 0.0), p(0.85, 0.09, 0.2), 3.0); } k.origin();
				k.paint(tone(crown, 0.85)); for i in to(0.0, 3.0) { k.cone(p(1.3 - i * 0.2, 1.5, 0.0), p(0.85 - i * 0.32, 1.95 - i * 0.12, 0.0), 0.16, 0.02, 5.0); }
				k.paint(beak); for z in [-0.3f32, 0.3] { k.limb(p(-0.3, -0.75, z), p(-0.95, -1.05, z), 0.09, 0.07, 5.0); for q in [-0.12f32, 0.0, 0.12] { k.limb(p(-0.95, -1.05, z), p(-1.3, -1.12, z + q), 0.06, 0.03, 4.0); } }
			}
			k.paint(crown);
			toys::eyes(k, 2.05, 0.98, 0.4, 0.24);
			k.paint(tone(color, 0.55)); for z in [-1.0f32, 1.0] { k.tube(&[p(2.28, 1.12, z * 0.2), p(2.16, 1.26, z * 0.42), p(1.95, 1.3, z * 0.62)], 0.06, 0.04, 4.0); }
		});
		for z in [-1.0f32, 1.0] {
			let wing = self.part(&format!("ala {color:x} {z}"), body, p(0.1, 0.35, z * 0.6), |k| {
				if bat { membrane(k, z, 0.0, color); return; }
				k.paint(color).ell(p(-0.1, 0.0, z * 0.85), p(0.85, 0.17, 1.0), 4.0);
				for i in to(0.0, 4.0) { k.paint(tone(color, 0.84 + 0.05 * (i % 2.0))).ell(p(-0.8, -0.05, z * (0.3 + i * 0.4)), p(0.75, 0.08, 0.25), 3.0); }
			});
			self.act(wing, Motion::Flap(42.0, hz, z));
			let tip = self.part(&format!("punta d'ala {color:x} {z}"), wing, p(0.0, 0.0, z * 1.6), |k| {
				if bat { membrane(k, z, 1.0, color); return; }
				k.paint(color).ell(p(-0.15, 0.0, z * 0.5), p(0.7, 0.14, 0.75), 4.0);
				for i in to(0.0, 5.0) { k.paint(tone(color, 0.7 + 0.05 * (i % 2.0))).att(p(-0.2, -0.04, z * 0.45), Q::rot_y(z * (-90.0 - i * 21.0))).ell(p(0.75, 0.0, 0.0), p(0.8, 0.07, 0.19), 3.0); } k.origin();
			});
			self.act(tip, Motion::Tip(34.0, hz, z));
		}
		body
	}
}
/// L'ala del pipistrello: le dita e la pelle tesa in mezzo.
fn membrane(k: &mut MeshKit, z: f32, tip: f32, color: i32) {
	let (a, b) = if tip > 0.0 { ([p(0.35, 0.05, 0.0), p(-1.4, -0.05, 0.0)], [p(-0.1, 0.0, z * 1.7), p(-0.8, -0.05, z * 1.1)]) } else { ([p(0.5, 0.0, 0.0), p(-1.0, 0.0, 0.0)], [p(0.35, 0.05, z * 1.6), p(-1.4, -0.05, z * 1.6)]) };
	let skin = tone(color, 1.25);
	k.paint(skin); for y in [-0.1f32, 0.1] { let q = p(0.0, y, 0.0); k.triangle(a[0] + q, b[0] + q, a[1] + q).triangle(a[1] + q, b[0] + q, b[1] + q); }
	k.paint(tone(color, 0.8)).limb(a[0], b[0], 0.13, 0.09, 6.0).rod(b[0], b[1], 0.05, 5.0).rod(b[0], a[1], 0.05, 5.0);
}
/// La carta da gioco: bordo, semi e lettera.
fn card(k: &mut MeshKit, c: i32) {
	k.paint(0xFFFDF6).bx(p(0.0, 3.35, 0.0), p(3.5, 4.3, 0.4), 0.18, 3.0).paint(c);
	for s in [-1.0f32, 1.0] { k.bx(p(s * 1.55, 3.35, -0.21), p(0.07, 3.8, 0.04), 0.01, 1.0).bx(p(0.0, 3.35 + s * 1.95, -0.21), p(3.1, 0.07, 0.04), 0.01, 1.0); }
	let mut heart = |x: f32, y: f32, r: f32| { k.ell(p(x - r * 0.45, y + r * 0.3, -0.2), p(r * 0.6, r * 0.6, 0.14), 3.0).ell(p(x + r * 0.45, y + r * 0.3, -0.2), p(r * 0.6, r * 0.6, 0.14), 3.0); let (a, b, q) = (p(x - r * 1.0, y + r * 0.12, -0.28), p(x + r * 1.0, y + r * 0.12, -0.28), p(x, y - r * 1.1, -0.28)); k.triangle(a, b, q).triangle(b, a, q); };
	heart(0.0, 3.3, 0.68); heart(-1.15, 4.3, 0.2); heart(1.15, 2.3, 0.2);
	k.pixels(&[".#.", "#.#", "###", "#.#", "#.#"], -1.35, 5.2, 0.13, -0.26, -0.2).pixels(&[".#.", "#.#", "###", "#.#", "#.#"], 0.98, 2.05, 0.13, -0.26, -0.2);
}
/// Il busto vestito: ogni mestiere ha la sua giacca.
fn dress(k: &mut MeshKit, q: &Man, flesh: i32) {
	let (c, dark) = (q.coat, tone(q.coat, 0.72));
	k.paint(flesh).limb(p(0.0, 4.6, 0.0), p(0.0, 5.3, 0.0), 0.42, 0.4, 10.0);
	k.paint(if q.skirt { c } else { q.legs }).ell(p(0.0, 2.25, 0.0), p(0.95, 0.55, 0.98), 4.0);
	k.paint(c).lathe(&[v(0.0, 1.95), v(0.95, 2.0), v(1.08, 2.8), v(0.97, 3.8), v(0.8, 4.4), v(0.5, 4.78), v(0.0, 4.85)], 24.0);
	let button = |k: &mut MeshKit, y: f32, a: f32| { k.on(lerp(1.1, 0.86, (y - 2.7) / 1.6), y, a).shiny(0xF7C52E, 0.7).ell(V3::ZERO, p(0.06, 0.11, 0.11), 2.0).origin(); };
	if q.skirt { // gonna a pieghe con l'orlo
		k.paint(c).lathe(&[v(0.0, 0.85), v(1.68, 0.78), v(1.4, 1.6), v(1.02, 2.85)], 26.0).paint(tone(c, 1.12)).lathe(&[v(1.7, 0.72), v(1.76, 0.8), v(1.68, 1.02)], 26.0).paint(tone(c, 0.88));
		for i in to(0.0, 14.0) { let a = i * PI / 7.0; k.limb(p(1.6 * cos(a), 1.05, 1.6 * sin(a)), p(1.0 * cos(a), 2.65, 1.0 * sin(a)), 0.09, 0.03, 4.0); }
	}
	let belt = |k: &mut MeshKit, c: i32, buckle: bool| { k.paint(c).lathe(&[v(1.0, 2.4), v(1.12, 2.44), v(1.13, 2.68), v(1.05, 2.72)], 24.0); if buckle { k.shiny(0xF7C52E, 0.7).bx(p(1.12, 2.56, 0.0), p(0.1, 0.34, 0.42), 0.05, 2.0).paint(c).bx(p(1.16, 2.56, 0.0), p(0.08, 0.16, 0.22), 0.02, 1.0); } };
	match q.wear {
		"stripes" => { // maglia a righe da marinaio, fusciacca
			for i in to(0.0, 4.0) { let y = 2.95 + i * 0.42; let r = lerp(1.09, 0.9, i / 3.6); k.paint(0xC22B3B).lathe(&[v(r - 0.05, y - 0.02), v(r + 0.02, y), v(r - 0.02 * i, y + 0.2), v(r - 0.09, y + 0.22)], 24.0); }
			k.paint(0xF2A72E).lathe(&[v(1.0, 2.2), v(1.14, 2.28), v(1.14, 2.66), v(1.04, 2.74)], 24.0).limb(p(0.55, 2.4, -0.95), p(0.7, 1.35, -1.12), 0.18, 0.1, 6.0).limb(p(0.35, 2.4, -1.05), p(0.4, 1.6, -1.2), 0.15, 0.08, 6.0);
		}
		"tails" => { // marsina: sparato bianco, risvolti, papillon, code
			k.paint(0xFFFFFF).ell(p(0.55, 3.75, 0.0), p(0.45, 0.95, 0.42), 4.0).paint(dark);
			for z in [-1.0f32, 1.0] { k.limb(p(0.72, 4.45, z * 0.28), p(1.06, 3.0, z * 0.16), 0.14, 0.07, 6.0).limb(p(-0.7, 2.5, z * 0.4), p(-1.25, 0.95, z * 0.42), 0.34, 0.2, 7.0); }
			for s in [-1.0f32, 1.0] { k.paint(0xD8344A).cone(p(0.8, 4.52, s * 0.04), p(0.78, 4.52, s * 0.42), 0.06, 0.2, 7.0); } k.ball(0.84, 4.52, 0.0, 0.1, 2.0);
			button(k, 3.0, 0.0); button(k, 2.75, 0.0);
		}
		"uniform" => { // spalline, bandoliere incrociate, bottoni in doppia fila
			k.shiny(0xF7C52E, 0.6); for z in [-1.0f32, 1.0] { k.ell(p(0.0, 4.52, z * 0.9), p(0.36, 0.12, 0.34), 3.0); for i in to(0.0, 7.0) { let a = i * PI / 6.0 - PI / 2.0; k.limb(p(0.32 * sin(a), 4.48, z * (0.92 + 0.3 * cos(a))), p(0.36 * sin(a), 4.2, z * (0.96 + 0.34 * cos(a))), 0.06, 0.05, 4.0); } }
			k.paint(0xFFFFFF); for z in [-1.0f32, 1.0] { k.tube(&[p(0.35, 4.6, z * 0.62), p(0.92, 3.75, z * 0.2), p(1.08, 3.2, z * -0.25), p(0.9, 2.65, z * -0.68)], 0.1, 0.1, 5.0); }
			belt(k, 0xFFFFFF, true);
			for y in [3.1, 3.95] { for a in [-34.0, 34.0] { button(k, y, a); } }
			k.paint(dark).lathe(&[v(0.5, 4.62), v(0.62, 4.66), v(0.58, 4.95), v(0.48, 4.98)], 18.0);
		}
		"apron" => { // grembiule con la pettorina e il fiocco dietro
			k.paint(0xFFFFFF); for i in upto(-4.0, 4.0) { let a = i * 10.0 * DEG; k.limb(p(1.6 * cos(a), 1.12, 1.6 * sin(a)), p(1.03 * cos(a), 2.8, 1.03 * sin(a)), 0.17, 0.1, 6.0); }
			k.bx(p(0.98, 3.4, 0.0), p(0.16, 1.1, 0.95), 0.07, 2.0).lathe(&[v(1.05, 2.6), v(1.13, 2.64), v(1.12, 2.84), v(1.05, 2.88)], 24.0);
			for z in [-1.0f32, 1.0] { k.tube(&[p(0.92, 3.9, z * 0.4), p(0.5, 4.6, z * 0.5), p(-0.5, 4.5, z * 0.45), p(-1.0, 2.8, z * 0.1)], 0.08, 0.08, 5.0).cone(p(-1.12, 2.75, z * 0.05), p(-1.2, 2.85, z * 0.6), 0.06, 0.26, 7.0); }
		}
		"captain" => { // giacca a doppio petto
			for y in [2.95, 3.4, 3.85] { for a in [-26.0, 26.0] { button(k, y, a); } }
			k.paint(dark).tube(&[p(0.72, 4.5, 0.32), p(1.0, 3.75, 0.1), p(1.1, 2.75, -0.05)], 0.05, 0.05, 5.0); for z in [-1.0f32, 1.0] { k.limb(p(0.66, 4.5, z * 0.3), p(0.98, 3.85, z * 0.3), 0.16, 0.08, 6.0); }
			k.paint(0xFFFFFF).lathe(&[v(0.48, 4.66), v(0.56, 4.7), v(0.54, 4.98), v(0.46, 5.0)], 18.0);
			k.shiny(0xF7C52E, 0.6); for z in [-1.0f32, 1.0] { k.bx(p(0.0, 4.5, z * 0.86), p(0.5, 0.1, 0.5), 0.05, 2.0); }
		}
		"patch" => { // camicia rattoppata, spago in vita
			k.paint(0xC9AE7A).lathe(&[v(1.0, 2.5), v(1.11, 2.54), v(1.06, 2.66)], 22.0).tube(&[p(1.08, 2.58, 0.2), p(1.18, 2.1, 0.26), p(1.12, 1.8, 0.2)], 0.06, 0.05, 5.0);
			for (y, a, c) in [(3.3, -30.0, 0xE23B3B), (3.9, 32.0, 0xF7C52E), (2.95, 24.0, 0x5DAE4A)] { k.on(lerp(1.06, 0.9, (y - 2.8) / 1.4), y, a).paint(c).bx(V3::ZERO, p(0.08, 0.5, 0.46), 0.03, 1.0).paint(0xFFF6DE); for s in [-1.0f32, 1.0] { k.rod(p(0.04, s * 0.15, -0.3), p(0.04, s * 0.15, -0.16), 0.03, 4.0).rod(p(0.04, s * 0.15, 0.16), p(0.04, s * 0.15, 0.3), 0.03, 4.0); } k.origin(); }
			k.paint(0xE0B040); for i in to(0.0, 9.0) { let a = i * 0.7; k.cone(p(0.4 * cos(a), 4.65, 0.4 * sin(a)), p(0.85 * cos(a), 4.95, 0.85 * sin(a)), 0.09, 0.01, 4.0); }
		}
		"fur" => { // pelo: pancia chiara e ciuffi sul petto
			k.paint(tone(c, 1.45)).ell(p(0.38, 3.2, 0.0), p(0.78, 1.15, 0.8), 5.0); for i in upto(-2.0, 2.0) { k.cone(p(0.88, 4.35 - abs(i) * 0.1, i * 0.18), p(1.18, 3.75 - abs(i) * 0.1, i * 0.22), 0.18, 0.02, 5.0); }
		}
		"tin" => { // lamiera: chiodini, sportello, imbuto d'olio
			k.shiny(0x7C8894, 0.8).lathe(&[v(1.05, 2.4), v(1.13, 2.46), v(1.05, 2.6)], 24.0).lathe(&[v(0.86, 4.2), v(0.92, 4.26), v(0.8, 4.4)], 24.0); for i in to(0.0, 10.0) { let a = i * PI / 5.0; k.ball(1.1 * cos(a), 2.8, 1.1 * sin(a), 0.07, 2.0); }
			k.bx(p(1.02, 3.45, 0.0), p(0.1, 0.85, 0.85), 0.05, 2.0).shiny(0xE23B3B, 0.7).ell(p(1.1, 3.5, -0.13), p(0.06, 0.17, 0.17), 2.0).ell(p(1.1, 3.5, 0.13), p(0.06, 0.17, 0.17), 2.0).cone(p(1.1, 3.45, 0.0), p(1.1, 3.15, 0.0), 0.24, 0.02, 8.0);
		}
		"ruffs" => { // da pagliaccio: gorgiera e pompon
			for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.paint(if i % 2.0 == 0.0 { 0xFFFFFF } else { 0x8FD3F2 }).ell(p(0.72 * cos(a), 4.72, 0.72 * sin(a)), p(0.26, 0.13, 0.26), 2.0); }
			for (y, h) in [(4.05, 0xE23B3B), (3.45, 0x3F6FB5), (2.85, 0x3FA95A)] { k.paint(h).ball(lerp(1.12, 0.96, (y - 2.8) / 1.3), y, 0.0, 0.21, 3.0); }
		}
		_ => { // giacca: colletto, abbottonatura, tasche, cintura
			k.paint(tone(c, 1.16)).lathe(&[v(0.5, 4.6), v(0.68, 4.62), v(0.6, 4.86), v(0.46, 4.92)], 18.0); for z in [-1.0f32, 1.0] { k.limb(p(0.56, 4.72, z * 0.12), p(0.78, 4.35, z * 0.34), 0.15, 0.06, 5.0); }
			k.paint(dark).tube(&[p(0.82, 4.35, 0.12), p(1.0, 3.6, 0.12), p(1.1, 2.75, 0.12)], 0.035, 0.035, 4.0);
			for y in [2.95, 3.4, 3.85] { button(k, y, 0.0); }
			for a in [-42.0f32, 42.0] { k.on(1.05, 3.05, a).paint(dark).bx(V3::ZERO, p(0.07, 0.1, 0.46), 0.03, 1.0).paint(tone(c, 0.9)).bx(p(-0.02, -0.2, 0.0), p(0.07, 0.34, 0.42), 0.03, 1.0).origin(); }
			if !q.skirt { belt(k, 0x2B2836, true); }
		}
	}
}

/// Le cose tenute in mano, con l'impugnatura nell'origine.
fn held(k: &mut MeshKit, what: &str) {
	match what {
		"sabre" => { // guardia, impugnatura fasciata, lama col filo
			k.paint(0x3A2418).rod(p(0.0, -0.45, 0.0), p(0.0, 0.25, 0.0), 0.13, 8.0).shiny(0xF7C52E, 0.8).ball(0.0, -0.5, 0.0, 0.18, 3.0).tube(&[p(0.0, -0.45, 0.0), p(0.42, -0.2, 0.0), p(0.36, 0.25, 0.0)], 0.07, 0.07, 6.0).ell(p(0.04, 0.3, 0.0), p(0.42, 0.09, 0.3), 3.0);
			k.shiny(0xDDE5EE, 0.95).tube(&[p(0.0, 0.3, 0.0), p(0.1, 1.2, 0.0), p(0.4, 2.1, 0.0), p(0.95, 2.95, 0.0)], 0.17, 0.03, 6.0).shiny(0xFFFFFF, 0.9).tube(&[p(0.13, 0.4, 0.0), p(0.24, 1.2, 0.0), p(0.52, 2.0, 0.0), p(0.95, 2.8, 0.0)], 0.07, 0.02, 4.0);
		}
		"spear" => { k.paint(0xA9764C).rod(p(0.0, -2.0, 0.0), p(0.0, 3.6, 0.0), 0.12, 8.0).shiny(0xF7C52E, 0.7).ball(0.0, 3.55, 0.0, 0.2, 3.0).shiny(0xE23B3B, 0.5).ball(-0.18, 3.9, 0.0, 0.32, 3.0).ball(0.18, 3.9, 0.0, 0.32, 3.0).cone(p(0.0, 4.0, 0.0), p(0.0, 4.8, 0.0), 0.3, 0.02, 8.0).paint(0xFFF6DE); for y in [-0.6, 1.4] { k.rod(p(0.0, y, 0.0), p(0.0, y + 0.3, 0.0), 0.145, 8.0); } }
		"pike" => { k.paint(0x6B4A2A).rod(p(0.0, -2.0, 0.0), p(0.0, 3.8, 0.0), 0.12, 8.0).shiny(0xDDE5EE, 0.95).cone(p(0.0, 3.9, 0.0), p(0.0, 5.1, 0.0), 0.3, 0.02, 4.0).cone(p(0.0, 3.75, 0.0), p(0.0, 3.95, 0.0), 0.2, 0.26, 8.0).cone(p(0.1, 3.7, 0.0), p(0.85, 3.95, 0.0), 0.2, 0.02, 5.0).cone(p(-0.1, 3.7, 0.0), p(-0.6, 3.5, 0.0), 0.15, 0.02, 5.0).paint(0xE23B3B); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.limb(p(0.1 * cos(a), 3.6, 0.1 * sin(a)), p(0.26 * cos(a), 3.0, 0.26 * sin(a)), 0.08, 0.03, 4.0); } }
		"club" => { k.paint(0x8A5A30).limb(p(0.0, -0.5, 0.0), p(0.7, 2.4, 0.0), 0.17, 0.5, 11.0).paint(0x5E3A1C).rod(p(-0.03, -0.45, 0.0), p(0.1, 0.25, 0.0), 0.21, 9.0).paint(0xB98652); for (x, y, z) in [(0.45, 2.0, -0.42), (0.9, 1.7, -0.25), (0.3, 1.3, -0.3)] { k.ell(p(x, y, z), p(0.14, 0.18, 0.08), 2.0); } k.shiny(0xC9D2DC, 0.9); for (y, a) in [(2.5f32, 0.0f32), (2.2, 1.6), (2.2, 3.1), (2.5, 4.4), (1.8, 0.8), (1.8, 5.4)] { let c = p(0.7 * y / 2.4, y, 0.0); k.cone(c + p(0.4 * cos(a), 0.0, 0.4 * sin(a)), c + p(0.72 * cos(a), 0.08, 0.72 * sin(a)), 0.09, 0.01, 5.0); } }
		"hoe" => { k.paint(0xA9764C).rod(p(0.0, -1.6, 0.0), p(0.0, 4.2, 0.0), 0.13, 8.0).shiny(0x6B7686, 0.7).ball(0.0, 4.1, 0.0, 0.22, 3.0).shiny(0x9AA5B4, 0.8).bx(p(0.45, 4.12, 0.0), p(0.9, 0.18, 0.3), 0.06, 2.0).at(0.98, 3.8, 0.0, 0.0, 0.0, -16.0).bx(V3::ZERO, p(0.16, 0.95, 0.95), 0.06, 2.0).origin(); }
		"brush" => { k.paint(0xE8C04E).rod(p(0.0, -0.6, 0.0), p(0.26, 1.4, 0.0), 0.11, 7.0).shiny(0xC9D2DC, 0.8).rod(p(0.26, 1.4, 0.0), p(0.32, 1.72, 0.0), 0.2, 9.0).shiny(0xE23B3B, 0.5).limb(p(0.32, 1.75, 0.0), p(0.42, 2.45, 0.0), 0.27, 0.1, 8.0).ell(p(0.62, 1.55, -0.12), p(0.07, 0.17, 0.07), 2.0); }
		"rifle" => { // calcio, grilletto, canna, mirino, baionetta
			k.paint(0x7A4A28).limb(p(-1.35, -0.38, 0.0), p(-0.4, -0.05, 0.0), 0.34, 0.2, 8.0).limb(p(-0.4, 0.0, 0.0), p(1.7, 0.12, 0.0), 0.2, 0.15, 8.0).shiny(0x5A6070, 0.85).rod(p(0.2, 0.26, 0.0), p(3.2, 0.42, 0.0), 0.1, 8.0).bx(p(0.1, 0.3, 0.0), p(0.7, 0.22, 0.2), 0.05, 2.0).tube(&[p(-0.3, -0.1, 0.0), p(-0.1, -0.42, 0.0), p(0.25, -0.1, 0.0)], 0.045, 0.045, 5.0).bx(p(2.95, 0.58, 0.0), p(0.1, 0.18, 0.05), 0.02, 1.0);
			k.shiny(0xF7C52E, 0.7).rod(p(1.4, 0.18, 0.0), p(1.52, 0.19, 0.0), 0.21, 9.0).shiny(0xDDE5EE, 0.95).cone(p(3.0, 0.26, 0.0), p(4.1, 0.34, 0.0), 0.08, 0.01, 4.0);
		}
		"cane" => { k.shiny(0x5E3A1C, 0.5).rod(p(0.0, -2.0, 0.0), p(0.0, 0.3, 0.0), 0.11, 8.0).shiny(0xF7C52E, 0.8).tube(&[p(0.0, 0.2, 0.0), p(0.0, 0.55, 0.0), p(0.28, 0.72, 0.0), p(0.52, 0.52, 0.0)], 0.13, 0.12, 8.0).rod(p(0.0, -2.05, 0.0), p(0.0, -1.8, 0.0), 0.14, 8.0); }
		"hook" => { k.shiny(0x3A3440, 0.4).lathe(&[v(0.0, 0.42), v(0.36, 0.36), v(0.42, -0.1), v(0.0, -0.18)], 14.0).shiny(0xDDE5EE, 0.95).tube(&[p(0.0, -0.1, 0.0), p(0.06, -0.75, 0.0), p(0.5, -1.15, 0.0), p(0.98, -0.8, 0.0), p(0.86, -0.32, 0.0)], 0.13, 0.03, 8.0); }
		"axe" => { k.paint(0xA9764C).rod(p(0.0, -1.2, 0.0), p(0.0, 2.9, 0.0), 0.14, 8.0).paint(0x5E3A1C).rod(p(0.0, -0.5, 0.0), p(0.0, 0.5, 0.0), 0.17, 8.0).shiny(0x9AA5B4, 0.8).bx(p(0.05, 2.45, 0.0), p(0.75, 0.62, 0.34), 0.1, 2.0).shiny(0xDDE5EE, 0.95).bx(p(0.62, 2.45, 0.0), p(0.7, 0.95, 0.14), 0.07, 2.0).bx(p(0.98, 2.45, 0.0), p(0.24, 1.35, 0.08), 0.04, 2.0); }
		"broom" => { k.paint(0xA9764C).rod(p(0.0, -2.0, 0.0), p(0.0, 2.6, 0.0), 0.12, 8.0).paint(0xC9352E); for y in [2.75, 3.0] { k.rod(p(0.0, y, 0.0), p(0.0, y + 0.12, 0.0), 0.32, 10.0); } let mut r = Seeded::new(2); for i in to(0.0, 16.0) { let a = i * 2.4; let q = 0.2 + 0.5 * sqrt(i / 16.0); k.paint(vary(&mut r, 0xE8C04E, 0.14)).limb(p(0.18 * cos(a), 2.6, 0.18 * sin(a)), p(q * cos(a), 4.3 + r.range(-0.2, 0.2), q * sin(a)), 0.1, 0.06, 5.0); } }
		"cigar" => { k.paint(0x7A4A28).limb(V3::ZERO, p(1.2, 0.18, 0.0), 0.17, 0.2, 9.0).paint(0xE23B3B).rod(p(0.3, 0.045, 0.0), p(0.45, 0.07, 0.0), 0.2, 9.0).paint(0x9A948C).rod(p(1.2, 0.18, 0.0), p(1.4, 0.21, 0.0), 0.2, 9.0).paint(0xFF6A1E).ell(p(1.42, 0.22, 0.0), p(0.08, 0.17, 0.17), 2.0); }
		"wand" => { k.paint(0xFFF1B0).rod(p(0.0, -0.4, 0.0), p(0.3, 1.5, 0.0), 0.08, 7.0).paint(0xE23B3B).rod(p(0.0, -0.4, 0.0), p(0.05, -0.1, 0.0), 0.11, 7.0).at(0.4, 1.9, 0.0, 0.0, 0.0, 0.0); props::star(k.paint(0xFFD94A), 0.6, 0.2); k.origin(); }
		_ => {}
	}
}

fn wheels(b: &mut Maker, parent: usize, r: f32, at: &[V3], color: i32) {
	for &c in at {
		let w = b.part(&format!("ruota {r} {color:x}"), parent, c, |k| {
			k.paint(0x2B2836).cone(p(0.0, 0.0, -0.25), p(0.0, 0.0, 0.25), r, r, 20.0).shiny(color, 0.6).cone(p(0.0, 0.0, -0.32), p(0.0, 0.0, 0.32), r * 0.3, r * 0.3, 10.0);
			for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.rod(p(0.0, 0.0, -0.3), p(r * 0.85 * cos(a), r * 0.85 * sin(a), -0.3), 0.09, 5.0); }
		});
		b.act(w, Motion::Roll(r));
	}
}

/// Tutti i nemici, gli ostacoli, gli amici e i mezzi. Falso se il nome non è fra loro.
pub fn figure(b: &mut Maker, name: &str, npc: bool, size: V2, stage: usize) -> bool {
	const SIDE: f32 = 26.0;
	const FRONT: f32 = 58.0;
	let yaw = if npc { FRONT } else { SIDE };
	let mut man = |b: &mut Maker, m: Man, h: f32| { b.man(ROOT, m, h, yaw); };
	match name {
		// ---- Alice
		"card" => { b.man(ROOT, Man { card: 0xE23B3B, coat: 0xE23B3B, legs: 0xE23B3B, hat: "soldier", hold: "spear", ..MAN }, 7.6, if npc { 14.0 } else { 10.0 }); }
		"cardpainter" => { b.man(ROOT, Man { card: 0x23273A, coat: 0x23273A, legs: 0x23273A, hold: "brush", ..MAN }, 8.0, 14.0); }
		"teapot" => {
			let c = b.joint(ROOT, p(0.0, 2.0, 0.0));
			b.act(c, Motion::Rock(16.0, 3.0));
			b.part("teiera", c, V3::ZERO, |k| {
				k.shiny(0xF6F0FF, 0.8).lathe(&[v(0.0, -1.7), v(1.2, -1.7), v(1.9, -0.6), v(1.75, 0.5), v(1.0, 1.1), v(0.0, 1.1)], 22.0).shiny(0x9A6BD8, 0.7).lathe(&[v(1.1, 1.05), v(0.8, 1.45), v(0.0, 1.7)], 18.0).ball(0.0, 1.9, 0.0, 0.3, 3.0).lathe(&[v(1.93, -0.7), v(1.98, -0.45), v(1.9, -0.2)], 22.0);
				k.shiny(0xF6F0FF, 0.8).tube(&[p(1.6, -0.5, 0.0), p(2.4, 0.0, 0.0), p(2.8, 1.0, 0.0)], 0.5, 0.26, 9.0).shiny(0x9A6BD8, 0.7).tube(&[p(-1.7, 0.4, 0.0), p(-2.7, 0.6, 0.0), p(-2.8, -0.5, 0.0), p(-1.8, -1.0, 0.0)], 0.22, 0.22, 8.0);
				k.paint(0x23273A).ell(p(0.5, 0.1, -1.72), p(0.2, 0.34, 0.12), 3.0).ell(p(-0.5, 0.1, -1.72), p(0.2, 0.34, 0.12), 3.0).tube(&[p(-0.6, -0.55, -1.75), p(0.0, -0.3, -1.85), p(0.6, -0.55, -1.75)], 0.09, 0.09, 5.0);
			});
			let s = b.part("vapore", c, p(2.9, 1.5, 0.0), |k| { k.paint(0xFFFFFF).ball(0.0, 0.0, 0.0, 0.35, 3.0).ball(0.3, 0.55, 0.0, 0.45, 3.0).ball(0.1, 1.2, 0.0, 0.32, 3.0); });
			b.act(s, Motion::Pulse(0.25, 6.0));
		}
		"hop_frog" => { let c = b.alive("rana", ROOT, V3::ZERO, |k| {
			k.shiny(0x5DBB4A, 0.5).ell(p(-0.2, 1.2, 0.0), p(1.6, 1.15, 1.35), 5.0).paint(0xF1F6C2).ell(p(0.3, 0.9, 0.0), p(1.2, 0.85, 1.1), 4.0).shiny(0x5DBB4A, 0.5);
			for z in [-1.0f32, 1.0] { k.ball(0.75, 2.3, z * 0.65, 0.5, 3.0).limb(p(0.8, 0.9, z * 0.9), p(1.1, 0.12, z * 1.2), 0.3, 0.22, 8.0); for q in [-0.22f32, 0.0, 0.22] { k.limb(p(1.1, 0.1, z * 1.2), p(1.5, 0.08, z * 1.2 + q), 0.12, 0.1, 5.0); } k.shiny(0x3F9A34, 0.5).ell(p(-0.6 - z * 0.2, 2.2, z * 0.4), p(0.34, 0.1, 0.26), 2.0).ell(p(-1.2, 1.8, z * 0.7), p(0.26, 0.12, 0.2), 2.0).shiny(0x5DBB4A, 0.5); }
			toys::eyes(k, 1.05, 2.4, 0.65, 0.36);
			k.paint(0x2F6E2A).tube(&[p(1.0, 1.35, -0.9), p(1.45, 1.4, 0.0), p(1.0, 1.35, 0.9)], 0.07, 0.07, 5.0);
		}); b.turn(c, Q::rot_y(35.0));
			for z in [-1.0f32, 1.0] {
				let l = b.part(&format!("zampa di rana {z}"), c, p(-0.9, 1.0, z * 1.1), |k| { k.shiny(0x5DBB4A, 0.5).tube(&[V3::ZERO, p(-0.7, 0.62, z * 0.25), p(-1.05, 0.5, z * 0.35)], 0.5, 0.32, 9.0); });
				let s = b.part(&format!("piede di rana {z}"), l, p(-1.05, 0.5, z * 0.35), |k| { k.shiny(0x5DBB4A, 0.5).tube(&[V3::ZERO, p(0.2, -0.75, z * 0.05), p(0.55, -1.3, z * 0.1)], 0.3, 0.2, 8.0); for q in [-0.3f32, 0.0, 0.3] { k.limb(p(0.5, -1.35, z * 0.1), p(1.3, -1.4, z * 0.1 + q), 0.15, 0.12, 6.0); } });
				b.act(l, Motion::Leap(-42.0)).act(s, Motion::Leap(-70.0));
			}
		}
		"hedgehog" => {
			let c = b.joint(ROOT, p(0.0, 1.8, 0.0));
			b.act(c, Motion::Roll(1.8));
			b.part("riccio", c, V3::ZERO, |k| { k.paint(0x8A6A4A).ball(0.0, 0.0, 0.0, 1.35, 4.0); let mut r = Seeded::new(3); for _ in 0..80 { let d = p(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)); if d.len() < 0.2 { continue; } let d = d.norm(); k.paint(vary(&mut r, 0x6B4A2A, 0.2)).cone(d * 1.2, d * 2.0, 0.17, 0.02, 4.0); } k.paint(0xF1DCC2).cone(p(1.0, 0.0, 0.0), p(2.1, 0.0, 0.0), 0.6, 0.12, 8.0).paint(0x23273A).ball(2.15, 0.0, 0.0, 0.2, 2.0).ball(1.4, 0.4, -0.5, 0.17, 2.0); });
		}
		"cheshire" => {
			let c = b.joint(ROOT, p(0.0, 5.0, 0.0));
			b.turn(c, Q::rot_y(64.0)).act(c, Motion::Bob(0.5, 1.6));
			b.part("gatto del Cheshire", c, V3::ZERO, |k| {
				for i in to(0.0, 7.0) { k.paint(if i % 2.0 == 0.0 { 0xE05CB0 } else { 0x9A4BD8 }).ell(p(-0.3 - i * 0.62, -1.9 + 0.1 * i, 0.0), p(0.62, 1.25 - 0.02 * i * i, 1.3 - 0.02 * i * i), 4.0); }
				k.tube(&[p(-4.0, -1.6, 0.0), p(-5.0, -0.6, 0.6), p(-4.6, 0.9, 1.0), p(-3.6, 1.3, 1.0)], 0.5, 0.4, 8.0);
				k.paint(0xE05CB0).ell(V3::ZERO, p(1.3, 1.5, 1.8), 5.0);
				for z in [-1.0f32, 1.0] { k.cone(p(-0.1, 1.0, z * 1.0), p(-0.2, 2.4, z * 1.5), 0.6, 0.04, 8.0); }
				k.shiny(0xFFE64A, 0.8); for z in [-1.0f32, 1.0] { k.ell(p(1.12, 0.45, z * 0.65), p(0.2, 0.42, 0.4), 3.0); } k.paint(0x23273A); for z in [-1.0f32, 1.0] { k.ell(p(1.3, 0.45, z * 0.62), p(0.08, 0.36, 0.1), 2.0); }
			});
			b.glow("sorriso del gatto", c, V3::ZERO, |k| { k.paint(0xFFFFFF); for i in upto(-5.0, 5.0) { let z = i * 0.24; k.bx(p(1.42 - z * z * 0.32, -0.75 + z * z * 0.42, z), p(0.2, 0.52, 0.21), 0.06, 2.0); } });
		}
		// ---- Peter Pan
		"pirate" => man(b, Man { head: "blackbeard", hat: "bandana", coat: 0xE8E4F0, legs: 0x3B6BB5, hold: "sabre", wear: "stripes", ..MAN }, 7.8),
		"wendy" => man(b, Man { head: "girl", coat: 0xA9CCF5, legs: SKIN, shoe: 0xFFFFFF, skirt: true, wear: "apron", ..MAN }, 7.8),
		"seagull" => { b.bird(ROOT, 2.0, 0xFBFCFF, 0xDDE4EE, 0xF2A72E, size.x, 2.2); }
		"crocodile" | "crocodile2" => {
			let up = name == "crocodile2";
			let c = b.joint(ROOT, p(0.0, 1.6, 0.0));
			b.size(c, if up { 0.9 } else { 1.0 }).turn(c, if up { Q::rot_y(30.0) * Q::rot_z(62.0) } else { Q::rot_y(16.0) });
			b.alive("coccodrillo", c, V3::ZERO, |k| {
				k.shiny(0x5D9B45, 0.4).ell(p(-1.8, 0.0, 0.0), p(3.3, 1.35, 1.5), 5.0).tube(&[p(-4.4, 0.0, 0.0), p(-6.2, 0.2, 0.0), p(-7.6, 0.8, 0.0)], 0.9, 0.1, 9.0).bx(p(3.2, -0.45, 0.0), p(4.4, 0.6, 1.5), 0.28, 3.0).ball(1.2, 0.5, 0.0, 1.2, 4.0);
				k.paint(0x3E7030); for i in to(0.0, 9.0) { k.cone(p(0.4 - i * 0.7, 1.1, 0.0), p(0.2 - i * 0.7, 1.9 - i * 0.05, 0.0), 0.35, 0.03, 5.0); }
				for z in [-1.0f32, 1.0] { for i in to(0.0, 6.0) { k.cone(p(0.0 - i * 0.75, 0.75, z * 0.85), p(-0.2 - i * 0.75, 1.15, z * 1.05), 0.26, 0.03, 5.0); } k.ball(5.1, 0.0, z * 0.42, 0.18, 2.0); }
				k.shiny(0x5D9B45, 0.4); for (x, z) in [(0.2f32, -1.4f32), (-3.6, -1.3), (0.2, 1.4), (-3.6, 1.3)] { k.tube(&[p(x, -0.4, z), p(x - 0.5, -0.9, z * 1.3), p(x + 0.2, -1.3, z * 1.35)], 0.5, 0.26, 8.0); for q in [-0.22f32, 0.0, 0.22] { k.limb(p(x + 0.2, -1.32, z * 1.35), p(x + 0.65, -1.38, z * 1.35 + q), 0.13, 0.08, 5.0); } }
				k.paint(0xD8E0A0).ell(p(-1.6, -0.55, 0.0), p(2.9, 0.95, 1.25), 4.0); for z in [-0.62f32, 0.62] { for i in to(0.0, 6.0) { k.paint(0xFFFFFF).cone(p(2.4 + i * 0.5, -0.2, z), p(2.4 + i * 0.5, 0.3, z), 0.14, 0.02, 5.0); } }
				k.shiny(0x5D9B45, 0.4);
				toys::eyes(k, 1.7, 1.55, 0.6, 0.42);
			});
			let jaw = b.part("mascella", c, p(1.2, 0.35, 0.0), |k| { k.shiny(0x5D9B45, 0.4).bx(p(2.1, 0.0, 0.0), p(4.4, 0.6, 1.5), 0.28, 3.0).paint(0xFFFFFF); for i in to(0.0, 7.0) { for z in [-0.62f32, 0.62] { k.cone(p(0.9 + i * 0.5, -0.2, z), p(0.9 + i * 0.5, -0.75, z), 0.17, 0.02, 5.0); } } });
			b.turn(jaw, Q::rot_z(18.0)).act(jaw, Motion::Rock(14.0, 5.0));
		}
		"cannonball" => { b.part("palla di cannone", ROOT, p(0.0, 1.5, 0.0), |k| { k.shiny(0x2B2D3A, 0.9).ball(0.0, 0.0, 0.0, 1.5, 7.0).paint(0x4A4E5E).lathe(&[v(1.48, -0.09), v(1.54, 0.0), v(1.48, 0.09)], 24.0).paint(0xFFFFFF).ell(p(-0.55, 0.65, -1.2), p(0.3, 0.2, 0.08), 3.0); }); let s = b.part("scia", ROOT, p(-1.9, 1.5, 0.0), |k| { k.paint(0xF4F4FA).ball(0.0, 0.0, 0.3, 0.8, 3.0).ball(-1.1, 0.2, 0.3, 0.6, 3.0).ball(-2.0, 0.0, 0.3, 0.4, 3.0); }); b.act(s, Motion::Pulse(0.2, 14.0)); }
		"hookrope" => {
			let c = b.joint(ROOT, p(0.0, 2.0, 0.0));
			b.act(c, Motion::Own(hang));
			b.part("gancio appeso", c, V3::ZERO, |k| { k.paint(0xC9A063).rod(p(0.0, 1.0, 0.0), p(0.0, 13.0, 0.0), 0.16, 7.0).shiny(0xC9D2DC, 0.9).ball(0.0, 1.2, 0.0, 0.5, 3.0).tube(&[p(0.0, 1.0, 0.0), p(0.0, -0.3, 0.0), p(0.7, -1.4, 0.0), p(1.7, -1.1, 0.0), p(1.9, 0.0, 0.0)], 0.38, 0.1, 9.0); });
		}
		// ---- Oz
		"crow" => { b.bird(ROOT, 2.0, 0x34323F, 0x4A4858, 0xF2A72E, size.x, 2.6); }
		"apple" => { let c = b.joint(ROOT, p(0.0, 1.5, 0.0)); b.act(c, Motion::Spin(V3::FORWARD, 400.0)); b.part("mela", c, V3::ZERO, |k| { k.shiny(0xE2332E, 0.8).ell(p(-0.35, 0.0, 0.0), p(1.15, 1.25, 1.2), 5.0).ell(p(0.35, 0.0, 0.0), p(1.15, 1.25, 1.2), 5.0).paint(0x6B4A2A).rod(p(0.0, 1.0, 0.0), p(0.2, 1.8, 0.0), 0.1, 5.0).paint(0x5DBB4A).ell(p(0.75, 1.5, 0.0), p(0.6, 0.12, 0.3), 3.0).paint(0xF7D04A); let mut r = Seeded::new(4); for _ in 0..22 { let d = p(r.range(-1.0, 1.0), r.range(-0.8, 0.8), r.range(-1.0, 1.0)).norm(); k.ball(1.42 * d.x, 1.2 * d.y, 1.18 * d.z, 0.05, 1.0); } k.paint(0x6B4A2A).cone(p(0.0, -1.22, 0.0), p(0.0, -1.3, 0.0), 0.2, 0.12, 6.0); }); }
		"monkey" => {
			let c = b.joint(ROOT, p(0.0, 2.6, 0.0));
			b.size(c, 0.85).turn(c, Q::rot_y(30.0)).act(c, Motion::Bob(0.3, 5.0));
			b.part("scimmia alata", c, V3::ZERO, |k| { k.paint(0x3F6FB5).ell(p(-0.2, -0.4, 0.0), p(1.0, 1.35, 0.95), 4.0).paint(0x8A5A34); for z in [-1.0f32, 1.0] { k.tube(&[p(0.2, 0.3, z * 0.8), p(1.3, -0.4, z * 1.1), p(2.0, 0.2, z * 0.8)], 0.32, 0.28, 7.0).tube(&[p(-0.3, -1.4, z * 0.5), p(0.5, -2.0, z * 0.6), p(-0.3, -2.7, z * 0.6)], 0.36, 0.26, 7.0); } k.tube(&[p(-1.0, -1.2, 0.0), p(-2.2, -1.4, 0.0), p(-2.6, -0.4, 0.0)], 0.18, 0.12, 6.0); });
			b.alive("testa monkey", c, p(0.4, 1.6, 0.0), |k| toys::head(k, "monkey"));
			b.part("fez", c, p(0.3, 2.65, 0.0), |k| { k.paint(0xD8344A).cone(V3::ZERO, p(-0.1, 0.8, 0.0), 0.6, 0.45, 12.0); });
			for z in [-1.0f32, 1.0] { let w = b.part(&format!("ala scimmia {z}"), c, p(-0.7, 0.4, z * 0.5), |k| { k.paint(0x5A5566).ell(p(-0.5, 0.3, z * 1.6), p(1.0, 0.14, 1.8), 4.0).ell(p(-1.1, 0.1, z * 2.2), p(0.8, 0.12, 1.4), 3.0); }); b.act(w, Motion::Flap(42.0, 2.8, z)); }
		}
		"winkie" => man(b, Man { hat: "soldier", coat: 0xE8B92E, legs: 0xC98F1E, hold: "pike", wear: "uniform", ..MAN }, 7.4),
		"scarecrowoz" => man(b, Man { head: "straw", hat: "straw", coat: 0x4F7FC9, legs: 0x8A6A4A, wear: "patch", ..MAN }, 7.8),
		// ---- Pinocchio
		"gendarme" => man(b, Man { head: "blackbeard", hat: "bicorne", coat: 0x2C3E7A, legs: 0xE8E4F0, hold: "sabre", wear: "uniform", ..MAN }, 7.6),
		"puppet" => {
			let c = b.joint(ROOT, V3::ZERO);
			b.act(c, Motion::Own(hang));
			b.man(c, Man { head: "wood", hat: "cone", coat: 0xE23B3B, legs: 0xF7D04A, wear: "ruffs", ..MAN }, 5.8, 36.0);
			b.part("fili", c, V3::ZERO, |k| { k.paint(0xF4F4FA); for (x, y) in [(-1.0, 3.2), (0.0, 6.0), (1.0, 3.2)] { k.rod(p(x, y, 0.0), p(x * 0.8, 17.0, 0.0), 0.05, 4.0); } k.paint(0xA9764C).rod(p(-1.4, 17.0, 0.0), p(1.4, 17.0, 0.0), 0.2, 6.0).rod(p(0.0, 17.0, -1.2), p(0.0, 17.0, 1.2), 0.2, 6.0); });
		}
		"donkey" => { b.beast(ROOT, "donkey", 0x9A94A3, size.x + 1.0, SIDE); }
		"fish" | "pike" => {
			let c = b.joint(ROOT, p(0.0, 2.4, 0.0));
			b.turn(c, Q::rot_z(62.0)).act(c, Motion::Rock(10.0, 9.0));
			let (a, l, s) = if name == "pike" { (0x6E9B4A, 0xE8E9B0, 1.1) } else { (0x3FA9C9, 0xD8F3F7, 1.0) };
			b.size(c, s);
			b.alive(name, c, V3::ZERO, |k| { k.shiny(a, 0.7).ell(V3::ZERO, p(2.3, 1.05, 0.8), 5.0).cone(p(-1.8, 0.0, 0.0), p(-3.3, 0.0, 0.0), 0.2, 1.1, 8.0).ell(p(-0.2, 1.0, 0.0), p(0.9, 0.55, 0.14), 3.0).shiny(l, 0.5).ell(p(0.2, -0.35, 0.0), p(1.8, 0.7, 0.72), 4.0).paint(0xFFFFFF); for i in to(0.0, 4.0) { k.cone(p(1.9 - i * 0.18, -0.1, -0.4 + i * 0.27), p(2.1 - i * 0.18, -0.5, -0.4 + i * 0.27), 0.12, 0.02, 4.0); } toys::eyes(k, 1.35, 0.4, 0.55, 0.3); });
		}
		"cricket" => man(b, Man { head: "cricket", hat: "top", coat: 0x2F5E3A, legs: 0x8DBB4A, hold: "cane", wear: "tails", ..MAN }, 7.0),
		"fox" if stage == 4 => man(b, Man { head: "fox", hat: "top", coat: 0x3F7A5A, legs: 0x5A3A28, hold: "cane", wear: "tails", ..MAN }, 8.0),
		"cat" => man(b, Man { head: "blackcat", hat: "straw", coat: 0x8A3B5A, legs: 0x3B3546, ..MAN }, 7.4),
		"fox" => { b.beast(ROOT, "fox", 0xE8792B, size.x, SIDE); }
		// ---- giungla
		"snake" => {
			for i in 0..9 { let f = i as f32; let s = b.part(&format!("anello {i}"), ROOT, p(2.4 - f * 0.68, 0.9, 0.0), |k| { let r = 0.72 - f * 0.05; k.shiny(if i % 2 == 0 { 0x6FAE3A } else { 0xE8D24A }, 0.6).ball(0.0, 0.0, 0.0, r, 5.0).paint(if i % 2 == 0 { 0x3F7A26 } else { 0xB5761E }).ell(p(0.0, r * 0.78, 0.0), p(r * 0.5, r * 0.3, r * 0.42), 2.0).paint(0xF4F0C8).ell(p(0.0, -r * 0.5, 0.0), p(r * 0.75, r * 0.56, r * 0.72), 3.0); }); b.act(s, Motion::Own(slither)); }
			let h = b.alive("testa serpente", ROOT, p(3.0, 1.9, 0.0), |k| { k.shiny(0x6FAE3A, 0.6).ell(V3::ZERO, p(1.05, 0.75, 0.85), 4.0).limb(p(-0.3, -0.3, 0.0), p(-0.8, -1.0, 0.0), 0.6, 0.62, 8.0).paint(0xE23B3B).rod(p(0.9, -0.2, 0.0), p(1.9, -0.3, 0.0), 0.07, 4.0); toys::eyes(k, 0.6, 0.4, 0.5, 0.27); });
			b.act(h, Motion::Rock(12.0, 4.0));
		}
		"bat" => { b.bird(ROOT, 2.0, 0x5A4A78, 0x7E6BA0, 0, size.x, 3.4); }
		"coconut" => { let c = b.joint(ROOT, p(0.0, 1.5, 0.0)); b.act(c, Motion::Spin(V3::FORWARD, 260.0)); b.part("cocco", c, V3::ZERO, |k| { k.paint(0x7A5230).ell(V3::ZERO, p(1.45, 1.55, 1.45), 4.0).paint(0x3A2418); for (x, y) in [(-0.4, 0.4), (0.4, 0.4), (0.0, -0.2)] { k.ball(x, y, -1.35, 0.22, 2.0); } let mut r = Seeded::new(6); for _ in 0..40 { let d = p(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)).norm(); k.paint(vary(&mut r, 0x9A7048, 0.2)).cone(d * 1.4, d * 1.75 + p(0.0, 0.2, 0.0), 0.07, 0.005, 3.0); } }); }
		"monkeyfoe" => { let c = b.joint(ROOT, V3::ZERO); b.act(c, Motion::Rock(12.0, 5.0)); b.man(c, Man { head: "monkey", coat: 0x8A5A34, legs: 0x8A5A34, shoe: 0xF0C79A, hold: "club", wear: "fur", ..MAN }, 5.6, 34.0); }
		"wolf" => { b.beast(ROOT, "wolf", 0x8B8F9C, size.x + 0.6, SIDE); }
		"bear" => man(b, Man { head: "bear", coat: 0x8A5A34, legs: 0x8A5A34, shoe: 0x5E3A1C, wear: "fur", ..MAN }, 9.0),
		"drummer" => man(b, Man { head: "monkey", coat: 0xE2622E, legs: 0x8A5A34, shoe: 0xF0C79A, hold: "club", wear: "uniform", ..MAN }, 7.4),
		// ---- salici
		"weasel" => man(b, Man { head: "weasel", hat: "bandana", coat: 0x4A5A7A, legs: 0xA8662F, hold: "club", ..MAN }, 6.2),
		"stoat" => man(b, Man { head: "stoat", hat: "cap", coat: 0x7A3B4A, legs: 0xD9C19A, hold: "rifle", ..MAN }, 6.2),
		"owl" => { let c = b.bird(ROOT, 2.4, 0x9A7348, 0xE8D2A8, 0xF2A72E, size.x, 1.8); b.part("occhi del gufo", c, p(1.7, 0.95, 0.0), |k| { for z in [-1.0f32, 1.0] { k.shiny(0xFFD94A, 0.8).ell(p(0.42, 0.1, z * 0.42), p(0.16, 0.4, 0.4), 3.0).paint(0x23273A).ell(p(0.56, 0.1, z * 0.42), p(0.08, 0.2, 0.2), 2.0); } }); }
		"rat" => man(b, Man { head: "rat", hat: "straw", coat: 0x3F7FC9, legs: 0xE8E4F0, ..MAN }, 7.4),
		"toad" => man(b, Man { head: "toad", hat: "cap", coat: 0xC9883A, legs: 0x7FA84A, wear: "tails", ..MAN }, 7.4),
		"barrow" => { let c = b.part("carretto", ROOT, V3::ZERO, |k| cart(k, 0xC98A4A)); b.size(c, 0.9); }
		"wheelbarrow" => { let c = b.joint(ROOT, V3::ZERO); b.act(c, Motion::Rock(3.0, 12.0)); b.part("carriola", c, V3::ZERO, |k| cart(k, 0x5D9B45)); wheels(b, c, 1.1, &[p(2.0, 1.1, 0.0)], 0xE8C04E); }
		"sheep" => {
			let c = b.joint(ROOT, V3::ZERO);
			b.size(c, 0.86).turn(c, Q::rot_y(205.0));
			b.alive("pecora", c, V3::ZERO, |k| { let mut r = Seeded::new(9); k.paint(0xFFFDF6); for i in 0..26 { let a = i as f32 * 2.4; k.ball(1.6 * cos(a) * r.range(0.5, 1.0), 2.6 + r.range(-0.7, 0.9), 0.8 * sin(a), 0.75, 3.0); } k.paint(0x3A3440); k.ell(p(2.4, 3.3, 0.0), p(0.85, 0.7, 0.6), 4.0).ell(p(2.0, 3.6, -0.7), p(0.2, 0.2, 0.5), 2.0).ell(p(2.0, 3.6, 0.7), p(0.2, 0.2, 0.5), 2.0); toys::eyes(k, 2.85, 3.5, 0.33, 0.2); });
			for x in [-1.2f32, 1.2] { for z in [-0.5f32, 0.5] { let l = b.part("zampa di pecora", c, p(x, 1.9, z), |k| { k.paint(0x3A3440).limb(V3::ZERO, p(0.0, -1.55, 0.0), 0.28, 0.2, 9.0).shiny(0x1F1C26, 0.4).cone(p(0.06, -1.9, 0.0), p(0.0, -1.55, 0.0), 0.28, 0.2, 10.0); }); b.act(l, Motion::Leap(if x > 0.0 { 46.0 } else { -46.0 })); } }
		}
		// ---- Peter Coniglio 
		"sparrow" => { b.bird(ROOT, 2.0, 0xA87448, 0xF1DCC2, 0x4A4654, size.x * 0.9, 3.6); }
		"flowerpot" => { let c = b.joint(ROOT, p(0.0, 2.0, 0.0)); b.act(c, Motion::Rock(20.0, 6.0)); b.part("vaso", c, V3::ZERO, |k| { k.paint(0xD9754A).lathe(&[v(0.0, -2.0), v(1.1, -2.0), v(1.6, 0.5), v(1.85, 0.5), v(1.85, 1.1), v(1.4, 1.1)], 18.0).paint(0x5A3A28).lathe(&[v(1.5, 0.9), v(0.0, 1.1)], 16.0).paint(0x5DBB4A).rod(p(0.0, 1.0, 0.0), p(0.2, 2.6, 0.0), 0.12, 6.0); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.paint(0xFF7FB0).ball(0.2 + 0.6 * cos(a), 2.9 + 0.6 * sin(a), 0.0, 0.42, 3.0); } k.paint(0xFFD94A).ball(0.2, 2.9, -0.2, 0.4, 3.0); }); }
		"rake" => { let c = b.part("rastrello", ROOT, V3::ZERO, |k| { k.paint(0xA9764C).rod(p(0.0, 0.8, 0.0), p(0.0, 9.0, 0.0), 0.22, 7.0).shiny(0x8A94A3, 0.7).bx(p(0.0, 1.0, 0.0), p(0.4, 0.4, 3.0), 0.1, 2.0); for i in upto(-3.0, 3.0) { k.cone(p(0.0, 1.0, i * 0.45), p(0.9, 0.1, i * 0.45), 0.14, 0.05, 5.0); } }); b.turn(c, Q::rot_y(58.0)).act(c, Motion::Rock(9.0, 3.2)); }
		"motherrabbit" => { let (_, h) = b.man(ROOT, Man { head: "rabbit", coat: 0xD87A9A, legs: 0xC89B6C, skirt: true, wear: "apron", ..MAN }, 7.6, FRONT); let _ = h; }
		"mouse" => man(b, Man { head: "mouse", coat: 0x7A9BD8, legs: 0xB98D62, shoe: 0xB98D62, skirt: true, ..MAN }, 5.6),
		// ---- Verne
		"jellyfish" => {
			let c = b.joint(ROOT, p(0.0, 4.2, 0.0));
			let u = b.alive("medusa", c, V3::ZERO, |k| { k.shiny(0xE88BD8, 0.9).lathe(&[v(2.2, -0.5), v(2.3, 0.2), v(1.7, 1.2), v(0.8, 1.7), v(0.0, 1.8)], 20.0).shiny(0xB85BB8, 0.6).lathe(&[v(0.0, 0.1), v(2.2, -0.5)], 20.0); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.shiny(0xF7B8EC, 0.8).ell(p(2.2 * cos(a), -0.5, 2.2 * sin(a)), p(0.36, 0.26, 0.36), 2.0).ell(p(1.45 * cos(a + 0.26), 1.38, 1.45 * sin(a + 0.26)), p(0.2, 0.09, 0.2), 2.0); } k.shiny(0xE88BD8, 0.9); toys::eyes(&mut *k, 1.95, 0.3, 0.6, 0.32); });
			b.turn(u, Q::rot_y(70.0)).act(u, Motion::Pulse(0.14, 4.0));
			for i in 0..6 {
				let a = i as f32 * PI / 3.0;
				let s = b.part("tentacolo", c, p(1.3 * cos(a), -0.4, 1.0 * sin(a)), |k| { k.paint(0xF3B3E6).tube(&[V3::ZERO, p(0.16, -0.8, 0.0), p(0.0, -1.7, 0.0)], 0.24, 0.17, 7.0); });
				let q = b.part("punta di tentacolo", s, p(0.0, -1.7, 0.0), |k| { k.paint(0xF3B3E6).tube(&[V3::ZERO, p(-0.2, -0.8, 0.0), p(0.15, -2.0, 0.0)], 0.17, 0.05, 7.0); });
				b.act(s, Motion::Sway(13.0, 4.0, a * 0.5)).act(q, Motion::Sway(26.0, 4.0, a * 0.5 - 1.2));
			}
		}
		"shark" => {
			let c = b.joint(ROOT, p(0.0, 2.0, 0.0));
			b.act(c, Motion::Own(|n, k, _, _, t| n[k].rot = n[k].rot * Q::rot_y(20.0 - 6.0 * (t * 7.0 + 0.7).sin())));
			b.alive("squalo", c, V3::ZERO, |k| { k.shiny(0x6B8AA8, 0.7).ell(V3::ZERO, p(3.6, 1.35, 1.15), 6.0).cone(p(-0.2, 0.9, 0.0), p(-1.1, 3.0, 0.0), 0.9, 0.05, 6.0); for z in [-1.0f32, 1.0] { k.cone(p(0.6, -0.4, z * 0.8), p(-0.6, -1.3, z * 2.6), 0.7, 0.05, 6.0); } k.shiny(0xE8EEF4, 0.6).ell(p(0.35, -0.42, 0.0), p(2.9, 0.95, 0.95), 5.0).paint(0x8A2A3A).ell(p(2.65, -0.45, 0.0), p(0.7, 0.32, 0.72), 3.0).paint(0xFFFFFF); for i in upto(-3.0, 3.0) { k.cone(p(3.1 - abs(i) * 0.14, -0.2, i * 0.2), p(3.15 - abs(i) * 0.14, -0.6, i * 0.2), 0.12, 0.01, 4.0); } k.paint(0x4A6884); for z in [-1.0f32, 1.0] { for i in to(0.0, 4.0) { k.tube(&[p(1.5 - i * 0.24, 0.35, z * 1.03), p(1.44 - i * 0.24, 0.0, z * 1.1), p(1.5 - i * 0.24, -0.35, z * 1.04)], 0.045, 0.03, 5.0); } k.ball(3.35, 0.2, z * 0.22, 0.06, 1.0); } k.shiny(0x6B8AA8, 0.7).cone(p(-2.3, 0.7, 0.0), p(-2.9, 1.4, 0.0), 0.3, 0.03, 5.0); toys::eyes(k, 2.5, 0.45, 0.72, 0.24); });
			let t = b.part("coda di squalo", c, p(-3.2, 0.0, 0.0), |k| { k.shiny(0x6B8AA8, 0.7).cone(V3::ZERO, p(-1.5, 1.9, 0.0), 0.55, 0.05, 6.0).cone(V3::ZERO, p(-1.2, -1.3, 0.0), 0.5, 0.05, 6.0); });
			b.act(t, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_y(26.0 * (t * 7.0).sin())));
		}
		"crab" => {
			let c = b.part("granchio", ROOT, V3::ZERO, |k| { k.paint(0xFFC9A0).ell(p(0.0, 1.3, 0.0), p(1.7, 0.8, 1.12), 4.0).paint(0x8A2A1A).tube(&[p(-0.5, 1.35, -1.2), p(0.0, 1.2, -1.28), p(0.5, 1.35, -1.2)], 0.05, 0.05, 5.0).shiny(0xC23A1E, 0.6); for (x, z) in [(-0.8f32, -0.3f32), (0.1, 0.2), (0.9, -0.2), (0.3, -0.6), (-0.4, 0.4)] { k.ell(p(x, 2.32 - x * x * 0.12, z), p(0.2, 0.1, 0.2), 2.0); } k.shiny(0xE8542E, 0.6).ell(p(0.0, 1.5, 0.0), p(1.9, 0.95, 1.2), 6.0); for z in [-1.0f32, 1.0] { k.rod(p(z * 0.5, 2.1, -0.6), p(z * 0.6, 2.9, -0.7), 0.1, 5.0).paint(0xFFFFFF).ball(z * 0.6, 3.0, -0.7, 0.32, 3.0).paint(0x23273A).ball(z * 0.6, 3.0, -0.98, 0.15, 2.0).shiny(0xE8542E, 0.6); } });
			b.act(c, Motion::Rock(2.0, 7.0));
			for z in [-1.0f32, 1.0] { for i in 0..3 { let f = i as f32; let l = b.part(&format!("zampa di granchio {i} {z}"), ROOT, p(-1.0 + f, 1.35, z * 0.9), |k| { k.shiny(0xE8542E, 0.6).tube(&[V3::ZERO, p(-0.5 + f * 0.5, 0.35, z), p(-0.8 + f * 0.8, -1.3, z * 1.3)], 0.22, 0.1, 8.0).ball(-0.5 + f * 0.5, 0.35, z, 0.2, 2.0); }); b.act(l, Motion::Step(15.0, (i as f32 + if z > 0.0 { 1.0 } else { 0.0 }) * PI)); } }
			for s in [-1.0f32, 1.0] { let q = b.part(&format!("chela {s}"), ROOT, p(s * 1.7, 1.9, -0.5), |k| { k.shiny(0xE8542E, 0.6).limb(V3::ZERO, p(s * 0.9, 0.8, 0.0), 0.28, 0.3, 7.0).ell(p(s * 1.2, 1.5, 0.0), p(0.7, 0.85, 0.45), 4.0).paint(0xFFF1DE).cone(p(s * 1.2, 1.7, -0.1), p(s * 1.5, 2.8, -0.1), 0.3, 0.05, 6.0).cone(p(s * 0.9, 1.7, -0.1), p(s * 0.7, 2.7, -0.1), 0.25, 0.05, 6.0); }); b.act(q, Motion::Rock(16.0, 6.0)); }
		}
		"gunner" => man(b, Man { head: "beard", hat: "soldier", coat: 0x2F62B8, legs: 0xE8E4F0, hold: "rifle", wear: "uniform", ..MAN }, 7.4),
		"selenite" => man(b, Man { head: "moonman", coat: 0x7AC2B8, legs: 0x5A9A90, shoe: 0xC9E88A, hold: "wand", ..MAN }, 7.0),
		"meteor" => { let c = b.joint(ROOT, p(0.0, 2.0, 0.0)); b.act(c, Motion::Spin(p(0.3, 0.2, 1.0).norm(), 200.0)); b.part("meteora", c, V3::ZERO, |k| { let mut r = Seeded::new(4); k.paint(0x6B5A6E).ball(0.0, 0.0, 0.0, 1.5, 2.0); for i in 0..12 { let a = i as f32 * 2.4; let y = i as f32 / 6.0 - 1.0; let q = (1.0 - y * y).max(0.0).sqrt(); k.paint(vary(&mut r, 0x8A6E7E, 0.2)).ball(1.2 * q * cos(a), 1.2 * y, 1.2 * q * sin(a), 0.7, 2.0); } }); let f = b.glow("fuoco della meteora", ROOT, p(-1.4, 3.4, 0.4), |k| { k.at(0.0, 0.0, 0.0, 0.0, 0.0, 45.0); props::flame(k, 0xFF7A1E, 1.6, 5.5); k.at(0.0, 0.0, -0.4, 0.0, 0.0, 45.0); props::flame(k, 0xFFD94A, 1.0, 3.6); k.origin(); }); b.act(f, Motion::Pulse(0.15, 18.0)); }
		"nemo" => man(b, Man { head: "beard", hat: "captain", coat: 0x23305E, legs: 0x23305E, wear: "captain", ..MAN }, 8.2),
		"barbicane" => man(b, Man { head: "blackbeard", hat: "top", coat: 0x4A3B5A, legs: 0x6B5A7A, hold: "cigar", wear: "tails", ..MAN }, 8.0),
		// ---- Nils
		"icicle" => { b.part("ghiacciolo", ROOT, V3::ZERO, |k| { k.shiny(0xCDEFFF, 0.95).cone(p(0.0, 5.0, 0.0), p(0.0, 0.0, 0.0), 1.2, 0.04, 9.0).cone(p(0.7, 5.0, 0.3), p(0.8, 2.0, 0.3), 0.6, 0.03, 7.0).cone(p(-0.7, 5.0, 0.2), p(-0.8, 2.6, 0.2), 0.6, 0.03, 7.0).paint(0xFFFFFF).ell(p(0.0, 5.0, 0.1), p(1.7, 0.5, 1.2), 4.0); }); }
		"steeple" => { b.part(&format!("campanile {}", size.y), ROOT, V3::ZERO, |k| {
			let h = size.y;
			k.paint(0xF4E9DA).bx(p(0.0, (h * 0.62 - 12.0) / 2.0, 0.0), p(4.6, h * 0.62 + 12.0, 4.6), 0.1, 2.0).paint(0xC23B3B).cone(p(0.0, h * 0.62, 0.0), p(0.0, h * 0.95, 0.0), 3.4, 0.1, 4.0).shiny(0xF7C52E, 0.8).rod(p(0.0, h * 0.93, 0.0), p(0.0, h + 0.4, 0.0), 0.12, 5.0).bx(p(0.0, h - 0.4, 0.0), p(1.2, 0.2, 0.2), 0.04, 1.0);
			k.paint(0x4A3B5A).bx(p(0.0, h * 0.45, -2.3), p(1.3, 2.4, 0.2), 0.5, 3.0).paint(0xFFFFFF).cone(p(0.0, h * 0.22, -2.2), p(0.0, h * 0.22, -2.45), 1.0, 1.0, 18.0).paint(0x23273A).rod(p(0.0, h * 0.22, -2.5), p(0.0, h * 0.22 + 0.7, -2.5), 0.07, 4.0).rod(p(0.0, h * 0.22, -2.5), p(0.5, h * 0.22, -2.5), 0.07, 4.0);
		}); }
		"eagle" => { b.bird(ROOT, 2.4, 0x7A5230, 0x5E3A1C, 0xF7C52E, size.x, 1.3); }
		"stormcloud" => { let c = b.part("nuvolone", ROOT, p(0.0, 4.6, 0.0), |k| { k.paint(0x5A6078); for (x, y, r) in [(-4.0, 0.0, 2.2), (-1.5, 1.0, 2.9), (1.6, 0.8, 2.8), (4.2, 0.0, 2.1), (0.0, -0.9, 2.6)] { k.ball(x, y, 0.0, r, 4.0); } }); b.act(c, Motion::Bob(0.3, 2.0)); let f = b.glow("fulmine", ROOT, p(0.0, 2.6, -1.5), |k| { k.paint(0xFFE64A).limb(p(0.6, 0.4, 0.0), p(-0.5, -1.4, 0.0), 0.35, 0.25, 5.0).limb(p(-0.5, -1.2, 0.0), p(0.5, -1.4, 0.0), 0.25, 0.25, 5.0).limb(p(0.5, -1.4, 0.0), p(-0.5, -3.4, 0.0), 0.28, 0.03, 5.0); }); b.act(f, Motion::Own(|n, k, _, _, t| n[k].on = (t * 1.7).fract() < 0.35)); }
		"akka" => { let c = b.joint(ROOT, V3::ZERO); goose(b, c, 0x9AA0AE, 0xD8DCE4, false); b.turn(c, Q::rot_y(30.0)); }
		// ---- Nemo
		"clown" => man(b, Man { head: "clown", hat: "cone", coat: 0xF7D04A, legs: 0xE23B3B, shoe: 0x3FA95A, wear: "ruffs", ..MAN }, 7.0),
		"raspberry" => { let c = b.joint(ROOT, p(0.0, 2.5, 0.0)); b.act(c, Motion::Rock(16.0, 4.0)); b.part("lampone", c, V3::ZERO, |k| { for r in to(0.0, 6.0) { let y = -1.9 + r * 0.7; let q = 1.75 * sqrt(max(0.05, 1.0 - ((y + -0.4) / 2.3).powi(2))); for a in to(0.0, 9.0) { let a = (a + (r % 2.0) * 0.5) * PI * 2.0 / 9.0; k.shiny(0xE2336B, 0.8).ball(q * cos(a), y, q * sin(a), 0.62, 2.0); } } k.paint(0x5DBB4A); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.cone(p(0.0, 2.2, 0.0), p(1.6 * cos(a), 2.4, 1.6 * sin(a)), 0.5, 0.03, 5.0); } }); }
		"starfish" => { let c = b.joint(ROOT, p(0.0, 2.5, 0.0)); b.act(c, Motion::Spin(V3::FORWARD, 70.0)); b.part("stella", c, V3::ZERO, |k| { props::star(k.shiny(0xFFB02E, 0.6), 2.7, 0.9); k.paint(0xFFDF8A); for i in to(0.0, 5.0) { let a = PI / 2.0 + i * PI * 2.0 / 5.0; for q in [0.9f32, 1.35, 1.8] { k.ball(q * cos(a), q * sin(a), -0.9 * (1.0 - q / 2.7) - 0.06, 0.15 - q * 0.03, 2.0); } } k.paint(0x8A3B32).tube(&[p(-0.35, -0.25, -0.95), p(0.0, -0.42, -0.95), p(0.35, -0.25, -0.95)], 0.05, 0.05, 5.0).paint(0x23273A).ball(-0.45, 0.2, -0.95, 0.2, 2.0).ball(0.45, 0.2, -0.95, 0.2, 2.0); }); }
		"house" => {
			let c = b.joint(ROOT, V3::ZERO);
			b.act(c, Motion::Rock(2.5, 3.0));
			const G: Gait = Gait { reach: 2.3, down: 0.54, lift: 0.7 };
			b.toy.cycle = G.cycle();
			for x in [-1.3f32, 1.3] {
				let l = b.part("coscia di casa", c, p(x, 3.1, 0.0), |k| { k.paint(0xF7D04A).limb(V3::ZERO, p(0.0, -1.35, 0.0), 0.55, 0.44, 11.0); });
				let shin = b.part("stinco di casa", l, p(0.0, -1.35, 0.0), |k| { k.paint(0xF7D04A).ball(0.0, 0.0, 0.0, 0.45, 3.0).limb(V3::ZERO, p(0.0, -1.3, 0.0), 0.43, 0.38, 11.0).paint(0xE23B3B); for i in to(0.0, 3.0) { k.lathe(&[v(0.4, -0.5 - i * 0.3), v(0.46, -0.44 - i * 0.3), v(0.4, -0.34 - i * 0.3)], 14.0); } });
				let shoe = b.part("scarpa di casa", shin, p(0.0, -1.3, 0.0), |k| { k.shiny(0xE23B3B, 0.4).bx(p(0.35, -0.1, 0.0), p(1.7, 0.5, 1.0), 0.24, 3.0).paint(0x7A2230).bx(p(0.35, -0.34, 0.0), p(1.8, 0.14, 1.08), 0.06, 2.0).paint(0xFFFFFF); for i in to(0.0, 3.0) { k.rod(p(0.3 + i * 0.2, 0.16, -0.25), p(0.36 + i * 0.2, 0.16, 0.25), 0.05, 4.0); } });
				b.act(l, Motion::Leg(Leg { shin, foot: shoe, l1: 1.35, l2: 1.3, high: 2.65, gait: G, phase: if x > 0.0 { 0.5 } else { 0.0 }, back: false, yaw: 0.0 }));
			}
			b.part("casa che cammina", c, V3::ZERO, |k| { k.paint(0xF4C9D8).bx(p(0.0, 5.0, 0.0), p(5.0, 4.4, 4.0), 0.2, 2.0).paint(0x6B5BC2).cone(p(0.0, 7.1, 0.0), p(0.0, 10.0, 0.0), 4.1, 0.1, 4.0).paint(0xB5563A).bx(p(1.4, 9.0, 0.6), p(0.8, 2.0, 0.8), 0.08, 1.0).shiny(0xFFF3A0, 0.8); for x in [-1.1f32, 1.1] { k.bx(p(x, 5.7, -2.0), p(1.1, 1.3, 0.2), 0.1, 2.0); } k.paint(0x23273A).ball(-1.0, 5.6, -2.15, 0.28, 2.0).ball(1.2, 5.6, -2.15, 0.28, 2.0).paint(0x8A3B32).bx(p(0.0, 3.9, -2.0), p(1.8, 0.8, 0.2), 0.35, 3.0); });
		}
		"flip" => man(b, Man { head: "clown", hat: "top", coat: 0x3F8A4A, legs: 0xF7D04A, hold: "cigar", wear: "tails", ..MAN }, 7.4),
		_ => return false,
	}
	true
}
fn cart(k: &mut MeshKit, c: i32) {
	k.paint(c).bx(p(-0.2, 2.6, 0.0), p(4.6, 1.5, 2.8), 0.2, 2.0).paint(0x8A5A30).rod(p(-1.8, 2.0, -1.0), p(-3.4, 2.9, -1.0), 0.16, 6.0).rod(p(-1.8, 2.0, 1.0), p(-3.4, 2.9, 1.0), 0.16, 6.0).rod(p(-1.6, 2.0, -1.0), p(-1.8, 0.0, -1.0), 0.16, 6.0).rod(p(-1.6, 2.0, 1.0), p(-1.8, 0.0, 1.0), 0.16, 6.0).rod(p(1.4, 2.0, 0.0), p(2.0, 1.1, 0.0), 0.2, 6.0);
	k.paint(0x3A3440).cone(p(2.0, 1.1, -0.3), p(2.0, 1.1, 0.3), 1.05, 1.05, 16.0);
	for (x, y, z) in [(-1.4, 3.6, 0.0), (-0.2, 3.9, 0.4), (0.9, 3.6, -0.3), (0.0, 3.5, -0.8)] { k.paint(0xF2A24A).ball(x, y, z, 0.85, 3.0); }
}
/// L'oca: serve sia in volo sia a terra. Le ali battono quando la si cavalca.
pub fn goose(b: &mut Maker, c: usize, color: i32, belly: i32, flies: bool) {
	b.alive(&format!("oca {color:x}"), c, V3::ZERO, |k| {
		k.paint(color).ell(p(-0.4, 2.6, 0.0), p(3.0, 1.5, 1.5), 6.0).cone(p(-2.8, 2.9, 0.0), p(-4.6, 3.6, 0.0), 0.9, 0.3, 7.0).tube(&[p(1.8, 3.0, 0.0), p(2.9, 4.0, 0.0), p(3.1, 5.4, 0.0), p(3.5, 6.2, 0.0)], 0.85, 0.5, 10.0).ell(p(3.7, 6.4, 0.0), p(0.85, 0.7, 0.65), 4.0);
		k.paint(belly).ell(p(0.0, 2.1, 0.0), p(2.4, 1.1, 1.25), 5.0).shiny(0xF2872E, 0.4).cone(p(4.3, 6.3, 0.0), p(5.6, 6.05, 0.0), 0.38, 0.12, 8.0);
		for i in upto(-2.0, 2.0) { k.paint(tone(color, 0.86)).att(p(-2.6, 2.9, 0.0), Q::rot_y(180.0 + i * 11.0) * Q::rot_z(18.0)).ell(p(1.0, 0.0, 0.0), p(1.0, 0.12, 0.28), 3.0); } k.origin();
		k.paint(tone(color, 0.9)); for z in [-0.18f32, 0.18] { k.ball(5.05, 6.32, z, 0.06, 1.0); }
		k.paint(color);
		toys::eyes(k, 4.05, 6.65, 0.4, 0.22);
		k.paint(0xF2872E); for z in [-0.6f32, 0.6] { k.limb(p(-0.3, 1.4, z), p(0.0, 0.3, z), 0.2, 0.16, 6.0).bx(p(0.3, 0.15, z), p(1.2, 0.22, 0.9), 0.1, 2.0); }
	});
	for z in [-1.0f32, 1.0] {
		let w = b.part(&format!("ala d'oca {color:x} {z}"), c, p(-0.2, 3.4, z * 1.1), |k| { k.paint(color).ell(p(-0.4, 0.0, z * 2.2), p(1.5, 0.22, 2.6), 5.0).ell(p(-1.2, -0.05, z * 2.8), p(1.4, 0.18, 2.2), 4.0); for i in to(0.0, 6.0) { k.paint(tone(color, if i % 2.0 == 0.0 { 0.78 } else { 0.88 })).att(p(-1.3, -0.1, z * (1.2 + i * 0.58)), Q::rot_y(180.0 + z * (i * 7.0))).ell(p(0.8, 0.0, 0.0), p(1.1, 0.1, 0.34), 3.0); } k.origin(); });
		b.act(w, Motion::Own(if flies { if z < 0.0 { |n, k, w, i, t| wing(n, k, w, i, t, -1.0) } else { |n, k, w, i, t| wing(n, k, w, i, t, 1.0) } } else if z < 0.0 { |n, k, _, _, _| n[k].rot = Q::axis(V3::RIGHT, -72.0) } else { |n, k, _, _, _| n[k].rot = Q::axis(V3::RIGHT, 72.0) }));
	}
}
fn wing(n: &mut [Node], k: usize, w: &World, i: usize, t: f32, side: f32) {
	let up = matches!(w.o[i].kind, Kind::Ride { home, .. } if (w.o[i].pos - home).len() > 0.1);
	n[k].rot = Q::axis(V3::RIGHT, side * if up { -10.0 + 42.0 * (t * 9.0).sin() } else { 72.0 });
}
/// Appeso a un filo: guarda sempre il punto da cui pende.
fn hang(n: &mut [Node], k: usize, w: &World, i: usize, _: f32) {
	let Kind::Mover { path: crate::stage::Path::Swing(len, ..), home, .. } = w.o[i].kind else { return };
	let d = home + v2(0.0, len) - w.draw_pos(i);
	n[k].rot = Q::rot_z(d.y.atan2(d.x) / DEG - 90.0);
}
fn slither(n: &mut [Node], k: usize, w: &World, i: usize, t: f32) {
	let x = n[k].pos.x;
	let _ = (w, i);
	n[k].pos.y += 0.35 * (x * 1.9 - t * 9.0).sin() - 0.1;
	n[k].pos.z = 0.45 * (x * 1.3 - t * 6.0).sin();
}
