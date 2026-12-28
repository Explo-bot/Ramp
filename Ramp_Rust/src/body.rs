//! Personaggi articolati (John, Jack, Mr ROB). Il corpo guarda verso +x; la posa dipende dal
//! fotogramma dell'animazione originale e viene raggiunta con un movimento morbido.
use crate::math::*;
use crate::meshkit::*;
use crate::model::*;
use crate::gait::{self, Gait};
use crate::props;
use crate::world::World;

#[derive(Clone, Copy, PartialEq)]
pub enum Who { John, Jack, Rob }

/// Angoli in gradi. Gambe e braccia: positivo = in avanti; spread = di lato.
#[derive(Clone, Copy, Default)]
struct Pose { hip_a: f32, knee_a: f32, hip_b: f32, knee_b: f32, foot_a: f32, foot_b: f32, twist: f32, arm_a: f32, elbow_a: f32, arm_b: f32, elbow_b: f32, spread_arms: f32, spread_legs: f32, lean: f32, nod: f32, yaw: f32, lie: f32, lift: f32, grounded: bool }
impl Pose {
	fn lerp(a: Pose, b: Pose, t: f32) -> Pose {
		macro_rules! mix { ($($f:ident)+) => { Pose { $($f: lerp(a.$f, b.$f, t),)+ yaw: lerp(a.yaw, b.yaw, t * 0.7), grounded: b.grounded } } }
		mix!(hip_a knee_a hip_b knee_b foot_a foot_b twist arm_a elbow_a arm_b elbow_b spread_arms spread_legs lean nod lie lift)
	}
}

/// Gli snodi e le cose che compaiono solo quando servono.
struct Joints { body: usize, hips: usize, chest: usize, head: usize, feet: [usize; 2], lids: usize, a: (usize, usize, usize, usize), b: (usize, usize, usize, usize), smile: usize, sad: usize, stars: usize, mug: usize, balloon: usize, brolly: usize, remote: usize, paper: usize, hands: [usize; 2], bubble: usize, words: usize, pompon: usize, can: usize, smoke: usize, goal: usize, foam: usize, drink: Drink }
/// Quello che si beve: snodo del recipiente, liquido che cala, gocce.
#[derive(Clone, Copy)]
struct Drink { cup: usize, liquid: usize, froth: usize, drops: usize }

pub struct Body { who: Who, hip_y: f32, thigh: f32, shin: f32, foot: f32, floor: f32, j: Joints, pose: Pose, started: bool, clock: f32, jumping: bool, sip: f32, foamy: f32, last: V2, gait: f32, sync: f32 }

/// Metà larghezza e altezza della scritta nel fumetto.
pub const TEXT: (f32, f32) = (2.0, 0.86);

fn smile_arc() -> Vec<V3> { (0..7).map(|i| { let a = lerp(200.0, 340.0, i as f32 / 6.0) * DEG; p(0.0, 0.42 * a.sin() * 0.8, 0.42 * a.cos()) }).collect() }

/// Ingrandisce il fumetto tenendo ferma la punta.
fn balloon_size(n: &mut Node, tip: V3, k: f32) { n.scale = V3::all(k); n.pos = tip + p(1.5 * k, 1.9 * k, -0.6); }
fn speech(k: &mut MeshKit) { k.paint(0xFFFFFF).bx(p(0.0, 0.0, 0.3), p(4.4, 2.3, 0.5), 0.7, 4.0).cone(p(-0.9, -0.9, 0.3), p(-1.5, -1.9, 0.3), 0.35, 0.02, 10.0); }
fn drops(m: &mut Model, sh: &mut Shapes, chest: usize, color: i32) -> usize {
	let j = m.joint(chest, V3::ZERO);
	for _ in 0..DROPS { m.add(sh, &format!("goccia {color:x}"), j, V3::ZERO, Mat::Toon, |k| { k.shiny(color, 0.8).ell(V3::ZERO, p(0.13, 0.19, 0.13), 3.0); }); }
	j
}
const DROPS: usize = 5;
/// Dal gomito al polso, e come si tiene il foglio: posto davanti al petto e inclinazione.
const WRIST: f32 = 0.84;
const PAPER: (V3, f32) = (v3(1.62, 1.12, 0.0), -12.0);
/// Il polso di chi regge il foglio, visto dal foglio.
fn wrist(side: f32) -> V3 { p(-0.56, -0.42, side * 1.62) }
const MUG: f32 = 0.68;
const CAN: f32 = 0.56;
/// Durata della bevuta (secondi) di giocatore e robot.
const SIP: (f32, f32) = (4.0, 3.0);
fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

