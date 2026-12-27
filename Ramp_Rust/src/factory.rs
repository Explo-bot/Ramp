//! Sceglie e assembla il modello giusto per ogni oggetto, riconoscendolo dal nome del disegno.
use crate::body::{Body, Who};
use crate::data::{Kind, Obj};
use crate::math::*;
use crate::meshkit::*;
use crate::model::*;
use crate::world::World;
use crate::{props, scenery};

const O: V3 = V3::ZERO;
const TOON: Mat = Mat::Toon;
const GLOW: Mat = Mat::Glow;

#[derive(Default)]
pub struct Factory { count: usize }
impl Factory {
	fn turn(&mut self, n: usize) -> usize { self.count += 1; (self.count - 1) % n }

	pub fn create(&mut self, w: &World, i: usize, sh: &mut Shapes) -> Model {
		let mut m = self.build(w, i, sh);
		// anche nel primo quadro bestie e macchinari stanno dietro a chi ci passa davanti
		if !w.dream() && matches!(&*m.sheet, "Spider" | "Peggy" | "Arcade" | "VendingMachine" | "DD_1" | "RC" | "Door") { m.behind(sh, LANE); }
		if &*m.sheet == "Rope" { m.depth = LANE + 3.0; }
		m
	}
	fn build(&mut self, w: &World, i: usize, sh: &mut Shapes) -> Model {
		let o = &w.o[i];
		let s = o.spr.as_ref().unwrap();
		let who = match o.kind { Kind::Player(0) => Some(Who::John), Kind::Player(_) => Some(Who::Jack), Kind::Rob => Some(Who::Rob), _ => None };
		if let Some(who) = who {
			let mut m = Model::new(o, 0.0);
			let b = Body::new(&mut m, sh, who);
			m.tick = Tick::Body(Box::new(b));
			return m;
		}
		if s.sheet.starts_with("q:") { return crate::sets::create(w, i, sh); }
		// un modello di un pezzo solo
		let one = |sh: &mut Shapes, z: f32, key: &str, f: fn(&mut MeshKit)| { let mut m = Model::new(o, z); m.add(sh, key, ROOT, O, TOON, f); m };
		let phase = o.pos.x * 0.7;
		let sway = |mut m: Model, deg: f32| { m.tick = Tick::Sway(deg, phase); m };
		let sheet = s.sheet.clone();
		match &*sheet {
			"Wall_1" => self.wall(o, sh, 3.6, 5.0, 0xF3F6F6, 0xB9C4C6, Some(&[[0.04, 1.0], [0.13, 0.84], [0.04, 0.73], [0.12, 0.62]]), 2.7),
			"Wall_2" => {
				let b = bounds(o);
				let (z0, z1, bw) = if b.x > 30.0 { (-5.0, 9.0, 4.0) } else if s.order == 1 { (3.6, 5.0, 2.7) } else { (-3.0, if b.y > b.x { 3.0 } else { 6.0 }, 2.7) };
				self.wall(o, sh, z0, z1, 0xF7A296, 0xE6CFC6, None, bw)
			}
			"Wall_3" => self.wall(o, sh, 3.6, 5.0, 0xFBF3EC, 0xC9BDB4, Some(&[[0.0, 1.0], [0.0, 1.0], [0.0, 0.92], [0.0, 0.83]]), 3.0),
			"Platform_1" => self.grass(o, sh, 1, 16.0, 1.5, 8.0, [0x7FA85A, 0x5F7F4A, 0x4A6B45], &[0.06, 1.4, 0.13, 0.5, 0.37, 1.5, 0.55, 0.7, 0.7, 0.6, 0.86, 0.8, 0.95, 1.3]),
			"Platform_2" => self.grass(o, sh, 2, 16.0, 1.5, 8.0, [0x6CC22E, 0x4F8F27, 0x3F7A22], &[0.1, 0.7, 0.18, 1.2, 0.27, 0.9, 0.46, 1.6, 0.6, 1.4, 0.75, 1.3, 0.88, 0.8]),
			"Platform_3" => self.grass(o, sh, 3, 16.0, 1.5, 6.5, [0x8EE548, 0x79A83F, 0x9C8A4A], &[0.05, 0.6, 0.18, 1.7, 0.46, 1.2, 0.64, 1.1, 0.83, 1.0, 0.95, 0.6]),
			"Platform_4" => self.grass(o, sh, 4, 8.0, 1.0, 3.4, [0xF2D33C, 0xD9A52E, 0xE8593A], &[0.1, 0.4, 0.26, 1.0, 0.42, 0.9, 0.62, 0.9, 0.84, 1.1]),
			"DK" => one(sh, 0.0, "trave", |k| scenery::girder(k, 8.0)),
			"Ladder" => { let mut m = Model::new(o, 1.7); let f = m.frame; m.add(sh, &format!("scala{f}"), ROOT, O, TOON, |k| scenery::ladder(k, f as f32)); m }
			"DD_2" => one(sh, 1.7, "scala neon", scenery::neon_ladder),
			"Flower_1" => { let z = if self.turn(2) == 0 { -2.5 } else { 2.6 }; sway(one(sh, z, "margherita", scenery::daisy), 3.0) }
			"Flower_2" => sway(one(sh, -2.5, "tulipani", scenery::tulips), 2.5),
			"Flower_3" => one(sh, 0.6, "rampicante", scenery::vine),
			"Flower_4" => sway(one(sh, if o.scale.x > 2.0 { 3.4 } else { 2.4 }, "fiore", scenery::big_flower), 1.5),
			"Tree_1" => one(sh, 5.0, "albero", scenery::big_tree),
			"GreyBackground" => Model::new(o, 0.0), // al suo posto c'è il panorama

			"Arcade" => {
				let mut m = one(sh, 2.4, "arcade", props::arcade);
				// schermo e insegna luminosa: ritagli del disegno
				m.add(sh, "arcade schermo", ROOT, O, Mat::Tex(sheet, 0.75), |k| {
					k.at(0.0, 1.75, 2.2, 12.0, 0.0, 0.0).quad(-2.4, -1.85, 2.4, 1.85, 0.0, [0.075, 0.495, 0.925, 0.81]).origin().quad(-2.4, 4.25, 2.4, 5.5, 0.12, [0.1, 0.865, 0.9, 0.965]);
				});
				m
			}
			"VendingMachine" => {
				let mut m = one(sh, 2.2, "distributore", props::vending);
				m.add(sh, "distributore grafica", ROOT, O, Mat::Tex(sheet, 0.15), |k| { k.quad(-5.2, -5.3, 1.9, 5.3, -0.04, [0.03, 0.12, 0.675, 0.88]); });
				m
			}
			"Door" => {
				let mut m = one(sh, 1.5, "tempio", props::temple);
				let y = m.add(sh, "uscita gialla", ROOT, O, GLOW, |k| props::exit_letters(k, 0xFFF02A));
				let r = m.add(sh, "uscita rossa", ROOT, O, GLOW, |k| props::exit_letters(k, 0xFF3020));
				m.tick = Tick::Temple(y, r);
				m
			}
			"DD_1" => {
				let mut m = one(sh, 0.0, "bidone", props::oil_drum);
				let c = [0xFF5A1F, 0xFFC93A, 0xFF7A1F, 0xFFF1B0, 0xFF3D14, 0xFFB02E, 0xFF6A1A];
				m.tick = Tick::Drum((0..7).map(|i| m.add(sh, &format!("fiamma{i}"), ROOT, p((i as f32 - 3.0) * 0.4, 0.65, if i % 2 == 0 { -0.5 } else { 0.45 }), GLOW, |k| props::flame(k, c[i], 0.55, 2.0))).collect());
				m
			}
			"RC" => {
				let mut m = one(sh, 0.0, "radio", props::radio);
				m.add(sh, "radio schermo", ROOT, O, GLOW, |k| { k.paint(0x7CC8FF).bx(p(0.0, -2.4, -0.95), p(2.15, 0.34, 0.1), 0.04, 2.0); });
				m.tick = Tick::Radio(m.add(sh, "radio onde", ROOT, p(0.0, 2.1, 0.0), GLOW, |k| {
					k.paint(0xFFF36B);
					for i in 0..7 { let d = Q::rot_z(-110.0 + i as f32 * 36.6) * V3::UP; k.rod(d * 0.42, d * 0.95, 0.06, 6.0); }
				}));
				m
			}
			"Head" => {
				let mut m = Model::new(o, 3.55);
				let mut k = MeshKit::new();
				k.mask(&sh.images[&sheet], 32.0, 0.9, 72);
				let mesh = k.finish();
				let id = sh.get("testa", |k| *k = MeshKit::from(mesh));
				m.add_mesh(id, ROOT, O, Mat::Tex(sheet, 0.0));
				m
			}
			"Eyes" => {
				let mut m = Model::new(o, 3.0);
				m.add(sh, "occhi maschera", ROOT, O, GLOW, |k| for x in [-0.58, 0.9] {
					k.shiny(0xFFFFFF, 0.5).ell(p(x, -0.21, 0.0), p(0.62, 0.45, 0.3), 4.0).shiny(0xB01010, 0.8).ell(p(x, -0.21, -0.25), p(0.2, 0.2, 0.1), 3.0).shiny(0x080808, 0.9).ell(p(x, -0.21, -0.32), p(0.1, 0.1, 0.06), 2.0);
				});
				m
			}
			"Bill" => sign(o, sh, 3.3, 0.12, 0.15, false),
			"OMG" => sign(o, sh, -3.35, 0.7, 0.2, false),
			"EndUniverse" => sign(o, sh, -5.35, 0.35, 0.3, false),
			"Volume" | "HowToDestroyAliens" => sign(o, sh, 0.0, 0.35, 0.4, true),
			"Escape" => sign(o, sh, 0.0, 0.6, 0.45, false),
			"DrinkMe" => sign(o, sh, 0.0, 0.5, 0.3, true),
			"Points" | "Penalties" => { let mut m = sign(o, sh, -3.0, 0.45, 0.55, true); m.flies = true; m }

			"Blu" => diamond(o, sh, 0x2E63FF),
			"Green" => diamond(o, sh, 0x23D33C),
			"Red" => diamond(o, sh, 0xFF2D4B),
			"Yellow" => diamond(o, sh, 0xFFBE1F),
			"Beer" => { let mut m = one(sh, 0.0, "birra", props::mug); m.fades = true; m }
			"Baloon" => sway(one(sh, 0.0, "pallone", |k| props::balloon(k, 2.2, 4.6, -4.6)), 5.0),
			"Butterfly" => {
				let mut m = one(sh, -1.5, "farfalla", props::butterfly_body);
				let a = m.add(sh, "ala sinistra", ROOT, O, TOON, |k| props::wing(k, -1.0));
				let b = m.add(sh, "ala destra", ROOT, O, TOON, |k| props::wing(k, 1.0));
				m.tick = Tick::Butterfly(a, b);
				m
			}
			"Spider" => {
				let mut m = Model::new(o, 0.0);
				m.turns = false;
				let body = m.add(sh, "ragno", ROOT, p(0.0, -5.0, 0.0), TOON, props::spider_body);
				let mesh = thread(sh, 1);
				let web = m.add_mesh(mesh, ROOT, p(0.0, -4.4, 0.0), TOON);
				let clod = w.o.iter().rposition(|q| q.spr.as_ref().is_some_and(|s| s.sheet.starts_with("Platform_")) && (q.pos.x - o.pos.x).abs() < 5.0 && (q.pos.y - o.pos.y).abs() < 6.0);
				m.tick = Tick::Spider { body, web, clod };
				m
			}
			"Peggy" => {
				let mut m = one(sh, 0.0, "gabbia", props::pig_cage);
				let pig = m.add(sh, "maiale", ROOT, p(-0.3, 0.0, 0.0), TOON, props::pig);
				m.add(sh, "arco", pig, p(3.75, -0.45, 0.0), TOON, props::bow);
				m.tick = Tick::Pig(pig);
				m
			}
			"Rope" => {
				let mut m = Model::new(o, 0.0);
				m.turns = false;
				m.add(sh, "fune", ROOT, O, TOON, |k| for i in 0..64 { let y = i as f32 * 2.0; k.paint(if i % 2 == 0 { 0xFFE02E } else { 0xF02BE0 }).cone(p(0.0, y - 62.5, 0.0), p(0.0, y - 60.5, 0.0), 0.16, 0.16, 7.0); });
				m
			}
			"Arrow" => one(sh, 0.0, "freccia", props::arrow),
			"parachute" => {
				let mut m = one(sh, 0.0, "cassa", props::crate_box);
				// i fotogrammi della chiusura, preparati una volta per tutte le casse
				let steps: Vec<usize> = (0..=CHUTE_STEPS).map(|i| sh.get(&format!("paracadute{i}"), |k| props::chute(k, i as f32 / CHUTE_STEPS as f32))).collect();
				let chute = m.add_mesh(steps[0], ROOT, O, TOON);
				m.tick = Tick::Chute { chute, steps, q: 0.0 };
				m
			}
			"Pengo" => {
				let mut m = Model::new(o, 0.0);
				let f = m.frame;
				m.add(sh, &format!("cubo{f}"), ROOT, O, TOON, |k| props::cube(k, [0x2A33F2, 0xF51E1E, 0xFFE01A][f.min(2) as usize]));
				m.tick = Tick::Glide(v3(o.pos.x, o.pos.y, 0.0));
				m
			}
			"SpaceInvaders" => {
				let mut m = sign(o, sh, 0.0, 1.2, 0.0, false);
				m.nodes[1].mat = TOON; // cubetti in tinta unita
				m.tint = hex(0x4A5CFF).lerp(hex(0x8A4DFF), (o.pos.y / 4.0).rem_euclid(4.0) / 3.0);
				m
			}
			"Starship" | "StarshipOff" => sign(o, sh, 0.0, 0.9, 0.25, false),
			"Laser" => { let mut m = Model::new(o, 0.0); m.add(sh, "laser", ROOT, O, GLOW, |k| { k.paint(0xFFF25A).limb(p(0.0, 0.9, 0.0), p(0.0, 1.85, 0.0), 0.13, 0.13, 8.0).paint(0xFF7A2E).limb(p(0.0, 0.5, 0.0), p(0.0, 1.0, 0.0), 0.08, 0.1, 6.0); }); m }
			"Explosion_1" | "Explosion_2" => {
				let mut m = Model::new(o, -0.5);
				let c = [0xFF5A1F, 0xFFC93A, 0xFFFFFF, 0xFF3D14];
				let unit = sh.cut(&sheet, m.frame).map_or(1.0, |c| c.rect[2] / c.ppu);
				let bits = (0..14).map(|i| m.add(sh, &format!("scheggia{}", i % 4), ROOT, O, GLOW, |k| { k.paint(c[i % 4]).ball(0.0, 0.0, 0.0, 1.0, 2.0); })).collect();
				m.tick = Tick::Boom { bits, unit };
				m
			}
			"Rock" => one(sh, 0.0, "masso", props::rock),
			"Grog Can" => one(sh, 0.0, "lattina", props::can_plain),
			_ => sign(o, sh, 0.0, 0.3, 0.2, true),
		}
	}

