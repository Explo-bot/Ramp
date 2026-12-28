//! Un giocatore automatico che finisce i quadri dopo il primo usando solo i tasti: cerca la strada provando le mosse nel gioco
//! vero, con la sua fisica e i suoi nemici. Se un quadro non si può finire, la prova fallisce.
use crate::data::*;
use crate::math::*;
use crate::physics::STEP;
use crate::stage::*;
use crate::tests::library;
use crate::world::*;
use std::collections::{BinaryHeap, HashMap};

const MOVE: usize = 5; // passi di fisica per ogni mossa
const NO: Input = Input { left: false, right: false, up: false, down: false, jump: false, fire: false, switch: false, overview: false, digit: None };

/// Quello che cambia mentre si cerca: il giocatore e l'ora. Nemici e piattaforme dipendono solo dall'ora.
#[derive(Clone)]
struct Snap { john: Obj, player: crate::player::Player, masks: [u32; 32], touching: Vec<(u32, u32)>, now: f64, fixed: f64, acc: f32, clock: f64, vars: [i32; 6], caught: f64, rng: u64, gui: crate::gui::Gui }
fn save(w: &World) -> Snap { Snap { john: w.o[w.players[0].obj].clone(), player: w.players[0].clone(), masks: w.masks, touching: w.touching.clone(), now: w.now, fixed: w.fixed, acc: w.acc, clock: w.d.clock, vars: w.d.vars, caught: w.d.caught_at, rng: w.rng.0, gui: w.gui.clone() } }
fn load(w: &mut World, s: &Snap) {
	let j = w.players[0].obj;
	w.o[j] = s.john.clone();
	w.players[0] = s.player.clone();
	(w.masks, w.touching, w.now, w.fixed, w.acc, w.d.clock, w.gui) = (s.masks, s.touching.clone(), s.now, s.fixed, s.acc, s.clock, s.gui.clone());
	(w.d.vars, w.d.caught_at, w.rng.0) = (s.vars, s.caught, s.rng);
	(w.d.dead, w.ended) = (false, false);
	for o in &mut w.o {
		let (path, home) = match o.kind { Kind::Mover { path, home, .. } | Kind::Hurdle { path, home } => (path, home), _ => continue };
		let (p, _, seen) = path.at(home, s.clock);
		o.pos = p;
		if !matches!(o.kind, Kind::Mover { solid: true, .. }) { o.hits[0].on = seen; }
	}
}
pub fn hold(w: &mut World, sec: f32, i: Input) {
	for n in 0..(sec / STEP).round() as i32 { w.update(STEP, Input { fire: i.fire && n == 0, switch: i.switch && n == 0, ..i }); w.sounds.clear(); w.out.clear(); }
}
pub fn at(w: &World) -> V2 { w.o[w.players[0].obj].pos - ZERO - v2(0.0, 4.0) }

