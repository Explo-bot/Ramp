//! Fisica 2D del gioco. Tutte le forme sono rettangoli dritti, quindi basta poco: si ripetono i conti
//! di Box2D (contatti, urti senza rimbalzo, correzione delle sovrapposizioni) con le stesse costanti.
use crate::data::*;
use crate::math::*;
use crate::world::World;

pub const STEP: f32 = 0.04;
const G: f32 = -9.81;
const SKIN: f32 = 0.02; // somma dei bordi di due rettangoli
const SLOP: f32 = 0.005;
const PUSH: f32 = 0.2;
const MAX_PUSH: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub c: V2, pub h: V2 }
impl Rect {
	pub fn has(&self, p: V2) -> bool { (p.x - self.c.x).abs() <= self.h.x && (p.y - self.c.y).abs() <= self.h.y }
	/// Distanze sui due assi: negative se c'è sovrapposizione.
	pub fn gap(&self, o: &Rect) -> V2 { v2((o.c.x - self.c.x).abs() - self.h.x - o.h.x, (o.c.y - self.c.y).abs() - self.h.y - o.h.y) }
	pub fn touches(&self, o: &Rect) -> bool { let g = self.gap(o); g.x.max(g.y) < SKIN }
}

pub fn shape(o: &Obj, h: &Hit) -> Rect {
	let (mut off, mut half) = (h.off.mul_each(o.scale), v2((h.size.x * o.scale.x).abs() * 0.5, (h.size.y * o.scale.y).abs() * 0.5));
	match (o.rot / 90.0).round() as i32 & 3 {
		1 => { off = v2(-off.y, off.x); half = v2(half.y, half.x); }
		2 => off = -off,
		3 => { off = v2(off.y, -off.x); half = v2(half.y, half.x); }
		_ => {}
	}
	Rect { c: o.pos + off, h: half }
}

struct Contact { a: usize, b: usize, n: V2 } // n va da b verso a
#[derive(Clone, Copy)]
struct Solid { obj: usize, hit: usize, layer: u8, body: Option<usize> }

