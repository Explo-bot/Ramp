//! Prove del gioco senza finestra, confrontate con i valori misurati nella versione Unity.
use crate::data::*;
use crate::math::*;
use crate::world::*;

pub const FRAME: f32 = 1.0 / 60.0;
pub fn library() -> std::rc::Rc<Library> { load(include_str!("../assets/level.txt"), include_str!("../assets/anim.txt")) }
pub fn run(w: &mut World, sec: f32, i: Input) {
	for n in 0..(sec / FRAME).round() as i32 { w.update(FRAME, Input { fire: i.fire && n == 0, switch: i.switch && n == 0, ..i }); }
}
pub fn start() -> World {
	let mut w = World::new(&library(), 12345);
	run(&mut w, 0.1, Input::default());
	w.play(1);
	run(&mut w, 2.0, Input::default());
	w
}
fn john(w: &World) -> V2 { w.o[w.players[0].obj].pos }
/// Posizioni a ogni passo di fisica tenendo premuti i tasti.
fn trace(w: &mut World, n: usize, i: impl Fn(usize) -> Input) -> Vec<V2> {
	let mut r = Vec::new();
	while r.len() < n {
		let f = w.fixed;
		w.update(FRAME, i(r.len()));
		if w.fixed != f { r.push(john(w)); }
	}
	r
}
const NO: Input = Input { left: false, right: false, up: false, down: false, jump: false, fire: false, switch: false, overview: false, digit: None };
const RIGHT: Input = Input { right: true, ..NO };
const LEFT: Input = Input { left: true, ..NO };
const UP: Input = Input { up: true, ..NO };
const JUMP: Input = Input { jump: true, ..NO };

#[test]
fn same_moves_as_unity() {
	let mut w = start();
	println!("riposo {:?} vel {:?}", john(&w), w.o[w.players[0].obj].body);
	assert!((john(&w) - v2(-50.0, -13.0)).len() < 0.02);
	let a = john(&w);
	let t = trace(&mut w, 60, |_| Input { jump: true, right: true, ..NO });
	println!("salto {}", t.iter().map(|p| format!("{:.3},{:.3}", p.x - a.x, p.y - a.y)).collect::<Vec<_>>().join(" "));
	let top = t.iter().map(|p| p.y - a.y).fold(0.0, f32::max);
	assert!((top - 12.729).abs() < 0.03, "{top}");
	run(&mut w, 1.0, NO);
	let t = trace(&mut w, 40, |n| if n < 4 { JUMP } else { NO });
	println!("breve {}", t.iter().map(|p| format!("{:.3}", p.y + 13.0)).collect::<Vec<_>>().join(" "));
	let top = t.iter().map(|p| p.y + 13.0).fold(0.0, f32::max);
	assert!((top - 19.888).abs() < 0.7, "{top}");
	run(&mut w, 1.0, NO);
	let a = john(&w);
	let t = trace(&mut w, 25, |_| RIGHT);
	println!("cammino da {a:?} {}", t.iter().map(|p| format!("{:.3}", p.x - a.x)).collect::<Vec<_>>().join(" "));
	let j = w.players[0].obj;
	w.set_pos(j, v2(-24.0, john(&w).y));
	run(&mut w, 2.0, RIGHT);
	println!("verso jack {:?} (Unity -9.25 -6.51)", john(&w));
	run(&mut w, 0.5, NO);
	w.set_pos(j, v2(-32.0, john(&w).y));
	run(&mut w, 0.3, NO);
	run(&mut w, 7.0, UP);
	println!("cima {:?} (Unity -33 -0.485)", john(&w));
	run(&mut w, 3.0, RIGHT);
	println!("a destra {:?} (Unity -11.5 -0.485)", john(&w));
	run(&mut w, 1.0, LEFT);
	run(&mut w, 3.0, Input { jump: true, ..LEFT });
	println!("a sinistra {:?} (Unity -56.25 -13)", john(&w));
}

#[test]
fn ladder() {
	let mut w = start();
	let j = w.players[0].obj;
	w.set_pos(j, v2(-32.0, -13.0));
	run(&mut w, 0.3, NO);
	run(&mut w, 2.0, UP);
	let c = john(&w).y + 13.0;
	run(&mut w, 6.0, UP);
	run(&mut w, 0.5, NO);
	println!("in 2 s {c}, in cima {}", john(&w).y + 13.0);
	assert!((c - 8.0).abs() < 0.4 && (john(&w).y + 13.0 - 12.515).abs() < 0.03);
}

#[test]
fn left_edge() {
	let mut w = start();
	let j = w.players[0].obj;
	w.set_pos(j, v2(-85.0, -12.0));
	run(&mut w, 0.5, NO);
	run(&mut w, 2.0, LEFT);
	run(&mut w, 0.5, Input { jump: true, ..LEFT });
	run(&mut w, 3.0, LEFT);
	run(&mut w, 1.5, NO);
	println!("bordo {:?}", john(&w));
	assert!((john(&w).x + 99.25).abs() < 0.8 && (john(&w).y + 13.0).abs() < 0.05);
}

#[test]
fn world_runs() {
	let mut w = start();
	let r = w.i_rob;
	let x = w.o[r].pos.x;
	let mut far = 0f32;
	for _ in 0..20 { run(&mut w, 1.0, NO); far = far.max((w.o[r].pos.x - x).abs()); }
	println!("robot spostato {far}");
	assert!(far > 5.0 && w.o[r].alive);
	run(&mut w, 100.0, NO);
	let landed: Vec<_> = w.o.iter().filter(|o| matches!(o.kind, Kind::Acme { .. })).map(|o| (o.pos.x, o.pos.y, o.anim.as_ref().unwrap().value)).collect();
	println!("casse {landed:?}");
	assert!(landed.iter().filter(|l| l.2 == 1).count() >= 5);
	println!("alieni {:?} farfalle {:?}", w.o[w.i_aliens].pos, w.o.iter().filter(|o| matches!(o.kind, Kind::Butterfly { .. })).map(|o| o.pos).collect::<Vec<_>>());
}

#[test]
fn diamonds_and_weapons() {
	let mut w = start();
	run(&mut w, 0.1, Input { fire: true, ..NO });
	let count = w.o.iter().filter(|o| matches!(o.kind, Kind::Diamond { .. })).count();
	assert_eq!(count, 28);
	let d = w.o.iter().position(|o| matches!(o.kind, Kind::Diamond { .. })).unwrap();
	let Kind::Diamond { points, .. } = w.o[d].kind else { panic!() };
	let p = john(&w);
	w.set_pos(d, p);
	run(&mut w, 0.5, NO);
	assert_eq!(w.gui.points, points);
	run(&mut w, 4.5, NO);
	assert!(!w.o[d].alive);
	for i in 0..8 { w.gui.add_weapon(i); }
	run(&mut w, 0.1, Input { switch: true, ..NO });
	assert_eq!(w.gui.weapon(), Some(1));
	run(&mut w, 0.05, Input { fire: true, ..NO });
	assert_eq!(w.gui.weapons.len(), 7);
	assert!(w.o.iter().any(|o| o.alive && matches!(o.kind, Kind::Rock { .. })));
	run(&mut w, 2.0, NO);
	assert!(!w.o.iter().any(|o| o.alive && matches!(o.kind, Kind::Rock { .. })), "la roccia diventa diamante");
	assert!(w.o.iter().any(|o| o.alive && matches!(o.kind, Kind::Diamond { .. }) && o.net.as_ref().is_some_and(|n| n.spawned)));
}

#[test]
fn falls_and_recovers() {
	let mut w = start();
	let (j, r) = (w.players[0].obj, w.i_rob);
	w.set_pos(j, v2(12.0, 14.0));
	run(&mut w, 0.4, NO);
	println!("sulla piattaforma {:?}", john(&w));
	let p = john(&w);
	w.set_pos(r, p);
	run(&mut w, 0.2, NO);
	assert_eq!(w.players[0].state, -1);
	run(&mut w, 2.0, NO);
	println!("caduto {:?} {}", john(&w), w.players[0].state);
	assert_eq!(w.players[0].state, -2);
	run(&mut w, 3.0, NO);
	assert_eq!(w.players[0].state, 0);
	run(&mut w, 0.3, RIGHT);
	assert_eq!(w.players[0].state, 1);
}

