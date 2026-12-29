//! La rete sulla Switch: le stesse cose di net.rs, ma senza thread. Ogni collegamento va avanti un pezzetto per
//! fotogramma, con le prese che gli mette a disposizione switch/main.c.
use super::Event;
use super::shared::*;
use miniquad::date::now;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::net::Ipv4Addr;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
	fn ramp_net_listen(port: u32) -> i32;
	fn ramp_net_accept(fd: i32, ip: *mut u32) -> i32; // -1: nessuno
	fn ramp_net_connect(ip: u32, port: u32) -> i32;
	fn ramp_net_ready(fd: i32) -> i32; // 0 si sta collegando, 1 collegato, -1 non riesce
	fn ramp_net_send(fd: i32, p: *const u8, n: usize) -> i32; // quanti byte sono partiti, -1 errore
	fn ramp_net_receive(fd: i32, p: *mut u8, n: usize) -> i32; // 0 niente di nuovo, -1 chiuso
	fn ramp_net_close(fd: i32);
	fn ramp_net_udp(port: u32) -> i32;
	fn ramp_net_send_to(fd: i32, ip: u32, port: u32, p: *const u8, n: usize);
	fn ramp_net_receive_from(fd: i32, p: *mut u8, n: usize, ip: *mut u32, port: *mut u32) -> i32; // -1 niente
	fn ramp_net_card(ip: *mut u32, mask: *mut u32) -> i32;
	fn ramp_random(p: *mut u8, n: usize);
	fn ramp_file_size(p: *const u8, n: usize) -> i32; // -1 non c'è
	fn ramp_file_read(p: *const u8, n: usize, to: *mut u8, size: usize);
}
fn random16() -> [u8; 16] { let mut b = [0; 16]; unsafe { ramp_random(b.as_mut_ptr(), 16) }; b }

/// Una presa TCP con quello che resta da spedire e quello che è arrivato.
struct Wire { fd: i32, out: Vec<u8>, sent: usize, got: Vec<u8>, dead: bool }
impl Wire {
	fn new(fd: i32) -> Wire { Wire { fd, out: vec![], sent: 0, got: vec![], dead: false } }
	fn put(&mut self, b: &[u8]) { self.out.extend_from_slice(b); }
	fn waiting(&self) -> usize { self.out.len() - self.sent }
	fn flush(&mut self) {
		while !self.dead && self.waiting() > 0 {
			let b = &self.out[self.sent..];
			match unsafe { ramp_net_send(self.fd, b.as_ptr(), b.len().min(65536)) } { n if n < 0 => self.dead = true, 0 => return, n => self.sent += n as usize }
		}
		(self.out, self.sent) = (vec![], 0);
	}
	fn fill(&mut self) {
		let mut b = [0u8; 4096];
		for _ in 0..64 {
			if self.dead { return; }
			match unsafe { ramp_net_receive(self.fd, b.as_mut_ptr(), b.len()) } { n if n < 0 => self.dead = true, 0 => return, n => self.got.extend_from_slice(&b[..n as usize]) }
		}
	}
	/// L'intestazione, quando è arrivata tutta.
	fn head(&mut self) -> Option<String> {
		let end = self.got.windows(4).position(|w| w == b"\r\n\r\n");
		if end.map_or(self.got.len(), |e| e) > MAX_REQUEST { self.dead = true; return None; }
		let h: Vec<u8> = self.got.drain(..end? + 4).collect();
		Some(String::from_utf8_lossy(&h).into_owned())
	}
}
impl Drop for Wire { fn drop(&mut self) { unsafe { ramp_net_close(self.fd) } } }