fn build_man(m: &mut Model, sh: &mut Shapes, john: bool) -> Joints {
	let n = if john { "John" } else { "Jack" };
	const HIP: f32 = -1.15;
	const THIGH: f32 = 1.05;
	const SHIN: f32 = 1.05;
	let (mut legs, mut feet, mut hands) = (vec![], vec![], vec![]);

	let suit = if john { 0x8FC3FF } else { 0xFFDF5C }; let dark = if john { 0x5E94DB } else { 0xDDB02E }; let skin = 0xFFD2A6; let hat = if john { 0xFF7480 } else { 0xA8EB3F }; let hat_dark = if john { 0xD94A5C } else { 0x7CC01E };
	let shoe = if john { 0x3F6FB5 } else { 0xC58A1B };

	let body = m.joint(ROOT, V3::ZERO);
	let hips = m.joint(body, p(0.0, HIP, 0.0));
	m.add(sh, &format!("{n} bacino"), hips, V3::ZERO, Mat::Toon, |k| { k.paint(suit).ell(p(0.0, 0.15, 0.0), p(0.98, 0.72, 1.02), 4.0); });
	let chest = m.joint(hips, p(0.0, 0.3, 0.0));
	m.add(sh, &format!("{n} petto"), chest, V3::ZERO, Mat::Toon, |k| { k.paint(suit)
		.lathe(&[v(0.0, -0.35), v(0.7, -0.3), v(1.08, 0.15), v(1.18, 0.75), v(1.08, 1.4), v(0.8, 1.95), v(0.42, 2.25), v(0.0, 2.32)], 22.0)
		.paint(dark).lathe(&[v(1.05, 0.02), v(1.18, 0.08), v(1.2, 0.2), v(1.12, 0.28)], 22.0)
		.shiny(0xFFE9A8, 0.6).bx(p(1.14, 0.15, 0.0), p(0.2, 0.34, 0.44), 0.06, 2.0)
		.paint(tone(suit, 0.86)).tube(&[p(1.17, 0.35, 0.16), p(1.16, 1.0, 0.16), p(0.96, 1.7, 0.16), p(0.6, 2.14, 0.12)], 0.03, 0.03, 4.0)
		// colletto rovesciato, tasca col bordo, bottoni
		.paint(dark).lathe(&[v(0.42, 2.12), v(0.66, 2.04), v(0.6, 2.28), v(0.4, 2.36)], 20.0);
		for z in [-1.0f32, 1.0] { k.limb(p(0.55, 2.16, z * 0.12), p(0.86, 1.84, z * 0.36), 0.15, 0.06, 6.0); }
		for y in [0.62, 1.05, 1.48] { k.on(lerp(1.17, 1.02, (y - 0.7) / 0.8), y, 0.0).shiny(dark, 0.6).ell(V3::ZERO, p(0.07, 0.12, 0.12), 3.0).paint(0xFFFFFF).ell(p(0.06, 0.03, -0.03), p(0.02, 0.03, 0.03), 1.0); }
		k.on(1.06, 1.42, -38.0).paint(tone(suit, 0.92)).bx(V3::ZERO, p(0.1, 0.5, 0.52), 0.06, 2.0).paint(dark).bx(p(0.03, 0.24, 0.0), p(0.1, 0.1, 0.56), 0.04, 1.0).shiny(if john { 0xE23B3B } else { 0x3F6FB5 }, 0.5).rod(p(0.05, 0.1, 0.12), p(0.05, 0.52, 0.12), 0.045, 6.0);
		k.on(0.0, 0.0, 0.0).origin().paint(tone(suit, 0.86)); for z in [-1.0f32, 1.0] { k.tube(&[p(0.1, 1.98, z * 0.78), p(0.62, 1.5, z * 0.86), p(0.86, 0.9, z * 0.78), p(0.88, 0.35, z * 0.72)], 0.028, 0.028, 4.0); } });

	for z in [-1.0f32, 1.0] {
		let hip = m.joint(hips, p(0.0, 0.0, z * 0.5));
		m.add(sh, &format!("{n} coscia"), hip, V3::ZERO, Mat::Toon, |k| { k.paint(suit).limb(V3::ZERO, p(0.0, -THIGH, 0.0), 0.56, 0.48, 12.0); });
		let knee = m.joint(hip, p(0.0, -THIGH, 0.0));
		m.add(sh, &format!("{n} gamba"), knee, V3::ZERO, Mat::Toon, |k| { k.paint(suit).limb(V3::ZERO, p(0.0, -SHIN + 0.24, 0.0), 0.48, 0.44, 14.0)
			.paint(dark).lathe(&[v(0.4, -SHIN + 0.06), v(0.52, -SHIN + 0.08), v(0.54, -SHIN + 0.34), v(0.47, -SHIN + 0.38)], 18.0); });
		// il piede ha la sua caviglia: la suola resta piatta sul terreno
		let foot = m.joint(knee, p(0.0, -SHIN, 0.0));
		m.add(sh, &format!("{n} scarpa"), foot, V3::ZERO, Mat::Toon, |k| { k.shiny(shoe, 0.4).ell(p(0.62, -0.26, 0.0), p(0.6, 0.36, 0.52), 5.0).bx(p(0.16, -0.24, 0.0), p(1.2, 0.56, 0.86), 0.28, 3.0).cone(p(0.0, -0.1, 0.0), p(-0.03, 0.16, 0.0), 0.45, 0.42, 16.0)
			.paint(0xF4F6FA).ell(p(0.62, -0.5, 0.0), p(0.68, 0.12, 0.57), 4.0).ell(p(0.02, -0.5, 0.0), p(0.6, 0.12, 0.5), 4.0).ell(p(1.02, -0.3, 0.0), p(0.24, 0.19, 0.34), 3.0)
			.paint(tone(shoe, 0.72)).ell(p(-0.42, -0.2, 0.0), p(0.12, 0.22, 0.26), 3.0).paint(0xFFFFFF);
			for i in to(0.0, 3.0) { k.tube(&[p(0.3 + i * 0.17, 0.0 - i * 0.05, -0.3), p(0.36 + i * 0.17, 0.09 - i * 0.05, 0.0), p(0.3 + i * 0.17, 0.0 - i * 0.05, 0.3)], 0.045, 0.045, 5.0); }
			for s in [-1.0f32, 1.0] { k.tube(&[p(0.26, 0.09, 0.0), p(0.2, 0.2, s * 0.16), p(0.28, 0.1, s * 0.3), p(0.26, 0.08, s * 0.05)], 0.035, 0.035, 4.0); } });
		feet.push(foot);

		let arm = m.joint(chest, p(0.0, 1.45, z * 0.98));
		m.add(sh, &format!("{n} braccio"), arm, V3::ZERO, Mat::Toon, |k| { k.paint(suit).limb(V3::ZERO, p(0.0, -0.95, 0.0), 0.44, 0.38, 12.0); });
		let elbow = m.joint(arm, p(0.0, -0.95, 0.0));
		m.add(sh, &format!("{n} mano"), elbow, V3::ZERO, Mat::Toon, |k| { k.paint(suit).limb(V3::ZERO, p(0.0, -0.66, 0.0), 0.38, 0.35, 14.0)
			.paint(dark).lathe(&[v(0.34, -0.92), v(0.42, -0.9), v(0.44, -0.68), v(0.37, -0.64)], 18.0).shiny(0xFFE9A8, 0.6).ball(0.3, -0.79, z * 0.32, 0.07, 2.0); });
		hands.push(m.add(sh, "mano aperta", elbow, p(0.0, -WRIST, 0.0), Mat::Toon, |k| crate::cast::hand(k, skin, z)));
		legs.push((hip, knee, arm, elbow));
	}

	// testa staccata dal corpo, come nei disegni
	let head = m.joint(chest, p(0.0, 3.62, 0.0));
	m.add(sh, &format!("{n} testa"), head, V3::ZERO, Mat::Toon, |k| {
		k.paint(skin).ell(V3::ZERO, p(1.16, 1.14, 1.12), 7.0).ell(p(0.22, -0.52, 0.0), p(0.88, 0.66, 0.84), 5.0);
		k.ell(p(1.18, -0.12, 0.0), p(0.25, 0.21, 0.21), 4.0); // naso con le narici
		for z in [-1.0f32, 1.0] { k.paint(skin).ell(p(1.08, -0.18, z * 0.16), p(0.15, 0.12, 0.11), 3.0).ell(p(-0.05, -0.1, z * 1.12), p(0.22, 0.31, 0.14), 4.0).paint(tone(skin, 0.82)).ell(p(0.02, -0.11, z * 1.23), p(0.11, 0.19, 0.05), 2.0); }
		// capelli che escono dal berretto
		k.paint(if john { 0x8A4B22 } else { 0x3A2A22 }); for z in [-1.0f32, 1.0] { k.limb(p(0.2, 0.4, z * 1.06), p(0.26, -0.05, z * 1.1), 0.14, 0.07, 6.0); } for i in upto(-3.0, 3.0) { let a = PI + i * 0.36; k.limb(p(1.08 * a.cos(), 0.42, 1.06 * a.sin()), p(1.14 * a.cos(), -0.12 + abs(i) * 0.06, 1.12 * a.sin()), 0.2, 0.08, 6.0); }
		k.paint(0xFFB59A).ell(p(0.88, -0.34, -0.62), p(0.12, 0.16, 0.2), 2.0).ell(p(0.88, -0.34, 0.62), p(0.12, 0.16, 0.2), 2.0);
		if john {
			k.paint(hat).lathe(&[v(1.2, 0.42), v(1.18, 0.72), v(1.0, 1.05), v(0.66, 1.27), v(0.25, 1.36), v(0.0, 1.37)], 24.0);
			k.paint(hat_dark).lathe(&[v(1.14, 0.34), v(1.25, 0.36), v(1.25, 0.55), v(1.17, 0.58)], 24.0).ball(0.0, 1.38, 0.0, 0.15, 2.0);
			k.bx(p(1.35, 0.44, 0.0), p(1.5, 0.13, 1.7), 0.5, 4.0);            // visiera
			// spicchi cuciti e stemma con la J
			for i in to(0.0, 6.0) { let a = (i + 0.5) * PI / 3.0; k.tube(&[p(1.19 * cos(a), 0.62, 1.19 * sin(a)), p(1.03 * cos(a), 1.04, 1.03 * sin(a)), p(0.66 * cos(a), 1.28, 0.66 * sin(a)), p(0.1 * cos(a), 1.385, 0.1 * sin(a))], 0.025, 0.025, 4.0); }
			k.paint(0xFFFFFF).att(p(1.06, 0.88, 0.0), Q::rot_z(26.0)).ell(V3::ZERO, p(0.08, 0.27, 0.27), 4.0).paint(hat_dark).tube(&[p(0.09, 0.16, 0.05), p(0.09, -0.08, 0.05), p(0.09, -0.15, -0.04), p(0.09, -0.07, -0.11)], 0.035, 0.035, 4.0).origin();
		}
		else {
			k.paint(hat).lathe(&[v(1.2, 0.42), v(1.16, 0.75), v(0.96, 1.12), v(0.6, 1.42), v(0.0, 1.55)], 24.0);
			k.paint(0xF4FFD9).lathe(&[v(1.1, 0.26), v(1.34, 0.32), v(1.38, 0.46), v(1.32, 0.62), v(1.12, 0.64)], 24.0);
			// pelliccia sul bordo e righe a maglia
			for i in to(0.0, 16.0) { let a = i * PI / 8.0; k.ell(p(1.32 * cos(a), 0.47, 1.32 * sin(a)), p(0.18, 0.2, 0.24), 2.0); }
			k.paint(hat_dark); for (r, y) in [(1.14f32, 0.8f32), (0.94, 1.14)] { k.lathe(&[v(r - 0.04, y - 0.05), v(r + 0.03, y), v(r - 0.06, y + 0.06)], 24.0); }
		}
	});
	m.add(sh, "occhi", head, V3::ZERO, Mat::Glow, |k| { // senza ombre: si leggono anche sotto la visiera
	for z in [-1.0f32, 1.0] {
			k.paint(0xFFFFFF).ell(p(0.96, 0.1, z * 0.4), p(0.24, 0.34, 0.3), 4.0)
				.paint(if john { 0x4A86D8 } else { 0x5D9B45 }).ell(p(1.14, 0.08, z * 0.37), p(0.07, 0.21, 0.16), 4.0)
				.paint(0x23273A).ell(p(1.17, 0.08, z * 0.365), p(0.06, 0.14, 0.1), 3.0)
				.paint(0xFFFFFF).ell(p(1.225, 0.15, z * 0.365 - 0.04), p(0.03, 0.05, 0.04), 2.0); } });
	// palpebre che si chiudono ogni tanto
	let lids = m.add(sh, "palpebre", head, V3::ZERO, Mat::Toon, |k| { let q: Vec<_> = [-1.0f32, 1.0].iter().map(|z| (p(0.96, 0.1, z * 0.4), 0.345, ink(skin, 0.0))).collect(); crate::toys::lids(k, &q); });
	let mut pompon = NONE;
	if !john {
		pompon = m.joint(head, p(-0.15, 1.3, 0.0));
		m.add(sh, &format!("{n} punta"), pompon, V3::ZERO, Mat::Toon, |k| { k.paint(hat).tube(&[p(0.0, 0.0, 0.0), p(-0.5, 0.32, 0.0), p(-1.0, 0.26, 0.0), p(-1.42, -0.08, 0.0)], 0.62, 0.2, 12.0)
			.paint(0xF4FFD9).ball(-1.62, -0.28, 0.0, 0.36, 3.0); });
	}
	let smile = m.add(sh, "sorriso", head, p(1.03, -0.28, 0.0), Mat::Toon, |k| { k.paint(0x8A3B32).tube(&smile_arc(), 0.055, 0.055, 6.0); });
	let sad = m.add(sh, "broncio", head, p(1.0, -0.58, 0.0), Mat::Toon, |k| { k.paint(0x8A3B32).ell(p(0.0, 0.0, 0.0), p(0.1, 0.24, 0.3), 3.0).paint(0xE0606A).ell(p(0.05, -0.1, 0.0), p(0.08, 0.1, 0.2), 2.0); });

	// cose che tiene in mano o attorno, visibili solo quando servono
	let mug = m.joint(chest, V3::ZERO);
	m.nodes[mug].scale = V3::ONE * MUG;
	m.add(sh, "boccale", mug, V3::ZERO, Mat::Toon, props::mug_empty);
	let liquid = m.add(sh, "birra nel boccale", mug, p(0.0, 1.05, 0.0), Mat::Toon, props::mug_beer);
	let froth = m.add(sh, "schiuma nel boccale", mug, V3::ZERO, Mat::Toon, props::mug_froth);
	let drops = drops(m, sh, chest, 0xF5B400);
	let foam = m.add(sh, "baffi di schiuma", head, p(1.08, -0.3, 0.0), Mat::Glow, |k| { k.paint(0xFFFDF3); for z in [-0.42f32, -0.2, 0.0, 0.2, 0.42] { k.ball(0.08 - z.abs() * 0.3, -z.abs() * 0.25, z, 0.2, 3.0); } });

	let balloon = m.joint(legs[0].3, p(0.0, -1.2, 0.0));
	m.add(sh, "palloncino in mano", balloon, V3::ZERO, Mat::Toon, |k| { props::balloon(k, 5.6, 3.9, 0.0); });

	let brolly = m.joint(legs[0].3, p(0.0, -1.2, 0.0));
	m.nodes[brolly].scale = V3::all(1.9);
	m.add(sh, "ombrello aperto", brolly, p(0.0, 1.1, 0.0), Mat::Toon, props::umbrella);

	let remote = m.joint(legs[0].3, p(0.15, -1.4, 0.55));
	m.nodes[remote].rot = euler(0.0, 0.0, 200.0);
	m.add(sh, "telecomando", remote, V3::ZERO, Mat::Toon, |k| { k.shiny(0x7A3B36, 0.3).bx(V3::ZERO, p(0.6, 1.1, 1.1), 0.14, 2.0)
		.paint(0x303038).rod(p(0.0, 0.5, 0.3), p(0.0, 2.1, 0.3), 0.05, 8.0).shiny(0xFF4040, 0.6).ball(0.0, 2.15, 0.3, 0.13, 2.0)
		.paint(0xFFD23F).ball(0.32, 0.2, -0.2, 0.15, 2.0).paint(0x55D6FF).ball(0.32, -0.2, 0.2, 0.15, 2.0); });

	// il foglio, con le mani che lo stringono ai bordi: pollice dalla parte di chi legge, le altre dita davanti
	let paper = m.joint(chest, PAPER.0);
	m.nodes[paper].rot = Q::rot_z(PAPER.1);
	m.add(sh, "mappa", paper, V3::ZERO, Mat::Toon, |k| {
		for z in [-1.0f32, 1.0] { k.at(0.0, 0.0, z * 0.74, 0.0, z * 7.0, 0.0).paint(0xFFFFFF).bx(V3::ZERO, p(0.05, 2.3, 1.5), 0.02, 2.0)
				.paint(0x8FA3C8).bx(p(0.05, 0.65, 0.0), p(0.05, 0.1, 1.0), 0.02, 2.0).bx(p(0.05, 0.3, 0.0), p(0.05, 0.1, 1.0), 0.02, 2.0).bx(p(0.05, -0.4, 0.0), p(0.05, 0.5, 0.8), 0.02, 2.0); }
		k.origin();
	});
	for z in [-1.0f32, 1.0] { m.add(sh, &format!("mano sul foglio {z}"), paper, V3::ZERO, Mat::Toon, |k| {
		// da dietro (y) e da fuori (x) verso il bordo del foglio, che passa a quota 0,54 fra pollice e dita
		let q = |x: f32, y: f32, up: f32| wrist(z) + p(y, up, -z * x);
		k.paint(skin).ell(q(0.0, 0.2, 0.0), p(0.32, 0.33, 0.24), 4.0);
		for i in to(0.0, 4.0) { let (h, l) = ((1.5 - i) * 0.17, if i == 0.0 || i == 3.0 { 0.86 } else { 1.0 }); k.tube(&[q(0.02, 0.3, h), q(0.02, 0.56, h), q(0.14, 0.69, h), q(0.36, 0.68, h), q(0.36 + 0.26 * l, 0.655, h)], 0.105, 0.085, 7.0); }
		k.tube(&[q(0.06, 0.12, 0.2), q(0.26, 0.3, 0.3), q(0.46, 0.41, 0.3), q(0.62, 0.42, 0.28)], 0.12, 0.09, 7.0);
	}); }

	let stars = m.joint(ROOT, p(0.0, -0.6, 0.0));
	for i in to(0.0, 3.0) { m.add(sh, "stellina", stars, euler(0.0, i * 120.0, 0.0) * p(1.9, 0.0, 0.0), Mat::Glow, |k| { props::star(k.paint(0xFFD21F), 0.55, 0.22); }); }

	let bubble = m.joint(ROOT, p(1.1, 6.1, -0.6));
	m.add(sh, "fumetto", bubble, V3::ZERO, Mat::Glow, speech);
	let words = m.add(sh, "parole", bubble, p(0.0, 0.0, -0.05), Mat::Text("?"), |k| { k.quad(-TEXT.0, -TEXT.1, TEXT.0, TEXT.1, 0.0, [0.0, 0.0, 1.0, 1.0]); });
	// il disegno delle istruzioni: un colore per ogni riga
	let goal = m.joint(bubble, p(-0.75, 0.0, -0.06));
	m.add(sh, "istruzioni cubi", goal, V3::ZERO, Mat::Glow, |k| {
		for (y, c) in [0x2A33F2, 0xFFE01A, 0xF51E1E].into_iter().enumerate() { for x in 0..3 { k.paint(c).bx(p((x as f32 - 1.0) * 0.62, (1.0 - y as f32) * 0.62, 0.0), p(0.56, 0.56, 0.1), 0.03, 2.0); } }
	});
	Joints { hips, feet: [feet[0], feet[1]], lids, goal, foam, drink: Drink { cup: mug, liquid, froth, drops }, body, chest, head, a: legs[0], b: legs[1], smile, sad, stars, mug, balloon, brolly, remote, paper, hands: [hands[0], hands[1]], bubble, words, pompon, can: NONE, smoke: NONE }
}

