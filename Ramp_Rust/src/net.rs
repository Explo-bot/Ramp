//! Collegamenti fra i due computer. C'è un solo modo di parlarsi, il WebSocket: va bene per un altro PC e per
//! il browser del telefono. Chi ospita usa la stessa porta per consegnare la pagina web e per la partita.
//! Sul PC è tutto scritto con la libreria standard; nel browser il WebSocket è quello del browser.

pub enum Event { Open, Data(Vec<u8>), Closed }

#[cfg(web)]
mod web {
	use super::Event;
	#[link(wasm_import_module = "env")]
	unsafe extern "C" {
		fn ramp_ws_open();
		fn ramp_ws_close();
		fn ramp_ws_state() -> i32; // 0 si sta collegando, 1 aperto, 2 chiuso
		fn ramp_ws_busy() -> i32;
		fn ramp_ws_send(p: *const u8, n: usize);
		fn ramp_ws_next() -> usize; // lunghezza del prossimo messaggio, 0 se non c'è
		fn ramp_ws_take(p: *mut u8);
	}
	pub struct Link { open: bool, closed: bool }
	impl Link {
		pub fn connect(_: &str) -> Option<Link> { unsafe { ramp_ws_open() }; Some(Link { open: false, closed: false }) }
		pub fn send(&self, m: Vec<u8>) { unsafe { ramp_ws_send(m.as_ptr(), m.len()) } }
		pub fn busy(&self) -> bool { unsafe { ramp_ws_busy() != 0 } }
		pub fn poll(&mut self) -> Option<Event> {
			unsafe {
				let state = ramp_ws_state();
				if !self.open && state == 1 { self.open = true; return Some(Event::Open); }
				let n = ramp_ws_next();
				if n > 0 { let mut b = vec![0; n]; ramp_ws_take(b.as_mut_ptr()); return Some(Event::Data(b)); }
				if !self.closed && state == 2 { self.closed = true; return Some(Event::Closed); }
			}
			None
		}
	}
	impl Drop for Link { fn drop(&mut self) { unsafe { ramp_ws_close() } } }
}
#[cfg(web)]
pub use web::*;

#[cfg(not(target_arch = "wasm32"))]
pub use pc::*;
#[cfg(switch)]
#[path = "net_switch.rs"]
mod switch;
#[cfg(switch)]
pub use switch::*;
#[cfg(not(web))]
pub use shared::*;

#[cfg(not(target_arch = "wasm32"))]
mod pc {
	use super::Event;
	use super::shared::*;
	use std::borrow::Cow;
	use std::collections::HashMap;
	use std::io::{self, Read, Write};
	use std::net::*;
	use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
	use std::sync::mpsc::*;
	use std::sync::Arc;
	use std::thread;
	use std::time::{Duration, Instant};