#[test]
fn beer_cube_baloon_aliens_exit() {
	let mut w = start();
	let j = w.players[0].obj;
	let beer = w.o.iter().position(|o| matches!(o.kind, Kind::Beer { .. })).unwrap();
	let p = w.o[beer].pos;
	w.set_pos(j, p);
	run(&mut w, 0.3, NO);
	assert_eq!((w.players[0].state, w.gui.points), (5, -500));
	run(&mut w, 4.5, NO);
	assert_eq!(w.players[0].state, 0);
	w.set_pos(j, v2(48.0, -13.0));
	run(&mut w, 0.3, NO);
	assert_eq!(w.players[0].state, 6);
	run(&mut w, 7.5, NO);
	assert_eq!(w.players[0].state, 0);

	let b = w.o.iter().position(|o| matches!(o.kind, Kind::Baloon { .. })).unwrap();
	let p = w.o[b].pos;
	w.set_pos(j, p + v2(1.0, -5.0));
	run(&mut w, 0.2, NO);
	assert_eq!(w.players[0].state, 10);
	run(&mut w, 15.0, NO);
	println!("atterrato vicino al cubo {:?} stato {}", john(&w), w.players[0].state);
	assert!(john(&w).x > 105.0 && john(&w).y > 55.0);

	assert_eq!((w.cubes_colors().len(), w.rows_done()), (9, 0), "all'arrivo i cubi sono mischiati");

	let door = w.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
	let p = w.o[door].pos;
	w.set_pos(j, p);
	run(&mut w, 0.3, NO);
	println!("{}", w.gui.text);
	assert!(w.gui.text.contains("John finished the level"));
}

/// Chi passa ubriaco dietro il muro non prende i diamanti; davanti sì.
#[test]
fn no_diamonds_behind_the_wall() {
	let mut w = start();
	let j = w.players[0].obj;
	let beer = w.o.iter().position(|o| matches!(o.kind, Kind::Beer { .. })).unwrap();
	let p = w.o[beer].pos;
	w.set_pos(j, p);
	run(&mut w, 4.8, NO);
	let reds = |w: &World| w.o.iter().filter(|o| o.alive && matches!(o.kind, Kind::Diamond { dead, .. } if dead <= 0.0) && o.pos.y == -14.0 && [35.0, 40.0, 56.0, 61.0].contains(&o.pos.x)).count();
	assert_eq!(reds(&w), 4);
	let points = w.gui.points;
	w.set_pos(j, v2(68.0, -13.0));
	run(&mut w, 0.3, NO);
	run(&mut w, 12.0, LEFT); // attraversa tutto, con la sosta in mezzo
	println!("dopo il muro {:?} punti {} -> {}", john(&w), points, w.gui.points);
	assert!(john(&w).x < 30.0);
	assert_eq!(reds(&w), 4); // quelli oltre il muro invece sono suoi
	let points = w.gui.points;
	w.set_pos(j, v2(30.0, -13.0));
	run(&mut w, 2.5, RIGHT);
	println!("davanti {:?} punti {}", john(&w), w.gui.points);
	assert!(w.gui.points > points && reds(&w) < 4);
}

/// I cubi partono mischiati e si completano con le mosse del giocatore.
#[test]
fn cubes_can_be_solved() {
	use std::collections::{HashSet, VecDeque};
	let lib = library();
	let mut far = vec![];
	for seed in 1..40 {
		let mut w = World::new(&lib, seed * 7919);
		run(&mut w, 0.1, NO);
		w.play(1);
		assert_eq!(w.rows_done(), 0);
		// la strada più corta, provando tutte le mosse
		let grid = |w: &World| { let mut g = [0i32; 9]; for c in &w.cubes { g[(c.y * 3 + c.x) as usize] = c.color; } g };
		let step = |g: [i32; 9], d: i32| {
			let mut n = g;
			for a in 0..3usize { match d { 0 => n[6 + (a + 1) % 3] = g[6 + a], 1 => n[6 + (a + 2) % 3] = g[6 + a], _ => { let x = d as usize - 2; n[(a + 1) % 3 * 3 + x] = g[a * 3 + x]; } } }
			n
		};
		let done = |g: &[i32; 9]| (0..3).all(|y| g[y * 3] == g[y * 3 + 1] && g[y * 3] == g[y * 3 + 2]);
		let (mut seen, mut q) = (HashSet::new(), VecDeque::from([(grid(&w), vec![])]));
		let path = loop {
			let (g, p) = q.pop_front().expect("nessuna soluzione");
			if done(&g) { break p; }
			for d in 0..5 { let n = step(g, d); if seen.insert(n) { let mut p2: Vec<i32> = p.clone(); p2.push(d); q.push_back((n, p2)); } }
		};
		far.push(path.len());
		if seed > 3 { continue; }
		run(&mut w, 1.0, NO);
		w.set_pos(w.players[0].obj, v2(114.0, 64.0)); // arriva
		run(&mut w, 9.0, NO);
		for d in path { assert!(w.cubes.iter().all(|c| c.on)); w.cube_move(d); run(&mut w, 0.1, NO); }
		run(&mut w, 0.5, NO);
		assert!(w.cubes.iter().all(|c| !c.on), "completato");
		println!("{}", w.gui.text);
	}
	println!("mosse minime {far:?}");
}

/// I tasti numerici con l'opzione debug, e soltanto con quella.
#[test]
fn debug_keys() {
	let key = |w: &mut World, digit: usize| { w.update(FRAME, Input { digit: Some(digit), ..NO }); };
	let mut w = start();
	let a = john(&w);
	for n in 0..=9 { key(&mut w, n); }
	run(&mut w, 0.2, NO);
	assert!(john(&w) == a && w.gui.weapons.is_empty() && !w.help, "senza opzione non fanno nulla");

	w.debug = true;
	for n in 5..=9 { key(&mut w, n); }
	assert_eq!(w.gui.weapons.iter().map(|a| a.kind).collect::<Vec<_>>(), [2, 0, 1, 5], "moneta, astronave, sasso, invulnerabilità; il 9 non fa nulla");
	key(&mut w, 0);
	run(&mut w, 1.0, NO);
	assert!(w.help && w.gui.weapons.len() == 4, "lo 0 mostra l'elenco");
	key(&mut w, 0);
	run(&mut w, 1.0, NO);
	assert!(!w.help, "e lo toglie");
	for _ in 0..9 { key(&mut w, 5); }
	assert_eq!(w.gui.weapons.len(), 8, "come con le casse, al massimo 8");

	// i quattro posti, partendo ogni volta da un'altra situazione: a terra, in aria, per le scale, cadendo
	let j = w.players[0].obj;
	let spots = [v2(114.0, 66.0), v2(-46.0, 13.0), v2(-56.0, 60.0), v2(72.0, 86.0)];
	for before in 0..4 {
		for (n, spot) in spots.iter().enumerate() {
			w.set_pos(j, v2(-32.0, -10.0));
			match before {
				1 => run(&mut w, 0.2, JUMP),
				2 => run(&mut w, 0.5, UP),
				3 => { w.set_pos(j, v2(12.0, 14.0)); run(&mut w, 0.4, NO); let p = john(&w); w.set_pos(w.i_rob, p); run(&mut w, 0.2, NO); assert_eq!(w.players[0].state, -1); }
				_ => {}
			}
			key(&mut w, n + 1);
			assert!((w.cam - john(&w)).len() < 3.0, "l'inquadratura lo segue subito");
			run(&mut w, 1.0, NO);
			println!("{before} tasto {} {:?} stato {} testo {:?}", n + 1, john(&w), w.players[0].state, w.gui.text);
			assert!((john(&w).x - spot.x).abs() < 1.0 && (john(&w).y - spot.y).abs() < 3.0, "{:?}", john(&w));
			assert!(!w.gui.text.contains("finished"));
			if n == 0 { run(&mut w, 8.0, NO); }
			assert_eq!(w.players[0].state, 0);
			assert!(n != 1 || !w.players[0].pigging);
		}
	}
	// dalla 2 un salto verso sinistra porta sotto tiro
	key(&mut w, 2);
	run(&mut w, 1.0, NO);
	assert!(!w.players[0].pigging);
	run(&mut w, 2.6, Input { left: true, jump: true, ..NO });
	assert!(w.players[0].pigging && john(&w).x < -68.0 && john(&w).y > 16.0, "{:?}", john(&w));
	// dalla 3 l'astronave parte subito, e i tasti funzionano anche mentre vola
	while w.gui.weapon() != Some(0) { run(&mut w, 0.1, Input { switch: true, ..NO }); }
	key(&mut w, 3);
	run(&mut w, 1.0, NO);
	run(&mut w, 0.2, Input { fire: true, ..NO });
	assert!(w.gunning);
	key(&mut w, 4);
	run(&mut w, 1.0, NO);
	assert!(!w.gunning && w.players[0].state == 0 && john(&w).x == 72.0);
	// e la porta è a un passo
	run(&mut w, 1.0, RIGHT);
	assert!(w.gui.text.contains("John finished the level"), "{}", w.gui.text);
}