fn build_robot(m: &mut Model, sh: &mut Shapes) -> Joints {
	const HIP: f32 = -1.6;
	const THIGH: f32 = 1.65;
	const SHIN: f32 = 1.75;
	let (mut legs, mut feet) = (vec![], vec![]);

	let steel = 0xB9BEC9; let light = 0xE6E9F4; let black = 0x23252E; let mint = 0xBFF3DE;
	let body = m.joint(ROOT, V3::ZERO);
	let hips = m.joint(body, p(0.0, HIP, 0.0));
	m.add(sh, "rob bacino", hips, V3::ZERO, Mat::Toon, |k| { k.shiny(light, 0.6).lathe(&[v(0.0, -0.95), v(0.6, -0.85), v(1.35, -0.2), v(1.75, 0.65), v(0.0, 0.7)], 24.0); });
	let chest = m.joint(hips, p(0.0, 0.55, 0.0));
	m.add(sh, "rob petto", chest, V3::ZERO, Mat::Toon, |k| {
		k.shiny(steel, 0.7).lathe(&[v(1.45, 0.0), v(1.85, 0.7), v(2.0, 1.6), v(1.85, 2.6), v(1.4, 3.45), v(1.15, 3.6)], 26.0);
		k.shiny(light, 0.6).lathe(&[v(1.15, 3.5), v(1.3, 3.55), v(1.3, 3.85), v(1.0, 3.9)], 26.0);
		k.paint(black);
		for i in to(0.0, 14.0) { let a: f32 = i * PI * 2.0 / 14.0; k.ball(1.3 * cos(a), 3.7, 1.3 * sin(a), 0.09, 2.0); }
		k.paint(0x8D93A3).lathe(&[v(2.0, 1.5), v(2.06, 1.55), v(2.06, 1.7), v(2.0, 1.75)], 26.0);
		// sportello con le viti, manometro, sfiati, zaino, collo a soffietto
		k.on(1.98, 1.05, 0.0).shiny(light, 0.6).bx(V3::ZERO, p(0.16, 0.7, 1.3), 0.07, 2.0).paint(0x6E7686).bx(p(0.05, 0.0, 0.0), p(0.1, 0.52, 1.12), 0.04, 1.0).paint(0x3A3F4C); for y in [-0.16, 0.0, 0.16] { k.bx(p(0.11, y, 0.2), p(0.03, 0.06, 0.55), 0.01, 1.0); } k.paint(0xFFFFFF).ell(p(0.1, 0.0, -0.32), p(0.05, 0.2, 0.2), 3.0).paint(0xE23B3B).rod(p(0.16, 0.0, -0.32), p(0.16, 0.12, -0.24), 0.025, 4.0).origin();
		k.shiny(steel, 0.7).bx(p(-1.9, 1.9, 0.0), p(0.9, 1.9, 1.7), 0.25, 2.0).shiny(light, 0.6); for z in [-0.45f32, 0.45] { k.rod(p(-2.1, 2.7, z), p(-2.1, 3.4, z), 0.16, 9.0).paint(black).rod(p(-2.1, 3.38, z), p(-2.1, 3.44, z), 0.12, 9.0).shiny(light, 0.6); }
		k.paint(black); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.ball(1.9 * cos(a), 0.62, 1.9 * sin(a), 0.07, 2.0).ball(1.62 * cos(a), 3.05, 1.62 * sin(a), 0.06, 2.0); }
		k.shiny(0xFF4D4D, 0.9).ball(1.93, 2.3, -0.35, 0.17, 3.0).shiny(0xFFD23F, 0.9).ball(1.93, 2.3, 0.05, 0.17, 3.0).shiny(0x57E08A, 0.9).ball(1.93, 2.3, 0.45, 0.17, 3.0);
	});
	let head = m.joint(chest, p(0.0, 3.9, 0.0));
	m.add(sh, "rob testa", head, V3::ZERO, Mat::Toon, |k| {
		k.shiny(mint, 0.8).lathe(&[v(1.08, 0.0), v(1.06, 0.7), v(0.98, 1.35), v(0.78, 1.85), v(0.4, 2.18), v(0.0, 2.28)], 26.0);
		k.paint(black).bx(p(1.0, 0.58, 0.0), p(0.16, 0.5, 1.05), 0.06, 2.0).paint(0xF6F6FF);
		for i in upto(-2.0, 2.0) { k.bx(p(1.07, 0.58, i * 0.19), p(0.08, 0.34, 0.1), 0.03, 2.0); }
		k.shiny(steel, 0.7).ball(0.0, 0.95, -1.02, 0.22, 3.0).ball(0.0, 0.95, 1.02, 0.22, 3.0);
		// cerniera, viti, antenna con la spia
		k.lathe(&[v(1.05, 1.0), v(1.1, 1.03), v(1.05, 1.08)], 26.0); for z in [-1.0f32, 1.0] { k.cone(p(0.0, 0.95, z * 1.15), p(0.0, 0.95, z * 1.4), 0.17, 0.12, 6.0); }
		k.rod(p(-0.1, 2.2, 0.0), p(-0.25, 3.0, 0.0), 0.06, 6.0).shiny(0xFF4D4D, 0.9).ball(-0.27, 3.1, 0.0, 0.17, 3.0).paint(black); for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.ball(1.08 * cos(a), 0.12, 1.08 * sin(a), 0.055, 1.0); }
	});
	m.add(sh, "rob occhi", head, V3::ZERO, Mat::Glow, |k| { k.paint(0xFF2222).ball(0.93, 1.33, -0.38, 0.22, 3.0).ball(0.93, 1.33, 0.38, 0.22, 3.0); });
	for z in [-1.0f32, 1.0] {
		let hip = m.joint(hips, p(0.0, -0.1, z * 0.95));
		m.add(sh, "rob coscia", hip, V3::ZERO, Mat::Toon, |k| { k.shiny(light, 0.6).ball(0.0, 0.0, 0.0, 0.82, 4.0).shiny(steel, 0.6).ball(0.0, -1.15, 0.0, 0.62, 4.0); });
		let knee = m.joint(hip, p(0.0, -THIGH, 0.0));
		m.add(sh, "rob gamba", knee, V3::ZERO, Mat::Toon, |k| { k.shiny(steel, 0.7).ell(p(0.0, -0.72, 0.0), p(0.74, 1.0, 0.72), 5.0).shiny(light, 0.6).ell(p(0.42, -0.1, 0.0), p(0.36, 0.42, 0.44), 3.0).paint(0x8D93A3).lathe(&[v(0.7, -0.9), v(0.78, -0.82), v(0.7, -0.74)], 18.0).shiny(0xC9CEDA, 0.8).rod(p(-0.5, -0.35, 0.0), p(-0.4, -1.5, 0.0), 0.11, 8.0); });
		let foot = m.joint(knee, p(0.0, -SHIN, 0.0));
		m.add(sh, "rob piede", foot, V3::ZERO, Mat::Toon, |k| { k.shiny(steel, 0.6).ball(0.0, -0.05, 0.0, 0.42, 3.0).shiny(light, 0.6).cone(p(0.1, -0.8, 0.0), p(0.0, 0.0, 0.0), 0.95, 0.5, 20.0).bx(p(0.35, -0.75, 0.0), p(2.1, 0.42, 1.5), 0.2, 3.0).paint(0x3A3F4C).bx(p(0.35, -0.93, 0.0), p(2.0, 0.14, 1.42), 0.06, 1.0).paint(0x8D93A3); for z in [-0.45f32, 0.0, 0.45] { k.bx(p(1.36, -0.72, z), p(0.12, 0.26, 0.3), 0.05, 1.0); } });
		feet.push(foot);
		let arm = m.joint(chest, p(0.0, 2.75, z * 1.8));
		m.add(sh, "rob braccio", arm, V3::ZERO, Mat::Toon, |k| { k.shiny(light, 0.6).ell(p(0.0, -0.05, 0.0), p(0.75, 0.85, 0.7), 4.0).shiny(steel, 0.6).ball(0.0, -1.05, 0.0, 0.58, 4.0); });
		let elbow = m.joint(arm, p(0.0, -1.5, 0.0));
		m.add(sh, "rob mano", elbow, V3::ZERO, Mat::Toon, |k| {
			k.shiny(light, 0.6).ball(0.0, -0.4, 0.0, 0.6, 4.0).shiny(steel, 0.6).rod(p(0.0, -0.9, 0.0), p(0.0, -1.25, 0.0), 0.24, 10.0).paint(black);
			for c in [-1.0f32, 1.0] { k.tube(&[p(c * 0.12, -1.2, 0.0), p(c * 0.42, -1.45, 0.0), p(c * 0.4, -1.85, 0.0), p(c * 0.16, -2.1, 0.0)], 0.13, 0.07, 7.0); }
		});
		legs.push((hip, knee, arm, elbow));
	}
	let can = m.joint(chest, V3::ZERO);
	m.nodes[can].scale = V3::ONE * CAN;
	m.add(sh, "lattina in mano", can, V3::ZERO, Mat::Toon, props::can_plain);
	let smoke = m.joint(ROOT, p(0.0, -1.0, 0.0));
	for i in to(0.0, 9.0) { m.add(sh, "nuvoletta", smoke, V3::ZERO, Mat::Toon, |k| { k.paint(0xFFFFFF).ball(0.0, 0.0, 0.0, 1.0, 5.0); }); }
	let drops = drops(m, sh, chest, 0xE8842A);
	let bubble = m.joint(ROOT, p(2.4, 6.6, -0.6));
	m.add(sh, "fumetto", bubble, V3::ZERO, Mat::Glow, speech);
	let words = m.add(sh, "parole", bubble, p(0.0, 0.0, -0.05), Mat::Text("?"), |k| { k.quad(-TEXT.0, -TEXT.1, TEXT.0, TEXT.1, 0.0, [0.0, 0.0, 1.0, 1.0]); });
	Joints { hips, feet: [feet[0], feet[1]], lids: NONE, goal: NONE, foam: NONE, drink: Drink { cup: can, liquid: NONE, froth: NONE, drops }, body, chest, head, a: legs[0], b: legs[1], smile: NONE, sad: NONE, stars: NONE, mug: NONE, balloon: NONE, brolly: NONE, remote: NONE, paper: NONE, hands: [NONE; 2], bubble, words, pompon: NONE, can, smoke }
}