	/// Un collegamento WebSocket. Legge e scrive su due thread suoi: il gioco non aspetta mai la rete.
	pub struct Link { tx: Option<Sender<Vec<u8>>>, rx: Receiver<Event>, waiting: Arc<AtomicUsize>, closed: bool }
	impl Link {
		/// Collegamento già aperto. Chi si collega (il client) deve mascherare quello che spedisce.
		fn start(stream: TcpStream, client: bool) -> io::Result<Link> {
			stream.set_nodelay(true)?;
			stream.set_read_timeout(None)?;
			stream.set_write_timeout(Some(Duration::from_secs(8)))?;
			let (out_tx, out_rx) = channel::<Vec<u8>>();
			let (in_tx, in_rx) = channel();
			let waiting = Arc::new(AtomicUsize::new(0));
			let _ = in_tx.send(Event::Open);
			let mut reader = stream.try_clone()?;
			let pongs = stream.try_clone()?;
			thread::spawn(move || {
				let _ = read_loop(&mut reader, pongs, client, &in_tx);
				let _ = in_tx.send(Event::Closed);
				let _ = reader.shutdown(Shutdown::Both);
			});
			let count = waiting.clone();
			let mut w = stream;
			thread::spawn(move || {
				for m in out_rx {
					let ok = write_frame(&mut w, 2, &m, client).is_ok();
					count.fetch_sub(1, SeqCst);
					if !ok { break; }
				}
				let _ = write_frame(&mut w, 8, &[], client);
				let _ = w.shutdown(Shutdown::Both);
			});
			Ok(Link { tx: Some(out_tx), rx: in_rx, waiting, closed: false })
		}
		/// Si collega alla partita di un altro computer. L'indirizzo può avere anche la porta.
		pub fn connect(address: &str) -> Option<Link> {
			let a = address.trim();
			let (ip, port) = a.split_once(':').unwrap_or((a, ""));
			let to = SocketAddr::new(IpAddr::V4(ip.parse().ok()?), if port.is_empty() { PORT } else { port.parse().ok()? });
			let (out_tx, out_rx) = channel::<Vec<u8>>();
			let (in_tx, in_rx) = channel();
			let waiting = Arc::new(AtomicUsize::new(0));
			let count = waiting.clone();
			thread::spawn(move || {
				let Ok(mut link) = TcpStream::connect_timeout(&to, Duration::from_secs(5)).and_then(|s| client_hello(s, to)) else { let _ = in_tx.send(Event::Closed); return };
				// da qui in poi fa da ponte fra il gioco e il collegamento vero
				let tx = link.tx.take().unwrap();
				thread::spawn(move || for m in out_rx { count.fetch_sub(1, SeqCst); if tx.send(m).is_err() { break; } });
				for e in &link.rx { if in_tx.send(e).is_err() { break; } }
			});
			Some(Link { tx: Some(out_tx), rx: in_rx, waiting, closed: false })
		}
		pub fn send(&self, m: Vec<u8>) { if let Some(t) = &self.tx { self.waiting.fetch_add(1, SeqCst); if t.send(m).is_err() { self.waiting.fetch_sub(1, SeqCst); } } }
		/// La rete è in ritardo: meglio non aggiungere posizioni che arriverebbero vecchie.
		pub fn busy(&self) -> bool { self.waiting.load(SeqCst) > 3 }
		pub fn poll(&mut self) -> Option<Event> {
			if self.closed { return None; }
			match self.rx.try_recv() {
				Ok(Event::Closed) | Err(TryRecvError::Disconnected) => { self.closed = true; Some(Event::Closed) }
				Ok(e) => Some(e),
				Err(TryRecvError::Empty) => None,
			}
		}
	}

	fn client_hello(mut s: TcpStream, to: SocketAddr) -> io::Result<Link> {
		s.set_read_timeout(Some(Duration::from_secs(5)))?;
		s.set_write_timeout(Some(Duration::from_secs(5)))?;
		let key = base64(&random16());
		write!(s, "GET /ws HTTP/1.1\r\nHost: {to}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n")?;
		let answer = read_head(&mut s)?;
		if !answer.starts_with("HTTP/1.1 101") || !answer.contains(&accept_key(&key)) { return Err(io::ErrorKind::InvalidData.into()); }
		Link::start(s, true)
	}

	fn random16() -> [u8; 16] {
		use std::hash::{BuildHasher, Hasher};
		let r = || std::collections::hash_map::RandomState::new().build_hasher().finish().to_le_bytes();
		let (a, b) = (r(), r());
		std::array::from_fn(|i| if i < 8 { a[i] } else { b[i - 8] })
	}

	fn write_frame(w: &mut impl Write, kind: u8, data: &[u8], mask: bool) -> io::Result<()> { w.write_all(&frame(kind, data, mask.then(random16))) }