#[test]
fn space_invaders() {
	let mut w = start();
	let j = w.players[0].obj;
	w.gui.add_weapon(0);
	let p = w.o[w.i_rc].pos;
	w.set_pos(j, p + v2(0.0, -1.0));
	run(&mut w, 0.3, NO);
	run(&mut w, 0.1, Input { fire: true, ..NO });
	assert!(w.gunning && w.players[0].state == 9, "{:?} {}", john(&w), w.players[0].state);
	let points = w.gui.points;
	for n in 0..30 { run(&mut w, 1.0, Input { left: n % 6 < 3, right: n % 6 >= 3, jump: true, ..NO }); }
	println!("punti {}", w.gui.points - points);
	assert!(w.gui.points > points);
	run(&mut w, 11.0, NO);
	assert!(!w.gunning && w.gui.weapons.is_empty() && w.players[0].state == 0);
}

/// Il missile torna sempre sulla punta, anche dopo tanti colpi, e non salta né gli alieni né il bordo in alto.
#[test]
fn missile_comes_back() {
	for style in 0..4 {
		let mut w = start();
		w.debug = true;
		// tre partite di fila con l'astronave: la terza vale come la prima
		for round in 0..3 {
			w.update(FRAME, Input { digit: Some(3), ..NO });
			run(&mut w, 1.0, NO);
			w.gui.add_weapon(0);
			run(&mut w, 0.1, Input { fire: true, ..NO });
			assert!(w.gunning);
			let (mut shots, mut resting, mut away, mut t) = (0, true, 0.0f32, 0.0f32);
			while w.gunning {
				let side = (t * [0.0, 0.3, 0.11, 0.7][style]) as i32 % 2;
				w.update(FRAME, Input { left: style > 0 && side == 0, right: style > 0 && side == 1, jump: true, ..NO });
				t += FRAME;
				let now = w.kinematic(w.i_laser);
				if resting && !now { shots += 1; }
				away = if now { 0.0 } else { away + FRAME };
				resting = now;
				assert!(away < 2.0 && w.o[w.i_laser].pos.y < 95.0, "missile perso dopo {shots} colpi");
			}
			println!("stile {style}, partita {round}: {shots} colpi in {t:.0} s, punti {}", w.gui.points);
			assert!(shots > 50 || t < 39.0);
			if !w.o[w.i_rc].alive { break; } // alieni finiti
		}
	}
}
/// Tra un colpo e l'altro il missile disegnato sta sulla punta dell'astronave, ferma o in movimento.
#[test]
fn missile_sticks_to_the_ship() {
	let mut w = start();
	w.debug = true;
	w.update(FRAME, Input { digit: Some(3), ..NO });
	run(&mut w, 1.0, NO);
	w.gui.add_weapon(0);
	run(&mut w, 0.1, Input { fire: true, ..NO });
	assert!(w.gunning);
	let mut seen = 0;
	for n in 0..1500 {
		let (shoot, side) = (n % 100 < 3, n / 100 % 4);
		w.update(FRAME, Input { jump: shoot, left: side == 1, right: side == 2, ..NO });
		if n % 100 < 90 || !w.kinematic(w.i_laser) { continue; }
		seen += 1;
		let d = w.draw_pos(w.i_laser) - w.draw_pos(w.i_ship);
		assert!(d.len() < 0.01, "staccato di {d:?} al fotogramma {n}");
	}
	assert!(seen > 100, "{seen}");
}

// ---- rete: due mondi in questo stesso programma, collegati davvero attraverso la porta del gioco ----

use crate::net::{base64, sha1, Search};
use crate::session::{Note, Session};

struct Side { w: World, s: Session, notes: Vec<String> }
impl Side {
	/// Come nel gioco: al quadro `n` da solo, o portando con sé l'altro.
	fn go(&mut self, n: usize, follow: bool) {
		let me = self.w.me;
		let now = self.w.now; // qui è anche l'orologio della rete, che non riparte
		self.w = self.w.fresh(n);
		(self.w.now, self.w.fixed) = (now, now);
		self.w.linked = true;
		let wait = self.s.moved(n, follow);
		self.w.play_as(me, if wait { Role::Client } else { Role::Server });
		self.notes.push(format!("quadro {n}"));
	}
	fn step(&mut self, t: f64, i: Input) {
		while let Some(n) = self.s.update(&mut self.w, t) {
			match n {
				Note::Joined if self.s.is_server() && !self.s.together => { self.w.play(1); self.s.welcome(&mut self.w); self.notes.push("Jack".into()); }
				Note::Joined => { if self.w.me == 0 { self.w.play_as(if self.s.is_server() { 1 } else { 2 }, Role::Client); } self.notes.push(if self.s.is_server() { "accolto" } else { "John" }.into()); }
				Note::Met => { self.s.welcome(&mut self.w); self.notes.push("insieme".into()); }
				Note::Away(n) => self.notes.push(format!("via {n}")),
				Note::Left(m) => self.notes.push(m),
				Note::Follow(n) => self.go(n, false),
			}
		}
		self.w.update(FRAME, i);
		self.s.flush(&mut self.w, t);
	}
}
fn both(a: &mut Side, b: &mut Side, sec: f32, i: Input, j: Input) {
	for n in 0..(sec / FRAME).round() as i32 {
		let t = a.w.now as f64;
		a.step(t, Input { fire: i.fire && n == 0, ..i });
		b.step(t, Input { fire: j.fire && n == 0, ..j });
		std::thread::sleep(std::time::Duration::from_millis(2));
	}
}
fn ids(w: &World) -> Vec<(u32, i32)> { let mut v: Vec<_> = w.o.iter().filter(|o| o.alive).filter_map(|o| o.net.as_ref()).filter(|n| n.id != 0).map(|n| (n.id, n.prefab)).collect(); v.sort(); v }

/// Jack non c'è finché nessuno lo comanda; compare sfumando, e da morto svanisce e torna alla partenza.
#[test]
fn jack_comes_and_goes() {
	let lib = library();
	let look = |w: &World| { let o = &w.o[w.players[1].obj]; (o.active, o.spr.as_ref().unwrap().alpha) };
	// John da solo: niente Jack, né prima né durante la partita
	let mut w = World::new(&lib, 1);
	assert!(!look(&w).0);
	w.play(1);
	run(&mut w, 1.0, NO);
	assert!(!look(&w).0);
	// arriva la prima posizione di Jack: compare a poco a poco
	let i = w.players[1].obj;
	let at = w.o[i].pos;
	let say = |w: &mut World, state: i32, at: V2| w.receive(i, Rpc::PlayerState { state, x: at.x, y: at.y, s: 1.0, v: 0.0 });
	w.other_joined();
	say(&mut w, 0, at);
	let mut last = 0.0;
	for _ in 0..60 { w.update(FRAME, NO); let (on, a) = look(&w); assert!(on && a > last && a < 1.0); last = a; }
	run(&mut w, 1.0, NO);
	assert_eq!(look(&w), (true, 1.0));
	// se ne va: resta un poco, poi svanisce
	w.other_left(2.0);
	run(&mut w, 1.5, NO);
	assert_eq!(look(&w), (true, 1.0));
	run(&mut w, 1.0, NO);
	assert!((0.1..0.9).contains(&look(&w).1));
	run(&mut w, 1.5, NO);
	assert!(!look(&w).0);

	// dalla parte di Jack: cade, resta a terra, svanisce e ricompare dove era partito
	let mut w = World::new(&lib, 2);
	w.play(2);
	run(&mut w, 2.0, NO);
	assert_eq!(look(&w), (true, 1.0));
	let home = w.o[i].pos;
	run(&mut w, 1.0, RIGHT);
	assert!((w.o[i].pos - home).len() > 5.0);
	let enemy = w.o.iter().position(|o| o.alive && o.tag == Tag::Enemy).unwrap();
	w.player_enter(1, enemy);
	let (mut dead, mut fading, mut back) = (0, 0, 0);
	for _ in 0..600 {
		w.update(FRAME, NO);
		let (on, a) = look(&w);
		match w.players[1].state { -2 => { dead += 1; assert_eq!(a, 1.0); } -3 => if on { fading += 1 }, 0 if dead > 0 && a < 1.0 => back += 1, _ => {} }
	}
	println!("a terra {dead}, svanisce {fading}, ricompare {back} fotogrammi");
	assert!((170..200).contains(&dead) && (60..80).contains(&fading) && (60..80).contains(&back));
	assert_eq!(look(&w), (true, 1.0));
	assert!((w.o[i].pos - home).len() < 0.5);
}

