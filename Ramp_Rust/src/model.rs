//! Modelli 3D: un piccolo albero di pezzi per ogni oggetto del gioco. L'oggetto resta la fonte di
//! posizione, verso, fotogramma e opacità: regole, fisica e rete non sanno nulla della grafica.
use crate::body::Body;
use crate::data::Obj;
use crate::image::Image;
use crate::math::*;
use crate::meshkit::*;
use crate::world::World;
use std::collections::HashMap;
use std::rc::Rc;

pub const ROOT: usize = 0;
pub const NONE: usize = usize::MAX;
/// John e Jack hanno una corsia tutta per loro: chi li incrocia comincia da questa profondità in poi, tutto intero, e passa dietro.
pub const LANE: f32 = 2.2;
/// Dietro alla corsia dei nemici cominciano le scenografie.
pub const SCENERY: f32 = 6.6;
/// Quanto sta indietro il cannone, e un mezzo mentre nessuno lo guida.
pub const PARKED: f32 = 5.0;
/// Fotogrammi e durata del paracadute che si chiude.
pub const CHUTE_STEPS: usize = 72;
const CHUTE_TIME: f32 = 1.8;
/// Punti dell'immagine con la scritta del fumetto (cento per unità).
pub const TEXT_PX: (usize, usize) = (400, 172);

