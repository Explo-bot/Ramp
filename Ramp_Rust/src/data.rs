//! Lettura dei dati del livello e delle animazioni (assets/level.txt e assets/anim.txt).
use crate::math::*;
use std::collections::HashMap;
use std::rc::Rc;

pub const DEFAULT: u8 = 0;
pub const UI: u8 = 5;
pub const PLATFORM: u8 = 8;
pub const PLAYER: u8 = 9;
pub const LADDER: u8 = 12;
pub const LADDER_DW: u8 = 14;
pub const LADDER_GROUND: u8 = 15;
pub const ENEMY: u8 = 18;
pub const GROUND_BASE: u8 = 19;
pub const FALLING: u8 = 20;
pub const EARTHQUAKE: u8 = 21;
pub const OBJECT: u8 = 23;
pub const LASER: u8 = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tag { #[default] None, Player, Diamond, AcmeBox, Enemy, Checkpoint, Beer, Pissi, WallArea, GrogVM, GrogCan, Starship, RC, Baloon, PigArea, Cube, Other }

/// Disegno mostrato: nome del foglio e numero del fotogramma. Il modello 3D si sceglie da qui.
#[derive(Clone, Debug)]
pub struct Sprite {
	pub sheet: Rc<str>,
	pub frame: u32,
	pub order: i32,
	pub on: bool,
	pub alpha: f32,
	/// lato in pixel, pixel per unità e perno
	pub size: V2,
	pub ppu: f32,
	pub pivot: V2,
}
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub off: V2, pub size: V2, pub base: V2, pub trigger: bool, pub on: bool }
#[derive(Clone, Copy, Debug)]
pub struct Body { pub dynamic: bool, pub gravity: f32, pub vel: V2, pub force: V2 }

#[derive(Clone, Debug)]
pub struct NetId { pub id: u32, pub sync: bool, pub prefab: i32, pub spawned: bool, pub mine: bool, pub last: V2, pub from: V2, pub to: V2, pub elapsed: f32, pub hold: f64 }