/// Una prova alla volta usa la porta del gioco.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// I quadri dei libri in due: passaggio insieme, varchi, minigiochi, chi arriva dopo, chi muore.
#[test]
fn books_for_two() {
	let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
	let lib = library();
	let mut john = Side { w: World::new(&lib, 1), s: Session::listen(crate::web::PAGES, 0.0).expect("porta occupata: c'è un altro Ramp aperto?"), notes: vec![] };
	john.w.linked = true;
	john.w.play(1);
	let join = |t: f64, seed| Side { w: World::new(&lib, seed), s: Session::join("127.0.0.1", t).unwrap(), notes: vec![] };
	let mut jack = join(john.w.now as f64, 2);
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!(jack.notes, ["John"]);
	john.w.gui.points = 700;
	john.w.gui.add_weapon(1);
	john.go(1, true);
	both(&mut john, &mut jack, 2.5, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, john.w.gui.points, john.w.gui.weapons.len()), (1, 1, 700, 0), "si passa insieme, a mani vuote e con i punti");
	assert_eq!(ids(&john.w), ids(&jack.w));
	let (o1, o2) = (john.w.players[0].obj, john.w.players[1].obj);
	both(&mut john, &mut jack, 0.8, RIGHT, RIGHT);
	both(&mut john, &mut jack, 0.5, NO, NO);
	for o in [o1, o2] { assert!((john.w.o[o].pos - jack.w.o[o].pos).len() < 0.2); }
	// la porticina è chiusa per tutti e due
	let gate = |w: &World| w.o.iter().position(|o| matches!(o.kind, Kind::Gate { need, .. } if need == crate::stage::KEY)).unwrap();
	let open = |w: &World| matches!(w.o[gate(w)].kind, Kind::Gate { open, .. } if open > 0.0);
	assert!(!open(&john.w) && !open(&jack.w));
	// Jack apre la porticina: si apre anche da John
	let at = jack.w.o[gate(&jack.w)].pos;
	jack.w.set_pos(o2, v2(at.x - 7.0, at.y + 4.02));
	jack.w.gui.add_weapon(crate::stage::KEY);
	both(&mut john, &mut jack, 0.5, NO, NO);
	both(&mut john, &mut jack, 1.0, NO, Input { fire: true, ..NO });
	assert!(open(&john.w) && open(&jack.w), "varco aperto per tutti e due");
	// John tocca una rosa, e cambia anche da Jack
	let rose = john.w.o.iter().position(|o| matches!(o.kind, Kind::Panel(..))).unwrap();
	let before = jack.w.d.vars;
	let at = john.w.o[rose].pos;
	john.w.set_pos(o1, v2(at.x, at.y + 4.02));
	both(&mut john, &mut jack, 0.6, NO, NO);
	both(&mut john, &mut jack, 0.2, Input { down: true, ..NO }, NO);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert!(jack.w.d.vars != before && jack.w.d.vars == john.w.d.vars, "{:?} {:?}", john.w.d.vars, jack.w.d.vars);
	// Jack se ne va e ritorna: trova il quadro com'è adesso
	drop(jack);
	for _ in 0..60 { let t = john.w.now as f64; john.step(t, NO); std::thread::sleep(std::time::Duration::from_millis(3)); }
	let mut jack = join(john.w.now as f64, 5);
	both(&mut john, &mut jack, 2.5, NO, NO);
	assert_eq!(jack.w.d.n, 1);
	assert!(open(&jack.w) && jack.w.d.vars == john.w.d.vars, "chi arriva dopo trova i varchi aperti");
	assert_eq!(ids(&john.w), ids(&jack.w));
	// Jack muore: solo lui deve scegliere, e riparte dall'inizio del quadro
	jack.w.gui.add_weapon(1);
	jack.w.set_pos(o2, v2(110.0, -40.0) + crate::stage::ZERO);
	both(&mut john, &mut jack, 3.0, NO, NO);
	assert!(jack.w.d.dead && !john.w.d.dead, "Jack {} John {}", jack.w.d.dead, john.w.d.dead);
	jack.w.respawn();
	both(&mut john, &mut jack, 1.0, NO, NO);
	assert!(!jack.w.d.dead && jack.w.gui.weapons.is_empty() && (jack.w.o[o2].pos - jack.w.d.begin).len() < 3.0);
	assert!(open(&john.w), "il quadro di John continua");
	// tutti i quadri nascono uguali dalle due parti
	for n in 2..=crate::stage::EPILOGUE {
		john.go(n, true);
		both(&mut john, &mut jack, 1.0, NO, NO);
		assert_eq!((john.w.d.n, jack.w.d.n), (n, n));
		assert_eq!(ids(&john.w), ids(&jack.w), "quadro {n}");
		assert_eq!(john.w.d.vars, jack.w.d.vars, "quadro {n}");
		if n == 2 {
			// Jack passa la porta: il quadro finisce per tutti e due
			let door = jack.w.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
			let p = jack.w.o[door].pos;
			jack.w.set_pos(o2, p);
			both(&mut john, &mut jack, 0.6, NO, NO);
			assert!(john.w.ended && jack.w.ended);
		}
	}
	// finita la storia ognuno ricomincia quando vuole, e si ritrovano nel primo quadro
	jack.go(0, false);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, jack.s.together), (crate::stage::EPILOGUE, 0, false));
	john.go(0, false);
	both(&mut john, &mut jack, 1.5, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, john.w.gui.points, john.s.together, jack.s.together), (0, 0, 0, true, true));
}

/// Il minigioco si gioca in due e il premio c'è per ciascuno, anche per chi arriva dopo o riparte dopo essere morto.
#[test]
fn prizes_for_two() {
	use crate::stage::*;
	let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
	let lib = library();
	let mut john = Side { w: World::new(&lib, 1), s: Session::listen(crate::web::PAGES, 0.0).expect("porta occupata: c'è un altro Ramp aperto?"), notes: vec![] };
	john.w.linked = true;
	john.w.play(1);
	let mut jack = Side { w: World::new(&lib, 2), s: Session::join("127.0.0.1", john.w.now).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 1.0, NO, NO);
	john.go(2, true);
	both(&mut john, &mut jack, 2.5, NO, NO);
	let (o1, o2) = (john.w.players[0].obj, john.w.players[1].obj);
	let prize = |w: &World| w.o.iter().find_map(|o| if let Kind::Prize { item, caged: true, .. } = o.kind { Some((o.pos + v2(0.0, 4.02), item)) } else { None }).unwrap();
	let (p, dust) = prize(&john.w);
	let has = |s: &Side| s.w.gui.weapons.iter().filter(|w| w.kind == dust).count();
	let take = |a: &mut Side, b: &mut Side, me: usize| { let (o, s) = if me == 0 { (o1, &mut *a) } else { (o2, &mut *b) }; s.w.set_pos(o, p); both(a, b, 0.4, NO, NO); };
	take(&mut john, &mut jack, 0);
	assert_eq!(has(&john), 0, "in gabbia non si prende");
	// Trilli si fa acchiappare due volte da John e una da Jack
	for n in 0..3 {
		let jacks = n == 1;
		for _ in 0..200 {
			if john.w.d.vars[A] > n { break; }
			let (s, o) = if jacks { (&mut jack, o2) } else { (&mut john, o1) };
			let at = fairy_at(&s.w.d);
			s.w.set_pos(o, at);
			both(&mut john, &mut jack, 0.04, NO, NO);
			// appena presa ci si allontana, se no la si riacchiappa mentre scappa
			if john.w.d.vars[A] > n || jack.w.d.vars[A] > n { john.w.set_pos(o1, v2(14.0, 4.02) + ZERO); jack.w.set_pos(o2, v2(18.0, 4.02) + ZERO); }
		}
		both(&mut john, &mut jack, 0.6, NO, NO);
		assert_eq!((john.w.d.vars, john.w.d.vars[A]), (jack.w.d.vars, n + 1));
	}
	assert!(john.w.d.vars[SOLVED] != 0);
	take(&mut john, &mut jack, 0);
	assert_eq!((has(&john), has(&jack)), (1, 0));
	take(&mut john, &mut jack, 1);
	assert_eq!((has(&john), has(&jack)), (1, 1), "ce n'è una per ciascuno");
	take(&mut john, &mut jack, 1);
	assert_eq!(has(&jack), 1, "e una sola");
	// Jack cade in acqua: riparte senza niente, e la polvere è ancora lì
	jack.w.set_pos(o2, v2(110.0, -20.0) + ZERO);
	both(&mut john, &mut jack, 3.0, NO, NO);
	assert!(jack.w.d.dead);
	jack.w.respawn();
	both(&mut john, &mut jack, 1.0, NO, NO);
	assert_eq!(has(&jack), 0);
	take(&mut john, &mut jack, 1);
	assert_eq!(has(&jack), 1);
	// chi arriva dopo trova la gabbia aperta
	drop(jack);
	for _ in 0..60 { let t = john.w.now; john.step(t, NO); std::thread::sleep(std::time::Duration::from_millis(3)); }
	let mut jack = Side { w: World::new(&lib, 9), s: Session::join("127.0.0.1", john.w.now).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 2.5, NO, NO);
	assert!(jack.w.d.n == 2 && jack.w.d.vars[SOLVED] != 0);
	take(&mut john, &mut jack, 1);
	assert_eq!(has(&jack), 1);
	// le stelle cadono uguali dalle due parti, e acchiapparne una vale per tutti e due
	john.go(10, true);
	both(&mut john, &mut jack, 2.5, NO, NO);
	let (a, b) = john.w.d.sky;
	john.w.set_pos(o1, v2((a.x + b.x) / 2.0, a.y + 4.02));
	both(&mut john, &mut jack, 0.6, NO, NO);
	for _ in 0..400 {
		if john.w.d.vars[A] > 0 { break; }
		if let Some(at) = (0..3).map(|i| star_at(&jack.w.d, i)).find(|s| s.2) { jack.w.set_pos(o2, at.1); }
		both(&mut john, &mut jack, 0.04, NO, NO);
	}
	both(&mut john, &mut jack, 0.4, NO, NO);
	assert!(john.w.d.vars[A] == 1 && john.w.d.vars == jack.w.d.vars, "{:?} {:?}", john.w.d.vars, jack.w.d.vars);
}

