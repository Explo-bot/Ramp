//! I quadri dopo il primo: oggetti, nemici, varchi, minigiochi e passaggi. Le mappe sono in maps.rs.
//! Tutto quello che si muove da solo dipende soltanto dall'orologio del quadro: così due computer collegati vedono la
//! stessa cosa scambiandosi solo l'ora e gli eventi.
use crate::data::*;
use crate::maps::MAPS;
use crate::math::*;
use crate::physics::STEP;
use crate::world::*;
use std::rc::Rc;

/// L'ultimo quadro e il finale, che si guarda soltanto.
pub const LAST: usize = MAPS.len();
pub const EPILOGUE: usize = LAST + 1;
/// Nelle mappe il terreno è a quota 0 e il bordo sinistro a 0.
pub const ZERO: V2 = v2(-100.0, -17.0);
const FEET: f32 = 4.0;
/// Velocità massima in aria: nel primo quadro non c'è, ma qui i fossi devono essere veri fossi.
pub const AIR: f32 = 22.0;
/// Durata della polvere di fata e dell'ombrello aperto.
pub const FLIGHT: f64 = 12.0;
pub const GLIDE: f64 = 25.0;
const DUST_SPEED: f32 = 15.0;

pub const COIN: i32 = 2;
pub const UMBRELLA: i32 = 4;
pub const KEY: i32 = 8;
pub const DUST: i32 = 10;
/// Nomi degli oggetti nelle mappe, nell'ordine dei loro numeri; i primi otto sono quelli del primo quadro.
pub const ITEMS: [&str; 27] = ["starship", "rock", "coin", "grog", "umbrella", "star", "barrel", "bomb", "key", "flamingo", "dust", "clock", "bucket", "oilcan", "pepper", "torch", "banana", "bonnet", "cudgel", "goldfish", "jacket", "harpoon", "powder", "flute", "corn", "sceptre", "moonstone"];
/// Come si chiamano sullo schermo.
pub const LABELS: [&str; 27] = ["Spaceship", "Stone", "Coin", "Grog can", "Umbrella", "Invulnerability", "Barrel", "Bomb", "Golden key", "Flamingo mallet", "Fairy dust", "Alarm clock", "Bucket of water", "Oil can", "Pepper", "Red Flower", "Bananas", "Washerwoman's bonnet", "Cudgel", "Goldfish", "Blue jacket", "Harpoon", "Gunpowder", "Pipe", "Corn", "Star sceptre", "Moonstone"];

/// Movimenti che dipendono solo dal tempo.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Path {
	#[default] Rest,
	/// avanti e indietro fino a x
	Walk(f32, f32, f32, f32),
	/// un otto coricato: larghezza, altezza, periodo
	Fly(f32, f32, f32, f32),
	/// salta, poi riposa
	Hop(f32, f32, f32),
	/// pendolo: lunghezza, gradi, periodo
	Swing(f32, f32, f32, f32),
	/// scivola avanti e indietro
	Slide(f32, f32, f32, f32),
	/// lanciato: velocità, ogni quanto, fin dove
	Line(f32, f32, f32, f32, f32),
}
impl Path {
	/// Posizione, verso e se si vede.
	pub fn at(&self, home: V2, t: f64) -> (V2, f32, bool) {
		let turn = |period: f32, phase: f32| (((t + phase as f64) / period as f64).fract() as f32) * PI * 2.0;
		match *self {
			Path::Rest => (home, 1.0, true),
			Path::Walk(to, speed, phase, rise) => {
				let d = to - home.x;
				let u = ((t + phase as f64) * speed as f64 / d.abs() as f64).rem_euclid(2.0) as f32;
				let k = if u < 1.0 { u } else { 2.0 - u };
				(home + v2(d, rise) * k, if u < 1.0 { sign(d) } else { -sign(d) }, true)
			}
			Path::Fly(dx, dy, period, phase) => { let a = turn(period, phase); (home + v2(dx * a.sin(), dy * (2.0 * a).sin()), if a.cos() >= 0.0 { sign(dx) } else { -sign(dx) }, true) }
			Path::Hop(h, period, phase) => (home + v2(0.0, h * turn(period, phase).sin().max(0.0)), 1.0, true),
			Path::Swing(len, deg, period, phase) => { let a = deg * DEG * turn(period, phase).sin(); (home + v2(len * a.sin(), len * (1.0 - a.cos())), 1.0, true) }
			Path::Slide(dx, dy, period, phase) => { let a = turn(period, phase); (home + v2(dx, dy) * (0.5 - 0.5 * a.cos()), if a.sin() >= 0.0 { sign(dx) } else { -sign(dx) }, true) }
			Path::Line(vx, vy, every, reach, phase) => {
				let u = (t + phase as f64).rem_euclid(every as f64) as f32;
				(home + v2(vx, vy) * u, if vx < 0.0 { -1.0 } else { 1.0 }, v2(vx, vy).len() * u < reach)
			}
		}
	}
}

/// Il minigioco del quadro: al massimo uno.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Game { #[default] None, Roses, Fairy, Jugs, Cups, Echo, Car, Carrots, Cannon, Goose, Stars }
/// Le tappe di un quadro, nell'ordine in cui la mappa le elenca: servono al giocatore automatico.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub enum Step { Via(V2), Obj(usize), Play(V2), Cross(i32, V2) }

/// Zona con regole sue: gravità e forza del salto, o vento che solleva (solo con l'ombrello, se richiesto).
#[derive(Clone, Copy, Debug)]
pub struct Zone { pub a: V2, pub b: V2, pub gravity: f32, pub jump: f32, pub wind: f32, pub umbrella: bool }