struct Open { f: f32, id: usize }
impl PartialEq for Open { fn eq(&self, o: &Open) -> bool { self.f == o.f } }
impl Eq for Open {}
impl PartialOrd for Open { fn partial_cmp(&self, o: &Open) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Open { fn cmp(&self, o: &Open) -> std::cmp::Ordering { o.f.total_cmp(&self.f) } }

/// Porta il giocatore dove `done` è vero, dirigendosi verso `to`, in un momento in cui poi può stare fermo per `calm` secondi.
/// Restituisce i secondi impiegati.
fn travel(w: &mut World, what: &str, to: V2, calm: f32, done: impl Fn(&World) -> bool) -> f32 {
	match seek(w, what, to, calm, 60_000, done) { Ok(t) => t, Err((n, p)) => panic!("quadro {} {what}: non ci si arriva (tentativi {n}, più vicino {p:?})", w.d.n) }
}
/// Come sopra, ma arrendersi non è un errore: restituisce quante mosse ha provato e il punto più vicino.
fn seek(w: &mut World, what: &str, to: V2, calm: f32, tries: usize, done: impl Fn(&World) -> bool) -> Result<f32, (usize, V2)> {
	let j = |l: i32, r: i32, u: i32, d: i32, s: i32| Input { left: l > 0, right: r > 0, up: u > 0, down: d > 0, jump: s > 0, ..NO };
	let moves = [j(0, 1, 0, 0, 0), j(0, 1, 0, 0, 1), j(1, 0, 0, 0, 0), j(1, 0, 0, 0, 1), j(0, 0, 0, 0, 1), NO, j(0, 0, 1, 0, 0), j(0, 0, 0, 1, 0), j(0, 1, 1, 0, 0), j(0, 1, 0, 1, 0)];
	let guess = |p: V2| 1.6 * (((p.x - to.x).abs() / 21.0).max((p.y - to.y).abs() / 14.0));
	let mut nodes: Vec<(Snap, usize, usize, f32)> = vec![(save(w), usize::MAX, 0, 0.0)];
	let mut open = BinaryHeap::from([Open { f: guess(at(w)), id: 0 }]);
	let mut seen: HashMap<(i32, i32, i32, i32, i32, i32), u32> = HashMap::new();
	// dove conta il momento giusto, aspettare è una mossa come le altre
	let waits = what == "stella";
	let mut best = (f32::MAX, v2(0.0, 0.0));
	while let Some(Open { id, .. }) = open.pop() {
		if nodes.len() > tries { break; }
		let (snap, _, _, g) = nodes[id].clone();
		for (m, i) in moves.iter().enumerate() {
			if m > 5 && snap.player.state < 12 && !snap.player.laddered && !snap.player.top { continue; }
			load(w, &snap);
			let mut ok = false;
			for _ in 0..MOVE { w.update(STEP, *i); if done(w) { ok = true; break; } }
			w.sounds.clear(); w.out.clear();
			if w.players[0].state < 0 || (snap.player.trip != Trip::No && w.players[0].trip == Trip::No && !ok) { continue; }
			if ok && calm > 0.0 {
				let here = save(w);
				hold(w, calm, NO);
				if w.players[0].state < 0 { continue; }
				load(w, &here);
			}
			let p = at(w);
			let v = w.o[w.players[0].obj].body.unwrap().vel;
			if !ok {
				let k = seen.entry(((p.x / 2.0) as i32, (p.y / 2.0).floor() as i32, (v.x / 9.0).round() as i32, (v.y / 6.0).round() as i32, w.players[0].state, if waits || matches!(snap.player.state, 14 | 15) { (w.d.clock * 2.5) as i32 } else { 0 })).or_default();
				*k += 1;
				if *k > 3 { continue; }
			}
			let g = g + MOVE as f32 * STEP;
			nodes.push((save(w), id, m, g));
			let n = nodes.len() - 1;
			if ok {
				let time = w.d.clock;
				let tries = nodes.len();
				// la strada trovata si rigioca dall'inizio, tasto per tasto
				let mut keys = vec![];
				let mut k = n;
				while nodes[k].1 != usize::MAX { keys.push(nodes[k].2); k = nodes[k].1; }
				load(w, &nodes[0].0);
				for &m in keys.iter().rev() { for _ in 0..MOVE { if done(w) { break; } w.update(STEP, moves[m]); w.sounds.clear(); w.out.clear(); } }
				assert!(done(w) && (w.d.clock - time).abs() < 0.01, "{what}: rigiocata non torna {:?}", at(w));
				println!("  {what}: {g:.1} s, {tries} mosse provate, ora {:?}", at(w));
				return Ok(g);
			}
			let h = guess(p);
			if h < best.0 { best = (h, p); }
			open.push(Open { f: g + h, id: n });
		}
	}
	load(w, &nodes[0].0);
	Err((nodes.len(), best.1))
}
fn near(w: &mut World, what: &str, x: f32, y: f32, reach: f32, calm: f32) {
	if calm < 1.0 && (at(w).x - x).abs() < reach && (at(w).y - y).abs() < 0.3 && w.players[0].grounded { return; }
	travel(w, what, v2(x, y), calm, |w| (at(w).x - x).abs() < reach && (at(w).y - y).abs() < 0.3 && w.players[0].grounded && w.players[0].state >= 0);
	hold(w, 0.12, NO);
}
fn choose(w: &mut World, item: i32) {
	for _ in 0..9 { if w.gui.weapon() == Some(item) { return; } hold(w, STEP, Input { switch: true, ..NO }); }
	panic!("{} non si può scegliere", ITEMS[item as usize]);
}
fn press(w: &mut World, i: Input) { hold(w, STEP, i); hold(w, 0.12, NO); }

/// Risolve il minigioco guardando le stesse cose che vede chi gioca.
fn solve(w: &mut World) {
	let down = Input { down: true, ..NO };
	let spots: Vec<V2> = (0..8).filter_map(|n| w.o.iter().find(|o| matches!(o.kind, Kind::Panel(i, _) if i == n)).map(|o| o.pos - ZERO)).collect();
	let go = |w: &mut World, i: usize| { near(w, &format!("pannello {i}"), spots[i].x, spots[i].y, 2.5, 0.5); hold(w, 0.1, NO); };
	match w.d.game {
		Game::Roses => {
			let start = w.d.vars[A];
			let all = (1 << ROSES) - 1;
			let touch = (0..1 << ROSES).find(|m| (0..ROSES).filter(|i| m >> i & 1 == 1).fold(start, |b, i| b ^ rose(i)) == all).expect("rose senza soluzione");
			for i in 0..ROSES { if touch >> i & 1 == 1 { go(w, i as usize); press(w, down); } }
		}
		Game::Echo => while w.d.vars[SOLVED] == 0 {
			// ascolta tutta la sequenza, poi la ripete
			go(w, 0);
			let mut heard = vec![];
			let mut last = None;
			let mut t = 0.0;
			loop {
				match echo_light(&w.d) { None => if !heard.is_empty() { break } else { last = None }, Some(l) => { if let (Some(i), true) = (l, last != Some(l)) { heard.push(i); } last = Some(l); } }
				hold(w, STEP, NO);
				t += STEP;
				assert!(t < 40.0);
			}
			for i in heard { go(w, i as usize); press(w, down); }
		},
		Game::Fairy => while w.d.vars[SOLVED] == 0 { let n = w.d.vars[A]; let p = fairy_at(&w.d) - ZERO; travel(w, "Trilli", v2(p.x, p.y - 4.0), 0.4, move |w| w.d.vars[A] > n); },
		Game::Stars => while w.d.vars[SOLVED] == 0 { let n = w.d.vars[A]; let p = (w.d.sky.0 + w.d.sky.1) * 0.5 - ZERO; travel(w, "stella", v2(p.x, w.d.sky.0.y - ZERO.y), if n == 5 { 2.6 } else { 1.6 }, move |w| w.d.vars[A] > n); },
		// 5 e 3 galloni per farne 4: riempi, travasa, svuota la piccola, travasa, riempi, travasa
		Game::Jugs => for i in [0, 2, 1, 2, 0, 2] { let at = w.o.iter().find(|o| matches!(o.kind, Kind::Panel(k, _) if k == i)).unwrap().pos - ZERO; near(w, "brocche", at.x, at.y, 2.5, 0.5); press(w, down); },
		Game::Carrots => for i in 0..4 {
			go(w, i);
			while watching(&w.d) != 0 || w.d.clock.rem_euclid(WATCH.0) > WATCH.1 - 0.6 { hold(w, STEP, NO); }
			press(w, down);
			assert!(w.d.vars[A] >> i & 1 == 1, "carota {i} non colta");
		},
		Game::Cups => {
			while !(w.d.vars[A] != 0 && cup_lift(&w.d, cups_coin(&w.d)) == 0.0 && w.d.clock > w.d.vars[B] as f64 / 100.0 + 8.0) { hold(w, STEP, NO); }
			let i = cups_at(&w.d)[cups_coin(&w.d)].0.round() as usize;
			go(w, i);
			press(w, down);
		}
		g => panic!("{g:?} si risolve strada facendo"),
	}
	hold(w, 0.3, NO);
	assert_eq!(w.d.vars[SOLVED], 1, "quadro {}: minigioco non risolto {:?}", w.d.n, w.d.vars);
	hold(w, 2.0, NO);
}

/// Tutto il quadro, seguendo le tappe della mappa.
fn finish(n: usize) {
	let mut w = World::at(&library(), 77 + n as u64, n);
	hold(&mut w, 0.1, NO);
	w.play(1);
	hold(&mut w, 32.0, NO);
	assert!(!w.d.dead && w.players[0].state == 0, "la partenza dev'essere un posto tranquillo");
	let door = w.o.iter().find(|o| matches!(o.kind, Kind::End)).unwrap().pos - ZERO;
	assert!(door.x > w.d.width * 0.8 && door.y > 60.0, "quadro {n}: la porta sta in alto a destra {door:?}");
	for (i, o) in w.o.iter().enumerate() { if let Kind::Acme { landed, .. } = o.kind { assert!(landed, "quadro {n}: la cassa {i} non arriva a terra {:?}", o.pos - ZERO); } }
	let has = |w: &World, i: i32| w.gui.weapons.iter().any(|g| g.kind == i);
	for s in w.d.route.clone() {
		match s {
			Step::Via(p) => near(&mut w, &format!("passa per {:.0} {:.0}", p.x, p.y), p.x, p.y, 5.0, 0.5),
			Step::Play(_) => solve(&mut w),
			Step::Cross(item, p) => {
				choose(&mut w, item);
				let k = save(&w);
				// senza l'oggetto di lì non si passa
				assert!(seek(&mut w, "", p, 0.0, 12_000, move |w| (at(w).x - p.x).abs() < 6.0 && (at(w).y - p.y).abs() < 1.0 && w.players[0].grounded).is_err(), "quadro {n}: si passa anche senza {}", ITEMS[item as usize]);
				load(&mut w, &k);
				press(&mut w, Input { fire: true, ..NO });
				assert!(!has(&w, item) && w.players[0].power.is_some());
				travel(&mut w, "traversata", p, 1.0, move |w| (at(w).x - p.x).abs() < 6.0 && (at(w).y - p.y).abs() < 1.0 && w.players[0].state >= 0);
				while w.players[0].power.is_some() { hold(&mut w, 0.2, NO); }
				hold(&mut w, 0.5, NO);
			}
			Step::Obj(i) => {
				let p = w.o[i].pos - ZERO;
				match w.o[i].kind {
					Kind::Prize { item, caged, .. } => {
						assert_eq!(w.offered(item, caged), 2, "quadro {n}: {} non si può prendere", ITEMS[item as usize]);
						travel(&mut w, ITEMS[item as usize], p, 0.5, move |w| w.gui.weapons.iter().any(|g| g.kind == item) && w.players[0].grounded);
						hold(&mut w, 0.12, NO);
						assert!(has(&w, item) && w.gui.weapon() == Some(item));
					}
					Kind::Gate { need: -1, .. } => {}
					Kind::Gate { need, .. } => {
						let solid = !w.o[i].hits.is_empty();
						let half = w.o[i].spr.as_ref().unwrap().size.x / 2.0;
						near(&mut w, &format!("varco a {:.0} {:.0}", p.x, p.y), p.x - half - 5.5, p.y, 2.5, 4.5);
						if solid { // chiuso è davvero chiuso, da qualunque parte si provi
							let k = save(&w);
							let r = seek(&mut w, "", p + v2(8.0, 0.0), 0.0, 12_000, move |w| at(w).x > p.x + 4.0 && at(w).y > p.y - 1.0 && at(w).y < p.y + 20.0);
							assert!(r.is_err(), "quadro {n}: il varco a {p:?} si aggira");
							load(&mut w, &k);
						}
						choose(&mut w, need);
						press(&mut w, Input { fire: true, ..NO });
						hold(&mut w, 2.0, NO);
						assert!(matches!(w.o[i].kind, Kind::Gate { open, .. } if open > 0.0), "quadro {n}: varco a {p:?} non aperto");
						assert!(!has(&w, need), "l'oggetto usato si consuma");
					}
					Kind::Ride { goal, .. } => {
						near(&mut w, "mezzo", p.x, p.y, 2.5, 0.5);
						press(&mut w, Input { down: true, ..NO });
						assert!(matches!(w.players[0].trip, Trip::Ride { .. }), "quadro {n}: non sale");
						travel(&mut w, "viaggio", goal - ZERO, 0.5, move |w| w.players[0].trip == Trip::No && at(w).x > goal.x - ZERO.x - 1.0);
						hold(&mut w, 2.2, NO);
						assert_eq!(w.d.vars[SOLVED], 1);
					}
					Kind::Cannon { land, .. } => {
						near(&mut w, "cannone", p.x, p.y, 2.5, 0.5);
						press(&mut w, Input { down: true, ..NO });
						assert!(matches!(w.players[0].trip, Trip::Aim(_)), "quadro {n}: non entra nel cannone");
						travel(&mut w, "Luna", land - ZERO, 0.5, move |w| w.players[0].trip == Trip::No && (at(w).x - (land.x - ZERO.x)).abs() < 2.0);
						hold(&mut w, 0.5, NO);
						assert_eq!(w.d.vars[SOLVED], 1);
					}
					_ => {
						travel(&mut w, "porta", p, 0.0, |w| w.ended);
						assert!(w.gui.text.contains("John finished the level"));
					}
				}
			}
		}
	}
	assert!(w.ended);
	println!("quadro {n} finito a {:.0} s", w.d.clock);
}
#[test] fn stage_01_alice() { finish(1); }
#[test] fn stage_02_peter_pan() { finish(2); }
#[test] fn stage_03_oz() { finish(3); }
#[test] fn stage_04_pinocchio() { finish(4); }
#[test] fn stage_05_jungle() { finish(5); }
#[test] fn stage_06_willows() { finish(6); }
#[test] fn stage_07_peter_rabbit() { finish(7); }
#[test] fn stage_08_verne() { finish(8); }
#[test] fn stage_09_nils() { finish(9); }
#[test] fn stage_10_nemo() { finish(10); }