impl World {
	pub fn ignored(&self, a: u8, b: u8) -> bool { self.masks[a as usize] >> b & 1 != 0 }
	pub fn ignore(&mut self, a: u8, b: u8, on: bool) {
		for (a, b) in [(a, b), (b, a)] {
			if on { self.masks[a as usize] |= 1 << b; } else { self.masks[a as usize] &= !(1 << b); }
		}
	}
	/// Corpo che muove l'oggetto: il suo o quello di chi lo contiene.
	pub fn carrier(&self, mut i: usize) -> Option<usize> {
		loop {
			if self.o[i].body.is_some() { return Some(i); }
			i = self.o[i].parent?;
		}
	}
	pub fn point_hits(&self, p: V2, layers: u32) -> bool {
		self.shapes(layers).any(|(_, _, r)| r.has(p))
	}
	pub fn area_hits(&self, a: V2, b: V2, layers: u32) -> bool {
		let area = Rect { c: (a + b) * 0.5, h: v2((b.x - a.x).abs() * 0.5, (b.y - a.y).abs() * 0.5) };
		self.shapes(layers).any(|(_, _, r)| { let g = r.gap(&area); g.x.max(g.y) <= SLOP })
	}
	fn shapes(&self, layers: u32) -> impl Iterator<Item = (usize, usize, Rect)> + '_ {
		self.o.iter().enumerate().filter(move |(_, o)| o.alive && o.active && !o.hits.is_empty() && layers >> o.layer & 1 != 0)
			.flat_map(|(i, o)| o.hits.iter().enumerate().filter(|(_, h)| h.on).map(move |(k, h)| (i, k, shape(o, h))))
	}

	/// Forma attuale (gli oggetti si spostano durante il passo).
	fn rect(&self, s: &Solid) -> Rect { let o = &self.o[s.obj]; shape(o, &o.hits[s.hit]) }

	pub fn step_physics(&mut self) {
		let dt = STEP;
		for o in self.o.iter_mut().filter(|o| o.alive && o.active) {
			if let Some(b) = &mut o.body {
				if b.dynamic { b.vel += (v2(0.0, G * b.gravity) + b.force) * dt; }
				b.force = V2::default();
			}
		}
		let solids: Vec<Solid> = self.o.iter().enumerate().filter(|(_, o)| o.alive && o.active)
			.flat_map(|(i, o)| o.hits.iter().enumerate().filter(|(_, h)| h.on && !h.trigger).map(move |(k, _)| (i, k, o.layer)))
			.map(|(obj, hit, layer)| Solid { obj, hit, layer, body: self.carrier(obj) }).collect();
		let dynamic = |w: &World, b: Option<usize>| b.is_some_and(|c| w.o[c].body.is_some_and(|b| b.dynamic));
		let movers: Vec<usize> = (0..self.o.len()).filter(|&i| self.o[i].alive && self.o[i].active && dynamic(self, Some(i)) && self.o[i].body.is_some()).collect();
		let mine: Vec<Solid> = solids.iter().filter(|s| dynamic(self, s.body)).copied().collect();

		// contatti già presenti
		let mut contacts: Vec<Contact> = Vec::new();
		for a in &mine {
			let ra = self.rect(a);
			for b in &solids {
				if b.body == a.body || self.ignored(a.layer, b.layer) || (b.obj < a.obj && dynamic(self, b.body)) { continue; }
				if let Some(n) = normal(&ra, &self.rect(b)) { contacts.push(Contact { a: a.body.unwrap(), b: b.body.unwrap_or(b.obj), n }); }
			}
		}
		for _ in 0..8 { for c in &contacts { self.stop(c); } }

		// spostamento, fermandosi al primo ostacolo
		for &i in &movers {
			let mut left = 1.0f32;
			for _ in 0..4 {
				let d = self.o[i].body.unwrap().vel * (dt * left);
				if d.dot(d) < 1e-12 { break; }
				let mut first: Option<(f32, V2)> = None;
				for a in mine.iter().filter(|s| s.body == Some(i)) {
					let ra = self.rect(a);
					for b in &solids {
						if b.body == Some(i) || self.ignored(a.layer, b.layer) { continue; }
						if let Some((t, n)) = sweep(&ra, d, &self.rect(b)) { if first.is_none_or(|f| t < f.0) { first = Some((t, n)); } }
					}
				}
				match first {
					None => { self.shift(i, d); break; }
					Some((t, n)) => {
						self.shift(i, d * t);
						left *= 1.0 - t;
						let b = self.o[i].body.as_mut().unwrap();
						let vn = b.vel.dot(n);
						if vn < 0.0 { b.vel -= n * vn; }
					}
				}
			}
		}
		for i in 0..self.o.len() {
			let o = &self.o[i];
			if let (true, true, Some(b)) = (o.alive, o.active, &o.body) { if !b.dynamic && b.vel != V2::default() { let d = b.vel * dt; self.shift(i, d); } }
		}

		// chi è rimasto dentro a qualcosa viene spinto fuori un poco alla volta
		for _ in 0..3 {
			for a in &mine {
				for b in &solids {
					if b.body == a.body || self.ignored(a.layer, b.layer) { continue; }
					let (ra, rb) = (self.rect(a), self.rect(b));
					let Some(n) = normal(&ra, &rb) else { continue };
					let g = ra.gap(&rb);
					let push = (-PUSH * (g.x.max(g.y) - SKIN + SLOP)).clamp(0.0, MAX_PUSH);
					if push > 0.0 { self.shift(a.body.unwrap(), n * if dynamic(self, b.body) { push * 0.5 } else { push }); }
				}
			}
		}
		self.triggers();
	}
	fn stop(&mut self, c: &Contact) {
		let of = |w: &World, i: usize| w.o[i].body.map_or((V2::default(), 0.0), |b| (b.vel, if b.dynamic { 1.0 } else { 0.0 }));
		let ((va, ma), (vb, mb)) = (of(self, c.a), of(self, c.b));
		let vn = (va - vb).dot(c.n);
		if vn >= 0.0 { return; }
		let j = -vn / (ma + mb);
		if ma > 0.0 { self.o[c.a].body.as_mut().unwrap().vel += c.n * j; }
		if mb > 0.0 { self.o[c.b].body.as_mut().unwrap().vel -= c.n * j; }
	}

	/// Avvisa gli oggetti che cominciano o smettono di toccarsi (almeno uno dei due deve essere un'area sensibile).
	fn triggers(&mut self) {
		let all: Vec<(usize, u8, Rect, Option<usize>, bool)> = self.o.iter().enumerate().filter(|(_, o)| o.alive && o.active)
			.flat_map(|(i, o)| o.hits.iter().filter(|h| h.on).map(move |h| (i, h, o)))
			.map(|(i, h, o)| (i, o.layer, shape(o, h), self.carrier(i), h.trigger)).collect();
		let mut now: Vec<(u32, u32)> = Vec::new();
		for (k, a) in all.iter().enumerate() {
			if a.3.is_none() { continue; }
			for (l, b) in all.iter().enumerate() {
				if (b.3.is_some() && l <= k) || a.3 == b.3 || !(a.4 || b.4) || self.ignored(a.1, b.1) || !a.2.touches(&b.2) { continue; }
				let (x, y) = (self.o[a.0].uid, self.o[b.0].uid);
				let pair = (x.min(y), x.max(y));
				if !now.contains(&pair) { now.push(pair); }
			}
		}
		let old = std::mem::replace(&mut self.touching, now.clone());
		for p in old.iter().filter(|p| !now.contains(p)) { self.notify(*p, false); }
		for p in now.iter().filter(|p| !old.contains(p)) { self.notify(*p, true); }
	}
	fn notify(&mut self, p: (u32, u32), enter: bool) {
		let find = |w: &World, u: u32| w.o.iter().position(|o| o.uid == u && o.alive);
		for (a, b) in [(p.0, p.1), (p.1, p.0)] {
			if let (Some(a), Some(b)) = (find(self, a), find(self, b)) { if enter { self.on_enter(a, b); } else { self.on_exit(a, b); } }
		}
	}
}