enum Step { Connecting(String), Greeting(String), Open }
/// Un collegamento WebSocket.
pub struct Link { w: RefCell<Wire>, client: bool, step: Step, until: f64, whole: Vec<u8>, ready: VecDeque<Event>, closed: bool }
impl Link {
	fn new(w: Wire, client: bool, step: Step) -> Link { Link { w: RefCell::new(w), client, step, until: now() + 5.0, whole: vec![], ready: VecDeque::new(), closed: false } }
	/// Si collega alla partita di un altro. L'indirizzo può avere anche la porta.
	pub fn connect(address: &str) -> Option<Link> {
		let a = address.trim();
		let (ip, port) = a.split_once(':').unwrap_or((a, ""));
		let (ip, port): (Ipv4Addr, u16) = (ip.parse().ok()?, if port.is_empty() { PORT } else { port.parse().ok()? });
		let fd = unsafe { ramp_net_connect(ip.into(), port as u32) };
		let mut w = Wire::new(fd);
		w.dead = fd < 0;
		Some(Link::new(w, true, Step::Connecting(format!("{ip}:{port}"))))
	}
	fn mask(&self) -> Option<[u8; 16]> { self.client.then(random16) }
	pub fn send(&self, m: Vec<u8>) { let f = frame(2, &m, self.mask()); let mut w = self.w.borrow_mut(); w.put(&f); if matches!(self.step, Step::Open) { w.flush(); } }
	/// La rete è in ritardo: meglio non aggiungere posizioni che arriverebbero vecchie.
	pub fn busy(&self) -> bool { self.w.borrow().waiting() > 2000 }
	pub fn poll(&mut self) -> Option<Event> {
		if self.closed { return None; }
		if self.ready.is_empty() && !self.advance() { self.w.borrow_mut().dead = true; }
		if let Some(e) = self.ready.pop_front() { return Some(e); }
		if self.w.borrow().dead { self.closed = true; return Some(Event::Closed); }
		None
	}
	/// Un pezzetto di lavoro; falso se dall'altra parte non rispettano le regole.
	fn advance(&mut self) -> bool {
		let w = self.w.get_mut();
		if w.dead { return true; }
		match &self.step {
			Step::Connecting(to) => match unsafe { ramp_net_ready(w.fd) } {
				0 => return now() < self.until,
				1 => {
					let key = base64(&random16());
					w.put(format!("GET /ws HTTP/1.1\r\nHost: {to}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n").as_bytes());
					self.step = Step::Greeting(key);
				}
				_ => return false,
			},
			Step::Greeting(key) => {
				w.fill();
				let Some(h) = w.head() else { return now() < self.until };
				if !h.starts_with("HTTP/1.1 101") || !h.contains(&accept_key(key)) { return false; }
				self.step = Step::Open;
				self.ready.push_back(Event::Open);
			}
			Step::Open => {}
		}
		self.w.get_mut().flush();
		if !matches!(self.step, Step::Open) { return true; }
		self.w.get_mut().fill();
		self.read_frames()
	}
	fn read_frames(&mut self) -> bool {
		let mut at = 0;
		let mut fine = true;
		let mut pongs = vec![];
		let w = self.w.get_mut();
		loop {
			let b = &w.got[at..];
			if b.len() < 2 { break; }
			let masked = b[1] & 0x80 != 0;
			if masked == self.client { fine = false; break; }
			let (n, mut h) = match b[1] & 0x7F {
				126 if b.len() >= 4 => (u16::from_be_bytes([b[2], b[3]]) as u64, 4),
				127 if b.len() >= 10 => (u64::from_be_bytes(b[2..10].try_into().unwrap()), 10),
				126 | 127 => break,
				n => (n as u64, 2),
			};
			if n > MAX_FRAME as u64 || self.whole.len() + n as usize > MAX_FRAME { fine = false; break; }
			let n = n as usize;
			let mut mask = [0; 4];
			if masked { if b.len() < h + 4 { break; } mask.copy_from_slice(&b[h..h + 4]); h += 4; }
			if b.len() < h + n { break; }
			let data: Vec<u8> = b[h..h + n].iter().enumerate().map(|(i, c)| c ^ mask[i % 4]).collect();
			let kind = b[0];
			at += h + n;
			match kind & 0x0F {
				0..=2 => { self.whole.extend(data); if kind & 0x80 != 0 { self.ready.push_back(Event::Data(std::mem::take(&mut self.whole))); } }
				8 => { fine = false; break; }
				9 => pongs.push(data),
				_ => {}
			}
		}
		w.got.drain(..at);
		for p in pongs { let f = frame(10, &p, self.client.then(random16)); w.put(&f); }
		fine
	}
}
impl Drop for Link {
	fn drop(&mut self) { if matches!(self.step, Step::Open) { let f = frame(8, &[], self.mask()); let mut w = self.w.borrow_mut(); w.put(&f); w.flush(); } }
}

// ---- chi ospita ----