/// Sulle rampe si cammina in su e in giù senza saltellare, coi piedi sul piano, e si salta come da terra.
#[test]
fn ramps_are_walkable() {
	let mut seen = 0;
	for n in 1..=10 {
		let base = World::new(&library(), 3).fresh(n);
		for r in base.d.ramps.clone() {
			for up in [true, false] {
				let mut w = World::new(&library(), 3).fresh(n);
				w.play(1);
				run(&mut w, 0.2, NO);
				for i in 0..w.o.len() { if w.o[i].tag == Tag::Enemy { w.o[i].pos.y -= 500.0; w.o[i].kind = Kind::Still; w.o[i].hits.clear(); } }
				let right = up == (r.1.y > r.0.y);
				let (a, b) = if right { (r.0, r.1) } else { (r.1, r.0) };
				let s = if right { 1.0 } else { -1.0 };
				let at = |x: f32| r.0.y + (x - r.0.x) * (r.1.y - r.0.y) / (r.1.x - r.0.x);
				let j = w.players[0].obj;
				w.set_pos(j, v2(a.x + 5.0 * s, at(a.x + 5.0 * s) + 6.0));
				run(&mut w, 0.6, NO);
				let still = john(&w);
				run(&mut w, 1.0, NO);
				assert!((john(&w) - still).len() < 0.05 && w.players[0].grounded, "quadro {}: sulla rampa si sta fermi", n + 1);
				let mut t = 0.0;
				while (john(&w).x - b.x) * s < -4.0 {
					run(&mut w, FRAME, if right { RIGHT } else { LEFT });
					t += FRAME;
					let q = john(&w);
					let foot = q.y - 4.0 - at(q.x + 3.0 * if r.1.y > r.0.y { 1.0 } else { -1.0 });
					assert!(foot.abs() < 0.8 && w.players[0].grounded, "quadro {}: {q:?} staccato di {foot}", n + 1);
					assert!(t < 12.0, "quadro {}: fermo a {q:?}", n + 1);
				}
				// dove sopra è libero si salta come da terra
				let best = [0.2, 0.35, 0.5, 0.65, 0.8].map(|q| {
					let x = lerp(a.x, b.x, q);
					w.set_pos(j, v2(x, at(x) + 5.5));
					run(&mut w, 0.6, NO);
					let from = john(&w).y;
					let mut top = from;
					for _ in 0..60 { run(&mut w, FRAME, JUMP); top = top.max(john(&w).y); }
					top - from
				}).into_iter().fold(0.0, f32::max);
				assert!(best > 6.0, "quadro {}: salto di {best}", n + 1);
				seen += 1;
			}
		}
	}
	println!("{seen} rampe");
	assert!(seen >= 36);
}

/// Chi muore e ricomincia dal primo quadro ci va da solo: l'altro resta dov'era, e quando si ritrovano giocano di nuovo insieme.
#[test]
fn each_in_their_own_level() {
	let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
	let lib = library();
	let mut john = Side { w: World::new(&lib, 1), s: Session::listen(crate::web::PAGES, 0.0).expect("porta occupata: c'è un altro Ramp aperto?"), notes: vec![] };
	john.w.linked = true;
	john.w.play(1);
	let mut jack = Side { w: World::new(&lib, 2), s: Session::join("127.0.0.1", john.w.now).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 1.0, NO, NO);
	john.go(1, true);
	both(&mut john, &mut jack, 2.5, NO, NO);
	let (o1, o2) = (john.w.players[0].obj, john.w.players[1].obj);
	let seen = |s: &Side, k: usize| s.w.o[s.w.players[k].obj].active;
	let near = |a: &Side, b: &Side| { for k in 0..2 { let o = a.w.players[k].obj; assert!((a.w.o[o].pos - b.w.o[b.w.players[k].obj].pos).len() < 0.2, "giocatore {k}: {:?} {:?}", a.w.o[o].pos, b.w.o[o].pos); } assert_eq!(ids(&a.w), ids(&b.w)); };
	assert!(seen(&john, 1) && seen(&jack, 0));
	let gate = |w: &World| w.o.iter().position(|o| matches!(o.kind, Kind::Gate { need, .. } if need == crate::stage::KEY)).unwrap();
	let open = |w: &World| matches!(w.o[gate(w)].kind, Kind::Gate { open, .. } if open > 0.0);
	let unlock = |s: &mut Side, me: usize| { let at = s.w.o[gate(&s.w)].pos; let o = s.w.players[me].obj; s.w.set_pos(o, v2(at.x - 7.0, at.y + 4.02)); s.w.gui.add_weapon(crate::stage::KEY); };

	// 1. Jack muore e riparte dal primo: John non si sposta, e il suo quadro è quello di prima
	unlock(&mut john, 0);
	both(&mut john, &mut jack, 0.5, NO, NO);
	both(&mut john, &mut jack, 0.5, Input { fire: true, ..NO }, NO);
	assert!(open(&john.w) && open(&jack.w));
	john.w.gui.points = 300;
	let place = john.w.o[o1].pos;
	jack.go(0, false);
	both(&mut john, &mut jack, 3.0, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, john.w.role, jack.w.role), (1, 0, Role::Server, Role::Server));
	assert!((john.w.o[o1].pos - place).len() < 0.2 && open(&john.w) && john.w.gui.points == 300, "John resta dov'era");
	assert!(!seen(&john, 1) && !seen(&jack, 0), "nessuno vede l'altro");
	assert_eq!(john.notes.last().unwrap(), "via 0");
	// ognuno gioca per conto suo: quello che si tocca di qua non c'entra con quello di là
	let d = jack.w.o.iter().position(|o| o.alive && matches!(o.kind, Kind::Diamond { .. })).unwrap();
	let p = jack.w.o[jack.w.players[1].obj].pos;
	jack.w.set_pos(d, p);
	let alive = john.w.o.iter().filter(|o| o.alive).count();
	let start = jack.w.o[jack.w.players[1].obj].pos;
	both(&mut john, &mut jack, 1.0, NO, RIGHT);
	assert!((jack.w.o[jack.w.players[1].obj].pos - start).len() > 5.0 && jack.w.gui.points > 0, "Jack gioca da solo nel primo quadro");
	assert_eq!((john.w.o.iter().filter(|o| o.alive).count(), john.w.gui.points_other), (alive, jack.w.gui.points), "a John arrivano solo i punti");
	// il primo quadro di Jack è vivo: il robot cammina e le casse scendono
	let rob = jack.w.o[jack.w.i_rob].pos;
	both(&mut john, &mut jack, 4.0, NO, NO);
	assert!((jack.w.o[jack.w.i_rob].pos - rob).len() > 1.0);

	// 2. Jack ripassa la porta da solo e ritrova John, con i varchi come li ha lasciati
	let door = jack.w.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
	let p = jack.w.o[door].pos;
	jack.w.set_pos(jack.w.players[1].obj, p);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert!(jack.w.ended && !john.w.ended && !jack.w.gui.text.contains("winner"), "{}", jack.w.gui.text);
	jack.go(1, true);
	assert_eq!(jack.w.role, Role::Client, "aspetta John, che c'è già");
	both(&mut john, &mut jack, 2.5, NO, NO);
	assert!(john.s.together && jack.s.together && open(&jack.w) && seen(&john, 1) && seen(&jack, 0));
	near(&john, &jack);

	// 3. ora tocca a John morire: Jack prende il comando e resta nel secondo quadro
	let place = jack.w.o[o2].pos;
	john.go(0, false);
	both(&mut john, &mut jack, 3.0, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, john.w.role, jack.w.role), (0, 1, Role::Server, Role::Server));
	assert!((jack.w.o[o2].pos - place).len() < 0.2 && open(&jack.w) && !seen(&jack, 0) && !seen(&john, 1));
	// il quadro va avanti anche senza chi lo comandava: le casse continuano a scendere, i minigiochi rispondono
	let state = |w: &World, i: usize| { let Kind::Acme { parked, landed, .. } = w.o[i].kind else { panic!() }; (parked, landed) };
	let c = (0..jack.w.o.len()).find(|&i| matches!(jack.w.o[i].kind, Kind::Acme { landed: true, .. })).expect("le casse già a terra restano a terra");
	let (at, back) = (jack.w.o[c].pos, jack.w.o[o2].pos);
	jack.w.set_pos(o2, at - v2(0.0, 2.2)); // la scatola sta sotto il paracadute
	both(&mut john, &mut jack, 0.2, NO, NO);
	jack.w.set_pos(o2, back);
	assert_eq!((state(&jack.w, c), jack.w.gui.weapons.len()), ((true, false), 1), "Jack prende la cassa");
	let mut fell = false;
	for _ in 0..30 { both(&mut john, &mut jack, 0.5, NO, NO); fell |= state(&jack.w, c) == (false, false); if state(&jack.w, c).1 { break; } }
	assert!(fell && state(&jack.w, c).1, "la cassa torna giù");
	jack.w.gui.weapons.clear();
	let rose = jack.w.o.iter().position(|o| matches!(o.kind, Kind::Panel(..))).unwrap();
	let before = jack.w.d.vars;
	let at = jack.w.o[rose].pos;
	jack.w.set_pos(o2, v2(at.x, at.y + 4.02));
	both(&mut john, &mut jack, 0.6, NO, NO);
	both(&mut john, &mut jack, 0.2, NO, Input { down: true, ..NO });
	both(&mut john, &mut jack, 0.3, NO, NO);
	assert!(jack.w.d.vars != before);
	// Jack lancia una roccia, poi John lo raggiunge: è Jack ad accoglierlo
	john.go(1, true);
	assert_eq!(john.w.role, Role::Client);
	both(&mut john, &mut jack, 2.5, NO, NO);
	assert!(john.s.together && jack.s.together && open(&john.w) && john.w.d.vars == jack.w.d.vars && seen(&john, 1) && seen(&jack, 0));
	assert_eq!((john.w.role, jack.w.role), (Role::Client, Role::Server));
	both(&mut john, &mut jack, 0.4, RIGHT, LEFT);
	both(&mut john, &mut jack, 0.5, NO, NO);
	near(&john, &jack);

	// 4. chi comanda passa la porta e porta con sé l'altro; poi si scollega Jack, e John riprende il comando
	jack.go(3, true);
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!((john.w.d.n, jack.w.d.n, john.s.together, john.w.role), (3, 3, true, Role::Client));
	near(&john, &jack);
	jack.go(0, false);
	both(&mut john, &mut jack, 1.0, NO, NO);
	john.go(0, false);
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!((john.w.d.n, john.w.role, jack.w.role, john.s.together), (0, Role::Client, Role::Server, true));
	let cubes = |w: &World| w.cubes.iter().map(|c| w.o[c.obj].pos).collect::<Vec<_>>();
	assert_eq!(cubes(&john.w), cubes(&jack.w));
	near(&john, &jack);
	let (rob, colors) = (john.w.o[john.w.i_rob].pos, jack.w.cubes_colors());
	drop(jack);
	for _ in 0..240 { let t = john.w.now; john.step(t, NO); std::thread::sleep(std::time::Duration::from_millis(2)); }
	assert_eq!((john.notes.last().unwrap().as_str(), john.w.role), ("Jack left the game", Role::Server));
	assert!((john.w.o[john.w.i_rob].pos - rob).len() > 1.0, "il robot continua");
	assert_eq!(john.w.cubes_colors(), colors, "i cubi sono dove li ha lasciati Jack");
	let before = cubes(&john.w);
	john.w.cube_move(3);
	assert!(cubes(&john.w) != before);
	// e può tornare chiunque
	let mut jack = Side { w: World::new(&lib, 6), s: Session::join("127.0.0.1", john.w.now).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert!(john.s.together && seen(&john, 1));
	assert_eq!(cubes(&john.w), cubes(&jack.w));
	near(&john, &jack);
}