	fn read_loop(r: &mut TcpStream, mut pongs: TcpStream, client: bool, out: &Sender<Event>) -> io::Result<()> {
		let bad = || io::Error::from(io::ErrorKind::InvalidData);
		let mut whole = Vec::new();
		loop {
			let mut h = [0u8; 2];
			r.read_exact(&mut h)?;
			let masked = h[1] & 0x80 != 0;
			if masked == client { return Err(bad()); }
			let n = match h[1] & 0x7F {
				126 => { let mut b = [0; 2]; r.read_exact(&mut b)?; u16::from_be_bytes(b) as usize }
				127 => { let mut b = [0; 8]; r.read_exact(&mut b)?; u64::from_be_bytes(b).min(usize::MAX as u64) as usize }
				n => n as usize,
			};
			if n > MAX_FRAME || whole.len() + n > MAX_FRAME { return Err(bad()); }
			let mut mask = [0; 4];
			if masked { r.read_exact(&mut mask)?; }
			let mut data = vec![0; n];
			r.read_exact(&mut data)?;
			for (i, b) in data.iter_mut().enumerate() { *b ^= mask[i % 4]; }
			match h[0] & 0x0F {
				0..=2 => {
					whole.extend(data);
					if h[0] & 0x80 != 0 && out.send(Event::Data(std::mem::take(&mut whole))).is_err() { return Ok(()); }
				}
				8 => return Ok(()),
				9 => write_frame(&mut pongs, 10, &data, client)?,
				_ => {}
			}
		}
	}

	fn read_head(s: &mut TcpStream) -> io::Result<String> {
		let mut b = Vec::new();
		let mut c = [0u8; 1];
		while b.len() < MAX_REQUEST { // un byte alla volta: dopo l'intestazione può già arrivare la partita
			s.read_exact(&mut c)?;
			b.push(c[0]);
			if b.ends_with(b"\r\n\r\n") { return Ok(String::from_utf8_lossy(&b).into_owned()); }
		}
		Err(io::ErrorKind::InvalidData.into())
	}

	// ---- chi ospita ----

	/// Un file della versione web, già dentro il programma.
	pub struct Page { pub path: &'static str, pub kind: &'static str, pub gzip: bool, pub data: &'static [u8] }