	fn wall(&mut self, o: &Obj, sh: &mut Shapes, z0: f32, z1: f32, brick: i32, mortar: i32, ends: Option<&[[f32; 2]]>, bw: f32) -> Model {
		// misure nel mondo: i mattoni restano orizzontali anche nei muri che in 2D erano ruotati
		let b = bounds(o);
		let (w, h) = (round(b.x * 100.0) / 100.0, round(b.y * 100.0) / 100.0);
		let mut rows = ends.map_or_else(|| max(2.0, round(h / if h > 14.0 && w > 30.0 { 1.9 } else { 1.0 })), |e| e.len() as f32);
		let mut bw = bw;
		if h > 14.0 && w < 30.0 { rows = 9.0; bw = 4.0; }
		let seed = round(o.pos.x * 7.0 + o.pos.y * 13.0);
		let mut m = Model::new(o, 0.0);
		m.turns = false;
		let t = m.add(sh, &format!("muro {w}x{h} {seed}"), ROOT, O, TOON, |k| scenery::bricks(k, w, h, z0, z1, bw, rows, brick, mortar, seed, ends));
		// i muri che si accavallano non devono sfarfallare
		let grow = 1.0 + self.turn(6) as f32 * 0.0015;
		if o.scale.y < 4.0 { m.nodes[t].scale.z = grow; }
		m
	}
	fn grass(&mut self, o: &Obj, sh: &mut Shapes, kind: usize, w: f32, top: f32, back: f32, c: [i32; 3], drips: &[f32]) -> Model {
		let seed = kind * 10 + self.turn(3);
		let mut m = Model::new(o, 0.0);
		m.add(sh, &format!("prato {seed}"), ROOT, O, TOON, |k| scenery::grass(k, w, top, -3.0, back, c[0], c[1], c[2], drips, seed as f32));
		m
	}
}

