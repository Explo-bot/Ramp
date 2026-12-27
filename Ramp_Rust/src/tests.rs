//! Prove del gioco senza finestra, confrontate con i valori misurati nella versione Unity.
use crate::data::*;
use crate::math::*;
use crate::world::*;

pub const FRAME: f32 = 1.0 / 60.0;
pub fn library() -> Library { load(include_str!("../assets/level.txt"), include_str!("../assets/anim.txt")) }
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
	fn restart(&mut self) {
		let me = self.w.me;
		let now = self.w.now; // qui è anche l'orologio della rete, che non riparte
		self.w = World::new(&library(), 99);
		(self.w.now, self.w.fixed) = (now, now);
		self.w.linked = true;
		self.w.play(me);
		if me == 1 { self.s.restart(); }
		self.notes.push("ancora".into());
	}
	fn step(&mut self, t: f64, i: Input) {
		while let Some(n) = self.s.update(&mut self.w, t) {
			match n {
				Note::Joined if self.s.is_server() => { self.w.play(1); self.s.welcome(&mut self.w); self.notes.push("Jack".into()); }
				Note::Joined => { self.w.play(2); self.notes.push("John".into()); }
				Note::Left(m) => self.notes.push(m),
				Note::Restart => self.restart(),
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
	w.jack_joined();
	say(&mut w, 0, at);
	let mut last = 0.0;
	for _ in 0..60 { w.update(FRAME, NO); let (on, a) = look(&w); assert!(on && a > last && a < 1.0); last = a; }
	run(&mut w, 1.0, NO);
	assert_eq!(look(&w), (true, 1.0));
	// se ne va: resta un poco, poi svanisce
	w.jack_left();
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

#[test]
fn two_players() {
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
	while !search.done() { search.update(); john.s.host.as_ref().unwrap().answer(); std::thread::sleep(std::time::Duration::from_millis(10)); }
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
	println!("punti di John {} e Jack {}", john.w.gui.points, john.w.gui.points_jack);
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

	// a livello finito Jack chiede di ricominciare: partita nuova per tutti e due, con lo stesso collegamento
	jack.s.restart();
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert_eq!(jack.notes, ["John"], "a metà partita la richiesta non vale");
	let door = jack.w.o.iter().position(|o| matches!(o.kind, Kind::End)).unwrap();
	let p = jack.w.o[door].pos;
	jack.w.set_pos(o2, p);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert!(john.w.ended && jack.w.ended && john.w.gui.text.contains("Jack finished the level"), "{}", john.w.gui.text);
	jack.s.restart();
	both(&mut john, &mut jack, 2.0, NO, NO);
	assert_eq!(jack.notes, ["John", "ancora", "John"]);
	assert_eq!(john.notes, ["Jack", "ancora", "Jack"]);
	assert!(!john.w.ended && !jack.w.ended && john.w.gui.text.is_empty() && john.w.gui.points == 0 && jack.w.gui.points == 0);
	assert!(john.w.o[d].alive && jack.w.o[d].alive, "il diamante preso è tornato");
	assert_eq!(ids(&john.w), ids(&jack.w));
	assert_eq!(cubes(&john.w), cubes(&jack.w));
	assert!(john.w.players[1].shown == 1.0 && (john.w.o[o2].pos - jack.w.o[o2].pos).len() < 0.1 && jack.w.o[o2].pos.y < 0.0);
	// ricomincia John
	john.w.ended = true;
	john.restart();
	both(&mut john, &mut jack, 2.0, NO, RIGHT);
	both(&mut john, &mut jack, 0.5, NO, NO);
	assert_eq!(jack.notes[3..], ["ancora", "John"]);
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