	pub struct Host { new: Receiver<Link>, news: Receiver<String>, stop: Arc<AtomicBool>, worker: Option<thread::JoinHandle<()>>, search: Option<UdpSocket>, id: String }
	impl Host {
		/// Apre la porta; None se è occupata, per esempio da un'altra copia del gioco.
		pub fn open(pages: &'static [Page]) -> Option<Host> {
			let l = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).ok()?;
			l.set_nonblocking(true).ok()?;
			let (tx, rx) = channel();
			let (say, news) = channel();
			let stop = Arc::new(AtomicBool::new(false));
			let st = stop.clone();
			let busy = Arc::new(AtomicUsize::new(0));
			let worker = thread::spawn(move || while !st.load(SeqCst) {
				let Ok((s, _)) = l.accept() else { thread::sleep(Duration::from_millis(15)); continue };
				if busy.load(SeqCst) >= 32 { continue; } // troppe richieste insieme: si chiude
				let (tx, say, busy) = (tx.clone(), say.clone(), busy.clone());
				busy.fetch_add(1, SeqCst);
				thread::spawn(move || { let _ = serve(s, pages, &tx, &say); busy.fetch_sub(1, SeqCst); });
			});
			Some(Host { new: rx, news, stop, worker: Some(worker), search: None, id: base64(&random16()) })
		}
		/// Un giocatore che si è appena collegato.
		pub fn accept(&self) -> Option<Link> { self.new.try_recv().ok() }
		/// Cosa succede a un telefono prima di entrare: ha aperto la pagina, oppure non riesce a partire.
		pub fn news(&self) -> Option<String> { self.news.try_recv().ok() }
		/// Si fa trovare da chi cerca una partita.
		pub fn announce(&mut self) {
			if self.search.is_some() { return; }
			self.search = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT + 1)).ok().filter(|s| s.set_nonblocking(true).is_ok());
		}
		/// Risponde a chi cerca, se c'è ancora posto.
		pub fn answer(&self, room: bool) {
			let Some(s) = &self.search else { return };
			let mut b = [0; 64];
			for _ in 0..32 {
				match s.recv_from(&mut b) {
					Ok((n, from)) if room && &b[..n] == QUESTION => { let _ = s.send_to(&[ANSWER, self.id.as_bytes()].concat(), from); }
					Ok(_) => {}
					Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
					Err(_) => {}
				}
			}
		}
	}
	impl Drop for Host { fn drop(&mut self) { self.stop.store(true, SeqCst); if let Some(w) = self.worker.take() { let _ = w.join(); } } }

	fn serve(mut s: TcpStream, pages: &[Page], games: &Sender<Link>, say: &Sender<String>) -> io::Result<()> {
		s.set_nonblocking(false)?;
		s.set_read_timeout(Some(Duration::from_secs(10)))?;
		s.set_write_timeout(Some(Duration::from_secs(30)))?;
		let request = read_head(&mut s)?;
		let r = answer(&request, &s.peer_addr()?.ip().to_string(), |path| pages.iter().find(|p| p.path == path).map(|p| (p.kind, p.gzip, Cow::Borrowed(p.data))));
		if let Some(m) = r.news { let _ = say.send(m); }
		s.write_all(r.head.as_bytes())?;
		if r.game { let _ = games.send(Link::start(s, false)?); return Ok(()); }
		if r.body.is_empty() { return Ok(()); }
		s.write_all(&r.body)?;
		s.shutdown(Shutdown::Write)?;
		let _ = s.read(&mut [0; 64]); // aspetta che il telefono abbia ricevuto tutto prima di chiudere
		Ok(())
	}

	// ---- ricerca delle partite ----

	/// Chi cerca manda una domanda a tutti, chi ospita risponde. La domanda parte da ogni scheda di rete con il suo indirizzo,
	/// così arriva nella sottorete giusta; se nessuno si fa vivo si bussa a una porta per volta, perché certi router
	/// non portano i messaggi per tutti dal Wi-Fi al cavo.
	pub struct Search { ways: Vec<Way>, next: Instant, knock: Instant, pub end: Instant, found: HashMap<Vec<u8>, (usize, String)> }
	/// Una strada per cercare: la presa di una scheda, gli indirizzi per tutti e quelli dei singoli vicini.
	struct Way { socket: UdpSocket, all: Vec<Ipv4Addr>, near: Vec<Ipv4Addr> }
	impl Way {
		fn new(from: Ipv4Addr, all: Vec<Ipv4Addr>, near: Vec<Ipv4Addr>) -> Option<Way> {
			let socket = UdpSocket::bind((from, 0)).ok()?;
			socket.set_broadcast(true).ok()?;
			socket.set_nonblocking(true).ok()?;
			Some(Way { socket, all, near })
		}
	}
	impl Search {
		pub fn new() -> Option<Search> {
			let mut ways = vec![];
			for c in cards_in_order() {
				// solo nella rete di casa si bussa a tutti, non in quelle virtuali
				ways.extend(Way::new(c.ip, vec![c.everyone(), Ipv4Addr::BROADCAST], if c.router && c.real { c.neighbours() } else { vec![] }));
			}
			ways.extend(Way::new(Ipv4Addr::UNSPECIFIED, vec![Ipv4Addr::LOCALHOST, Ipv4Addr::BROADCAST], vec![]));
			if ways.is_empty() { return None; }
			let now = Instant::now();
			Some(Search { ways, next: now, knock: now + Duration::from_millis(900), end: now + Duration::from_millis(2500), found: HashMap::new() })
		}
		pub fn update(&mut self) {
			let now = Instant::now();
			if now >= self.next {
				self.next = now + Duration::from_millis(400);
				for w in &self.ways { for a in &w.all { let _ = w.socket.send_to(QUESTION, (*a, PORT + 1)); } }
			}
			if now >= self.knock && self.found.is_empty() {
				for w in &mut self.ways { let n = w.near.len().min(16); for a in w.near.drain(..n) { let _ = w.socket.send_to(QUESTION, (a, PORT + 1)); } }
			}
			let mut b = [0; 128];
			for (rank, w) in self.ways.iter().enumerate() {
				for _ in 0..64 {
					match w.socket.recv_from(&mut b) {
						// la stessa partita può rispondere da più schede: vale l'indirizzo sulla rete di casa
						Ok((n, from)) => if let Some(id) = b[..n].strip_prefix(ANSWER) {
							let f = self.found.entry(id.to_vec()).or_insert((usize::MAX, String::new()));
							if rank < f.0 { *f = (rank, from.ip().to_string()); }
						},
						Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
						Err(_) => {} // un computer interrogato non ha la porta aperta: normale
					}
				}
			}
		}
		pub fn done(&self) -> bool { Instant::now() > self.end }
		pub fn games(&self) -> Vec<String> { let mut g: Vec<String> = self.found.values().map(|f| f.1.clone()).collect(); g.sort(); g }
	}

	#[cfg(windows)]
	fn cards() -> Vec<Card> {
		#[repr(C)]
		struct Addr { next: *const Addr, ip: [u8; 16], mask: [u8; 16], context: u32 }
		#[repr(C)]
		struct Info { next: *const Info, combo: u32, name: [u8; 260], description: [u8; 132], len: u32, address: [u8; 8], index: u32, kind: u32, dhcp: u32, current: *const Addr, ips: Addr, gateways: Addr }
		#[link(name = "iphlpapi")]
		unsafe extern "system" { fn GetAdaptersInfo(info: *mut u8, size: *mut u32) -> u32; }
		let text = |b: &[u8; 16]| std::str::from_utf8(b.split(|c| *c == 0).next().unwrap()).ok().and_then(|s| s.parse::<Ipv4Addr>().ok()).filter(|a| !a.is_unspecified());
		let mut list = vec![];
		unsafe {
			let mut size = 0u32;
			GetAdaptersInfo(std::ptr::null_mut(), &mut size);
			if size == 0 { return list; }
			let mut b = vec![0u64; size as usize / 8 + 128]; // allineato come vogliono i puntatori
			size = (b.len() * 8) as u32;
			if GetAdaptersInfo(b.as_mut_ptr() as *mut u8, &mut size) != 0 { return list; }
			let mut i = b.as_ptr() as *const Info;
			while !i.is_null() {
				let c = &*i;
				let router = text(&c.gateways.ip).is_some();
				let mut a: *const Addr = &c.ips;
				while !a.is_null() {
					if let (Some(ip), Some(mask)) = (text(&(*a).ip), text(&(*a).mask)) { list.push(Card { ip, mask, router, real: c.kind == 6 || c.kind == 71 }); }
					a = (*a).next;
				}
				i = c.next;
			}
		}
		list
	}
	/// Altrove basta la scheda scelta dal sistema; in casa la maschera è quasi sempre questa.
	#[cfg(not(windows))]
	fn cards() -> Vec<Card> {
		match default_address() { Some(ip) => vec![Card { ip, mask: Ipv4Addr::new(255, 255, 255, 0), router: true, real: true }], None => vec![] }
	}
	fn default_address() -> Option<Ipv4Addr> {
		// collegare un socket UDP non spedisce nulla: fa solo scegliere al sistema la scheda di rete
		let a = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).and_then(|s| { s.connect(("192.0.2.1", PORT))?; s.local_addr() }).ok()?;
		match a.ip() { std::net::IpAddr::V4(ip) => Some(ip), _ => None }
	}

	/// Le schede di rete, per prima quella di casa: Ethernet o Wi-Fi, collegata a un router, meglio se è quella che usa il sistema.
	fn cards_in_order() -> Vec<Card> {
		let default = default_address();
		let mut c = cards();
		c.sort_by_key(|c| (!(c.router && c.real), Some(c.ip) != default, !c.router));
		c
	}
	/// Come cominciano gli indirizzi della rete di casa, vuoto se il computer non è in rete.
	pub fn subnet() -> String { cards_in_order().first().map(|c| c.start()).unwrap_or_default() }

	/// Indirizzo di questo computer sulla rete di casa: quello di una scheda Ethernet o Wi-Fi collegata a un
	/// router. Una VPN o una scheda virtuale vale solo se non c'è altro.
	pub fn local_address() -> Option<String> {
		let default = default_address().map(|a| a.to_string());
		let good: Vec<String> = cards().iter().filter(|c| c.router && c.real).map(|c| c.ip.to_string()).collect();
		if let Some(d) = &default { if good.contains(d) { return default; } }
		good.into_iter().next().or(default)
	}
	pub fn url() -> Option<String> { local_address().map(|a| format!("http://{a}:{PORT}/")) }
}