/// Ingombro del disegno nel mondo.
fn bounds(o: &Obj) -> V2 {
	let s = o.spr.as_ref().unwrap();
	let (w, h) = (s.size.x / s.ppu * o.scale.x.abs(), s.size.y / s.ppu * o.scale.y.abs());
	let (si, co) = (o.rot * DEG).sin_cos();
	v2(w * co.abs() + h * si.abs(), w * si.abs() + h * co.abs())
}

/// Disegni e scritte in rilievo.
fn sign(o: &Obj, sh: &mut Shapes, z: f32, thick: f32, glow: f32, fades: bool) -> Model {
	let mut m = Model::new(o, z);
	m.fades = fades;
	let mesh = sh.relief(&m.sheet, m.frame, thick);
	let at = sh.cut(&m.sheet, m.frame).map_or(O, |c| c.center());
	let node = m.add_mesh(mesh, ROOT, at, Mat::Tex(m.sheet.clone(), glow));
	m.tick = Tick::Sign { node, shown: m.frame, thick };
	m
}

fn diamond(o: &Obj, sh: &mut Shapes, color: i32) -> Model {
	let mut m = Model::new(o, 0.0);
	m.fades = true;
	let gem = m.add(sh, &format!("diamante{color}"), ROOT, O, TOON, |k| props::diamond(k, color));
	let spark = m.add(sh, "scintilla", ROOT, p(1.25, 1.15, -1.6), GLOW, props::sparkle);
	m.tick = Tick::Diamond { gem, spark, phase: o.pos.x * 1.3 + o.pos.y };
	m
}

