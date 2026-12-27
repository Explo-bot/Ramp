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
struct Snap { john: Obj, player: crate::player::Player, masks: [u32; 32], touching: Vec<(u32, u32)>, now: f64, fixed: f64, acc: f32, clock: f64, gui: crate::gui::Gui }
fn save(w: &World) -> Snap { Snap { john: w.o[w.players[0].obj].clone(), player: w.players[0].clone(), masks: w.masks, touching: w.touching.clone(), now: w.now, fixed: w.fixed, acc: w.acc, clock: w.d.clock, gui: w.gui.clone() } }
fn load(w: &mut World, s: &Snap) {
	let j = w.players[0].obj;
	w.o[j] = s.john.clone();
	w.players[0] = s.player.clone();
	(w.masks, w.touching, w.now, w.fixed, w.acc, w.d.clock, w.gui) = (s.masks, s.touching.clone(), s.now, s.fixed, s.acc, s.clock, s.gui.clone());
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
	let j = |l: i32, r: i32, u: i32, d: i32, s: i32| Input { left: l > 0, right: r > 0, up: u > 0, down: d > 0, jump: s > 0, ..NO };
	let moves = [j(0, 1, 0, 0, 0), j(0, 1, 0, 0, 1), j(1, 0, 0, 0, 0), j(1, 0, 0, 0, 1), j(0, 0, 0, 0, 1), NO, j(0, 0, 1, 0, 0), j(0, 0, 0, 1, 0), j(0, 1, 1, 0, 0), j(0, 1, 0, 1, 0)];
	let guess = |p: V2| 1.6 * (((p.x - to.x).abs() / 21.0).max((p.y - to.y).abs() / 14.0));
	let mut nodes: Vec<(Snap, usize, usize, f32)> = vec![(save(w), usize::MAX, 0, 0.0)];
	let mut open = BinaryHeap::from([Open { f: guess(at(w)), id: 0 }]);
	let mut seen: HashMap<(i32, i32, i32, i32, i32), u32> = HashMap::new();
	let mut best = (f32::MAX, v2(0.0, 0.0));
	while let Some(Open { id, .. }) = open.pop() {
		if nodes.len() > 60_000 { break; }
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
				let k = seen.entry(((p.x / 2.0) as i32, (p.y / 2.0).floor() as i32, (v.x / 9.0).round() as i32, (v.y / 6.0).round() as i32, w.players[0].state)).or_default();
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
				return g;
			}
			let h = guess(p);
			if h < best.0 { best = (h, p); }
			open.push(Open { f: g + h, id: n });
		}
	}
	panic!("quadro {} {what}: non ci si arriva (tentativi {}, più vicino {:?})", w.d.n, nodes.len(), best.1);
}
fn near(w: &mut World, what: &str, x: f32, y: f32, reach: f32, calm: f32) {
	if calm < 1.0 && (at(w).x - x).abs() < reach && (at(w).y - y).abs() < 2.0 { return; }
	travel(w, what, v2(x, y), calm, |w| (at(w).x - x).abs() < reach && (at(w).y - y).abs() < 1.0 && w.players[0].grounded && w.players[0].state >= 0);
	hold(w, 0.12, NO);
}
/// Prende dalle casse l'oggetto che serve.
fn fetch(w: &mut World, item: i32, from: f32, to: f32) {
	if w.gui.weapons.iter().any(|g| g.kind == item) { return; }
	// le casse scendono mentre si aspetta in un posto tranquillo
	let list: Vec<usize> = (0..w.o.len()).filter(|&i| matches!(w.o[i].kind, Kind::Acme { .. }) && w.o[i].pos.x > from && w.o[i].pos.x < to).collect();
	assert!(!list.is_empty(), "quadro {}: nessuna cassa fra {} e {} per {}", w.d.n, from, to, ITEMS[item as usize]);
	for i in list {
		if !matches!(w.o[i].kind, Kind::Acme { landed: true, .. }) { continue; }
		let p = w.o[i].pos - ZERO - v2(0.0, 6.2);
		w.d.sure();
		// durante la ricerca la cassa si può prendere molte volte: conta solo che si riesca a toccarla
		let me = w.players[0].obj;
		let touch = move |w: &World| w.players[0].state >= 0 && w.players[0].grounded && crate::physics::shape(&w.o[me], &w.o[me].hits[0]).touches(&crate::physics::shape(&w.o[i], &w.o[i].hits[0]));
		w.o[i].hits[0].on = false;
		travel(w, &format!("cassa a {:.0} {:.0}", p.x, p.y), p, 0.6, touch);
		w.o[i].hits[0].on = true;
		hold(w, 0.12, NO);
		let got: Vec<i32> = w.gui.weapons.iter().map(|g| g.kind).collect();
		if got.contains(&item) { return; }
		println!("  presa {got:?}");
	}
	panic!("quadro {}: {} non si trova", w.d.n, ITEMS[item as usize]);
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

/// Tutto il quadro, da sinistra a destra.
fn finish(n: usize) {
	let mut w = World::at(&library(), 77 + n as u64, n);
	hold(&mut w, 0.1, NO);
	w.play(1);
	hold(&mut w, 32.0, NO); // intanto le casse sono scese tutte
	assert!(!w.d.dead && w.players[0].state == 0, "la partenza dev'essere un posto tranquillo");
	#[derive(Debug)]
	enum Stop { Gate(usize, i32), Cross(i32, f32, f32), Ride(usize), Cannon(usize), Door(usize) }
	let mut stops: Vec<(f32, Stop)> = vec![];
	for (i, o) in w.o.iter().enumerate() {
		let x = o.pos.x - ZERO.x;
		match o.kind {
			Kind::Gate { need, .. } => stops.push((x, Stop::Gate(i, need))),
			Kind::Ride { .. } => stops.push((x + 0.1, Stop::Ride(i))),
			Kind::Cannon { .. } => stops.push((x, Stop::Cannon(i))),
			Kind::End => stops.push((x, Stop::Door(i))),
			_ => {}
		}
	}
	for &(item, end) in &w.d.until {
		// comincia dall'ultimo terreno prima dell'acqua larga
		let water = w.o.iter().filter(|o| o.spr.as_ref().is_some_and(|s| &*s.sheet == "q:water")).max_by(|a, b| a.spr.as_ref().unwrap().size.x.total_cmp(&b.spr.as_ref().unwrap().size.x)).unwrap();
		stops.push((water.pos.x - ZERO.x - water.spr.as_ref().unwrap().size.x / 2.0, Stop::Cross(item, water.pos.x - ZERO.x - water.spr.as_ref().unwrap().size.x / 2.0 - 7.0, end - ZERO.x + 6.0)));
	}
	stops.sort_by(|a, b| a.0.total_cmp(&b.0));
	let mut from = ZERO.x;
	let mut total = 0.0;
	for (x, s) in stops {
		let y = 0.0;
		let _ = &mut total;
		match s {
			Stop::Gate(_, -1) if matches!(w.d.game, Game::Car) => assert_eq!(w.d.vars[SOLVED], 1),
			Stop::Gate(g, -1) => {
				if w.d.game == Game::Statues { continue; }
				solve(&mut w);
				assert!(matches!(w.o[g].kind, Kind::Gate { open, .. } if open > 0.0));
			}
			Stop::Gate(g, item) => {
				fetch(&mut w, item, from, x + ZERO.x + 12.0);
				let solid = !w.o[g].hits.is_empty();
				near(&mut w, &format!("varco a {x:.0}"), x - 11.0, y, 2.5, 4.5);
				choose(&mut w, item);
				if solid { // chiuso è davvero chiuso
					let k = save(&w);
					hold(&mut w, 1.5, Input { right: true, jump: true, ..NO });
					assert!(at(&w).x < x, "quadro {n}: il varco a {x} si salta");
					load(&mut w, &k);
				}
				press(&mut w, Input { fire: true, ..NO });
				hold(&mut w, 2.0, NO);
				assert!(matches!(w.o[g].kind, Kind::Gate { open, .. } if open > 0.0), "quadro {n}: varco a {x} non aperto");
				assert!(!w.gui.weapons.iter().any(|g| g.kind == item), "l'oggetto usato si consuma");
				from = x + ZERO.x;
			}
			Stop::Cross(item, a, b) => {
				fetch(&mut w, item, from, x + ZERO.x);
				near(&mut w, "riva", a, y, 3.0, 1.0);
				choose(&mut w, item);
				press(&mut w, Input { fire: true, ..NO });
				total += travel(&mut w, "traversata", v2(b, 0.0), 1.0, move |w| at(w).x > b && at(w).y < 1.0 && w.players[0].state >= 0);
				while w.players[0].power.is_some() { hold(&mut w, 0.2, NO); }
				hold(&mut w, 0.5, NO);
				from = x + ZERO.x;
			}
			Stop::Ride(i) => {
				near(&mut w, "mezzo", x, y, 2.5, 0.5);
				press(&mut w, Input { down: true, ..NO });
				assert!(matches!(w.players[0].trip, Trip::Ride { .. }), "quadro {n}: non sale");
				let Kind::Ride { goal, .. } = w.o[i].kind else { unreachable!() };
				travel(&mut w, "viaggio", goal - ZERO, 0.5, move |w| w.players[0].trip == Trip::No && at(w).x > goal.x - ZERO.x - 1.0);
				hold(&mut w, 2.2, NO);
				from = x + ZERO.x;
			}
			Stop::Cannon(i) => {
				near(&mut w, "cannone", x, y, 2.5, 0.5);
				press(&mut w, Input { down: true, ..NO });
				assert!(matches!(w.players[0].trip, Trip::Aim(_)), "quadro {n}: non entra nel cannone");
				let Kind::Cannon { land, .. } = w.o[i].kind else { unreachable!() };
				travel(&mut w, "Luna", land - ZERO, 0.5, move |w| w.players[0].trip == Trip::No && (at(w).x - (land.x - ZERO.x)).abs() < 2.0);
				hold(&mut w, 0.5, NO);
				from = x + ZERO.x;
			}
			Stop::Door(_) => {
				travel(&mut w, "porta", v2(x, y), 0.0, |w| w.ended);
				assert!(w.gui.text.contains("John finished the level"));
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
