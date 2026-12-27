//! Il passo: il piede che poggia resta fermo sul terreno mentre il corpo gli passa sopra, l'altro si stacca, si alza e va avanti.
//! Vale per John, Jack, Mr ROB, le persone e le bestie dei quadri.
use std::f32::consts::PI;

/// Un modo di camminare: quanto è lungo l'appoggio, che parte del ciclo dura, quanto si alza il piede.
#[derive(Clone, Copy)]
pub struct Gait { pub reach: f32, pub down: f32, pub lift: f32 }
impl Gait {
	/// La strada che si fa in un ciclo intero, cioè in due passi.
	pub fn cycle(&self) -> f32 { self.reach / self.down }
	/// Dov'è la caviglia rispetto a quando si sta fermi, e quanto è inclinata la suola (gradi, positivo = punta in su).
	pub fn foot(&self, u: f32) -> (f32, f32, f32) {
		let u = u.rem_euclid(1.0);
		let r = self.reach;
		if u < self.down {
			let q = u / self.down;
			// tacco, pianta, punta
			let pitch = if q < 0.2 { 16.0 * (1.0 - q / 0.2) } else if q > 0.72 { -34.0 * ((q - 0.72) / 0.28).powi(2) } else { 0.0 };
			(r * (0.5 - q), 0.0, pitch)
		} else {
			let q = (u - self.down) / (1.0 - self.down);
			let m = -r * (1.0 - self.down) / self.down; // parte e arriva con la velocità del terreno
			let (q2, q3) = (q * q, q * q * q);
			let x = (2.0 * q3 - 3.0 * q2 + 1.0) * (-r / 2.0) + (q3 - 2.0 * q2 + q) * m + (3.0 * q2 - 2.0 * q3) * (r / 2.0) + (q3 - q2) * m;
			(x, self.lift * (PI * q).sin().powf(0.8), -34.0 * (1.0 - q).powi(2) + 16.0 * q2)
		}
	}
}
/// Anca e ginocchio (gradi) perché la caviglia arrivi in (x, -down) rispetto all'anca. Il ginocchio piega in avanti, `back` lo piega all'indietro.
pub fn bend(x: f32, down: f32, l1: f32, l2: f32, back: bool) -> (f32, f32) {
	let r = (x * x + down * down).sqrt().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.9995);
	let a = ((l1 * l1 + r * r - l2 * l2) / (2.0 * l1 * r)).clamp(-1.0, 1.0).acos();
	let k = PI - ((l1 * l1 + l2 * l2 - r * r) / (2.0 * l1 * l2)).clamp(-1.0, 1.0).acos();
	let s = if back { -1.0 } else { 1.0 };
	((x.atan2(down) + s * a).to_degrees(), -s * k.to_degrees())
}
/// Quanto deve abbassarsi il bacino perché la gamba arrivi agli estremi del passo.
pub fn drop(reach: f32, h: f32, l1: f32, l2: f32) -> f32 { let l = (l1 + l2) * 0.995; (h - (l * l - reach * reach * 0.2).max(0.0).sqrt()).max(0.0) }