/// Le forme senza i disegni: bastano per misurare i modelli dei quadri dopo il primo.
fn shapes() -> crate::model::Shapes { crate::model::Shapes::new(Default::default(), include_str!("../assets/sprites.txt")) }
/// Chi incrocia John e Jack passa tutto intero dietro di loro, denti e ali compresi, qualunque movimento faccia.
#[test]
fn nobody_steps_into_the_lane() {
	for n in 1..=10 {
		let mut w = World::new(&library(), 3).fresh(n);
		w.play(1);
		let (mut sh, mut f) = (shapes(), crate::factory::Factory::default());
		let list: Vec<usize> = (0..w.o.len()).filter(|&i| w.o[i].spr.is_some() && match w.o[i].kind { Kind::Npc(_) | Kind::Gate { .. } | Kind::Panel(..) | Kind::Watcher | Kind::Hurdle { .. } | Kind::Mover { solid: false, .. } => true, Kind::Still => w.o[i].tag == Tag::Enemy && w.o[i].z == 0.0, _ => false }).collect();
		let mut models: Vec<_> = list.iter().map(|&i| f.create(&w, i, &mut sh)).collect();
		for t in 0..40 {
			let dt = 0.11;
			w.update(dt, NO);
			for (m, &i) in models.iter_mut().zip(&list) {
				m.update(&w, i, &mut sh, dt, t as f32 * dt);
				if !m.on || t % 5 != 0 { continue; }
				let z = m.nodes.iter().filter(|q| q.seen).filter_map(|q| q.mesh.map(|k| (q, k))).flat_map(|(q, k)| sh.list[k].verts.iter().map(|v| q.world.point(v.pos).z)).fold(f32::MAX, f32::min);
				assert!(z > 1.5, "quadro {}: {} arriva a {z:.2}", n + 1, m.sheet);
			}
		}
	}
}

/// I piedi non scivolano: mentre un piede poggia resta fermo sul terreno, per John, per il robot e per tutti quelli che camminano.
#[test]
fn feet_do_not_slip() {
	let mut seen = 0;
	for n in 0..=10 {
		let mut w = World::new(&library(), 3).fresh(n);
		w.play(1);
		let (mut sh, mut f) = (shapes(), crate::factory::Factory::default());
		let me = w.players[0].obj;
		let list: Vec<usize> = (0..w.o.len()).filter(|&i| w.o[i].spr.is_some() && (i == me || (n > 0 && matches!(w.o[i].kind, Kind::Mover { .. } | Kind::Hurdle { .. })))).collect();
		let mut models: Vec<_> = list.iter().map(|&i| f.create(&w, i, &mut sh)).collect();
		let mut last: Vec<Vec<Option<V3>>> = vec![vec![None; 4]; list.len()];
		let (mut slip, mut road) = (vec![0.0f32; list.len()], vec![0.0f32; list.len()]);
		let dt = 1.0 / 60.0;
		for t in 0..360 {
			w.update(dt, Input { right: t > 60 && t < 130, left: t > 160 && t < 220, ..NO });
			for (q, &i) in list.iter().enumerate() {
				let at = w.draw_pos(i).x;
				let m = &mut models[q];
				m.update(&w, i, &mut sh, dt, t as f32 * dt);
				let soles = match &m.tick { crate::model::Tick::Body(b) if w.o[i].spr.as_ref().unwrap().sheet.starts_with("Walking") && (t > 90 && t < 130 || t > 190 && t < 220) => b.soles().to_vec(), crate::model::Tick::Toy(y) => y.soles(), _ => vec![] };
				for k in 0..4 {
					let x = soles.get(k).filter(|s| s.1).map(|s| m.nodes[s.0].world.point(V3::ZERO));
					if let (Some(a), Some(b)) = (last[q][k], x) { let d = a - b; slip[q] += v2(d.x, d.z).len(); road[q] += 1.0; }
					last[q][k] = x;
				}
				let _ = at;
			}
		}
		for (q, &i) in list.iter().enumerate() {
			if road[q] < 20.0 { continue; }
			seen += 1;
			let v = slip[q] / road[q] / dt; // unità al secondo
			println!("quadro {} {}: scivola di {v:.2} u/s", n + 1, w.o[i].spr.as_ref().unwrap().sheet);
			assert!(v < 1.0, "quadro {}: {} scivola di {v:.2} u/s", n + 1, w.o[i].spr.as_ref().unwrap().sheet);
		}
	}
	assert!(seen > 20, "misurati solo {seen}");
}