/// Lo stato del quadro.
#[derive(Clone, Default)]
pub struct Dream {
	/// 0 è il quadro originale
	pub n: usize,
	pub clock: f64,
	pub vars: [i32; 6],
	pub director: usize,
	pub game: Game,
	pub zones: Vec<Zone>,
	/// oggetti che qui servono, nell'ordine in cui si incontrano, e quelli che non servono
	pub needs: Vec<i32>,
	pub junk: Vec<i32>,
	/// rampe su cui si cammina: da sinistra a destra
	pub ramps: Vec<(V2, V2)>,
	/// i lumi fra cui vola Trilli, e il cielo da cui cadono le stelle
	pub posts: Vec<V2>,
	pub sky: (V2, V2),
	#[cfg(test)]
	pub route: Vec<Step>,
	/// posti dove portano i tasti della modalità debug
	pub places: Vec<(&'static str, V2)>,
	/// quando si attraversa la porta
	pub left_at: f64,
	/// il giocatore è morto e deve scegliere da dove ripartire
	pub dead: bool,
	pub hint: Option<(Rc<str>, &'static str)>,
	/// tratto da passare senza farsi vedere: da x a x, e a che altezza
	pub watch: (f32, f32, f32),
	pub begin: V2,
	tick: i32,
	near: Option<usize>,
	pub caught_at: f64,
	pub width: f32,
	pub top: f32,
}
// variabili condivise
pub const SOLVED: usize = 0;
pub const A: usize = 1;
pub const B: usize = 2;
pub const C: usize = 3;
pub const D: usize = 4;

const DIRECTOR: &str = "Regia";
pub const ROSES: i32 = 5;
/// Il gioco dell'eco: quanto dura ogni luce e quante ce ne sono all'inizio e alla fine.
const FLASH: f64 = 0.75;
const ECHO: (i32, i32) = (3, 4);
/// Il gioco dei bicchieri: si guarda la moneta, poi gli scambi.
const LOOK: f64 = 1.8;
const SWAP: f64 = 0.55;
const SWAPS: usize = 6;
const REVEAL: f64 = 1.8;
/// Il giardiniere: periodo, quando comincia a voltarsi, quando guarda.
pub const WATCH: (f64, f64, f64) = (6.4, 3.4, 4.1);
/// Il cannone: velocità del proiettile e sua gravità.
const BLAST: f32 = 72.0;
const FALL: f32 = 26.0;
pub const MOON: f32 = 13.0;

/// Il giocatore a bordo di qualcosa.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Trip { #[default] No, Ride { obj: usize, vy: f32 }, Aim(usize), Shot { obj: usize, from: V2, vel: V2, t: f32 } }

fn sprite(sheet: &str, w: f32, h: f32, order: i32) -> Option<Sprite> {
	Some(Sprite { sheet: format!("q:{sheet}").into(), frame: 0, order, on: true, alpha: 1.0, size: v2(w, h), ppu: 1.0, pivot: v2(w / 2.0, h / 2.0) })
}
fn thing(name: &str, sheet: &str, at: V2, size: V2, layer: u8, kind: Kind) -> Obj {
	Obj { name: name.into(), alive: true, active: true, layer, pos: at, before: at, scale: v2(1.0, 1.0), spr: sprite(sheet, size.x, size.y, 0), kind, ..Obj::default() }
}
fn hit(off: V2, size: V2, trigger: bool) -> Hit { Hit { off, size, base: size, trigger, on: true } }
fn body(dynamic: bool, gravity: f32) -> Option<Body> { Some(Body { dynamic, gravity, vel: V2::default(), force: V2::default() }) }
fn net(at: V2, sync: bool) -> Option<NetId> { Some(NetId { id: 0, sync, prefab: -1, spawned: false, mine: false, last: v2(f32::NAN, 0.0), from: at, to: at, elapsed: 1.0, hold: 0.0 }) }

/// Costruisce gli oggetti di un quadro dalla sua mappa.
pub fn build(lib: &Library, n: usize) -> (Vec<Obj>, Dream) {
	let mut d = Dream { n, ..Dream::default() };
	let mut o: Vec<Obj> = Vec::new();
	let take = |name: &str| { let mut q = lib.scene.iter().find(|q| &*q.name == name).unwrap().clone(); q.parent = None; q.kids.clear(); q };
	// un segnaposto spento per quello che esiste solo nel primo quadro
	let mut nothing = thing("Nulla", "nulla", v2(0.0, -500.0), v2(1.0, 1.0), DEFAULT, Kind::Still);
	(nothing.alive, nothing.body) = (false, body(false, 0.0));
	o.push(nothing);
	o.push(take("John"));
	o.push(take("Jack"));
	o.push(take("GUI Manager"));
	let mut director = thing(DIRECTOR, "nulla", V2::default(), v2(1.0, 1.0), DEFAULT, Kind::Director);
	(director.spr, director.net) = (None, net(V2::default(), false));
	d.director = o.len();
	o.push(director);
	if n == EPILOGUE {
		(d.width, d.top) = (60.0, 40.0);
		o[1].active = false;
		o[2].active = false;
		for (s, w) in [("room", 60.0), ("bed", 20.0), ("nemo", 6.0)] { o.push(thing(s, s, v2(0.0, 0.0), v2(w, w), DEFAULT, Kind::Still)); }
		return finish(lib, o, d);
	}
	for line in crate::maps::map(n).lines() {
		let line = line.trim();
		if line.is_empty() || line.starts_with('#') { continue; }
		let (line, words) = line.split_once('"').unwrap_or((line, ""));
		let words = words.trim_end_matches('"');
		let w: Vec<&str> = line.split_whitespace().collect();
		let f = |i: usize| w.get(i).map_or(0.0, |s| s.parse::<f32>().unwrap_or_else(|_| panic!("quadro {n}: {line}")));
		let item = |s: &str| ITEMS.iter().position(|i| *i == s).unwrap_or_else(|| panic!("quadro {n}: oggetto {s}")) as i32;
		let path = |i: usize| -> Path {
			let f = |k: usize| f(i + k);
			match w.get(i).copied() {
				None => Path::Rest,
				Some("walk") => Path::Walk(f(1) + ZERO.x, f(2), f(3), f(4)),
				Some("fly") => Path::Fly(f(1), f(2), f(3), f(4)),
				Some("hop") => Path::Hop(f(1), f(2), f(3)),
				Some("swing") => Path::Swing(f(1), f(2), f(3), f(4)),
				Some("slide") => Path::Slide(f(1), f(2), f(3), f(4)),
				Some("line") => Path::Line(f(1), f(2), f(3), f(4), f(5)),
				Some(p) => panic!("quadro {n}: movimento {p}"),
			}
		};
		let block = |x0: f32, x1: f32, y0: f32, y1: f32, sheet: &str, layer: u8| {
			let (at, size) = (v2((x0 + x1) / 2.0, (y0 + y1) / 2.0) + ZERO, v2(x1 - x0, y1 - y0));
			let mut q = thing(sheet, sheet, at, size, layer, Kind::Still);
			q.hits.push(hit(V2::default(), size, false));
			q
		};
		match w[0] {
			"size" => {
				(d.width, d.top) = (f(1), f(2));
				// ai lati e in alto non si esce
				for (x0, x1, y0, y1) in [(-6.0, 0.0, -30.0, 200.0), (f(1), f(1) + 6.0, -30.0, 200.0), (-6.0, f(1) + 6.0, f(2), f(2) + 6.0)] { let mut q = block(x0, x1, y0, y1, "nulla", GROUND_BASE); q.spr = None; o.push(q); }
			}
			"start" => { d.begin = v2(f(1), f(2) + FEET) + ZERO; for k in [1, 2] { let p = d.begin + v2(if k == 1 { 0.0 } else { 7.0 }, 0.0); (o[k].pos, o[k].before) = (p, p); if let Some(n) = &mut o[k].net { (n.from, n.to) = (p, p); } } }
			"needs" => d.needs = w[1..].iter().map(|s| item(s)).collect(),
			// quello che cambia solo per il giocatore automatico: per dove si passa, dove si risolve il gioco, che cosa si usa per arrivare fin lì
			"via" | "play" | "cross" => {
				#[cfg(test)]
				d.route.push(match w[0] { "via" => Step::Via(v2(f(1), f(2))), "play" => Step::Play(v2(f(1), f(2))), _ => Step::Cross(item(w[1]), v2(f(2), f(3))) });
			}
			"junk" => d.junk = w[1..].iter().map(|s| item(s)).collect(),
			"game" => d.game = match w[1] { "roses" => Game::Roses, "fairy" => Game::Fairy, "jugs" => Game::Jugs, "echo" => Game::Echo, "cups" => Game::Cups, "carrots" => Game::Carrots, "stars" => Game::Stars, "car" => Game::Car, "cannon" => Game::Cannon, "goose" => Game::Goose, g => panic!("gioco {g}") },
			"place" => d.places.push((words, v2(f(1), f(2) + FEET) + ZERO)),
			// terreno, piattaforma, muro
			"ground" => o.push(block(f(1), f(2), f(3) - if w.len() > 4 { f(4) } else { 26.0 }, f(3), "ground", GROUND_BASE)),
			// rampa: x0 quota0 x1 quota1, da sinistra a destra; ci si cammina sopra e ci si salta attraverso da sotto
			"ramp" => {
				let (a, b) = (v2(f(1), f(2)) + ZERO, v2(f(3), f(4)) + ZERO);
				d.ramps.push((a, b));
				o.push(thing("ramp", "ramp", (a + b) * 0.5, b - a, DEFAULT, Kind::Still));
			}
			"p" => o.push(block(f(1), f(2), f(3) - 2.0, f(3), "plat", PLATFORM)),
			"wall" => o.push(block(f(1), f(2), f(3), f(4), "wall", GROUND_BASE)),
			// barriera invisibile
			"stop" => { let mut q = block(f(1), f(2), f(3), f(4), "nulla", GROUND_BASE); q.spr = None; o.push(q); }
			"water" => {
				let (x0, x1, y) = (f(1), f(2), f(3));
				let mut q = thing("water", "water", v2((x0 + x1) / 2.0, y) + ZERO, v2(x1 - x0, 24.0), ENEMY, Kind::Still);
				(q.tag, q.body) = (Tag::Enemy, body(false, 0.0));
				q.hits.push(hit(v2(0.0, -4.0), v2(x1 - x0 - 1.0, 4.0), true));
				o.push(q);
			}
			"surface" => o.push(thing("surface", "surface", v2((f(1) + f(2)) / 2.0, f(3)) + ZERO, v2(f(2) - f(1), 1.0), DEFAULT, Kind::Still)),
			// piattaforma mobile: x0 x1 quota movimento
			"lift" => {
				let mut q = block(f(1), f(2), f(3) - 2.0, f(3), w[4], PLATFORM);
				(q.kind, q.body) = (Kind::Mover { path: path(5), home: q.pos, solid: true }, body(false, 0.0));
				o.push(q);
			}
			"ladder" => ladder(&mut o, f(1), f(2), f(3)),
			// nemico: modello x quota larghezza altezza movimento
			"foe" | "hurdle" => {
				let at = v2(f(2), f(3)) + ZERO;
				let mut q = thing(w[1], w[1], at, v2(f(4), f(5)), ENEMY, Kind::Mover { path: path(6), home: at, solid: false });
				if w[0] == "foe" { q.tag = Tag::Enemy; } else { q.kind = Kind::Hurdle { path: path(6), home: at }; q.layer = UI; }
				q.body = body(false, 0.0);
				q.hits.push(hit(v2(0.0, f(5) / 2.0), v2(f(4), f(5)), true));
				o.push(q);
			}
			"diamond" => {
				let mut q = lib.prefabs.iter().find(|p| &*p.name == w[1]).unwrap().clone();
				(q.pos, q.body) = (v2(f(2), f(3)) + ZERO, body(false, 1.0));
				q.before = q.pos;
				q.net = net(q.pos, false);
				o.push(q);
			}
			// cassa: x, quota dove si ferma, ritardo iniziale
			"crate" => {
				let mut q = lib.scene.iter().find(|q| matches!(q.kind, Kind::Acme { .. })).unwrap().clone();
				let at = v2(f(1), f(2) + 60.0) + ZERO;
				(q.pos, q.before, q.parent) = (at, at, None);
				q.kind = Kind::Acme { level: f(2) + ZERO.y + 10.0, delay: 8.0, delay_s: f(3), perc: [0; 8], start: at, landing: true, parked: true, landed: false, at: -1.0 };
				if let Some(n) = &mut q.net { (n.from, n.to) = (at, at); }
				o.push(q);
			}
			// varco: modello x quota larghezza altezza oggetto ("game" = si apre col minigioco) "suggerimento"
			"gate" | "helper" => {
				let at = v2(f(2), f(3)) + ZERO;
				let need = if w[6] == "game" { -1 } else { item(w[6]) };
				#[cfg(test)]
				d.route.push(Step::Obj(o.len()));
				let mut q = thing(w[1], w[1], at, v2(f(4), f(5)), GROUND_BASE, Kind::Gate { need, open: 0.0, words });
				q.net = net(at, false);
				if w[0] == "gate" { q.hits.push(hit(v2(0.0, f(5) / 2.0), v2(f(4), f(5)), false)); }
				o.push(q);
				if need >= 0 { // l'oggetto che serve, sospeso sopra
					let mut q = thing("sign", &format!("item{need}"), at + v2(0.0, f(5) + 4.5), v2(4.0, 4.0), DEFAULT, Kind::Sign(o.len() - 1));
					if w[0] == "helper" { q.pos = at + v2(0.0, f(5) + 3.0); }
					o.push(q);
				}
			}
			// l'oggetto che serve: posato da qualche parte, o chiuso in gabbia finché non si vince il minigioco
			"find" | "prize" => {
				#[cfg(test)]
				d.route.push(Step::Obj(o.len()));
				let i = item(w[1]);
				o.push(thing("prize", &format!("item{i}"), v2(f(2), f(3)) + ZERO, v2(5.0, 6.0), DEFAULT, Kind::Prize { item: i, caged: w[0] == "prize", words }));
			}
			"fairy" => { let at = v2(f(1), f(2)) + ZERO; if d.posts.is_empty() { o.push(thing("toy", "fairy", at, v2(4.0, 4.0), DEFAULT, Kind::Toy(0))); } d.posts.push(at); o.push(thing("fairylamp", "fairylamp", at, v2(1.0, 1.0), DEFAULT, Kind::Still)); }
			"sky" => { d.sky = (v2(f(1), f(3)) + ZERO, v2(f(2), f(4)) + ZERO); for i in 0..SHOWER.len() { o.push(thing("toy", "fallingstar", d.sky.1, v2(4.0, 4.0), DEFAULT, Kind::Toy(i as i32))); } }
			"npc" => { let at = v2(f(2), f(3)) + ZERO; o.push(thing(w[1], w[1], at, v2(6.0, 9.0), DEFAULT, Kind::Npc(words))); }
			// arredo: modello x quota profondità grandezza
			"deco" => {
				let mut q = thing(w[1], w[1], v2(f(2), f(3)) + ZERO, v2(1.0, 1.0), DEFAULT, Kind::Still);
				q.z = f(4);
				let k = if w.len() > 5 { f(5) } else { 1.0 };
				q.scale = v2(k, k.abs());
				o.push(q);
			}
			"spring" => {
				let mut q = thing("spring", w[1], v2(f(2), f(3)) + ZERO, v2(8.0, 4.0), DEFAULT, Kind::Spring(f(4), -1.0));
				q.body = body(false, 0.0);
				q.hits.push(hit(v2(0.0, 2.0), v2(7.0, 3.6), true));
				o.push(q);
			}
			"zone" => d.zones.push(Zone { a: v2(f(1), f(3)) + ZERO, b: v2(f(2), f(4)) + ZERO, gravity: f(5), jump: f(6), wind: 0.0, umbrella: false }),
			"wind" => {
				let (a, b) = (v2(f(1), f(3)) + ZERO, v2(f(2), f(4)) + ZERO);
				d.zones.push(Zone { a, b, gravity: 1.0, jump: 1.0, wind: f(5), umbrella: w.get(7) == Some(&"umbrella") });
				o.push(thing("wind", w[6], v2((a.x + b.x) / 2.0, a.y), b - a, DEFAULT, Kind::Still));
			}
			// pezzi dei minigiochi
			"panel" => { let at = v2(f(3), f(4)) + ZERO; let mut q = thing("panel", w[1], at, v2(5.0, 5.0), DEFAULT, Kind::Panel(f(2) as i32, words)); q.body = body(false, 0.0); o.push(q); }
			"watch" => { d.watch = (f(1) + ZERO.x, f(2) + ZERO.x, f(4) + ZERO.y + FEET); o.push(thing("watcher", w[5], v2(f(3), f(4)) + ZERO, v2(6.0, 12.0), DEFAULT, Kind::Watcher)); }
			// mezzo: modello x quota arrivo-x arrivo-quota
			"ride" => {
				#[cfg(test)]
				d.route.push(Step::Obj(o.len()));
				let at = v2(f(2), f(3)) + ZERO; o.push(thing("ride", w[1], at, v2(9.0, 7.0), DEFAULT, Kind::Ride { home: at, goal: v2(f(4), f(5)) + ZERO, air: w[1] == "goose" }));
			}
			"cannon" => {
				#[cfg(test)]
				d.route.push(Step::Obj(o.len()));
				let at = v2(f(1), f(2)) + ZERO; o.push(thing("cannon", "cannon", at, v2(8.0, 8.0), DEFAULT, Kind::Cannon { moon: v2(f(3), f(4)) + ZERO, land: v2(f(5), f(6) + FEET) + ZERO })); o.push(thing("moon", "moon", v2(f(3), f(4)) + ZERO, v2(20.0, 20.0), DEFAULT, Kind::Still));
			}
			"back" => { let at = v2(f(1), f(2)) + ZERO; o.push(thing("back", "back", at, v2(8.0, 12.0), DEFAULT, Kind::Npc("This door is locked: there is no way back."))); }
			"door" => {
				#[cfg(test)]
				d.route.push(Step::Obj(o.len()));
				let at = v2(f(1), f(2)) + ZERO;
				let mut q = thing("Door", "door", at, v2(8.0, 12.0), 22, Kind::End);
				q.hits.push(hit(v2(0.0, 5.0), v2(4.0, 9.0), true));
				q.net = net(at, false);
				o.push(q);
			}
			c => panic!("quadro {n}: comando {c}"),
		}
	}
	d.places.push(("Exit door", o.iter().find(|q| matches!(q.kind, Kind::End)).unwrap().pos + v2(-10.0, FEET)));
	finish(lib, o, d)
}
fn finish(_: &Library, mut o: Vec<Obj>, d: Dream) -> (Vec<Obj>, Dream) {
	for (i, q) in o.iter_mut().enumerate() { q.uid = i as u32 + 1; }
	let mut id = 0;
	for n in o.iter_mut().filter_map(|q| q.net.as_mut()) { id += 1; n.id = id; }
	(o, d)
}
/// Una scala come quelle del primo quadro: in cima un pezzo solido, in fondo uno che fa scendere, in mezzo i pioli.
fn ladder(o: &mut Vec<Obj>, x: f32, y0: f32, y1: f32) {
	let mut piece = |y: f32, h: f32, layer: u8, trigger: bool, frame: u32| {
		let mut q = thing("ladder", "ladder", v2(x, y) + ZERO, v2(4.0, h), layer, Kind::Still);
		q.spr.as_mut().unwrap().frame = frame;
		q.hits.push(hit(V2::default(), v2(4.0, h), trigger));
		o.push(q);
	};
	piece(y1 + 3.0, 2.0, 13, true, 0);
	piece(y1 + 1.0, 2.0, 13, true, 1);
	piece(y1 - 1.0, 2.0, LADDER_GROUND, false, 1);
	let n = ((y1 - y0 - 4.0) / 2.0).round() as i32;
	for i in 0..n { piece(y1 - 3.0 - 2.0 * i as f32, 2.0, LADDER, true, 1); }
	piece(y0 + 1.0, 2.0, LADDER_DW, true, 2);
}

// ---- minigiochi: conti che valgono per tutti e due i giocatori ----
/// Quale luce è accesa adesso nel gioco dell'eco; None quando tocca al giocatore.
pub fn echo_light(d: &Dream) -> Option<Option<i32>> {
	let t = d.clock - d.vars[B] as f64 / 100.0;
	let k = (t / FLASH).floor();
	if t < 0.0 { return Some(None); }
	if k >= d.vars[C] as f64 { return None; }
	Some((t / FLASH - k < 0.75).then_some(d.vars[A] >> (2 * k as i32) & 3))
}
/// Gli scambi dei tre bicchieri: posizione (0..2, con la virgola mentre si muovono) e quanto passa davanti.
pub fn cups_at(d: &Dream) -> [(f32, f32); 3] {
	let t = d.clock - d.vars[B] as f64 / 100.0 - LOOK;
	let mut slot = [0usize, 1, 2]; // dove sta ogni bicchiere
	let mut r = Rng(d.vars[A] as u64 * 7919 + 1);
	for s in 0..SWAPS {
		let still = (r.unit() * 3.0) as usize % 3;
		let begin = s as f64 * SWAP;
		if t < begin { break; }
		let (a, b) = match still { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
		let k = ((t - begin) / SWAP).min(1.0) as f32;
		if k < 1.0 {
			let e = k * k * (3.0 - 2.0 * k);
			return std::array::from_fn(|i| {
				let arc = (k * PI).sin();
				if slot[i] == a { (lerp(a as f32, b as f32, e), arc) } else if slot[i] == b { (lerp(b as f32, a as f32, e), -arc) } else { (slot[i] as f32, 0.0) }
			});
		}
		for s in &mut slot { if *s == a { *s = b; } else if *s == b { *s = a; } }
	}
	std::array::from_fn(|i| (slot[i] as f32, 0.0))
}
/// Il bicchiere con la moneta.
pub fn cups_coin(d: &Dream) -> usize { (d.vars[A] % 3) as usize }
/// Quanto è sollevato un bicchiere.
pub fn cup_lift(d: &Dream, i: usize) -> f32 {
	let t = d.clock - d.vars[B] as f64 / 100.0;
	let up = |t: f64, end: f64| ((t.min(end - t)) * 3.0).clamp(0.0, 1.0) as f32;
	if d.vars[SOLVED] != 0 { return if i == cups_coin(d) { 1.0 } else { 0.0 }; }
	if d.vars[C] > 0 { let r = d.clock - d.vars[D] as f64 / 100.0; return if i == d.vars[C] as usize - 1 || (r > REVEAL * 0.35 && i == cups_coin(d)) { up(r, REVEAL) } else { 0.0 }; }
	if i == cups_coin(d) { up(t, LOOK) } else { 0.0 }
}
fn cups_ready(d: &Dream) -> bool { d.vars[C] == 0 && d.clock - d.vars[B] as f64 / 100.0 > LOOK + SWAP * SWAPS as f64 }
/// Trilli resta un poco su un lume e poi vola al successivo; presa, scappa subito.
const STAY: f64 = 2.4;
const DART: f64 = 1.1;
pub fn fairy_at(d: &Dream) -> V2 {
	let n = d.posts.len() as i64;
	let t = d.clock - d.vars[B] as f64 / 100.0;
	let k = (t / (STAY + DART)).floor();
	let post = |s: i64| d.posts[(d.vars[C] as i64 + s * d.vars[D].max(1) as i64).rem_euclid(n) as usize];
	let e = (((t - k * (STAY + DART) - STAY) / DART).clamp(0.0, 1.0)) as f32;
	let e = e * e * (3.0 - 2.0 * e);
	let c = d.clock as f32;
	post(k as i64).lerp(post(k as i64 + 1), e) + v2(0.7 * (c * 3.1).sin(), 5.0 + 0.6 * (c * 4.3).sin() + 5.0 * (e * PI).sin())
}
/// Le stelle cadenti: ogni quanto parte ciascuna. In fondo alla caduta riposano un momento.
const SHOWER: [f64; 3] = [3.4, 4.1, 4.9];
/// A che caduta è la stella, dov'è e se si vede.
pub fn star_at(d: &Dream, i: usize) -> (i32, V2, bool) {
	let u = d.clock / SHOWER[i];
	let lap = u.floor();
	let q = ((u - lap) * 1.12) as f32;
	let x = Rng((lap as u64 * 31 + i as u64 * 7 + d.vars[C] as u64 * 101).wrapping_mul(0x9E37_79B9) + 1).unit();
	let lap = lap as i32 & 1023;
	let (a, b) = d.sky;
	(lap, v2(lerp(a.x + 2.0, b.x - 2.0, x), lerp(b.y, a.y, q)), q < 1.0 && d.vars[D] >> (10 * i) & 1023 != lap && d.vars[B] != 0 && d.vars[SOLVED] == 0)
}
const STARS: i32 = 6;
/// Le due brocche: quanta acqua tengono, e quanta ne vuole il secchio.
pub const JUGS: (i32, i32) = (5, 3);
const GALLONS: i32 = 4;
const CARROTS: i32 = 4;
/// Quanto manca a vincere il minigioco: fatti e in tutto.
pub fn progress(d: &Dream) -> (i32, i32) {
	let v = &d.vars;
	let (a, b) = match d.game {
		Game::Roses => (v[A].count_ones() as i32, ROSES),
		Game::Fairy => (v[A], 3),
		Game::Echo => (if v[C] > ECHO.0 { 1 } else { 0 }, 2),
		Game::Carrots => (v[A].count_ones() as i32, CARROTS),
		Game::Stars => (v[A], STARS),
		_ => (0, 1),
	};
	(if v[SOLVED] != 0 { b } else { a.min(b) }, b)
}
/// Il giardiniere: 0 lavora, 1 si sta voltando, 2 guarda.
pub fn watching(d: &Dream) -> u32 { let t = d.clock.rem_euclid(WATCH.0); if t > WATCH.2 { 2 } else if t > WATCH.1 { 1 } else { 0 } }
/// L'alzo del cannone in gradi, avanti e indietro.
pub fn cannon_angle(d: &Dream) -> f32 { 55.0 + 25.0 * ((d.clock * 1.1).sin() as f32) }

impl World {
	pub fn dream(&self) -> bool { self.d.n > 0 }
	/// La stessa partita in un altro quadro: gli oggetti raccolti si perdono, i punti restano.
	pub fn fresh(&self, n: usize) -> World {
		let mut w = World::at(&self.lib, self.rng.0 ^ (self.now * 1000.0) as u64 ^ (n as u64) << 40, n);
		(w.linked, w.music_volume, w.help, w.pick, w.debug) = (self.linked, self.music_volume, self.help, self.pick.map(|_| 0), self.debug);
		w.away = self.away;
		w.gui.points_other = self.gui.points_other;
		if n > 0 { w.gui.points = self.gui.points; }
		w.points0 = w.gui.points;
		w
	}
	/// Il quadro da capo, con i punti che si avevano entrando.
	pub fn again(&self) -> World {
		let mut w = self.fresh(self.d.n);
		if self.d.n > 0 { (w.gui.points, w.points0) = (self.points0, self.points0); }
		w
	}
	fn clock100(&self) -> i32 { (self.d.clock * 100.0) as i32 }
	fn share(&mut self) { let v = self.d.vars; self.rpc(self.d.director, Rpc::Vars(v), To::Others); }
	fn solved(&mut self) {
		if self.d.vars[SOLVED] != 0 { return; }
		self.d.vars[SOLVED] = 1;
		self.share();
		for i in 0..self.o.len() { if let Kind::Gate { need: -1, open, .. } = self.o[i].kind { if open == 0.0 { self.rpc(i, Rpc::Open, To::All); } } }
	}

	// ---- tempo ----
	pub fn dream_fixed(&mut self) {
		if self.d.n == 0 { return; }
		self.d.clock += STEP as f64;
		let t = self.d.clock;
		for i in 0..self.o.len() {
			if let Kind::Toy(k) = self.o[i].kind {
				let (at, on) = if self.d.game == Game::Fairy { (fairy_at(&self.d), true) } else { let s = star_at(&self.d, k as usize); (s.1, s.2) };
				let o = &mut self.o[i];
				if (at - o.pos).len() > 6.0 { o.before = at; o.stepped = false; } else { o.stepped = true; }
				if at.x != o.pos.x { o.scale.x = sign(at.x - o.pos.x); }
				o.pos = at;
				o.spr.as_mut().unwrap().on = on;
				continue;
			}
			let (path, home, solid) = match self.o[i].kind { Kind::Mover { path, home, solid } => (path, home, solid), Kind::Hurdle { path, home } => (path, home, false), _ => continue };
			let (to, dir, seen) = path.at(home, t);
			let o = &mut self.o[i];
			let v = (to - o.pos) * (1.0 / STEP);
			o.body.as_mut().unwrap().vel = v;
			if !solid { o.scale.x = o.scale.x.abs() * dir; o.hits[0].on = seen; o.spr.as_mut().unwrap().on = seen; }
		}
		if self.is_server() {
			self.d.tick += 1;
			if self.d.tick % 25 == 0 { let c = self.d.clock as f32; self.rpc(self.d.director, Rpc::Clock(c), To::Others); }
			self.referee();
		}
	}
	/// Chi comanda il mondo fa da arbitro nei minigiochi.
	fn referee(&mut self) {
		let now = self.clock100();
		let d = &mut self.d;
		if d.vars[SOLVED] != 0 { return; }
		match d.game {
			Game::Roses if d.vars[B] == 0 => {
				// una disposizione che si può sempre risolvere: si parte dalla fine e si toccano rose a caso
				let mut bits = (1 << ROSES) - 1;
				while bits == (1 << ROSES) - 1 { for i in 0..ROSES { if self.rng.unit() < 0.5 { bits ^= rose(i); } } }
				(d.vars[A], d.vars[B]) = (bits, 1);
				self.share();
			}
			Game::Echo if d.vars[C] == 0 => {
				let mut last = -1;
				let mut seq = 0;
				for k in 0..ECHO.1 { let mut i; loop { i = (self.rng.unit() * 4.0) as i32 & 3; if i != last { break; } } last = i; seq |= i << (2 * k); }
				(d.vars[A], d.vars[B], d.vars[C], d.vars[D]) = (seq, now + 200, ECHO.0, 0);
				self.share();
			}
			Game::Fairy if d.vars[D] == 0 => {
				let n = d.posts.len() as f32;
				(d.vars[B], d.vars[C], d.vars[D]) = (now, (self.rng.unit() * n) as i32, 1 + (self.rng.unit() * (n - 1.0)) as i32);
				self.share();
			}
			Game::Stars if d.vars[B] == 0 => { (d.vars[B], d.vars[C], d.vars[D]) = (1, 1 + (self.rng.unit() * 9999.0) as i32, 0x3FFF_FFFF); self.share(); }
			// se nessuno risponde la sequenza si ripete
			Game::Echo if now - d.vars[B] > (d.vars[C] as f64 * FLASH * 100.0) as i32 + 1200 => { (d.vars[B], d.vars[D]) = (now + 60, 0); self.share(); }
			Game::Cups if d.vars[A] == 0 || (d.vars[C] > 0 && now - d.vars[D] > (REVEAL * 100.0) as i32) => {
				(d.vars[A], d.vars[B], d.vars[C]) = (1 + (self.rng.unit() * 9999.0) as i32, now + 60, 0);
				self.share();
			}
			_ => {}
		}
	}
	/// Una mossa in un minigioco, decisa da chi comanda anche quando la fa l'altro.
	fn act(&mut self, i: i32) {
		let now = self.clock100();
		if self.d.vars[SOLVED] != 0 { return; }
		let d = &mut self.d;
		match d.game {
			Game::Roses if (0..ROSES).contains(&i) => {
				d.vars[A] ^= rose(i);
				let done = d.vars[A] == (1 << ROSES) - 1;
				self.share();
				if done { self.solved(); }
			}
			Game::Echo if echo_light(d).is_none() => {
				if i == d.vars[A] >> (2 * d.vars[D]) & 3 {
					d.vars[D] += 1;
					if d.vars[D] == d.vars[C] {
						if d.vars[C] == ECHO.1 { self.solved(); return; }
						(d.vars[B], d.vars[C], d.vars[D]) = (now + 120, d.vars[C] + 1, 0);
					}
				} else { (d.vars[B], d.vars[D]) = (now + 120, 0); }
				self.share();
			}
			Game::Cups if cups_ready(d) => {
				let at = cups_at(d);
				let Some(cup) = (0..3).find(|&c| at[c].0.round() as i32 == i) else { return };
				if cup == cups_coin(d) { self.solved(); return; }
				(d.vars[C], d.vars[D]) = (cup as i32 + 1, now);
				self.share();
			}
			// i salti di Trilli sono contati, così la stessa presa non vale due volte
			Game::Fairy if i == d.vars[A] => {
				let n = d.posts.len() as i32;
				let k = ((d.clock - d.vars[B] as f64 / 100.0) / (STAY + DART)).floor() as i32;
				let here = (d.vars[C] + k * d.vars[D]).rem_euclid(n);
				(d.vars[A], d.vars[B], d.vars[C], d.vars[D]) = (i + 1, now - (STAY * 100.0) as i32, here, 1 + (self.rng.unit() * (n - 1) as f32) as i32);
				let done = d.vars[A] == 3;
				self.share();
				if done { self.solved(); }
			}
			Game::Jugs => {
				let (big, small) = (d.vars[A], d.vars[B]);
				(d.vars[A], d.vars[B]) = match i {
					0 => (if big == JUGS.0 { 0 } else { JUGS.0 }, small),
					1 => (big, if small == JUGS.1 { 0 } else { JUGS.1 }),
					2 => { let q = big.min(JUGS.1 - small); (big - q, small + q) }
					_ => { let q = small.min(JUGS.0 - big); (big + q, small - q) }
				};
				let done = d.vars[A] == GALLONS;
				self.share();
				if done { self.solved(); }
			}
			Game::Carrots if (0..CARROTS).contains(&i) => {
				d.vars[A] |= 1 << i;
				let done = d.vars[A] == (1 << CARROTS) - 1;
				self.share();
				if done { self.solved(); }
			}
			// la mossa dice quale stella e quale caduta
			Game::Stars => {
				let s = (i & 3) as usize;
				let (lap, _, on) = star_at(d, s);
				if s >= SHOWER.len() || !on || (lap - (i >> 2)) & 1023 > 1 { return; }
				d.vars[D] = d.vars[D] & !(1023 << (10 * s)) | lap << (10 * s);
				d.vars[A] += 1;
				let done = d.vars[A] >= STARS;
				self.share();
				if done { self.solved(); }
			}
			Game::Car | Game::Goose | Game::Cannon => self.solved(),
			_ => {}
		}
	}
	pub fn director_says(&mut self, r: Rpc) {
		match r {
			Rpc::Vars(v) => { if self.is_client() { self.d.vars = v; } }
			Rpc::Act(i) => if self.is_server() { self.act(i); },
			Rpc::Clock(c) => if self.is_client() { let e = c as f64 - self.d.clock; self.d.clock += if e.abs() > 0.25 { e } else { e * 0.1 }; },
			_ => {}
		}
	}
	pub fn dream_update(&mut self) {
		if self.d.n == EPILOGUE {
			// alla fine lo sguardo sale, per lasciare posto alle scritte
			let k = ((self.d.clock as f32 - 11.8) / 1.2).clamp(0.0, 1.0);
			self.cam = v2(0.0, 11.0 + 6.0 * k * k * (3.0 - 2.0 * k));
			self.ortho = 17.0;
			// le didascalie, come nelle vecchie tavole a fumetti
			let t = self.d.clock;
			let s = if t < 1.2 { "" } else if t < 4.8 { "Nemo steps through the door, and Slumberland drops away under his feet..." } else if t < 6.2 { "" } else if t < 9.0 { "BUMP!" } else { "Nemo! Back to sleep! That is what you get for eating cheese before bed!" };
			self.d.hint = (!s.is_empty()).then(|| ("".into(), s));
			if self.d.clock > 13.0 && !self.ended {
				self.ended = true;
				let (a, b) = (self.gui.points, self.gui.points_other);
				let t = if b > 0 { format!("THE END\nJohn: {} pts   Jack: {} pts", if self.me == 2 { b } else { a }, if self.me == 2 { a } else { b }) } else { format!("THE END\n{a} pts") };
				self.gui.set_text(&t);
			}
			return;
		}
		let me = self.me.max(1) - 1;
		let at = self.o[self.players[me].obj].pos;
		let mut near: Option<(f32, usize)> = None;
		for i in 0..self.o.len() {
			if !self.o[i].alive || !self.o[i].active { continue; }
			let p = self.o[i].pos;
			let far = v2(p.x - at.x, p.y + FEET - at.y);
			match self.o[i].kind {
				Kind::Gate { open, .. } if open > 0.0 => {
					let k = ((self.now - open) / 1.8) as f32;
					if k >= 1.0 { self.o[i].spr.as_mut().unwrap().on = false; } else { self.o[i].spr.as_mut().unwrap().alpha = (2.0 - 2.0 * k).min(1.0); }
				}
				Kind::Prize { item, caged, .. } => {
					let s = self.offered(item, caged);
					self.o[i].spr.as_mut().unwrap().on = s > 0;
					if s == 1 && far.x.abs() < 6.0 && far.y.abs() < 9.0 && near.is_none_or(|n| far.x.abs() < n.0) && !self.o[i].words().is_empty() { near = Some((far.x.abs(), i)); }
				}
				Kind::Gate { .. } | Kind::Npc(_) | Kind::Panel(..) | Kind::Cannon { .. } | Kind::Ride { .. } if far.y.abs() < 9.0 => {
					// un poco più lontano dai varchi, che non si possono attraversare
					let reach = if matches!(self.o[i].kind, Kind::Gate { .. }) { 13.0 } else { 6.0 };
					if far.x.abs() < reach && near.is_none_or(|n| far.x.abs() < n.0) && !self.o[i].words().is_empty() { near = Some((far.x.abs(), i)); }
				}
				Kind::Sign(g) => if !matches!(self.o[g].kind, Kind::Gate { open: 0.0, .. }) { self.destroy(i); },
				Kind::Watcher => self.o[i].spr.as_mut().unwrap().frame = watching(&self.d),
				_ => {}
			}
		}
		// il mezzo segue chi lo guida, su tutti e due i computer
		for i in 0..self.o.len() {
			let Kind::Ride { home, air, .. } = self.o[i].kind else { continue };
			let driver = (0..2).find(|&k| self.players[k].state == if air { 13 } else { 12 } && self.o[self.players[k].obj].active);
			let to = driver.map_or(home, |k| self.draw_pos(self.players[k].obj) - v2(0.0, FEET));
			self.set_pos(i, to);
		}
		let near = near.map(|n| n.1);
		self.d.near = near;
		self.d.hint = near.and_then(|i| { let w = self.o[i].words(); (!w.is_empty()).then(|| (self.o[i].name.clone(), w)) });
	}

	// ---- il giocatore nei quadri ----
	/// Regole della zona in cui si trova.
	pub fn zone(&self, p: V2) -> Zone {
		self.d.zones.iter().find(|z| p.x >= z.a.x && p.x <= z.b.x && p.y >= z.a.y && p.y <= z.b.y).copied()
			.unwrap_or(Zone { a: p, b: p, gravity: 1.0, jump: 1.0, wind: 0.0, umbrella: false })
	}
	/// La piattaforma mobile sotto i piedi: la sua velocità.
	pub fn carried(&self, p: V2) -> Option<V2> {
		if self.d.n == 0 { return None; }
		self.o.iter().find(|o| o.alive && matches!(o.kind, Kind::Mover { solid: true, .. }) && {
			let h = o.hits[0].size;
			(p.x - o.pos.x).abs() < h.x / 2.0 + 2.8 && (p.y - 4.03 - (o.pos.y + h.y / 2.0)).abs() < 0.35
		}).map(|o| o.body.unwrap().vel)
	}
	fn closed_gate(&self, k: usize, w: i32) -> Option<usize> {
		let p = self.o[self.players[k].obj].pos;
		self.o.iter().position(|o| matches!(o.kind, Kind::Gate { need, open: 0.0, .. } if need == w) && (o.pos.x - p.x).abs() < 15.0 && (o.pos.y + FEET - p.y).abs() < 13.0)
	}
	/// Usa un oggetto in un quadro nuovo. False se è uno di quelli del primo quadro, con le regole di sempre.
	pub fn use_in_dream(&mut self, k: usize, w: i32) -> bool {
		if let Some(g) = self.closed_gate(k, w) {
			self.gui.delete();
			self.face(k, sign(self.o[g].pos.x - self.o[self.players[k].obj].pos.x));
			self.rpc(g, Rpc::Open, To::All);
			return true;
		}
		if w == DUST || (w == UMBRELLA && self.d.needs.contains(&UMBRELLA)) { if self.players[k].power.is_some() { return true; } self.set_power(k, Some(w)); return true; }
		if w == 1 || w == 5 { return false; }
		// un oggetto che qui serve non si butta via: chi lo usa nel posto sbagliato resta perplesso
		if !self.d.needs.contains(&w) { self.gui.delete(); }
		self.puzzled(k);
		true
	}
	/// Che cosa c'è in una cassa: cianfrusaglie, o un poco di invulnerabilità. Quello che serve per andare avanti non viene dal cielo.
	pub fn crate_gift(&mut self) -> i32 {
		if self.rng.unit() < 0.4 { return 5; }
		let i = (self.rng.unit() * self.d.junk.len() as f32) as usize;
		self.d.junk[i.min(self.d.junk.len() - 1)]
	}
	/// Un oggetto essenziale per chi gioca qui: 0 non c'è (lo ha già, o non serve più), 1 è ancora in gabbia, 2 si può prendere.
	pub fn offered(&self, item: i32, caged: bool) -> u8 {
		let k = self.me.max(1) - 1;
		if self.gui.weapons.iter().any(|w| w.kind == item) || self.players[k].power.is_some_and(|p| p.0 == item) { return 0; }
		let mut gates = self.o.iter().filter_map(|o| if let Kind::Gate { need, open, .. } = o.kind { (need == item).then_some(open) } else { None }).peekable();
		if gates.peek().is_some() && gates.all(|t| t > 0.0) { return 0; }
		if caged && self.d.vars[SOLVED] == 0 { 1 } else { 2 }
	}
	/// Quello che si prende toccandolo: gli oggetti essenziali, Trilli, le stelle.
	fn touch(&mut self, k: usize) {
		let p = self.o[self.players[k].obj].pos;
		if self.players[k].state < 0 { return; }
		for i in 0..self.o.len() {
			match self.o[i].kind {
				Kind::Prize { item, caged, .. } => {
					let far = self.o[i].pos + v2(0.0, FEET) - p;
					if far.x.abs() > 4.6 || far.y.abs() > 6.0 || self.offered(item, caged) != 2 { continue; }
					// a mani piene si lascia una cianfrusaglia
					if self.gui.weapons.len() >= 8 { if let Some(j) = self.gui.weapons.iter().position(|w| !self.d.needs.contains(&w.kind)) { self.gui.drop(j); } }
					self.gui.take(item);
					self.sound(Sfx::DrinkBoom, i, 30.0, 0.5);
					self.gui.fading(LABELS[item as usize], 1.8, self.now);
				}
				Kind::Toy(s) => {
					let far = self.o[i].pos - p;
					if self.d.vars[SOLVED] != 0 || far.x.abs() > 5.0 || far.y.abs() > 6.0 || self.now < self.d.caught_at || !self.o[i].spr.as_ref().unwrap().on { continue; }
					let code = if self.d.game == Game::Fairy { self.d.vars[A] } else { s | star_at(&self.d, s as usize).0 << 2 };
					self.d.caught_at = self.now + 0.4;
					self.sound(Sfx::Ice, i, 30.0, 0.8);
					self.rpc(self.d.director, Rpc::Act(code), To::Server);
				}
				_ => {}
			}
		}
	}
	/// La rampa sotto i piedi: a che quota è, e quanto sale andando a destra. Conta il piede più alto.
	pub fn slope(&self, p: V2) -> Option<(f32, f32)> {
		self.d.ramps.iter().find_map(|&(a, b)| {
			if p.x < a.x - 3.0 || p.x > b.x + 3.0 { return None; }
			let m = (b.y - a.y) / (b.x - a.x);
			let x = p.x + 3.0 * sign(m);
			let y = a.y + (x.clamp(a.x, b.x) - a.x) * m;
			let over = p.y - FEET - y;
			(over > -1.7 && over < 0.75).then_some((y, if x > a.x && x < b.x { m } else { 0.0 }))
		})
	}
	/// Contatti con gli oggetti nuovi, dalla parte del giocatore.
	pub fn dream_enter(&mut self, k: usize, b: usize) {
		let falls = self.vel(self.players[k].obj).y <= 1.0;
		match self.o[b].kind {
			Kind::Spring(power, _) if falls => {
				self.o[b].kind = Kind::Spring(power, self.now);
				self.spring(k, power);
				self.sound(Sfx::Ice, b, 20.0, 0.7);
			}
			_ => {}
		}
	}
	/// Comandi e regole speciali, prima della fisica. True se il giocatore non si muove da solo.
	pub fn dream_player(&mut self, k: usize) -> bool {
		if self.d.n == 0 { return false; }
		if self.d.dead { return true; }
		let i = self.players[k].obj;
		let input = self.input;
		let p = self.o[i].pos;
		self.touch(k);
		match self.players[k].trip {
			Trip::No => {}
			Trip::Ride { obj, mut vy } => {
				let Kind::Ride { home, goal, air } = self.o[obj].kind else { return false };
				// la strada (o la rotta) può salire
				let (a, b) = self.d.ramps.iter().copied().find(|r| !air && r.0.x > home.x && r.1.x < goal.x).unwrap_or((home, goal));
				let along = |x: f32| lerp(a.y, b.y, ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0)) + FEET;
				let base = along(p.x);
				let mut q = p;
				if air {
					q.x += 17.0 * STEP;
					vy = toward(vy, if input.up || input.jump { 17.0 } else if input.down { -17.0 } else { 0.0 }, 70.0 * STEP);
					q.y = (q.y + vy * STEP).clamp(base - 4.0, base + 34.0);
				} else {
					q.x += 26.0 * STEP;
					if q.y <= base + 0.05 && input.jump { vy = 27.0; }
					vy -= if input.jump && vy > 0.0 { 42.0 } else { 75.0 } * STEP;
					let up = q.y - base;
					let base = along(q.x);
					q.y = base + (up + vy * STEP).max(0.0);
					if q.y <= base + 0.05 { vy = 0.0; }
				}
				self.players[k].trip = Trip::Ride { obj, vy };
				self.shift(i, q - p);
				let me = crate::physics::Rect { c: q - v2(0.0, 1.2), h: v2(3.2, 2.2) };
				let bump = self.o.iter().any(|o| o.alive && matches!(o.kind, Kind::Hurdle { .. }) && o.hits[0].on && crate::physics::shape(o, &o.hits[0]).touches(&me));
				if bump {
					self.sound(Sfx::Explosion, i, 20.0, 0.7);
					self.gui.fading("Crash!\nTry again", 1.6, self.now);
					self.trip_over(k, home + v2(-9.0, FEET));
				} else {
					// il casello si alza mentre si arriva
					if q.x >= goal.x - 20.0 && self.d.vars[SOLVED] == 0 { self.rpc(self.d.director, Rpc::Act(0), To::Server); }
					if q.x >= goal.x { self.trip_over(k, goal + v2(0.0, FEET)); }
				}
				return true;
			}
			Trip::Aim(obj) => {
				let at = self.o[obj].pos;
				self.set_pos(i, at + v2(0.0, FEET));
				if input.left || input.down && self.players[k].released { self.trip_over(k, at + v2(-10.0, FEET)); return true; }
				if input.jump && self.players[k].released {
					let a = cannon_angle(&self.d) * DEG;
					let dir = v2(a.cos(), a.sin());
					self.sound(Sfx::Explosion, i, 60.0, 1.0);
					self.players[k].state = 15;
					self.players[k].trip = Trip::Shot { obj, from: at + v2(0.0, FEET) + dir * 7.0, vel: dir * BLAST, t: 0.0 };
				}
				if !input.jump && !input.down { self.players[k].released = true; }
				return true;
			}
			Trip::Shot { obj, from, vel, t } => {
				let Kind::Cannon { moon, land } = self.o[obj].kind else { return false };
				let t = t + STEP;
				let q = from + vel * t - v2(0.0, FALL * t * t / 2.0);
				self.shift(i, q - p);
				self.players[k].trip = Trip::Shot { obj, from, vel, t };
				if (q - moon).len() < MOON { self.rpc(self.d.director, Rpc::Act(0), To::Server); self.trip_over(k, land); }
				else if q.y < from.y - 4.0 {
					self.gui.fading("Missed the Moon!\nTry again", 1.8, self.now);
					let at = self.o[obj].pos;
					self.trip_over(k, at + v2(-10.0, FEET));
				}
				return true;
			}
		}
		if self.players[k].state >= 0 {
			// passare di soppiatto: chi si muove mentre il giardiniere guarda torna indietro
			let (a, b, y) = self.d.watch;
			if a < b && self.d.vars[SOLVED] == 0 && p.x > a && p.x < b && (p.y - y).abs() < 14.0 && watching(&self.d) == 2 && self.d.clock.rem_euclid(WATCH.0) > WATCH.2 + 0.3 && (input.left || input.right || input.jump || input.down) && !self.players[k].inv {
				if self.now > self.d.caught_at {
					self.d.caught_at = self.now + 1.0;
					self.sound(Sfx::Roar, i, 30.0, 0.7);
					self.gui.fading("Stop thief!", 1.6, self.now);
					self.trip_over(k, v2(a - 6.0, y));
				}
				return false;
			}
			if let (Some(n), true) = (self.d.near, input.down && self.players[k].grounded) {
				if self.players[k].pushed { return false; }
				self.players[k].pushed = true;
				match self.o[n].kind {
					Kind::Panel(i, _) => { self.sound(Sfx::Ice, n, 30.0, 0.8); self.rpc(self.d.director, Rpc::Act(i), To::Server); }
					Kind::Ride { home, air, .. } if self.helped() => { self.board(k, home + v2(0.0, FEET), if air { 13 } else { 12 }, Trip::Ride { obj: n, vy: 0.0 }); return true; }
					Kind::Cannon { .. } if self.helped() => { let at = self.o[n].pos; self.board(k, at + v2(0.0, FEET), 14, Trip::Aim(n)); return true; }
					_ => {}
				}
			} else if !input.down { self.players[k].pushed = false; }
		}
		false
	}
	/// Il cannone va caricato e l'oca va sfamata, prima.
	fn helped(&self) -> bool { !self.o.iter().any(|o| matches!(o.kind, Kind::Gate { open: 0.0, .. }) && o.hits.is_empty()) }
	pub fn opened(&mut self, i: usize) {
		let now = self.now.max(0.001);
		let Kind::Gate { open, .. } = &mut self.o[i].kind else { return };
		if *open > 0.0 { return; }
		*open = now;
		for h in &mut self.o[i].hits { h.on = false; }
		self.o[i].spr.as_mut().unwrap().frame = 1;
		self.sound(Sfx::DrinkBoom, i, 30.0, 0.5);
	}
	/// Tasti della modalità debug di questo quadro: i posti, gli oggetti che servono e il quadro seguente.
	pub fn dream_cheats(&self) -> Vec<(&'static str, Option<i32>)> {
		let mut l: Vec<(&'static str, Option<i32>)> = self.d.places.iter().map(|p| (p.0, None)).collect();
		l.extend(self.d.needs.iter().map(|&n| (LABELS[n as usize], Some(n))));
		l
	}
}
/// Una rosa toccata cambia colore insieme alle vicine.
pub fn rose(i: i32) -> i32 { (1 << i | if i > 0 { 1 << (i - 1) } else { 0 } | 1 << (i + 1)) & ((1 << ROSES) - 1) }

impl Obj {
	pub fn words(&self) -> &'static str {
		match self.kind { Kind::Npc(w) | Kind::Panel(_, w) | Kind::Prize { words: w, .. } => w, Kind::Gate { words, open: 0.0, .. } => words, Kind::Ride { air: true, .. } => "Press DOWN to climb on the goose's back, then UP and DOWN to fly.", Kind::Ride { .. } => "Press DOWN to get in the car, then JUMP over everything!", Kind::Cannon { .. } => "Press DOWN to get in. JUMP fires: aim at the Moon!", _ => "" }
	}
}