/// Comportamento dell'oggetto, con il suo stato.
#[derive(Clone, Debug, Default)]
pub enum Kind {
	#[default] Still,
	Player(usize),
	Rob,
	Acme { level: f32, delay: f32, delay_s: f32, perc: [i32; 8], start: V2, landing: bool, parked: bool, landed: bool, at: f64 },
	Diamond { points: i32, dead: f64 },
	Beer { dead: f64 },
	Butterfly { nest: V2, ok: bool, v: V2 },
	Options([i32; 6]),
	Alien { points: i32, hit: bool },
	Arcade, Arrow, Baloon { start: V2, at: f64 }, Cube, End, Eyes(V2), Laser, Pig, Rc, Invaders, Ship,
	Rock { top: f32 }, Grog, Gui,
	// quadri dopo il primo (stage.rs)
	Director, Watcher,
	Mover { path: crate::stage::Path, home: V2, solid: bool },
	Hurdle { path: crate::stage::Path, home: V2 },
	Gate { need: i32, open: f64, words: &'static str },
	Sign(usize),
	Npc(&'static str),
	Spring(f32, f64),
	Panel(i32, &'static str),
	Ride { home: V2, goal: V2, air: bool },
	Cannon { moon: V2, land: V2 },
	Prize { item: i32, caged: bool, words: &'static str },
	Toy(i32),
}

#[derive(Clone, Debug, Default)]
pub struct Obj {
	pub name: Rc<str>,
	pub uid: u32,
	pub alive: bool,
	pub active: bool,
	pub tag: Tag,
	pub layer: u8,
	pub pos: V2,
	pub z: f32,
	pub scale: V2,
	pub rot: f32,
	pub parent: Option<usize>,
	pub kids: Vec<usize>,
	pub spr: Option<Sprite>,
	pub hits: Vec<Hit>,
	pub body: Option<Body>,
	pub anim: Option<Anim>,
	pub net: Option<NetId>,
	pub kind: Kind,
	/// posizione al passo di fisica precedente, per disegnare il movimento in modo fluido
	pub before: V2,
	pub stepped: bool,
}

// ---- animazioni ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event { End, Drunk, Fired }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cmp { Eq, Ne, Less, More, If, IfNot }
#[derive(Clone, Debug)]
struct Change { to: usize, exit: Option<f32>, selfish: bool, when: Vec<(bool, Cmp, f32)> } // true = Speed, false = State o interruttore
#[derive(Debug, Default)]
pub struct State {
	pub name: String,
	pub len: f32,
	pub frames: Vec<(f32, Rc<str>, u32)>,
	pub size: (Option<f32>, Option<f32>),
	pub trigger: bool,
	pub path: Vec<[f32; 7]>,
	pub turn: Vec<(f32, f32)>,
	pub events: Vec<(f32, Event)>,
	next: Vec<Change>,
}
#[derive(Debug, Default)]
pub struct Controller { pub name: String, first: usize, any: Vec<Change>, pub states: Vec<State>, pub sizes: bool, pub triggers: bool }
#[derive(Clone, Debug)]
pub struct Anim { pub ctrl: Rc<Controller>, pub state: usize, pub t: f32, pub value: i32, pub speed: f32, pub flag: bool }

impl Anim {
	fn test(&self, c: &Change) -> bool {
		c.when.iter().all(|&(speed, cmp, x)| {
			let v = if speed { self.speed } else { self.value as f32 };
			match cmp { Cmp::Eq => v == x, Cmp::Ne => v != x, Cmp::Less => v < x, Cmp::More => v > x, Cmp::If => self.flag, Cmp::IfNot => !self.flag }
		}) && c.exit.is_none_or(|e| self.t >= e * self.st().len)
	}
	pub fn st(&self) -> &State { &self.ctrl.states[self.state] }
	/// Avanza e restituisce l'evento incontrato.
	pub fn step(&mut self, dt: f32) -> Option<Event> {
		let ctrl = self.ctrl.clone();
		let go = ctrl.any.iter().find(|c| (c.selfish || c.to != self.state) && self.test(c)).or_else(|| ctrl.states[self.state].next.iter().find(|c| self.test(c)));
		if let Some(c) = go {
			self.state = c.to;
			self.t = 0.0;
			return None;
		}
		let s = &ctrl.states[self.state];
		let t0 = self.t;
		self.t += dt;
		let hit = s.events.iter().find(|e| t0 < e.0 && self.t >= e.0).map(|e| e.1);
		if self.t >= s.len && s.len > 0.0 {
			// i passaggi di fine animazione vengono prima di ricominciarla
			match s.next.iter().find(|c| c.exit.is_some() && self.test(c)) { Some(c) => { self.state = c.to; self.t = 0.0; } None => self.t %= s.len }
		}
		hit
	}
	pub fn frame(&self) -> Option<&(f32, Rc<str>, u32)> { let s = self.st(); s.frames.iter().rev().find(|f| f.0 <= self.t + 1e-4).or(s.frames.first()) }
	pub fn path(&self) -> Option<V2> {
		let p = &self.st().path;
		if p.is_empty() { return None; }
		let i = p.iter().rposition(|k| k[0] <= self.t).unwrap_or(0);
		if i + 1 >= p.len() { return Some(v2(p[i][1], p[i][2])); }
		let (a, b) = (&p[i], &p[i + 1]);
		let d = b[0] - a[0];
		let t = ((self.t - a[0]) / d).clamp(0.0, 1.0);
		let h = |a0: f32, m0: f32, a1: f32, m1: f32| {
			let (t2, t3) = (t * t, t * t * t);
			(2. * t3 - 3. * t2 + 1.) * a0 + (t3 - 2. * t2 + t) * m0 * d + (3. * t2 - 2. * t3) * a1 + (t3 - t2) * m1 * d
		};
		Some(v2(h(a[1], a[5], b[1], b[3]), h(a[2], a[6], b[2], b[4])))
	}
	pub fn turn(&self) -> Option<f32> {
		let r = &self.st().turn;
		let i = r.iter().rposition(|k| k.0 <= self.t)?;
		let z = if i + 1 < r.len() { lerp(r[i].1, r[i + 1].1, (self.t - r[i].0) / (r[i + 1].0 - r[i].0)) } else { r[i].1 };
		Some(2.0 * z.asin() / DEG)
	}
}

fn f(s: &str) -> f32 { s.trim().parse().unwrap_or(0.0) }
fn list(s: &str) -> Vec<f32> { s.split(',').map(f).collect() }
fn pair(s: &str) -> V2 { let l = list(s); v2(l[0], l[1]) }

pub struct Library { pub ignored: Vec<(u8, u8)>, pub controllers: HashMap<String, Rc<Controller>>, pub scene: Vec<Obj>, pub prefabs: Vec<Obj> }

pub fn load(level: &str, anim: &str) -> Rc<Library> {
	let (ignored, controllers) = load_anim(anim);
	let mut scene: Vec<Obj> = Vec::new();
	let mut prefabs: Vec<Obj> = Vec::new();
	let mut stack: Vec<usize> = Vec::new();
	let mut pre = false;
	for l in level.lines() {
		let p: Vec<&str> = l.split('|').collect();
		if p[0] == "F" { pre = true; continue; }
		if p[0] == "O" {
			let depth = f(p[1]) as usize;
			let pos = list(p[5]);
			let tag = match p[3] {
				"Untagged" | "MainCamera" => Tag::None, "Player" => Tag::Player, "Diamond" => Tag::Diamond, "AcmeBox" => Tag::AcmeBox, "Enemy" => Tag::Enemy,
				"Checkpoint" => Tag::Checkpoint, "Beer" => Tag::Beer, "Pissi" => Tag::Pissi, "WallArea" => Tag::WallArea, "GrogVM" => Tag::GrogVM,
				"GrogCan" => Tag::GrogCan, "Starship" => Tag::Starship, "RC" => Tag::RC, "Baloon" => Tag::Baloon, "PigArea" => Tag::PigArea, "Cube" => Tag::Cube, _ => Tag::Other,
			};
			let o = Obj {
				name: p[2].into(), alive: true, active: p[8] == "1", tag, layer: f(p[4]) as u8, pos: v2(pos[0], pos[1]), z: pos.get(2).copied().unwrap_or(0.0),
				scale: pair(p[6]), rot: f(p[7]), before: v2(pos[0], pos[1]), ..Obj::default()
			};
			if pre { prefabs.push(o); continue; }
			stack.truncate(depth);
			let i = scene.len();
			scene.push(o);
			if let Some(&q) = stack.last() {
				scene[i].parent = Some(q);
				scene[q].kids.push(i);
				if !scene[q].active { scene[i].active = false; }
			}
			stack.push(i);
			continue;
		}
		let o = if pre { prefabs.last_mut() } else { scene.last_mut() };
		let Some(o) = o else { continue };
		match p[0] {
			"S" => {
				let r = list(p[6]);
				o.spr = Some(Sprite { sheet: p[1].into(), frame: f(p[2]) as u32, order: f(p[3]) as i32, on: p[4] == "1", alpha: f(p[5]), size: v2(r[2], r[3]), ppu: f(p[7]), pivot: pair(p[8]) });
			}
			"B" => { let s = pair(p[2]); o.hits.push(Hit { off: pair(p[1]), size: s, base: s, trigger: p[3] == "1", on: true }); }
			"R" => o.body = Some(Body { dynamic: p[1] == "0", gravity: f(p[2]), vel: V2::default(), force: V2::default() }),
			"A" => o.anim = controllers.get(p[1]).map(|c| Anim { ctrl: c.clone(), state: c.first, t: 0.0, value: 0, speed: 0.0, flag: false }),
			"N" => o.net = Some(NetId { id: 0, sync: p[1] == "1", prefab: -1, spawned: false, mine: false, last: v2(f32::NAN, 0.0), from: o.pos, to: o.pos, elapsed: 1.0, hold: 0.0 }),
			"C" => {
				let get = |k: &str| p[2..].iter().find_map(|x| x.strip_prefix(k).and_then(|x| x.strip_prefix('='))).unwrap_or("0");
				let kind = match p[1] {
					"PlayerController" => Kind::Player(if &*o.name == "John" { 0 } else { 1 }),
					"ROBController" => Kind::Rob,
					"AcmeBoxController" => Kind::Acme {
						level: f(get("Level")), delay: f(get("Delay")), delay_s: f(get("DelayS")),
						perc: ["Starship", "Rock", "Doblon", "GrogCan", "Umbrella", "Invulnerability", "Barrel", "Bomb"].map(|n| f(get(&format!("perc{n}"))) as i32),
						start: o.pos, landing: true, parked: true, landed: false, at: -1.0,
					},
					"DiamondController" => Kind::Diamond { points: f(get("Points")) as i32, dead: -1.0 },
					"BeerController" => Kind::Beer { dead: -1.0 },
					"ButterflyController" => Kind::Butterfly { nest: pair(get("NestPosition")), ok: false, v: V2::default() },
					"Options" => Kind::Options(["MoveLeft", "MoveRight", "MoveLR", "MoveUp", "MoveDown", "Earthquake"].map(|n| f(get(n)) as i32)),
					"AlienController" => Kind::Alien { points: f(get("Points")) as i32, hit: false },
					"ArcadeController" => Kind::Arcade,
					"ArrowController" => Kind::Arrow,
					"BaloonController" => Kind::Baloon { start: o.pos, at: 0.0 },
					"CubeController" => Kind::Cube,
					"EndLevel" => Kind::End,
					"EyesController" => Kind::Eyes(o.pos),
					"LaserController" => Kind::Laser,
					"PigController" => Kind::Pig,
					"RCController" => Kind::Rc,
					"SIController" => Kind::Invaders,
					"RockController" => Kind::Rock { top: -1000.0 },
					"GUIController" => Kind::Gui,
					"WeaponCollider" if matches!(o.kind, Kind::Rock { .. }) => continue,
					"WeaponCollider" => if &*o.name == "Galaxians" { Kind::Ship } else { Kind::Grog },
					_ => continue,
				};
				o.kind = kind;
			}
			_ => {}
		}
	}
	for (i, o) in scene.iter_mut().enumerate() { o.uid = i as u32 + 1; }
	let mut id = 0;
	for n in scene.iter_mut().filter_map(|o| o.net.as_mut()) { id += 1; n.id = id; }
	Rc::new(Library { ignored, controllers, scene, prefabs })
}

fn load_anim(text: &str) -> (Vec<(u8, u8)>, HashMap<String, Rc<Controller>>) {
	let mut ignored = Vec::new();
	let mut all = HashMap::new();
	for block in text.split("K|") {
		let mut lines = block.lines();
		let head = lines.next().unwrap_or("");
		if let Some(x) = head.strip_prefix("I|") {
			ignored = x.split(' ').map(|p| { let l = list(p); (l[0] as u8, l[1] as u8) }).collect();
			continue;
		}
		let names: Vec<&str> = block.lines().filter_map(|l| l.strip_prefix("S|")).collect();
		let find = |n: &str| names.iter().position(|x| *x == n).unwrap_or(0);
		let mut c = Controller { name: head.to_string(), ..Default::default() };
		for l in lines {
			let p: Vec<&str> = l.split('|').collect();
			match p[0] {
				"D" => c.first = find(p[1]),
				"S" => c.states.push(State { name: p[1].to_string(), ..Default::default() }),
				"T_" => {
					let when = p[5].split(" & ").filter(|x| !x.is_empty()).map(|x| {
						let w: Vec<&str> = x.split(' ').collect();
						(w[0] == "Speed", match w[1] { "Equals" => Cmp::Eq, "NotEqual" => Cmp::Ne, "Less" => Cmp::Less, "Greater" => Cmp::More, "If" => Cmp::If, _ => Cmp::IfNot }, f(w[2]))
					}).collect();
					let t = Change { to: find(p[2]), exit: if p[3] == "-" { None } else { Some(f(p[3])) }, selfish: p[4] == "1", when };
					if p[1] == "ANY" { c.any.push(t); } else if let Some(s) = c.states.last_mut() { s.next.push(t); }
				}
				_ => {
					let Some(s) = c.states.last_mut() else { continue };
					match p[0] {
						"L" => s.len = f(p[1]),
						"F" => s.frames = p[1..].iter().map(|x| { let w: Vec<&str> = x.split(':').collect(); (f(w[0]), w[1].into(), f(w[2]) as u32) }).collect(),
						"Z" => { if p[1] == "x" { s.size.0 = Some(f(p[2])); } else { s.size.1 = Some(f(p[2])); } c.sizes = true; }
						"T" => { s.trigger = true; c.triggers = true; }
						"P" => s.path = p[1].split(' ').map(|k| { let l = list(k); std::array::from_fn(|i| l[i]) }).collect(),
						"R" => s.turn = p[1].split(' ').map(|k| { let w: Vec<&str> = k.split('=').collect(); (f(w[0]), f(w[1])) }).collect(),
						"E" => s.events.push((f(p[1]), match p[2] { "EndEvent" => Event::End, "Drunk" => Event::Drunk, _ => Event::Fired })),
						_ => {}
					}
				}
			}
		}
		all.insert(c.name.clone(), Rc::new(c));
	}
	(ignored, all)
}