#[derive(Clone, PartialEq, Debug)]
pub enum Mat { Toon, Glow, Tex(Rc<str>, f32), Text(&'static str) }

pub struct Node { parent: usize, pub pos: V3, pub rot: Q, pub scale: V3, pub on: bool, pub turn: Option<Q>, pub mesh: Option<usize>, pub mat: Mat, pub world: M4, pub seen: bool }
impl Node {
	fn new(parent: usize, pos: V3) -> Node { Node { parent, pos, rot: Q::ID, scale: V3::ONE, on: true, turn: None, mesh: None, mat: Mat::Toon, world: M4::ID, seen: true } }
}

/// Ritaglio di un foglio di disegni.
#[derive(Clone, Copy, Debug)]
pub struct Cut { pub rect: [f32; 4], pub ppu: f32, pub pivot: V2 }
impl Cut { pub fn center(&self) -> V3 { v3((self.rect[2] / 2.0 - self.pivot.x) / self.ppu, (self.rect[3] / 2.0 - self.pivot.y) / self.ppu, 0.0) } }

/// Le forme già costruite, i disegni e i ritagli: condivisi fra tutti i modelli.
pub struct Shapes { names: HashMap<String, usize>, pub list: Vec<Mesh>, pub images: HashMap<Rc<str>, Image>, cuts: HashMap<(Rc<str>, u32), Cut> }
impl Shapes {
	pub fn new(images: HashMap<Rc<str>, Image>, cuts: &str) -> Shapes {
		let cuts = cuts.lines().map(|l| {
			let w: Vec<&str> = l.split_whitespace().collect();
			let n = |i: usize| w[i].parse::<f32>().unwrap();
			((w[0].into(), n(1) as u32), Cut { rect: [n(2), n(3), n(4), n(5)], ppu: n(6), pivot: v2(n(7), n(8)) })
		}).collect();
		Shapes { names: HashMap::new(), list: vec![], images, cuts }
	}
	pub fn get(&mut self, key: &str, f: impl FnOnce(&mut MeshKit)) -> usize {
		if let Some(&i) = self.names.get(key) { return i; }
		self.list.push(MeshKit::build(f));
		self.names.insert(key.to_string(), self.list.len() - 1);
		self.list.len() - 1
	}
	pub fn cut(&self, sheet: &Rc<str>, frame: u32) -> Option<Cut> { self.cuts.get(&(sheet.clone(), frame)).copied() }
	pub fn relief(&mut self, sheet: &Rc<str>, frame: u32, thick: f32) -> usize {
		let key = format!("rilievo {sheet}/{frame}");
		if let Some(&i) = self.names.get(&key) { return i; }
		let mut k = MeshKit::new();
		if let (Some(c), Some(t)) = (self.cut(sheet, frame), self.images.get(sheet)) { k.relief(t, c.rect, c.ppu, -thick / 2.0, thick / 2.0); }
		self.list.push(k.finish());
		self.names.insert(key, self.list.len() - 1);
		self.list.len() - 1
	}
}

/// Che cosa fa il modello a ogni fotogramma.
pub enum Tick {
	None, Sway(f32, f32), Spin(f32), Glide(V3),
	Sign { node: usize, shown: u32, thick: f32 },
	Temple(usize, usize), Drum(Vec<usize>), Radio(usize),
	Diamond { gem: usize, spark: usize, phase: f32 },
	Butterfly(usize, usize), Spider { body: usize, web: usize, clod: Option<usize> }, Pig(usize),
	Chute { chute: usize, steps: Vec<usize>, q: f32 },
	Boom { bits: Vec<usize>, unit: f32 },
	Body(Box<Body>),
	Toy(crate::cast::Toy),
}

pub struct Model { pub uid: u32, pub sheet: Rc<str>, pub depth: f32, pub fades: bool, pub turns: bool, pub flies: bool, pub frame: u32, pub alpha: f32, pub tint: Col4, pub on: bool, pub front: bool, pub nodes: Vec<Node>, pub tick: Tick }
impl Model {
	pub fn new(o: &Obj, depth: f32) -> Model {
		let s = o.spr.as_ref().unwrap();
		Model { uid: o.uid, sheet: s.sheet.clone(), depth, fades: false, turns: true, flies: false, frame: s.frame, alpha: 1.0, tint: WHITE, on: true, front: false, nodes: vec![Node::new(NONE, V3::ZERO)], tick: Tick::None }
	}
	pub fn jointed(&self) -> bool { matches!(self.tick, Tick::Body(_)) }
	/// Modello isolato, per le fotografie delle icone.
	pub fn studio() -> Model { Model { uid: 0, sheet: "".into(), depth: 0.0, fades: false, turns: false, flies: true, frame: 0, alpha: 1.0, tint: WHITE, on: true, front: false, nodes: vec![Node::new(NONE, V3::ZERO)], tick: Tick::None } }
	pub fn joint(&mut self, parent: usize, pos: V3) -> usize { self.nodes.push(Node::new(parent, pos)); self.nodes.len() - 1 }
	pub fn add(&mut self, sh: &mut Shapes, key: &str, parent: usize, pos: V3, mat: Mat, f: impl FnOnce(&mut MeshKit)) -> usize { let m = sh.get(key, f); self.add_mesh(m, parent, pos, mat) }
	pub fn add_mesh(&mut self, mesh: usize, parent: usize, pos: V3, mat: Mat) -> usize {
		let i = self.joint(parent, pos);
		self.nodes[i].mesh = Some(mesh);
		self.nodes[i].mat = mat;
		i
	}
	/// Sposta indietro il modello finché nessuna sua parte entra nella corsia dei giocatori.
	pub fn behind(&mut self, sh: &Shapes, lane: f32) {
		self.place();
		let z = self.nodes.iter().filter_map(|n| n.mesh.map(|m| (n, m))).flat_map(|(n, m)| sh.list[m].verts.iter().map(|v| n.world.point(v.pos).z)).fold(f32::MAX, f32::min);
		if z < f32::MAX { self.depth = self.depth.max(lane - z * self.nodes[ROOT].scale.x.abs()); }
	}
	/// Le trasformazioni nel mondo; i padri vengono sempre prima dei figli.
	pub fn place(&mut self) {
		for i in 0..self.nodes.len() {
			let n = &self.nodes[i];
			let local = M4::trs(n.pos, n.rot, n.scale);
			let (m, seen) = if n.parent == NONE { (local, n.on) } else {
				let p = &self.nodes[n.parent];
				let mut m = p.world * local;
				if let Some(q) = n.turn { m = M4::trs(m.point(V3::ZERO), q, V3::all(n.scale.x)); } // orientato rispetto al mondo
				(m, n.on && p.seen)
			};
			self.nodes[i].world = m;
			self.nodes[i].seen = seen;
		}
	}
	pub fn update(&mut self, w: &World, i: usize, sh: &mut Shapes, dt: f32, t: f32) {
		let o = &w.o[i];
		let s = o.spr.as_ref().unwrap();
		self.on = shown(w, i);
		if !self.on { return; }
		self.frame = s.frame;
		if self.fades { self.alpha = s.alpha; }
		let at = w.draw_pos(i);
		let mut tick = std::mem::replace(&mut self.tick, Tick::None);
		if let crate::data::Kind::Ride { home, .. } = o.kind { self.depth = toward(self.depth, if (o.pos - home).len() > 0.1 { 0.0 } else { PARKED }, dt * 14.0); }
		if let Tick::Body(b) = &mut tick { b.follow(self, w, i, at, dt); } else {
			let r = &mut self.nodes[ROOT];
			r.pos = v3(at.x, at.y, self.depth);
			if self.turns { r.rot = Q::rot_z(o.rot); r.scale = v3(o.scale.x, o.scale.y, o.scale.y.abs()); }
			self.animate(&mut tick, w, i, sh, dt, t);
		}
		self.tick = tick;
		self.place();
	}
	fn animate(&mut self, tick: &mut Tick, w: &World, i: usize, sh: &mut Shapes, dt: f32, t: f32) {
		let f = self.frame as f32;
		let n = &mut self.nodes;
		match tick {
			Tick::None | Tick::Body(_) => {}
			Tick::Toy(toy) => toy.play(n, w, i, dt, t),
			Tick::Sway(deg, phase) => n[0].rot = n[0].rot * Q::rot_z(*deg * (t * 1.6 + *phase).sin()),
			Tick::Spin(v) => n[0].rot = n[0].rot * Q::rot_y(t * *v % 360.0),
			// i cubi scivolano nella nuova casella invece di saltarci
			Tick::Glide(p) => {
				let to = n[0].pos;
				let d = to - *p;
				*p = if d.dot(d) > 90.0 || d.len() <= dt * 24.0 { to } else { *p + d.norm() * (dt * 24.0) };
				n[0].pos = *p;
			}
			Tick::Sign { node, shown, thick } => if *shown != self.frame {
				*shown = self.frame;
				n[*node].mesh = Some(sh.relief(&self.sheet, *shown, *thick));
				if let Some(c) = sh.cut(&self.sheet, *shown) { n[*node].pos = c.center(); }
			},
			Tick::Temple(y, r) => { n[*y].on = self.frame == 0; n[*r].on = self.frame != 0; }
			Tick::Drum(fl) => for (i, &k) in fl.iter().enumerate() {
				let i = i as f32;
				let q = t * 9.0 + i * 1.9;
				n[k].scale = v3(1.0 + 0.15 * (q * 1.3).sin(), 0.95 + 0.35 * q.sin() + (3.0 - (i - 3.0).abs()) * 0.12, 1.0);
				n[k].rot = Q::rot_z(9.0 * (q * 0.8).sin());
			},
			Tick::Radio(k) => n[*k].scale = V3::all(0.7 + 0.45 * (t * 1.5).fract()),
			Tick::Diamond { gem, spark, phase } => {
				n[*gem].rot = Q::euler(8.0, (t * 55.0 + *phase * 40.0) % 360.0, 0.0);
				n[*gem].pos.y = 0.14 * (t * 2.0 + *phase).sin();
				n[*spark].scale = V3::all(f / 3.0);
				n[*spark].rot = Q::rot_z(t * 60.0 % 360.0);
			}
			Tick::Butterfly(a, b) => {
				let q = 38.0 + 42.0 * (t * 13.0).sin();
				n[*a].rot = Q::rot_y(q);
				n[*b].rot = Q::rot_y(-q);
				n[0].rot = Q::euler(18.0, 24.0, 8.0 * (t * 2.3).sin());
				n[0].scale = n[0].scale * 1.25;
			}
			Tick::Spider { body, web, clod } => {
				// il filo si ferma dentro la zolla dell'albero, a cui è appeso
				let under = clod.map_or(1e6, |c| w.o[c].pos.y + 0.3);
				let from = n[0].pos.y - 4.4;
				let to = if from < under { under.min(from + 10.4) } else { from + 10.4 };
				n[*web].mesh = Some(thread(sh, ((to - from) / 0.5).ceil().clamp(1.0, 21.0) as i32));
				n[*body].rot = Q::euler(0.0, 16.0 * (t * 1.4).sin(), 5.0 * (t * 3.0).sin());
			}
			Tick::Pig(k) => n[*k].rot = Q::euler(0.0, 16.0 + 7.0 * (t * 0.9).sin(), 1.5 * (t * 2.0).sin()),
			Tick::Chute { chute, steps, q } => {
				// si chiude da quando la cassa tocca terra; una cassa che riparte ce l'ha di nuovo aperto
				let landed = matches!(w.o[i].kind, crate::data::Kind::Acme { landed: true, .. });
				*q = if landed { (*q + dt / CHUTE_TIME).min(1.0) } else { 0.0 };
				let k = &mut n[*chute];
				k.on = *q < 1.0;
				k.mesh = Some(steps[(*q * CHUTE_STEPS as f32).round() as usize]);
				// finché scende, e finché il paracadute non si è chiuso, passa davanti a tutto
				self.front = *q < 1.0;
				let swing = (1.0 - *q * 8.0).max(0.0);
				n[0].rot = n[0].rot * Q::rot_z(3.0 * swing * (t * 1.3 + w.o[i].pos.x).sin());
			}
			Tick::Boom { bits, unit } => for (i, &k) in bits.iter().enumerate() {
				let d = Q::euler(i as f32 * 57.0, i as f32 * 101.0, 0.0) * V3::RIGHT;
				n[k].pos = d * (*unit * (0.12 + 0.14 * f));
				n[k].scale = V3::all(*unit * (0.2 - 0.045 * f).max(0.04));
			},
		}
	}
}

pub fn thread(sh: &mut Shapes, n: i32) -> usize {
	sh.get(&format!("tela{n}"), |k| {
		k.paint(0x3A3947);
		for i in 0..n {
			let (a, y) = (if i % 2 == 0 { -0.16 } else { 0.16 }, i as f32 * 0.5);
			k.limb(p(a, y, 0.0), p(-a, y + 0.5, 0.0), 0.055, 0.055, 5.0);
		}
	})
}

pub fn shown(w: &World, i: usize) -> bool {
	let o = &w.o[i];
	let mut up = Some(i);
	while let Some(k) = up { if !w.o[k].alive || !w.o[k].active { return false; } up = w.o[k].parent; }
	o.spr.as_ref().is_some_and(|s| s.on)
}