/// Nemo cade sul letto: né la testa né altro passano attraverso la spalliera, la pediera o il materasso.
#[test]
fn nemo_misses_the_headboard() {
	let mut w = World::new(&library(), 3).fresh(crate::stage::EPILOGUE);
	w.play(1);
	let (mut sh, mut f) = (shapes(), crate::factory::Factory::default());
	let i = w.o.iter().position(|o| o.spr.as_ref().is_some_and(|s| s.sheet.ends_with("nemo"))).unwrap();
	let mut m = f.create(&w, i, &mut sh);
	let (mut left, mut right, mut low) = (f32::MAX, f32::MIN, f32::MAX);
	for step in 0..600 {
		w.d.clock = 5.0 + step as f64 * 0.01;
		m.update(&w, i, &mut sh, 0.01, step as f32 * 0.01);
		for q in m.nodes.iter().filter(|q| q.seen) { let Some(k) = q.mesh else { continue }; for v in &sh.list[k].verts {
			let p = q.world.point(v.pos);
			if p.z > 0.0 { low = low.min(p.y); if p.y < 13.0 { left = left.min(p.x); right = right.max(p.x); } }
		} }
	}
	println!("sinistra {left:.2} destra {right:.2} basso {low:.2}");
	assert!(left > crate::sets::HEADBOARD + 0.5, "la testa arriva a {left:.2}");
	assert!(right < 9.0 && low > 3.6, "destra {right:.2} basso {low:.2}");
}

/// Il tasto M: tutto il quadro in vista, e poi di nuovo il personaggio.
#[test]
fn whole_level_in_view() {
	for n in 0..=10 {
		let mut w = World::new(&library(), 3).fresh(n);
		w.aspect = 16.0 / 9.0;
		w.play(1);
		run(&mut w, 2.0, NO);
		let near = w.ortho;
		run(&mut w, 0.02, Input { overview: true, ..NO });
		run(&mut w, 2.5, NO);
		assert!(w.map && w.ortho > near * 2.5, "quadro {n}: {} e poi {}", near, w.ortho);
		for o in w.o.iter().filter(|o| o.alive && matches!(o.kind, Kind::End | Kind::Player(0))) { assert!((o.pos.x - w.cam.x).abs() < w.ortho * w.aspect, "quadro {n}: fuori vista"); }
		run(&mut w, 0.02, Input { overview: true, ..NO });
		run(&mut w, 2.5, NO);
		assert!(!w.map && (w.ortho - near).abs() < 0.5);
	}
}

