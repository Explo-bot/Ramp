//! Vettori, rotazioni e matrici. Stesse convenzioni del gioco Unity: assi sinistrorsi, z verso il fondo.
use std::ops::*;

pub const DEG: f32 = std::f32::consts::PI / 180.0;
pub const PI: f32 = std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

pub const fn v2(x: f32, y: f32) -> V2 { V2 { x, y } }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }

macro_rules! ops {
	($t:ident, $($f:ident),+) => {
		impl Add for $t { type Output = $t; fn add(self, o: $t) -> $t { $t { $($f: self.$f + o.$f),+ } } }
		impl Sub for $t { type Output = $t; fn sub(self, o: $t) -> $t { $t { $($f: self.$f - o.$f),+ } } }
		impl Mul<f32> for $t { type Output = $t; fn mul(self, k: f32) -> $t { $t { $($f: self.$f * k),+ } } }
		impl Neg for $t { type Output = $t; fn neg(self) -> $t { $t { $($f: -self.$f),+ } } }
		impl AddAssign for $t { fn add_assign(&mut self, o: $t) { *self = *self + o; } }
		impl SubAssign for $t { fn sub_assign(&mut self, o: $t) { *self = *self - o; } }
		impl $t {
			pub fn dot(self, o: $t) -> f32 { 0.0 $(+ self.$f * o.$f)+ }
			pub fn len(self) -> f32 { self.dot(self).sqrt() }
			pub fn norm(self) -> $t { let l = self.len(); if l < 1e-12 { self } else { self * (1.0 / l) } }
			pub fn lerp(self, o: $t, t: f32) -> $t { self + (o - self) * t.clamp(0.0, 1.0) }
			pub fn mul_each(self, o: $t) -> $t { $t { $($f: self.$f * o.$f),+ } }
		}
	};
}
ops!(V2, x, y);
ops!(V3, x, y, z);

impl V3 {
	pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
	pub const ONE: V3 = v3(1.0, 1.0, 1.0);
	pub const UP: V3 = v3(0.0, 1.0, 0.0);
	pub const RIGHT: V3 = v3(1.0, 0.0, 0.0);
	pub const FORWARD: V3 = v3(0.0, 0.0, 1.0);
	pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
	pub fn all(k: f32) -> V3 { v3(k, k, k) }
}