/// Direzione in cui "a" si stacca da "b", se si toccano.
fn normal(a: &Rect, b: &Rect) -> Option<V2> {
	let g = a.gap(b);
	if g.x.max(g.y) >= SKIN { return None; }
	if g.y >= g.x {
		if g.x > -1e-3 { return None; } // solo spigolo contro spigolo
		Some(v2(0.0, sign(a.c.y - b.c.y)))
	} else {
		if g.y > -1e-3 { return None; }
		Some(v2(sign(a.c.x - b.c.x), 0.0))
	}
}

/// Istante (0-1) in cui "a", spostandosi di "d", tocca "b", e direzione dell'urto.
fn sweep(a: &Rect, d: V2, b: &Rect) -> Option<(f32, V2)> {
	let g = a.gap(b);
	if g.x.max(g.y) < SKIN { return None; } // già a contatto: ci pensa la velocità
	let axis = |c: f32, bc: f32, h: f32, d: f32| {
		if d.abs() < 1e-9 { return if (c - bc).abs() < h - 1e-3 { (f32::NEG_INFINITY, f32::INFINITY) } else { (f32::INFINITY, f32::NEG_INFINITY) }; }
		let (t0, t1) = ((bc - h - c) / d, (bc + h - c) / d);
		(t0.min(t1), t0.max(t1))
	};
	let x = axis(a.c.x, b.c.x, a.h.x + b.h.x + SLOP, d.x);
	let y = axis(a.c.y, b.c.y, a.h.y + b.h.y + SLOP, d.y);
	let (t0, t1) = (x.0.max(y.0), x.1.min(y.1));
	if t0 >= t1 || !(0.0..=1.0).contains(&t0) { return None; }
	Some((t0, if x.0 > y.0 { v2(-sign(d.x), 0.0) } else { v2(0.0, -sign(d.y)) }))
}
