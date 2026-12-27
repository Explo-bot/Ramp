//! Partita in due. John ospita e comanda il mondo di gioco, Jack si collega. Gli eventi arrivano tutti e in
//! ordine; delle posizioni conta solo l'ultima. Jack può entrare anche a partita iniziata: John gli manda la
//! situazione corrente.
use crate::net::*;
use crate::math::*;
use crate::world::*;

const HELLO: u8 = 0;
const WELCOME: u8 = 1;
const REFUSED: u8 = 2;
const REMOVED: u8 = 3;
const SPAWN: u8 = 4;
const RPC: u8 = 5;
const STATE: u8 = 6;
const PING: u8 = 7;
/// Da Jack: vuole ricominciare. Da John: si ricomincia.
const RESTART: u8 = 8;
/// Da cambiare insieme ai messaggi o al livello: due giochi diversi non si capirebbero.
const PROTOCOL: u32 = 0x5241_0003;
const SEND_EVERY: f64 = 1.0 / 30.0;
const REFRESH_EVERY: f64 = 1.0; // ogni tanto si rimanda tutto
const TIMEOUT: f64 = 8.0;

pub enum Note { Joined, Left(String), Restart }

type Key = (u32, u8);
pub struct Session {
	server: bool,
	link: Option<Link>,
	#[cfg(not(target_arch = "wasm32"))]
	pub host: Option<Host>,
	pub ready: bool,
	visits: u32,
	buffered: Vec<(Key, Vec<u8>)>,
	pending: Vec<(Key, Vec<u8>)>,
	events: Vec<Vec<u8>>,
	inbox: std::collections::VecDeque<Vec<u8>>,
	next_send: f64,
	next_refresh: f64,
	heard: f64,
}

struct Pack(Vec<u8>);
impl Pack {
	fn new(kind: u8) -> Pack { Pack(vec![kind]) }
	fn u8(mut self, v: u8) -> Self { self.0.push(v); self }
	fn u32(mut self, v: u32) -> Self { self.0.extend(v.to_le_bytes()); self }
	fn f32(mut self, v: f32) -> Self { self.0.extend(v.to_le_bytes()); self }
}
struct Read<'a>(&'a [u8]);
impl Read<'_> {
	fn take<const N: usize>(&mut self) -> Option<[u8; N]> { let (a, b) = self.0.split_first_chunk::<N>()?; self.0 = b; Some(*a) }
	fn u8(&mut self) -> Option<u8> { self.take::<1>().map(|b| b[0]) }
	fn u32(&mut self) -> Option<u32> { self.take().map(u32::from_le_bytes) }
	fn i32(&mut self) -> Option<i32> { self.take().map(i32::from_le_bytes) }
	fn f32(&mut self) -> Option<f32> { self.take().map(f32::from_le_bytes).filter(|f| f.is_finite()) }
	fn v2(&mut self) -> Option<V2> { Some(v2(self.f32()?, self.f32()?)) }
}

fn write_rpc(id: u32, r: &Rpc) -> (u8, Vec<u8>) {
	let (kind, ints, floats): (u8, Vec<i32>, Vec<f32>) = match *r {
		Rpc::PlayerSound(a) => (0, vec![a], vec![]),
		Rpc::PlayerState { state, x, y, s, v } => (1, vec![state], vec![x, y, s, v]),
		Rpc::RobSound(a) => (2, vec![a], vec![]),
		Rpc::RobState { state, x, y, s, ex, ey } => (3, vec![state], vec![x, y, s, ex, ey]),
		Rpc::CrateRestart => (4, vec![], vec![]),
		Rpc::CrateState(a) => (5, vec![a], vec![]),
		Rpc::Destroy => (6, vec![], vec![]),
		Rpc::Boom => (7, vec![], vec![]),
		Rpc::BaloonTaken => (8, vec![], vec![]),
		Rpc::CubeMoved => (9, vec![], vec![]),
		Rpc::CubeSolved => (10, vec![], vec![]),
		Rpc::CubeMove(a) => (11, vec![a], vec![]),
		Rpc::CubeDestroy => (12, vec![], vec![]),
		Rpc::EndServer(a) => (13, vec![a], vec![]),
		Rpc::End(a, b, c) => (14, vec![a, b, c], vec![]),
		Rpc::Points(a) => (15, vec![a], vec![]),
	};
	let mut p = Pack::new(RPC).u32(id).u8(kind);
	for i in ints { p = p.u32(i as u32); }
	for f in floats { p = p.f32(f); }
	(kind, p.0)
}
fn read_rpc(kind: u8, r: &mut Read) -> Option<Rpc> {
	Some(match kind {
		0 => Rpc::PlayerSound(r.i32()?),
		1 => Rpc::PlayerState { state: r.i32()?, x: r.f32()?, y: r.f32()?, s: r.f32()?, v: r.f32()? },
		2 => Rpc::RobSound(r.i32()?),
		3 => Rpc::RobState { state: r.i32()?, x: r.f32()?, y: r.f32()?, s: r.f32()?, ex: r.f32()?, ey: r.f32()? },
		4 => Rpc::CrateRestart,
		5 => Rpc::CrateState(r.i32()?),
		6 => Rpc::Destroy,
		7 => Rpc::Boom,
		8 => Rpc::BaloonTaken,
		9 => Rpc::CubeMoved,
		10 => Rpc::CubeSolved,
		11 => Rpc::CubeMove(r.i32()?),
		12 => Rpc::CubeDestroy,
		13 => Rpc::EndServer(r.i32()?),
		14 => Rpc::End(r.i32()?, r.i32()?, r.i32()?),
		15 => Rpc::Points(r.i32()?),
		_ => return None,
	})
}
/// Conta solo l'ultimo: lo stato di un giocatore o del robot.
fn latest(kind: u8) -> bool { kind == 1 || kind == 3 }
/// Va ripetuto a chi entra dopo.
fn kept(kind: u8) -> bool { matches!(kind, 5 | 6 | 7 | 12 | 14) }