/// Le pagine sono file dentro Ramp.nro: qui non c'è un elenco.
pub struct Page;
fn page(path: &str) -> Option<File> {
	let kind = match path.rsplit('.').next()? { "html" => "text/html; charset=utf-8", "js" => "application/javascript", "wasm" => "application/wasm", "png" => "image/png", "mp3" => "audio/mpeg", _ => return None };
	if !path.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'/' || c == b'.') || path.contains("..") { return None; }
	let size = unsafe { ramp_file_size(path.as_ptr(), path.len()) };
	if size < 0 { return None; }
	let mut b = vec![0; size as usize];
	unsafe { ramp_file_read(path.as_ptr(), path.len(), b.as_mut_ptr(), b.len()) };
	Some((kind, kind.ends_with("wasm"), Cow::Owned(b)))
}
/// Un telefono (o un altro giocatore) che ha chiesto qualcosa.
struct Guest { w: Wire, peer: String, until: f64, answered: bool }
struct Desk { guests: Vec<Guest>, games: VecDeque<Link>, news: VecDeque<String> }
pub struct Host { fd: i32, search: i32, id: String, desk: RefCell<Desk> }
impl Host {
	/// Apre la porta; None se non si può, per esempio senza Wi-Fi.
	pub fn open(_: &'static [Page]) -> Option<Host> {
		let fd = unsafe { ramp_net_listen(PORT as u32) };
		(fd >= 0).then(|| Host { fd, search: -1, id: base64(&random16()), desk: RefCell::new(Desk { guests: vec![], games: VecDeque::new(), news: VecDeque::new() }) })
	}
	/// Un giocatore che si è appena collegato.
	pub fn accept(&self) -> Option<Link> { self.serve(); self.desk.borrow_mut().games.pop_front() }
	/// Cosa succede a un telefono prima di entrare: ha aperto la pagina, oppure non riesce a partire.
	pub fn news(&self) -> Option<String> { self.desk.borrow_mut().news.pop_front() }
	/// Si fa trovare da chi cerca una partita.
	pub fn announce(&mut self) { if self.search < 0 { self.search = unsafe { ramp_net_udp(PORT as u32 + 1) }; } }
	/// Risponde a chi cerca, se c'è ancora posto.
	pub fn answer(&self, room: bool) {
		if self.search < 0 { return; }
		let (mut b, mut ip, mut port) = ([0u8; 64], 0, 0);
		for _ in 0..32 {
			let n = unsafe { ramp_net_receive_from(self.search, b.as_mut_ptr(), b.len(), &mut ip, &mut port) };
			if n < 0 { break; }
			if room && &b[..n as usize] == QUESTION { let m = [ANSWER, self.id.as_bytes()].concat(); unsafe { ramp_net_send_to(self.search, ip, port, m.as_ptr(), m.len()) } }
		}
	}
	fn serve(&self) {
		let d = &mut *self.desk.borrow_mut();
		let mut ip = 0;
		while d.guests.len() < 16 {
			let fd = unsafe { ramp_net_accept(self.fd, &mut ip) };
			if fd < 0 { break; }
			d.guests.push(Guest { w: Wire::new(fd), peer: Ipv4Addr::from(ip).to_string(), until: now() + 10.0, answered: false });
		}
		let mut i = 0;
		while i < d.guests.len() {
			let g = &mut d.guests[i];
			let mut game = false;
			if !g.answered {
				g.w.fill();
				if let Some(request) = g.w.head() {
					let r = answer(&request, &g.peer, page);
					g.w.put(r.head.as_bytes());
					g.w.put(&r.body);
					d.news.extend(r.news);
					(g.answered, g.until, game) = (true, now() + 30.0, r.game);
				}
			}
			g.w.flush();
			// spedito tutto, si aspetta che sia l'altro a chiudere: così non perde la fine
			if g.answered && !game { g.w.fill(); }
			if game { let g = d.guests.swap_remove(i); let mut l = Link::new(g.w, false, Step::Open); l.ready.push_back(Event::Open); d.games.push_back(l); }
			else if g.w.dead || now() > g.until { d.guests.swap_remove(i); }
			else { i += 1; }
		}
	}
}
impl Drop for Host { fn drop(&mut self) { unsafe { ramp_net_close(self.fd); if self.search >= 0 { ramp_net_close(self.search); } } } }

// ---- ricerca delle partite ----

pub struct Search { fd: i32, all: Vec<Ipv4Addr>, near: Vec<Ipv4Addr>, next: f64, knock: f64, end: f64, found: HashMap<Vec<u8>, String> }
impl Search {
	pub fn new() -> Option<Search> {
		let c = card()?;
		let fd = unsafe { ramp_net_udp(0) };
		let t = now();
		(fd >= 0).then(|| Search { fd, all: vec![c.everyone(), Ipv4Addr::BROADCAST], near: c.neighbours(), next: t, knock: t + 0.9, end: t + 2.5, found: HashMap::new() })
	}
	fn ask(&self, a: Ipv4Addr) { unsafe { ramp_net_send_to(self.fd, a.into(), PORT as u32 + 1, QUESTION.as_ptr(), QUESTION.len()) } }
	pub fn update(&mut self) {
		let t = now();
		if t >= self.next { self.next = t + 0.4; for a in &self.all { self.ask(*a); } }
		// se nessuno si fa vivo si bussa a una porta per volta
		if t >= self.knock && self.found.is_empty() { let n = self.near.len().min(16); for a in self.near.drain(..n).collect::<Vec<_>>() { self.ask(a); } }
		let (mut b, mut ip, mut port) = ([0u8; 128], 0, 0);
		for _ in 0..64 {
			let n = unsafe { ramp_net_receive_from(self.fd, b.as_mut_ptr(), b.len(), &mut ip, &mut port) };
			if n < 0 { break; }
			if let Some(id) = b[..n as usize].strip_prefix(ANSWER) { self.found.entry(id.to_vec()).or_insert(Ipv4Addr::from(ip).to_string()); }
		}
	}
	pub fn done(&self) -> bool { now() > self.end }
	pub fn games(&self) -> Vec<String> { let mut g: Vec<String> = self.found.values().cloned().collect(); g.sort(); g }
}
impl Drop for Search { fn drop(&mut self) { unsafe { ramp_net_close(self.fd) } } }

fn card() -> Option<Card> {
	let (mut ip, mut mask) = (0, 0);
	(unsafe { ramp_net_card(&mut ip, &mut mask) } != 0 && ip != 0).then(|| Card { ip: ip.into(), mask: mask.into(), router: true, real: true })
}
pub fn subnet() -> String { card().map(|c| c.start()).unwrap_or_default() }
pub fn local_address() -> Option<String> { card().map(|c| c.ip.to_string()) }
pub fn url() -> Option<String> { local_address().map(|a| format!("http://{a}:{PORT}/")) }