const STAND: Pose = Pose { foot_a: 0.0, foot_b: 0.0, twist: 0.0, hip_a: 4.0, knee_a: -6.0, hip_b: -4.0, knee_b: -4.0, arm_a: 6.0, elbow_a: 14.0, arm_b: 2.0, elbow_b: 14.0, spread_arms: 24.0, spread_legs: 7.0, lean: 0.0, nod: 0.0, yaw: 0.0, lie: 0.0, lift: 0.0, grounded: true };


/// Come corrono i due giocatori e come cammina il robot, in misure del modello.
const RUN: Gait = Gait { reach: 2.35, down: 0.4, lift: 0.95 };
const PLOD: Gait = Gait { reach: 2.3, down: 0.6, lift: 0.7 };

/// Due segmenti: spalla-gomito-polso, col gomito dalla parte di `pole`; se non ci arriva il braccio si allunga un po'.
fn reach(m: &mut Model, arm: (usize, usize, usize, usize), shoulder: V3, hand: V3, pole: V3, l1: f32, l2: f32) {
	let d = hand - shoulder;
	let far = d.len();
	let s = (far / ((l1 + l2) * 0.985)).max(1.0);
	let (l1, l2) = (l1 * s, l2 * s);
	let n = d.norm();
	let side = (pole - n * pole.dot(n)).norm();
	let c = ((l1 * l1 + far * far - l2 * l2) / (2.0 * l1 * far)).clamp(-1.0, 1.0);
	let e = n * (c * l1) + side * ((1.0 - c * c).sqrt() * l1);
	let down = p(0.0, -1.0, 0.0);
	let r1 = Q::from_to(down, e);
	(m.nodes[arm.2].pos, m.nodes[arm.2].rot) = (shoulder, r1);
	m.nodes[arm.3].pos = p(0.0, -l1, 0.0);
	m.nodes[arm.3].rot = r1.conj() * Q::from_to(down, d - e);
	m.nodes[arm.3].scale = p(1.0, s, 1.0);
}