#[test]
fn two_players() {
	let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
	let lib = library();
	let mut john = Side { w: World::new(&lib, 1), s: Session::listen(crate::web::PAGES, 0.0).expect("porta occupata: c'è un altro Ramp aperto?"), notes: vec![] };
	john.w.linked = true;
	john.w.play(1);
	let (o1, o2) = (john.w.players[0].obj, john.w.players[1].obj);
	for _ in 0..60 { let t = john.w.now as f64; john.step(t, NO); }
	// prima che Jack arrivi John raccoglie un diamante e tira una roccia
	let d = john.w.o.iter().position(|o| matches!(o.kind, Kind::Diamond { .. })).unwrap();
	let p = john.w.o[o1].pos;
	john.w.set_pos(d, p);
	john.w.gui.add_weapon(1);
	for n in 0..400 { let t = john.w.now as f64; john.step(t, Input { fire: n == 60, ..NO }); }
	assert!(!john.w.o[d].alive);

	// la partita si trova da sola
	john.s.host.as_mut().unwrap().announce();
	let mut search = Search::new().unwrap();
	while !search.done() { search.update(); john.s.host.as_ref().unwrap().answer(true); std::thread::sleep(std::time::Duration::from_millis(10)); }
	let games = search.games();
	println!("partite trovate {games:?}, indirizzo {:?}", crate::net::url());
	assert_eq!(games.len(), 1);

	let t = john.w.now as f64;
	let mut jack = Side { w: World::new(&lib, 2), s: Session::join(&games[0], t).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!((&john.notes[..], &jack.notes[..]), (&["Jack".to_string()][..], &["John".to_string()][..]));
	assert_eq!(ids(&john.w), ids(&jack.w), "stessi oggetti nei due giochi");
	let cubes = |w: &World| w.cubes.iter().map(|c| w.o[c.obj].pos).collect::<Vec<_>>();
	assert_eq!(cubes(&john.w), cubes(&jack.w), "cubi mischiati allo stesso modo");
	jack.w.cube_move(3);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert_eq!(cubes(&john.w), cubes(&jack.w), "Jack sposta una colonna");

	// ognuno vede l'altro muoversi
	both(&mut john, &mut jack, 1.0, RIGHT, LEFT);
	both(&mut john, &mut jack, 0.5, NO, NO);
	for o in [o1, o2] { let (a, b) = (john.w.o[o].pos, jack.w.o[o].pos); println!("{a:?} {b:?}"); assert!((a - b).len() < 0.1); }
	assert!(jack.w.o[o1].pos.x > -45.0 && john.w.o[o2].pos.x < -12.0);

	// Jack raccoglie un diamante: sparisce anche da John, i punti sono suoi
	let d = john.w.o.iter().position(|o| o.alive && matches!(o.kind, Kind::Diamond { .. })).unwrap();
	let p = jack.w.o[o2].pos;
	john.w.set_pos(d, p);
	jack.w.set_pos(d, p);
	both(&mut john, &mut jack, 6.0, NO, NO);
	println!("punti di John {} e Jack {}", john.w.gui.points, john.w.gui.points_other);
	assert_eq!(john.w.gui.points_other, jack.w.gui.points);
	assert!(!john.w.o[d].alive && !jack.w.o[d].alive);

	// le armi di Jack arrivano a John: la prima roccia gli cade addosso e lui la raccoglie, la seconda finisce a terra
	jack.w.gui.add_weapon(1);
	both(&mut john, &mut jack, 0.5, NO, Input { fire: true, ..NO });
	assert_eq!(john.w.gui.weapon(), Some(0));
	assert!(!john.w.o.iter().chain(&jack.w.o).any(|o| o.alive && matches!(o.kind, Kind::Rock { .. })));
	both(&mut john, &mut jack, 0.3, NO, RIGHT);
	jack.w.gui.add_weapon(1);
	both(&mut john, &mut jack, 0.3, NO, Input { fire: true, ..NO });
	let rock = |w: &World| w.o.iter().filter(|o| o.alive && matches!(o.kind, Kind::Rock { .. })).count();
	assert_eq!((rock(&john.w), rock(&jack.w)), (1, 1));
	both(&mut john, &mut jack, 4.0, NO, NO);
	assert_eq!(ids(&john.w), ids(&jack.w));
	let (a, b) = (john.w.o[john.w.i_rob].pos, jack.w.o[jack.w.i_rob].pos);
	println!("robot {a:?} {b:?}");
	assert!((a - b).len() < 1.0);

	// un secondo Jack non entra e non disturba
	let t = john.w.now as f64;
	let mut third = Side { w: World::new(&lib, 3), s: Session::join("127.0.0.1", t).unwrap(), notes: vec![] };
	for _ in 0..60 { both(&mut john, &mut jack, FRAME, NO, NO); let t = john.w.now as f64; third.step(t, NO); }
	assert_eq!(third.notes, ["Can't join the game"]);

	// Jack passa la porta: il livello finisce per tutti e due; poi una partita nuova con lo stesso collegamento
	let door = jack.w.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
	let p = jack.w.o[door].pos;
	jack.w.set_pos(o2, p);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert!(john.w.ended && jack.w.ended && john.w.gui.text.contains("Jack finished the level"), "{}", john.w.gui.text);
	john.go(0, true);
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!(jack.notes, ["John", "quadro 0", "John"]);
	assert_eq!(john.notes, ["Jack", "quadro 0", "insieme"]);
	assert!(!john.w.ended && !jack.w.ended && john.w.gui.text.is_empty() && john.w.gui.points == 0 && jack.w.gui.points == 0);
	assert!(john.w.o[d].alive && jack.w.o[d].alive, "il diamante preso è tornato");
	assert_eq!(ids(&john.w), ids(&jack.w));
	assert_eq!(cubes(&john.w), cubes(&jack.w));
	assert!(john.w.players[1].shown == 1.0 && (john.w.o[o2].pos - jack.w.o[o2].pos).len() < 0.1 && jack.w.o[o2].pos.y < 0.0);
	// ricomincia John
	john.w.ended = true;
	john.go(0, true);
	both(&mut john, &mut jack, 2.0, NO, RIGHT);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert_eq!(jack.notes[3..], ["quadro 0", "John"]);
	assert!(john.w.o[o2].pos.x > -5.0 && (john.w.o[o2].pos - jack.w.o[o2].pos).len() < 0.1, "si muove anche nella partita nuova");

	// Jack se ne va e poi torna
	drop(jack);
	for _ in 0..60 { let t = john.w.now as f64; john.step(t, NO); std::thread::sleep(std::time::Duration::from_millis(3)); }
	assert_eq!(john.notes.last().unwrap(), "Jack left the game");
	let t = john.w.now as f64;
	let mut jack = Side { w: World::new(&lib, 4), s: Session::join("127.0.0.1", t).unwrap(), notes: vec![] };
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!(jack.notes, ["John"]);
	assert_eq!(ids(&john.w), ids(&jack.w));

	// la pagina web esce dalla stessa porta
	let get = |path: &str, more: &str| {
		use std::io::{Read, Write};
		let mut s = std::net::TcpStream::connect(("127.0.0.1", crate::net::PORT)).unwrap();
		write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\n{more}\r\n").unwrap();
		let mut b = vec![];
		let _ = s.read_to_end(&mut b);
		String::from_utf8_lossy(&b).into_owned()
	};
	let page = get("/", "");
	assert!(page.starts_with("HTTP/1.1 200") && page.contains("PLAY JACK") && page.ends_with("</html>\n"));
	let tag = page.lines().find_map(|l| l.strip_prefix("ETag: ")).unwrap();
	assert!(get("/", &format!("If-None-Match: {tag}\r\n")).starts_with("HTTP/1.1 304"));
	assert!(get("/../Cargo.toml", "").starts_with("HTTP/1.1 404"));
	assert!(get("/ws", "Sec-WebSocket-Key: abc\r\nOrigin: http://altrove\r\n").starts_with("HTTP/1.1 403"));

	// se John chiude, Jack lo sa e la porta torna subito libera
	drop(john);
	for _ in 0..60 { let t = jack.w.now as f64 + 1000.0; jack.step(t.min(1001.0), NO); std::thread::sleep(std::time::Duration::from_millis(3)); }
	assert_eq!(jack.notes.last().unwrap(), "John left the game");
	assert!(Session::listen(crate::web::PAGES, 0.0).is_some());
}

#[test]
fn handshake_code() {
	// esempio del documento che definisce il WebSocket
	assert_eq!(base64(&sha1(b"dGhlIHNhbXBsZSBub25jZQ==258EAFA5-E914-47DA-95CA-C5AB0DC85B11")), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
	assert_eq!((base64(b"a"), base64(b"ab")), ("YQ==".into(), "YWI=".into()));
}

/// La cassa scende col paracadute, che si chiude una volta sola quando tocca terra.
#[test]
fn crate_lands_once() {
	let mut w = start();
	let list: Vec<usize> = (0..w.o.len()).filter(|&i| matches!(w.o[i].kind, Kind::Acme { .. })).collect();
	let mut seen: Vec<Vec<u32>> = vec![vec![]; list.len()];
	for _ in 0..60 * 100 {
		w.update(FRAME, NO);
		for (k, &i) in list.iter().enumerate() { let f = w.o[i].spr.as_ref().unwrap().frame as u32; if seen[k].last() != Some(&f) { seen[k].push(f); } }
	}
	for (k, &i) in list.iter().enumerate() { println!("cassa {:?} fotogrammi {:?}", w.o[i].pos, seen[k]); }
	assert!(seen.iter().filter(|s| **s == [0, 1, 2, 3]).count() >= 4 && seen.iter().all(|s| s.len() <= 4));
}

/// Telecomando: OK premuto appena lasciata la direzione salta da quella parte, da fermi salta sul posto.
#[test]
fn remote_control() {
	use crate::controls::*;
	let mut r = Remote::default();
	assert_eq!(r.read(OK, 1.0), JUMP);
	r.read(0, 1.5);
	assert_eq!(r.read(RIGHT, 2.0), RIGHT);
	assert_eq!(r.read(0, 2.1), 0);
	assert_eq!(r.read(OK, 2.2), JUMP | RIGHT);
	assert_eq!(r.read(0, 2.6), RIGHT);
	assert_eq!(r.read(0, 3.0), 0);
	assert_eq!(r.read(OK, 3.1), JUMP); // la direzione è vecchia
	r.read(RIGHT, 4.0); r.read(OK, 4.1);
	assert_eq!(r.read(LEFT, 4.2), LEFT); // comanda chi preme
	assert_eq!(r.read(RIGHT | OK, 5.0), RIGHT | JUMP);
}

/// Mr ROB torna sempre indietro ai capi della sua piattaforma, anche se il caso dice 0 o se cambia chi comanda il mondo.
#[test]
fn rob_stays_on_his_platform() {
	let lib = library();
	let (mut turns, mut low, mut high) = (0, f32::MAX, f32::MIN);
	for seed in 0..40 {
		let mut w = World::new(&lib, seed * 104729 + 3);
		w.play(1);
		let mut side = 0.0;
		for n in 0..60 * 25 {
			w.update(1.0 / 10.0, NO);
			w.sounds.clear();
			// ogni tanto se ne va chi comandava, nel momento peggiore: mentre tocca il punto di svolta
			if seed % 3 == 0 && n % 97 == 0 { w.role = Role::Client; w.take_charge(); }
			let o = &w.o[w.i_rob];
			if side != o.scale.x.signum() { side = o.scale.x.signum(); turns += 1; }
			(low, high) = (low.min(o.pos.x), high.max(o.pos.x));
			assert!(o.alive && (o.pos.y - 13.7).abs() < 1.3 && o.pos.x > 3.0 && o.pos.x < 49.0, "seme {seed}, {n}: {:?}", o.pos);
		}
	}
	println!("svolte {turns}, da {low:.1} a {high:.1}");
	assert!(turns > 200);
}

/// La ricerca resta nella sottorete della scheda, qualunque sia la sua maschera.
#[test]
fn la_ricerca_usa_la_sottorete_giusta() {
	use crate::net::Card;
	let card = |ip: [u8; 4], mask: [u8; 4]| Card { ip: ip.into(), mask: mask.into(), router: true, real: true };
	let home = card([192, 168, 0, 67], [255, 255, 255, 0]);
	assert_eq!((home.everyone().to_string().as_str(), home.start().as_str()), ("192.168.0.255", "192.168.0."));
	let near = home.neighbours();
	assert_eq!(near.len(), 253); // tutti tranne sé stesso, la rete e l'indirizzo per tutti
	assert!(near.iter().all(|a| a.octets()[..3] == [192, 168, 0] && !matches!(a.octets()[3], 0 | 67 | 255)));
	let small = card([10, 1, 2, 70], [255, 255, 255, 192]);
	assert_eq!((small.everyone().to_string().as_str(), small.start().as_str(), small.neighbours().len()), ("10.1.2.127", "10.1.2.", 61));
	let large = card([172, 20, 5, 9], [255, 255, 240, 0]);
	assert_eq!((large.everyone().to_string().as_str(), large.start().as_str(), large.neighbours().len()), ("172.20.15.255", "172.20.", 253));
	// una VPN con un indirizzo solo non ha vicini
	assert!(card([10, 8, 0, 2], [255, 255, 255, 255]).neighbours().is_empty());
}

/// La modalità debug si apre tenendo premuto M per tre secondi, una volta per pressione.
#[test]
fn debug_con_la_pressione_lunga() {
	let mut h = crate::controls::Hold::default();
	let mut hits = |from: f64, to: f64, down: bool| { let mut n = 0; let mut t = from; while t < to { n += h.read(down, t) as i32; t += 0.1; } n };
	assert_eq!(hits(0.0, 2.9, true), 0);
	assert_eq!(hits(2.9, 3.0, false), 0);
	assert_eq!(hits(3.0, 5.9, true), 0, "due pressioni brevi non si sommano");
	assert_eq!(hits(5.9, 12.0, true), 1);
	assert_eq!(hits(12.0, 12.2, false) + hits(12.2, 15.5, true), 1);
}

/// L'elenco del debug si scorre anche senza tasti numerici.
#[test]
fn elenco_del_debug() {
	let mut w = start();
	w.open_cheats();
	assert!(w.debug && w.help && w.pick == Some(0));
	for _ in 0..5 { assert_eq!(w.browse(1, false), None); }
	let d = w.browse(0, true);
	assert_eq!(d, Some(5)); // la moneta: l'elenco resta aperto
	w.update(FRAME, Input { digit: d, ..NO });
	assert!(w.gui.weapons.len() == 1 && w.pick == Some(5));
	for _ in 0..4 { w.browse(-1, false); }
	let d = w.browse(0, true);
	assert!(d == Some(1) && w.pick.is_none() && !w.help, "dopo uno spostamento si toglie");
	let a = john(&w);
	w.update(FRAME, Input { digit: d, ..NO });
	assert!((john(&w) - a).len() > 5.0);
	w.open_cheats();
	w.browse(-1, false);
	assert_eq!(w.pick, Some(w.cheats().len()), "dalla prima voce si passa all'ultima");
	w.pick = Some(0);
	let d = w.browse(0, true);
	w.update(FRAME, Input { digit: d, ..NO });
	assert!(!w.help && w.pick.is_none(), "la prima voce toglie l'elenco");
	for n in 1..=10 { assert!(World::at(&w.lib, 1, n).cheats().len() <= 9, "ogni voce ha la sua cifra"); }
}