fn put(list: &mut Vec<(Key, Vec<u8>)>, key: Key, m: Vec<u8>) { match list.iter_mut().find(|e| e.0 == key) { Some(e) => e.1 = m, None => list.push((key, m)) } }

impl Session {
	fn new(server: bool, link: Option<Link>, now: f64) -> Session {
		Session { server, link, #[cfg(not(target_arch = "wasm32"))] host: None, ready: false, visits: 0, buffered: vec![], pending: vec![], events: vec![], inbox: Default::default(), next_send: 0.0, next_refresh: 0.0, heard: now }
	}
	/// Aspetta Jack.
	#[cfg(not(target_arch = "wasm32"))]
	pub fn listen(pages: &'static [Page], now: f64) -> Option<Session> { let host = Host::open(pages)?; Some(Session { host: Some(host), ..Session::new(true, None, now) }) }
	/// None se l'indirizzo è sbagliato.
	pub fn join(address: &str, now: f64) -> Option<Session> { Link::connect(address).map(|l| Session::new(false, Some(l), now)) }

	pub fn is_server(&self) -> bool { self.server }
	/// Una partita nuova con lo stesso collegamento. Jack può solo chiederla; quando John la comincia, Jack azzera il suo
	/// mondo e si ripresenta: fino ad allora i suoi messaggi, che parlano della partita vecchia, non contano.
	pub fn restart(&mut self) {
		if self.server {
			self.buffered.clear();
			self.pending.clear();
			self.events.clear();
		}
		if !self.ready { return; }
		self.events.push(Pack::new(RESTART).0);
		if self.server { self.ready = false; }
	}
	fn lost(&mut self, w: &mut World) -> Option<Note> {
		let was = std::mem::replace(&mut self.ready, false);
		self.link = None;
		self.inbox.clear();
		self.events.clear();
		self.pending.clear();
		if !self.server { return Some(Note::Left(if was { "John left the game" } else { "Can't join the game" }.into())); }
		if !was { return None; }
		w.jack_left();
		// quello che Jack aveva lanciato resta in gioco e passa a John
		for i in 0..w.o.len() {
			let Some(n) = w.o[i].net.as_mut().filter(|n| n.spawned && !n.mine) else { continue };
			n.mine = true;
			if n.sync { w.set_kinematic(i, false); }
		}
		Some(Note::Left("Jack left the game".into()))
	}

	/// Messaggi in arrivo. Va richiamata finché restituisce qualcosa.
	pub fn update(&mut self, w: &mut World, now: f64) -> Option<Note> {
		#[cfg(not(target_arch = "wasm32"))]
		if let Some(h) = &self.host {
			h.answer();
			while let Some(l) = h.accept() { if self.link.is_none() { self.link = Some(l); self.heard = now; } } // i posti sono due
		}
		loop {
			if let Some(m) = self.inbox.pop_front() {
				if let Some(note) = self.handle(w, &m) { return Some(note); }
				continue;
			}
			match self.link.as_mut()?.poll() {
				Some(Event::Open) => { self.heard = now; if !self.server { self.events.push(Pack::new(HELLO).u32(PROTOCOL).0); } }
				Some(Event::Data(d)) => {
					self.heard = now;
					let mut r = Read(&d);
					while let Some(n) = r.take::<2>().map(|b| u16::from_le_bytes(b) as usize) {
						if n == 0 || n > r.0.len() { break; }
						self.inbox.push_back(r.0[..n].to_vec());
						r.0 = &r.0[n..];
					}
				}
				Some(Event::Closed) => return self.lost(w),
				None => return if now - self.heard > TIMEOUT { self.lost(w) } else { None },
			}
		}
	}
	fn handle(&mut self, w: &mut World, m: &[u8]) -> Option<Note> {
		let mut r = Read(m);
		let kind = r.u8()?;
		if !self.ready && kind > REFUSED { return None; }
		match kind {
			HELLO if self.server && !self.ready => {
				if r.u32()? != PROTOCOL { self.events.push(Pack::new(REFUSED).0); return None; } // sarà Jack a scollegarsi
				return Some(Note::Joined);
			}
			WELCOME if !self.server => {
				w.next_net = 0x8000_0000 | r.u32()? << 20;
				w.linked = true;
				self.ready = true;
				return Some(Note::Joined);
			}
			REFUSED if !self.server => { self.link = None; return Some(Note::Left("The two games have\ndifferent versions".into())); }
			REMOVED if !self.server => while let Some(id) = r.u32() { w.net_removed(id); },
			SPAWN => { let (id, prefab) = (r.u32()?, r.u8()?); let at = r.v2()?; w.spawn_copy(id, prefab as i32, at); }
			RPC => {
				let (id, k) = (r.u32()?, r.u8()?);
				let rpc = read_rpc(k, &mut r)?;
				let i = w.by_net(id)?; // l'oggetto nel frattempo può essere sparito
				if self.server && kept(k) { put(&mut self.buffered, (id, k), m.to_vec()); }
				w.receive(i, rpc);
			}
			STATE => while let Some(id) = r.u32() {
				let p = r.v2()?;
				if let Some(i) = w.by_net(id) { if !w.is_mine(i) { w.move_to(i, p); } }
			},
			RESTART if self.server => if w.ended { return Some(Note::Restart); },
			RESTART => {
				self.ready = false;
				self.pending.clear();
				self.events.clear();
				self.events.push(Pack::new(HELLO).u32(PROTOCOL).0);
				return Some(Note::Restart);
			}
			_ => {}
		}
		None
	}
	/// Accoglie Jack e gli manda la situazione corrente.
	pub fn welcome(&mut self, w: &mut World) {
		self.visits += 1;
		w.jack_joined();
		self.events.push(Pack::new(WELCOME).u32(self.visits).0);
		self.ready = true;
		let gone: Vec<u32> = w.o[..w.scene_count].iter().filter(|o| !o.alive).filter_map(|o| o.net.as_ref()).map(|n| n.id).filter(|&i| i != 0).collect();
		if !gone.is_empty() { self.events.push(gone.iter().fold(Pack::new(REMOVED), |p, &i| p.u32(i)).0); }
		for o in w.o.iter().filter(|o| o.alive) {
			if let Some(n) = o.net.as_ref().filter(|n| n.spawned && n.id != 0) { self.events.push(Pack::new(SPAWN).u32(n.id).u8(n.prefab as u8).f32(o.pos.x).f32(o.pos.y).0); }
		}
		for (k, m) in &self.buffered { if w.by_net(k.0).is_some() { self.events.push(m.clone()); } }
		let s = states(w, true);
		self.events.extend(s);
	}
	/// Messaggi in partenza, a fine fotogramma.
	pub fn flush(&mut self, w: &mut World, now: f64) {
		for o in std::mem::take(&mut w.out) {
			match o {
				Out::Rpc(id, r) => {
					let (k, m) = write_rpc(id, &r);
					if self.server && kept(k) { put(&mut self.buffered, (id, k), m.clone()); }
					if !self.ready { continue; }
					if latest(k) { put(&mut self.pending, (id, k), m); } else { self.events.push(m); }
				}
				Out::Spawn { id, prefab, at } => if self.ready { self.events.push(Pack::new(SPAWN).u32(id).u8(prefab as u8).f32(at.x).f32(at.y).0); },
			}
		}
		let Some(link) = &self.link else { return };
		if now >= self.next_send && !link.busy() {
			self.next_send = now + SEND_EVERY;
			let all = now >= self.next_refresh;
			if all { self.next_refresh = now + REFRESH_EVERY; self.events.push(vec![PING]); }
			if self.ready {
				self.events.extend(std::mem::take(&mut self.pending).into_iter().map(|p| p.1));
				self.events.extend(states(w, all));
			}
		}
		if self.events.is_empty() { return; }
		let mut packet = vec![];
		for m in self.events.drain(..) { packet.extend((m.len() as u16).to_le_bytes()); packet.extend(m); }
		link.send(packet);
	}
}
/// Le posizioni degli oggetti comandati da questo computer: tutte, o solo quelle cambiate.
fn states(w: &mut World, all: bool) -> Vec<Vec<u8>> {
	let mut list = vec![];
	for i in 0..w.o.len() {
		let mine = w.is_mine(i);
		let o = &mut w.o[i];
		if !o.alive || !o.active || !mine { continue; }
		let Some(n) = o.net.as_mut().filter(|n| n.sync && n.id != 0) else { continue };
		if !all && n.last == o.pos { continue; }
		n.last = o.pos;
		list.push((n.id, o.pos));
	}
	list.chunks(60).map(|c| c.iter().fold(Pack::new(STATE), |p, (id, at)| p.u32(*id).f32(at.x).f32(at.y)).0).collect()
}