impl Q {
	pub const ID: Q = Q { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
	pub fn axis(a: V3, deg: f32) -> Q {
		let (s, c) = (deg * DEG * 0.5).sin_cos();
		Q { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
	}
	/// Angoli in gradi applicati nell'ordine z, x, y.
	pub fn euler(x: f32, y: f32, z: f32) -> Q { Q::axis(V3::UP, y) * Q::axis(V3::RIGHT, x) * Q::axis(V3::FORWARD, z) }
	pub fn rot_z(z: f32) -> Q { Q::axis(V3::FORWARD, z) }
	pub fn rot_y(y: f32) -> Q { Q::axis(V3::UP, y) }
	pub fn conj(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
	pub fn from_to(a: V3, b: V3) -> Q {
		let (a, b) = (a.norm(), b.norm());
		let d = a.dot(b);
		if d > 0.999999 { return Q::ID; }
		if d < -0.999999 {
			let mut k = V3::RIGHT.cross(a);
			if k.len() < 1e-4 { k = V3::UP.cross(a); }
			return Q::axis(k.norm(), 180.0);
		}
		let c = a.cross(b);
		let q = Q { x: c.x, y: c.y, z: c.z, w: 1.0 + d };
		let l = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
		Q { x: q.x / l, y: q.y / l, z: q.z / l, w: q.w / l }
	}
}
impl Mul<Q> for Q {
	type Output = Q;
	fn mul(self, r: Q) -> Q {
		let l = self;
		Q {
			x: l.w * r.x + l.x * r.w + l.y * r.z - l.z * r.y,
			y: l.w * r.y + l.y * r.w + l.z * r.x - l.x * r.z,
			z: l.w * r.z + l.z * r.w + l.x * r.y - l.y * r.x,
			w: l.w * r.w - l.x * r.x - l.y * r.y - l.z * r.z,
		}
	}
}
impl Mul<V3> for Q {
	type Output = V3;
	fn mul(self, v: V3) -> V3 {
		let u = v3(self.x, self.y, self.z);
		let t = u.cross(v) * 2.0;
		v + t * self.w + u.cross(t)
	}
}

/// Matrice 4x4 per colonne.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct M4(pub [f32; 16]);
impl M4 {
	pub const ID: M4 = M4([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
	pub fn trs(p: V3, r: Q, s: V3) -> M4 {
		let (a, b, c) = (r * v3(s.x, 0., 0.), r * v3(0., s.y, 0.), r * v3(0., 0., s.z));
		M4([a.x, a.y, a.z, 0., b.x, b.y, b.z, 0., c.x, c.y, c.z, 0., p.x, p.y, p.z, 1.])
	}
	pub fn point(&self, p: V3) -> V3 {
		let m = &self.0;
		v3(m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12], m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13], m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14])
	}
	pub fn vec(&self, p: V3) -> V3 {
		let m = &self.0;
		v3(m[0] * p.x + m[4] * p.y + m[8] * p.z, m[1] * p.x + m[5] * p.y + m[9] * p.z, m[2] * p.x + m[6] * p.y + m[10] * p.z)
	}
	fn col(&self, i: usize) -> V3 { v3(self.0[i * 4], self.0[i * 4 + 1], self.0[i * 4 + 2]) }
	pub fn det(&self) -> f32 { self.col(0).cross(self.col(1)).dot(self.col(2)) }
	/// Matrice per le normali (cofattori: va bene a meno della lunghezza).
	pub fn cofactor(&self) -> [V3; 3] {
		let (a, b, c) = (self.col(0), self.col(1), self.col(2));
		let k = if self.det() < 0.0 { -1.0 } else { 1.0 };
		[b.cross(c) * k, c.cross(a) * k, a.cross(b) * k]
	}
	pub fn max_scale(&self) -> f32 { self.col(0).len().max(self.col(1).len()).max(self.col(2).len()) }
}
impl Mul for M4 {
	type Output = M4;
	fn mul(self, o: M4) -> M4 {
		let mut r = [0f32; 16];
		for c in 0..4 {
			for l in 0..4 {
				r[c * 4 + l] = (0..4).map(|k| self.0[k * 4 + l] * o.0[c * 4 + k]).sum();
			}
		}
		M4(r)
	}
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t.clamp(0.0, 1.0) }
pub fn toward(a: f32, b: f32, d: f32) -> f32 { if (b - a).abs() <= d { b } else { a + (b - a).signum() * d } }
/// Come Mathf.Sign: vale 1 anche per lo zero.
pub fn sign(a: f32) -> f32 { if a >= 0.0 { 1.0 } else { -1.0 } }
/// Come Mathf.RoundToInt: le metà vanno al numero pari.
pub fn round_even(a: f32) -> f32 { a.round_ties_even() }

/// Colore da 0 a 1; negli oggetti 3D l'alfa vale 1 - lucentezza.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Col4 { Col4 { r, g, b, a } }
pub const WHITE: Col4 = rgba(1., 1., 1., 1.);
pub fn hex(h: u32) -> Col4 { gloss(h, 0.0) }
pub fn gloss(h: u32, g: f32) -> Col4 { rgba((h >> 16 & 255) as f32 / 255., (h >> 8 & 255) as f32 / 255., (h & 255) as f32 / 255., 1. - g) }
impl Col4 {
	pub fn scaled(self, k: f32) -> Col4 { rgba(self.r * k, self.g * k, self.b * k, self.a) }
	pub fn lerp(self, o: Col4, t: f32) -> Col4 { rgba(lerp(self.r, o.r, t), lerp(self.g, o.g, t), lerp(self.b, o.b, t), lerp(self.a, o.a, t)) }
	pub fn alpha(self, a: f32) -> Col4 { rgba(self.r, self.g, self.b, a) }
	pub fn bytes(self) -> [u8; 4] { [self.r, self.g, self.b, self.a].map(|c| (c.clamp(0., 1.) * 255.0 + 0.5) as u8) }
}

/// Il generatore di System.Random: con lo stesso seme lo scenario nasce identico a quello della versione Unity.
pub struct Seeded { s: [i32; 56], a: usize, b: usize }
impl Seeded {
	pub fn new(seed: i32) -> Seeded {
		let mut s = [0i32; 56];
		let mut mj = 161803398 - seed.wrapping_abs();
		s[55] = mj;
		let mut mk = 1i32;
		for i in 1..55 {
			let ii = 21 * i % 55;
			s[ii] = mk;
			mk = mj.wrapping_sub(mk);
			if mk < 0 { mk = mk.wrapping_add(i32::MAX); }
			mj = s[ii];
		}
		for _ in 1..5 {
			for i in 1..56 {
				s[i] = s[i].wrapping_sub(s[1 + (i + 30) % 55]);
				if s[i] < 0 { s[i] = s[i].wrapping_add(i32::MAX); }
			}
		}
		Seeded { s, a: 0, b: 21 }
	}
	pub fn unit(&mut self) -> f32 {
		self.a = if self.a + 1 >= 56 { 1 } else { self.a + 1 };
		self.b = if self.b + 1 >= 56 { 1 } else { self.b + 1 };
		let mut r = self.s[self.a].wrapping_sub(self.s[self.b]);
		if r == i32::MAX { r -= 1; }
		if r < 0 { r = r.wrapping_add(i32::MAX); }
		self.s[self.a] = r;
		(r as f64 * (1.0 / i32::MAX as f64)) as f32
	}
	pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.unit() }
	pub fn below(&mut self, n: f32) -> f32 { (self.unit() * n).floor().min(n - 1.0) }
}

/// Caso del gioco (non deve ripetersi uguale).
pub struct Rng(pub u64);
impl Rng {
	pub fn unit(&mut self) -> f32 {
		self.0 ^= self.0 << 13;
		self.0 ^= self.0 >> 7;
		self.0 ^= self.0 << 17;
		(self.0 >> 40) as f32 / (1u64 << 24) as f32
	}
	pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.unit() }
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn seeded_like_dotnet() {
		// new System.Random(0).NextDouble() vale 0.7262432699679598
		assert!((Seeded::new(0).unit() - 0.72624326).abs() < 1e-6);
	}
	#[test]
	fn euler_order() {
		let v = Q::euler(0.0, 90.0, 0.0) * V3::RIGHT; // in Unity +x va a -z
		assert!((v - v3(0.0, 0.0, -1.0)).len() < 1e-5);
		let v = Q::euler(90.0, 0.0, 0.0) * V3::UP;
		assert!((v - V3::FORWARD).len() < 1e-5);
	}
}