/// I modelli fotografati per le icone: ingrandimento (metà altezza inquadrata) e modello.
pub fn icon(name: &str, sh: &mut Shapes) -> (f32, Model) {
	let mut m = Model::studio();
	let mut size = 2.1;
	let mut put = |m: &mut Model, key: &str, f: fn(&mut MeshKit), rot: Q| { m.add(sh, key, ROOT, O, TOON, f); m.nodes[ROOT].rot = rot; };
	match name {
		"Rock" => put(&mut m, "masso", props::rock, Q::ID),
		"Grog Can" => put(&mut m, "lattina", props::can_plain, Q::euler(-14.0, 12.0, -14.0)),
		"Umbrella" => put(&mut m, "ombrello", props::umbrella, Q::euler(-12.0, 0.0, -14.0)),
		"Barrel" => put(&mut m, "barile", props::barrel, Q::euler(-14.0, 32.0, 0.0)),
		"bOMB" => put(&mut m, "bomba", props::bomb, Q::ID),
		"Doblon" => {
			put(&mut m, "moneta", props::coin, Q::euler(-8.0, 24.0, 0.0));
			m.add(sh, "moneta faccia", ROOT, O, Mat::Tex("Doblon".into(), 0.2), |k| { k.flat_uv = true; k.shiny(0xFFFFFF, 0.5).cone(p(0.0, 0.0, -0.27), p(0.0, 0.0, -0.22), 1.74, 1.74, 32.0); });
		}
		"Starship" => {
			let mesh = sh.relief(&"Starship".into(), 0, 0.9);
			m.add_mesh(mesh, ROOT, O, Mat::Tex("Starship".into(), 0.25));
			m.nodes[ROOT].rot = Q::euler(-10.0, 24.0, 0.0);
		}
		_ => {
			let mut b = Body::new(&mut m, sh, if name.ends_with("John") { Who::John } else { Who::Jack });
			b.portrait(&mut m);
			size = 4.3;
			if name.starts_with("Inv") { // alone azzurro dell'invulnerabilità
				size = 4.7;
				m.add(sh, "alone", ROOT, O, GLOW, |k| { k.paint(0x19C8FF).ell(p(0.0, 0.2, 6.0), p(3.6, 4.6, 0.2), 6.0).paint(0xBDF3FF).ell(p(0.0, 0.2, 5.6), p(3.0, 4.0, 0.2), 6.0); });
			}
		}
	}
	m.place();
	(size, m)
}