/// Quello che non dipende da come si usa la rete: intestazioni, codifiche, indirizzi.
#[cfg(not(web))]
mod shared {
	use std::borrow::Cow;
	use std::net::Ipv4Addr;

	/// Porta (TCP) della pagina web e della partita; la ricerca usa quella dopo (UDP).
	pub const PORT: u16 = 21170;
	pub const QUESTION: &[u8] = b"RAMP-RUST?";
	pub const ANSWER: &[u8] = b"RAMP-RUST!";
	pub const MAX_FRAME: usize = 1 << 20;
	pub const MAX_REQUEST: usize = 8192;

	/// Un messaggio del WebSocket, pronto da spedire. `mask` serve a chi si è collegato, non a chi ospita.
	pub fn frame(kind: u8, data: &[u8], mask: Option<[u8; 16]>) -> Vec<u8> {
		let mut b = Vec::with_capacity(data.len() + 14);
		b.push(0x80 | kind);
		let m = if mask.is_some() { 0x80 } else { 0 };
		match data.len() {
			n @ 0..=125 => b.push(m | n as u8),
			n @ 126..=65535 => { b.push(m | 126); b.extend((n as u16).to_be_bytes()); }
			n => { b.push(m | 127); b.extend((n as u64).to_be_bytes()); }
		}
		if let Some(r) = mask {
			b.extend(&r[..4]);
			b.extend(data.iter().enumerate().map(|(i, c)| c ^ r[i % 4]));
		} else { b.extend(data); }
		b
	}