impl Body {
	/// Il passo vero: ogni piede appoggiato sta fermo rispetto al terreno, l'altro gli passa davanti.
	fn stepping(&self, arms: f32, lean: f32) -> Pose {
		let g = if self.who == Who::Rob { PLOD } else { RUN };
		let high = self.thigh + self.shin;
		let down = high - gait::drop(g.reach, high * 0.97, self.thigh, self.shin) - high * 0.03;
		let leg = |u: f32| { let (x, y, tilt) = g.foot(u); let (a, b) = gait::bend(x, down - y, self.thigh, self.shin, false); (a, b, tilt - a - b) };
		let (a, b) = (leg(self.gait), leg(self.gait + 0.5));
		let c = (self.gait * PI * 2.0).cos();
		// fra un appoggio e l'altro c'è un attimo in cui si vola
		let air = if g.down < 0.5 { let q = (self.gait * 2.0).rem_euclid(1.0); 0.22 * ((q - g.down * 2.0) / (1.0 - g.down * 2.0)).clamp(0.0, 1.0).mul_add(PI, 0.0).sin() } else { 0.0 };
		Pose { hip_a: a.0, knee_a: a.1, foot_a: a.2, hip_b: b.0, knee_b: b.1, foot_b: b.2, arm_a: -arms * c - 6.0, elbow_a: 62.0 - 20.0 * c, arm_b: arms * c - 6.0, elbow_b: 62.0 + 20.0 * c, spread_arms: 12.0, spread_legs: 0.0, lean, nod: -lean * 0.7, twist: 1.0, lift: air + self.floor - (self.hip_y - down - self.foot), ..Pose::default() }
	}
	pub fn new(m: &mut Model, sh: &mut Shapes, who: Who) -> Body {
		let j = if who == Who::Rob { build_robot(m, sh) } else { build_man(m, sh, who == Who::John) };
		m.fades = who != Who::Rob;
		let (hip_y, thigh, shin, foot, floor) = if who == Who::Rob { (-1.6, 1.65, 1.75, 1.0, -6.0) } else { (-1.15, 1.05, 1.05, 0.62, -4.0) };
		Body { who, hip_y, thigh, shin, foot, floor, j, pose: Pose::default(), started: false, clock: 0.0, jumping: false, sip: -1.0, foamy: 0.0, last: V2::default(), gait: 0.0, sync: 0.0 }
	}
	/// In piedi e sorridente, per le icone.
	pub fn portrait(&mut self, m: &mut Model) {
		self.pose = Pose { yaw: 70.0, ..STAND };
		self.apply(m);
		let j = &self.j;
		for k in [j.lids, j.sad, j.stars, j.mug, j.balloon, j.brolly, j.remote, j.paper, j.bubble, j.foam, j.drink.drops] { m.nodes[k].on = false; }
	}
	/// I due piedi e se in questo momento poggiano.
	#[cfg(test)]
	pub fn soles(&self) -> [(usize, bool); 2] { let g = if self.who == Who::Rob { PLOD } else { RUN }; [0.0, 0.5].map(|q| (self.gait + q).fract()).map(|u| u > 0.03 && u < g.down - 0.03).into_iter().zip(self.j.feet).map(|(a, k)| (k, a)).collect::<Vec<_>>().try_into().unwrap() }
	fn target(&self, right: bool, sheet: &str, frame: u32) -> Pose {
		let (side, front) = if right { (24.0, 62.0) } else { (156.0, 118.0) };
		let pick = |a: f32, b: f32| if right { a } else { b };
		let mut p = Pose { yaw: front, ..STAND };
		if self.who == Who::Rob {
			match sheet {
				"ROB_walking" => { p = self.stepping(24.0, 0.0); p.elbow_a *= 0.5; p.elbow_b *= 0.5; p.spread_arms = 16.0; p.yaw = pick(26.0, 154.0); }
				"Drinking" => {
					p.yaw = pick(26.0, 154.0);
					let (up, _, gulp) = self.sipping();
					p.nod = up * (24.0 + 3.0 * gulp);
					p.lean = up * 7.0;
				}
				_ => if frame > 0 { p.spread_arms = if frame == 1 { 152.0 } else { 118.0 }; p.elbow_a = 6.0; p.elbow_b = 6.0; p.nod = 8.0; p.lift = if frame == 1 { 0.5 } else { 0.0 }; }
			}
			return p;
		}
		let (s1, s2) = ((self.clock * 2.2).sin(), (self.clock * 1.3).sin());
		let z = frame == 0;
		let or = |a: f32, b: f32| if z { a } else { b };
		match sheet {
			"Walking" => {
				if frame == 10 { return p; }
				if frame == 11 { 
					let (up, drunk, gulp) = self.sipping();
					p.yaw = side + pick(8.0, -8.0); // di profilo: si vede il boccale alla bocca
					p.arm_b = -18.0 * up; p.elbow_b = 30.0;
					p.nod = up * (14.0 + 22.0 * drunk + 3.0 * gulp);
					p.lean = up * (6.0 + 6.0 * drunk);
					return p;
				}
				if self.jumping || (frame >= 8 && self.who == Who::Jack) { // salto: gambe larghe, braccio avanti
					return Pose { hip_a: 78.0, knee_a: -38.0, hip_b: -46.0, knee_b: -34.0, arm_a: -58.0, elbow_a: 40.0, arm_b: 118.0, elbow_b: 28.0, spread_arms: 16.0, spread_legs: 4.0, lean: -14.0, nod: 12.0, yaw: side + pick(10.0, -10.0), ..Pose::default() };
				}
				p = self.stepping(48.0, -13.0);
				p.yaw = side;
			}
			"Climbing" | "Climbing_c" => {
				// mani e piedi si danno il cambio secondo la strada fatta sulla scala
				let q = 0.5 + 0.5 * (self.gait * PI * 2.0).sin().clamp(-0.8, 0.8) / 0.8;
				let u = |a: f32, b: f32| lerp(b, a, q);
				p = Pose { hip_a: u(78.0, 22.0), knee_a: u(-92.0, -30.0), hip_b: u(22.0, 78.0), knee_b: u(-30.0, -92.0), arm_a: u(128.0, 166.0), elbow_a: u(40.0, 8.0), arm_b: u(166.0, 128.0), elbow_b: u(8.0, 40.0), spread_arms: 10.0, spread_legs: 12.0, nod: 10.0, yaw: -90.0, ..Pose::default() };
			}
			"Falling" => p = Pose { hip_a: or(20.0, -10.0), knee_a: -20.0, hip_b: or(-10.0, 20.0), knee_b: -20.0, arm_a: 10.0, elbow_a: 10.0, arm_b: -10.0, elbow_b: 10.0, spread_arms: or(158.0, 122.0), spread_legs: or(12.0, 34.0), nod: 12.0, yaw: 90.0, lean: or(5.0, -5.0), ..Pose::default() },
			"Flying" | "Flying_c" => p = Pose { hip_a: 10.0 + 8.0 * s1, knee_a: -18.0, hip_b: -12.0 - 8.0 * s1, knee_b: -26.0, arm_a: 176.0, elbow_a: 0.0, arm_b: 10.0, elbow_b: 20.0, spread_arms: 24.0, spread_legs: 8.0, nod: 12.0, yaw: 52.0, lean: 4.0 * s2, ..Pose::default() },
			"RC" => { p.yaw = 34.0; p.arm_a = 62.0; p.elbow_a = 42.0; p.arm_b = 52.0; p.elbow_b = 52.0; p.spread_arms = -8.0; }
			"Reading" => {
				p.yaw = 74.0;
				if frame == 1 || frame >= 3 { p.arm_a = 48.0; p.arm_b = 48.0; p.elbow_a = 52.0; p.elbow_b = 52.0; p.spread_arms = 10.0; p.nod = -14.0; }
				else if frame == 2 { p.spread_arms = 40.0; p.elbow_a = 70.0; p.elbow_b = 70.0; }
			}
			"Stars" => p = Pose { hip_a: 22.0, knee_a: -34.0, hip_b: 14.0, knee_b: -26.0, elbow_a: 10.0, elbow_b: 10.0, spread_arms: 74.0, spread_legs: 20.0, yaw: front, lie: 84.0, lift: -2.7, ..Pose::default() },
			_ => {}
		}
		p
	}
	/// Le pose dei quadri dopo il primo: al volante, in groppa all'oca, nel cannone, in volo.
	fn trip(&self, state: i32, right: bool) -> Option<Pose> {
		let s = (self.clock * 2.2).sin();
		let yaw = if right { 24.0 } else { 156.0 };
		Some(match state {
			12 => Pose { hip_a: 84.0, knee_a: -62.0, hip_b: 80.0, knee_b: -62.0, arm_a: 58.0, elbow_a: 26.0, arm_b: 58.0, elbow_b: 26.0, spread_arms: 6.0, spread_legs: 6.0, lift: 0.9 + 0.1 * (self.clock * 22.0).sin(), yaw, ..Pose::default() },
			13 => Pose { hip_a: 52.0, knee_a: -64.0, hip_b: 52.0, knee_b: -64.0, arm_a: 66.0, elbow_a: 10.0, arm_b: 66.0, elbow_b: 10.0, spread_arms: 6.0, spread_legs: 26.0, lean: -10.0, lift: 1.7, yaw, ..Pose::default() },
			14 => Pose { arm_a: 12.0, arm_b: 12.0, spread_arms: 8.0, yaw, ..Pose::default() },
			15 => Pose { hip_a: 6.0, knee_a: -10.0, hip_b: -6.0, knee_b: -8.0, arm_a: 176.0, arm_b: 172.0, spread_arms: 8.0, nod: 26.0, yaw, ..Pose::default() },
			16 => Pose { hip_a: 6.0 + 10.0 * s, knee_a: -22.0, hip_b: -10.0 - 10.0 * s, knee_b: -30.0, arm_a: 150.0, elbow_a: 8.0, arm_b: 30.0, elbow_b: 10.0, spread_arms: 62.0, spread_legs: 8.0, nod: 24.0, lie: -52.0 + 4.0 * s, yaw, ..Pose::default() },
			17 => Pose { hip_a: 12.0 + 12.0 * s, knee_a: -24.0, hip_b: -8.0 - 12.0 * s, knee_b: -30.0, arm_a: 176.0, arm_b: 18.0, elbow_b: 24.0, spread_arms: 14.0, spread_legs: 8.0, nod: 14.0, yaw: if right { 40.0 } else { 140.0 }, ..Pose::default() },
			_ => return None,
		})
	}
	/// Quanto è alzato il gomito (0..1), quanto ha già bevuto (0..1) e il ritmo dei sorsi.
	fn sipping(&self) -> (f32, f32, f32) {
		let (t, end) = (self.sip, if self.who == Who::Rob { SIP.1 } else { SIP.0 - 0.7 });
		let up = ease(t / 0.5) * (1.0 - ease((t - end + 0.35) / 0.35));
		(up, ((t - 0.6) / (end - 1.1)).clamp(0.0, 1.0), if up > 0.95 { (t * PI * 4.4).sin() } else { 0.0 })
	}
	/// Porta il recipiente alla bocca e ci mette la mano: tutto nello spazio del petto.
	fn drink(&self, m: &mut Model) {
		let (j, rob) = (&self.j, self.who == Who::Rob);
		let (up, drunk, _) = self.sipping();
		// dove sono bocca, spalla e recipiente a riposo; misure del recipiente e del braccio
		let (lips, rest, lip, grip, size, arm, shoulder, l1, l2) = if rob { (p(1.12, 0.55, 0.0), p(2.9, 1.5, 0.35), p(-0.9, 2.0, 0.0), p(-0.5, -0.3, 0.55), CAN, j.b, p(0.35, 2.85, 1.55), 1.5, 1.85) }
			else { (p(1.14, -0.42, 0.0), p(1.75, 1.0, -0.3), p(-1.2, 1.3, 0.0), p(-0.9, -0.7, -0.6), MUG, j.a, p(0.25, 1.6, -0.85), 0.95, 1.15) };
		let head = m.nodes[j.head].pos;
		let mouth = head + Q::rot_z(self.pose.nod) * lips;
		let tilt = Q::rot_z(lerp(0.0, 62.0 + 48.0 * drunk, up));
		let cup = (rest + tilt * p(0.0, 0.0, 0.0)).lerp(mouth - tilt * (lip * size), up);
		(m.nodes[j.drink.cup].pos, m.nodes[j.drink.cup].rot) = (cup, tilt);
		let hand = cup + tilt * (grip * size);
		reach(m, arm, shoulder, hand, p(0.0, -1.0, if rob { 0.4 } else { -0.4 }), l1, l2);
		// il livello cala, qualche goccia scappa
		if !rob {
			m.nodes[j.drink.liquid].scale = p(1.0, (1.0 - drunk).max(0.02), 1.0);
			m.nodes[j.drink.liquid].on = drunk < 0.97;
			m.nodes[j.drink.froth].on = drunk < 0.35;
		}
		m.nodes[j.drink.drops].on = up > 0.9 && drunk < 1.0;
		for i in 0..DROPS {
			let (f, k) = ((self.sip * 1.7 + i as f32 / DROPS as f32).fract(), i as f32 * 2.4);
			m.nodes[j.drink.drops + 1 + i].pos = mouth + p(0.1 + f * 0.5 * k.cos().abs(), -0.1 - 3.6 * f * f, 0.3 * k.sin());
		}
	}
	pub fn follow(&mut self, m: &mut Model, w: &World, i: usize, at: V2, dt: f32) {
		self.clock += dt;
		let o = &w.o[i];
		let s = o.spr.as_ref().unwrap();
		if self.who != Who::Rob {
			self.jumping = o.anim.as_ref().is_some_and(|a| a.value == 2);
			// ubriaco dietro il muro / davanti a tutto mentre cade o vola / nella sua corsia
			let k = (self.who == Who::Jack) as usize;
			let other = &w.o[w.players[1 - k].obj];
			let state = if w.dream() { w.players[k].state } else { 0 };
			let z = if s.order < 2 { 7.0 }
				else if s.order > 2 && !(w.dream() && o.pos.y < crate::stage::ZERO.y + 3.0) { -4.6 }
				else if state == 14 || state == 15 { PARKED }
				// quando si incrociano John passa davanti a Jack
				else if w.me != 0 && other.active && !matches!(state, 12 | 13) && (other.pos.x - at.x).abs() < 8.0 && (other.pos.y - at.y).abs() < 9.0 { if k == 0 { -1.9 } else { 0.7 } }
				else { 0.0 };
			m.depth = if self.started { toward(m.depth, z, dt * 14.0) } else { z };
		} else { m.nodes[ROOT].scale = V3::all(o.scale.y.abs()); m.depth = LANE + 2.4; }
		m.nodes[ROOT].pos = v3(at.x, at.y, m.depth);
		let sips = if self.who == Who::Rob { &*s.sheet == "Drinking" && s.frame < 5 } else { &*s.sheet == "Walking" && s.frame == 11 };
		if sips { self.sip = self.sip.max(0.0) + dt; self.foamy = 4.0; }
		else if self.sip >= 0.0 { // braccio di nuovo come prima
			self.sip = -1.0;
			let (arm, at, l) = if self.who == Who::Rob { (self.j.b, p(0.0, 2.75, 1.8), 1.5) } else { (self.j.a, p(0.0, 1.45, -0.98), 0.95) };
			m.nodes[arm.2].pos = at;
			(m.nodes[arm.3].pos, m.nodes[arm.3].scale) = (p(0.0, -l, 0.0), V3::ONE);
		} else { self.foamy -= dt; }
		let state = if self.who == Who::Rob || !w.dream() { 0 } else { w.players[(self.who == Who::Jack) as usize].state };
		// il passo va avanti con la strada, non col tempo
		let size = m.nodes[ROOT].scale.x.abs().max(0.1);
		let go = at - self.last;
		let climbs = s.sheet.starts_with("Climbing");
		let g = if self.who == Who::Rob { PLOD } else { RUN };
		if go.len() < 6.0 { self.gait = (self.gait + if climbs { go.y.abs() / 5.6 } else { go.x.abs() / (g.cycle() * size) }).fract(); }
		let walks = matches!(&*s.sheet, "ROB_walking") || (&*s.sheet == "Walking" && !matches!(s.frame, 10 | 11) && !self.jumping);
		self.sync = if walks { (self.sync + dt).min(0.35) } else { 0.0 };
		let t = self.trip(state, o.scale.x >= 0.0).unwrap_or_else(|| self.target(o.scale.x >= 0.0, &s.sheet, s.frame));
		self.pose = if self.started { Pose::lerp(self.pose, t, 1.0 - (-dt * (20.0 + self.sync * 900.0)).exp()) } else { t };
		self.started = true;
		self.apply(m);
		if sips { self.drink(m); }
		let reads = self.who != Who::Rob && &*s.sheet == "Reading" && (s.frame == 1 || s.frame >= 3);
		if reads { for (arm, z) in [(self.j.a, -1.0f32), (self.j.b, 1.0)] { reach(m, arm, p(0.0, 1.45, z * 0.98), PAPER.0 + Q::rot_z(PAPER.1) * wrist(z), p(-0.5, -1.0, z * 0.7), 0.95, WRIST); } }
		for k in self.j.hands { if k != NONE { m.nodes[k].on = !reads; } }
		self.extras(m, &s.sheet, s.frame);
		if self.who != Who::Rob { m.nodes[self.j.brolly].on = state == 17; m.nodes[self.j.brolly].turn = Some(Q::rot_z(4.0 * (self.clock * 1.9).sin())); }
		if state == 14 || state == 15 { // dentro la bocca del cannone, poi a testa avanti
			let a = if state == 14 { crate::stage::cannon_angle(&w.d) } else { let v = at - self.last; if v.len() > 0.01 { v.y.atan2(v.x) / DEG } else { 45.0 } };
			let r = Q::rot_z(a - 90.0);
			m.nodes[self.j.body].rot = r * Q::rot_y(24.0);
			if state == 14 { m.nodes[self.j.body].pos = r * p(0.0, 6.6, 0.0); }
		}
		self.last = at;
	}
	fn apply(&self, m: &mut Model) {
		let (q, j) = (&self.pose, &self.j);
		let mut set = |k: usize, r: Q| m.nodes[k].rot = r;
		let limb = |swing: f32, spread: f32, side: f32| Q::axis(V3::RIGHT, -side * spread) * Q::rot_z(swing);
		set(j.a.0, limb(q.hip_a, q.spread_legs, -1.0));
		set(j.b.0, limb(q.hip_b, q.spread_legs, 1.0));
		// caviglie: a terra la suola è piatta, per aria la punta va in giù
		let sole = |hip: f32, knee: f32, foot: f32| Q::rot_z(if q.grounded { -(hip + knee) } else if q.twist > 0.5 { foot } else { foot - 18.0 });
		set(j.feet[0], sole(q.hip_a, q.knee_a, q.foot_a));
		set(j.feet[1], sole(q.hip_b, q.knee_b, q.foot_b));
		// correndo il bacino guarda dove si va, il petto resta un po' verso di noi
		let side = if q.yaw.abs() < 90.0 { q.yaw } else { q.yaw - 180.0 };
		set(j.hips, Q::rot_y(-side * q.twist));
		set(j.a.1, Q::rot_z(q.knee_a));
		set(j.b.1, Q::rot_z(q.knee_b));
		set(j.a.2, limb(q.arm_a, q.spread_arms, -1.0));
		set(j.b.2, limb(q.arm_b, q.spread_arms, 1.0));
		set(j.a.3, Q::rot_z(q.elbow_a));
		set(j.b.3, Q::rot_z(q.elbow_b));
		set(j.chest, Q::rot_y(side * q.twist) * Q::rot_z(q.lean + if q.grounded { 1.2 * (self.clock * 2.6).sin() } else { 0.0 }));
		set(j.head, Q::rot_z(q.nod));
		set(j.body, Q::rot_y(q.yaw) * Q::rot_z(q.lie));
		let foot = |hip: f32, knee: f32| self.hip_y - self.thigh * (hip * DEG).cos() - self.shin * ((hip + knee) * DEG).cos() - self.foot;
		let mut y = q.lift;
		if q.grounded { y += self.floor - foot(q.hip_a, q.knee_a).min(foot(q.hip_b, q.knee_b)) * (q.spread_legs * DEG).cos(); }
		m.nodes[j.body].pos = v3(0.0, y, 0.0);
	}
	fn extras(&mut self, m: &mut Model, sheet: &str, frame: u32) {
		let j = &self.j;
		let t = self.clock;
		let (up, drunk, _) = self.sipping();
		let sips = self.sip >= 0.0;
		let glug = if up > 0.9 { Some(if (self.sip * 2.2).fract() < 0.5 { "Glug" } else { "Glug!" }) } else if sips && drunk >= 1.0 { Some(if self.who == Who::Rob { "Hic!" } else { "Aaah!" }) } else { None };
		m.nodes[j.drink.drops].on &= sips;
		if self.who == Who::Rob {
			let drinks = sheet == "Drinking";
			m.nodes[j.can].on = sips;
			m.nodes[j.can].scale = p(CAN, CAN * if sips && up < 0.5 && drunk >= 1.0 { 0.35 } else { 1.0 }, CAN); // vuota: la schiaccia
			m.nodes[j.bubble].on = glug.is_some() && frame < 3;
			balloon_size(&mut m.nodes[j.bubble], p(0.9, 5.0, 0.0), 1.4);
			if let Some(s) = glug { m.nodes[j.words].mat = Mat::Text(s); }
			m.nodes[j.body].on = !drinks || frame < 5;
			m.nodes[j.smoke].on = drinks && frame >= 5;
			// diventa d'oro, poi rosso, poi si dissolve in una nuvola
			m.tint = if drinks && frame == 3 { rgba(1.0, 0.78, 0.4, 1.0) } else if drinks && frame == 4 { rgba(1.0, 0.45, 0.42, 1.0) } else { WHITE };
			if drinks && frame >= 5 {
				let g = frame as f32 - 5.0;
				for i in 0..9 {
					let (n, f) = (&mut m.nodes[j.smoke + 1 + i], i as f32);
					let (a, spread) = (f * 2.4, 0.9 + g * 0.8);
					n.pos = p(a.cos() * spread, (f - 4.0) * 1.05 + g * 0.9 + 0.2 * (t * 3.0 + f).sin(), a.sin() * spread * 0.7);
					n.scale = V3::all((1.75 - 0.55 * g - 0.08 * (f % 3.0)).max(0.05));
				}
			}
			return;
		}
		let reads = sheet == "Reading";
		let hurt = sheet == "Falling" || sheet == "Stars" || (reads && frame < 3 && frame > 0);
		let mut show = |k: usize, on: bool| m.nodes[k].on = on;
		show(j.smile, !hurt);
		show(j.sad, hurt);
		let wink = ((t + if self.who == Who::Jack { 1.3 } else { 0.0 }) / 3.3).fract();
		show(j.lids, sheet == "Stars" || wink > 0.962);
		show(j.mug, sips);
		show(j.foam, self.foamy > 0.0 && (!sips || (up < 0.5 && drunk >= 1.0)));
		show(j.balloon, sheet.starts_with("Flying"));
		show(j.remote, sheet == "RC");
		show(j.paper, reads && (frame == 1 || frame >= 3));
		show(j.stars, sheet == "Stars");
		show(j.bubble, (reads && frame != 3) || glug.is_some());
		let goal = reads && frame == 4;
		show(j.goal, goal);
		m.nodes[j.balloon].turn = Some(Q::rot_z(5.0 * (t * 1.7).sin()));
		m.nodes[j.stars].pos = p(0.0, -0.2, 1.6);
		m.nodes[j.stars].rot = Q::rot_y(t * 210.0);
		for i in 1..4 { m.nodes[j.stars + i].turn = Some(Q::rot_z(t * 90.0)); }
		m.nodes[j.words].mat = Mat::Text(if let Some(s) = glug { s } else { match frame { 0 => "?", 1 => "N Y I", 2 => "Grrr", _ => "!" } });
		balloon_size(&mut m.nodes[j.bubble], p(-0.4, 4.3, 0.0), if goal { 2.2 } else if sips { 1.6 } else { 1.0 });
		m.nodes[j.words].pos.x = if goal { 1.25 } else { 0.0 };
		if j.pompon != NONE { m.nodes[j.pompon].rot = Q::rot_z(-self.pose.lean * 0.8 + 6.0 * (t * 5.0).sin() + if self.jumping { -34.0 } else { 0.0 }); }
	}
}