	/// Un file della pagina web: tipo, se è compresso, contenuto.
	pub type File = (&'static str, bool, Cow<'static, [u8]>);
	/// Risposta a una richiesta; con `game` il collegamento diventa una partita, `news` è un messaggio per chi ospita.
	pub struct Reply { pub head: String, pub body: Cow<'static, [u8]>, pub game: bool, pub news: Option<String> }
	pub fn answer(request: &str, peer: &str, page: impl FnOnce(&str) -> Option<File>) -> Reply {
		let header = |name: &str| request.lines().skip(1).filter_map(|l| l.split_once(':')).find(|(k, _)| k.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim());
		let first: Vec<&str> = request.lines().next().unwrap_or("").split(' ').collect();
		let head = |status: &str, more: &str| Reply { head: format!("HTTP/1.1 {status}\r\n{more}Connection: close\r\n\r\n"), body: Cow::Borrowed(&[]), game: false, news: None };
		if first.len() != 3 || (first[0] != "GET" && first[0] != "HEAD") { return head("405 Method Not Allowed", "Content-Length: 0\r\n"); }
		let path = first[1].split('?').next().unwrap();
		if path == "/ws" {
			// una pagina di un altro sito aperta sullo stesso telefono non può entrare in partita
			let host = header("Host").unwrap_or("");
			let own = header("Origin").is_none_or(|o| o.split_once("://").is_some_and(|(_, h)| h.eq_ignore_ascii_case(host)));
			let (Some(key), true) = (header("Sec-WebSocket-Key"), own) else { return head("403 Forbidden", "Content-Length: 0\r\n") };
			return Reply { head: format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", accept_key(key)), game: true, ..head("", "") };
		}
		if path == "/problem" { return Reply { news: Some(format!("Problem on the phone:\n{}", plain(first[1].split_once('?').map_or("", |q| q.1)))), ..head("204 No Content", "") }; }
		let path = if path == "/" { "/index.html" } else { path };
		let Some((kind, gzip, data)) = page(path) else { return head("404 Not Found", "Content-Length: 0\r\n") };
		let news = (path == "/index.html").then(|| format!("Phone found: tap PLAY JACK\n{peer}"));
		// il telefono tiene i file, ma chiede ogni volta se sono cambiati
		let tag = format!("\"{:x}-{:x}\"", hash(&data), data.len());
		let cache = format!("Cache-Control: no-cache\r\nETag: {tag}\r\n");
		if header("If-None-Match").is_some_and(|t| t.contains(&tag)) { return Reply { news, ..head("304 Not Modified", &cache) }; }
		let r = head("200 OK", &format!("Content-Type: {kind}\r\n{}Content-Length: {}\r\n{cache}", if gzip { "Content-Encoding: gzip\r\n" } else { "" }, data.len()));
		Reply { news, body: if first[0] == "GET" { data } else { Cow::Borrowed(&[]) }, ..r }
	}

	/// Testo arrivato in un indirizzo (%20 ...): solo caratteri semplici e poche righe.
	pub fn plain(q: &str) -> String {
		let (b, mut i, mut t) = (q.as_bytes(), 0, String::new());
		while i < b.len() && t.len() < 90 {
			let hex = if b[i] == b'%' { q.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) } else { None };
			let c = hex.unwrap_or(b[i]);
			i += if hex.is_some() { 3 } else { 1 };
			t.push(if (32..127).contains(&c) { c as char } else { ' ' });
			if t.len() == 45 { t.push('\n'); }
		}
		t
	}
	pub fn hash(d: &[u8]) -> u64 { d.iter().fold(0xcbf29ce484222325, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)) }

	/// Scheda di rete collegata.
	#[derive(Debug)]
	pub struct Card { pub ip: Ipv4Addr, pub mask: Ipv4Addr, pub router: bool, pub real: bool }
	impl Card {
		/// L'indirizzo che nella sottorete vale per tutti.
		pub fn everyone(&self) -> Ipv4Addr { Ipv4Addr::from(u32::from(self.ip) | !u32::from(self.mask)) }
		/// Gli altri indirizzi della sottorete; di una molto grande, solo i 254 più vicini.
		pub fn neighbours(&self) -> Vec<Ipv4Addr> {
			let (ip, mask) = (u32::from(self.ip), u32::from(self.mask) | 0xFFFF_FF00);
			let first = ip & mask;
			(first + 1..first | !mask).filter(|a| *a != ip).map(Ipv4Addr::from).collect()
		}
		/// La parte dell'indirizzo uguale per tutta la sottorete, da completare: `192.168.0.`
		pub fn start(&self) -> String { let o = self.ip.octets(); (0..(self.mask.to_bits().leading_ones() as usize / 8).min(3)).map(|i| format!("{}.", o[i])).collect() }
	}

	// ---- stretta di mano del WebSocket ----

	pub fn accept_key(key: &str) -> String { base64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes())) }
	pub fn base64(d: &[u8]) -> String {
		const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
		let mut s = String::new();
		for c in d.chunks(3) {
			let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
			for i in 0..4 { s.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
		}
		s
	}
	pub fn sha1(d: &[u8]) -> [u8; 20] {
		let mut h = [0x67452301u32, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
		let mut m = d.to_vec();
		m.push(0x80);
		while m.len() % 64 != 56 { m.push(0); }
		m.extend((d.len() as u64 * 8).to_be_bytes());
		for b in m.chunks(64) {
			let mut w = [0u32; 80];
			for i in 0..16 { w[i] = u32::from_be_bytes(b[i * 4..][..4].try_into().unwrap()); }
			for i in 16..80 { w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1); }
			let [mut a, mut b, mut c, mut d, mut e] = h;
			for (i, w) in w.iter().enumerate() {
				let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5A827999), 1 => (b ^ c ^ d, 0x6ED9EBA1), 2 => (b & c | b & d | c & d, 0x8F1BBCDC), _ => (b ^ c ^ d, 0xCA62C1D6) };
				let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w);
				(e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
			}
			for (x, y) in h.iter_mut().zip([a, b, c, d, e]) { *x = x.wrapping_add(y); }
		}
		std::array::from_fn(|i| h[i / 4].to_be_bytes()[i % 4])
	}
}
