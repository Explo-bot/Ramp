//! Il gioco in esecuzione: mondo, modelli, disegno e comandi.
use crate::audio::Audio;
use crate::controls::*;
use crate::data;
use crate::factory::{self, Factory};
use crate::hud::Hud;
use crate::image::Image;
use crate::math::*;
use crate::menu::{Act, Menu};
use crate::model::{Model, Shapes};
use crate::render::Renderer;
use crate::session::{Note, Session};
use crate::web::{TV, WEB};
use crate::world::{Input, World};
use miniquad::*;
use std::collections::HashMap;
use std::rc::Rc;

macro_rules! images { ($($n:literal),+) => { [$(($n, include_bytes!(concat!("../assets/tex/", $n, ".png")) as &[u8])),+] } }

pub struct View { pub r: Renderer, sh: Shapes, factory: Factory, models: Vec<Model>, slot: Vec<usize>, t: f32 }
impl View {
	pub fn new() -> View {
		// disegni usati dai modelli
		let list = images!("Arcade", "Bill", "Doblon", "DrinkMe", "EndUniverse", "Escape", "Head", "HowToDestroyAliens", "OMG", "Penalties", "Points", "SpaceInvaders", "Starship", "StarshipOff", "VendingMachine", "Volume");
		let images: HashMap<Rc<str>, Image> = list.iter().map(|(n, d)| ((*n).into(), Image::png(d))).collect();
		let mut sh = Shapes::new(images, include_str!("../assets/sprites.txt"));
		let font = fontdue::Font::from_bytes(include_bytes!("../assets/BradBunR.ttf") as &[u8], fontdue::FontSettings::default()).expect("carattere");
		let mut r = Renderer::new(&mut sh, font);
		for (n, d) in images!("J&J") { r.put_image(&format!("hud:{n}"), &Image::png(d)); }
		for n in ["Starship", "Rock", "Doblon", "Grog Can", "Umbrella", "InvJohn", "InvJack", "Barrel", "bOMB"] {
			let (size, m) = factory::icon(n, &mut sh);
			r.photo(&format!("foto:{n}"), size, &m, &sh);
		}
		r.put_image("disco", &shape(disc));
		r.put_image("freccia", &shape(arrow));
		View { r, sh, factory: Factory::default(), models: vec![], slot: vec![], t: 0.0 }
	}
	/// Dimentica i modelli: la partita ricomincia.
	pub fn reset(&mut self) { self.models.clear(); self.slot.clear(); self.factory = Factory::default(); }

	/// Allinea i modelli agli oggetti del gioco e disegna la scena.
	pub fn draw(&mut self, w: &World, dt: f32) {
		let dt = dt.min(0.1);
		self.t += dt;
		self.slot.resize(w.o.len(), usize::MAX);
		for (i, o) in w.o.iter().enumerate() {
			let Some(s) = &o.spr else { continue };
			let k = self.slot[i];
			if k != usize::MAX {
				let m = &mut self.models[k];
				if !o.alive { m.on = false; continue; }
				// lo stesso oggetto può cambiare disegno (diamante preso -> punti)
				if m.uid == o.uid && (m.sheet == s.sheet || m.jointed()) { m.update(w, i, &mut self.sh, dt, self.t); continue; }
			}
			if !o.alive { continue; }
			let mut m = self.factory.create(w, i, &mut self.sh);
			m.update(w, i, &mut self.sh, dt, self.t);
			if k == usize::MAX { self.slot[i] = self.models.len(); self.models.push(m); } else { self.models[k] = m; }
		}
		self.r.scene(w.cam, w.ortho, &self.models, &self.sh);
	}
}

pub struct App {
	w: World, lib: data::Library, view: View, hud: Hud, audio: Audio, controls: Controls, menu: Menu,
	session: Option<Session>, #[cfg(not(target_arch = "wasm32"))] search: Option<crate::net::Search>,
	goodbye: Option<String>, last: f64, start: f64, full: bool, frames: u32, speed: Speed, leave_until: f64, restart_at: f64, asleep: bool,
	#[cfg(not(target_arch = "wasm32"))] url: String, #[cfg(not(target_arch = "wasm32"))] url_at: f64,
	#[cfg(not(target_arch = "wasm32"))] script: Option<Script>,
}

/// Prova automatica: comandi a tempo e fotografie.
#[cfg(not(target_arch = "wasm32"))]
struct Script { steps: Vec<(f64, String)>, t: f64, input: Input, pace: Option<f32> }

/// Sul telefono, se in partita si resta sotto i 28 fotogrammi, si disegnano meno punti.
struct Speed { since: f64, frames: u32, scale: f32, before: f64, settled: bool }

impl App {
	pub fn new() -> App {
		let lib = data::load(include_str!("../assets/level.txt"), include_str!("../assets/anim.txt"));
		let w = World::new(&lib, (date::now() * 1000.0) as u64);
		let now = date::now();
		let mut a = App {
			w, lib, view: View::new(), hud: Hud::new(), audio: Audio::new(), controls: Controls::new(), menu: Menu::default(), session: None,
			#[cfg(not(target_arch = "wasm32"))] search: None,
			goodbye: None, last: now, start: now, full: false, frames: 0, speed: Speed { since: -6.0, frames: 0, scale: 1.0, before: 0.0, settled: false }, leave_until: 0.0, restart_at: 0.0, asleep: false,
			#[cfg(not(target_arch = "wasm32"))] url: String::new(), #[cfg(not(target_arch = "wasm32"))] url_at: 0.0,
			#[cfg(not(target_arch = "wasm32"))] script: script(),
		};
		a.open_menu();
		a
	}
	fn time(&self) -> f64 { date::now() - self.start }

	// ---- menu ----
	/// La prima pagina. Nel browser del telefono non c'è: Jack entra subito nella partita del computer che ha dato la pagina.
	fn open_menu(&mut self) {
		self.menu.clear();
		if WEB {
			match self.goodbye.take() { Some(m) => self.no_game(&m), None => self.act(Act::Again) }
			return;
		}
		self.menu.button([80.0, 25.0, 150.0, 40.0], "A new game with John", Act::Single);
		self.menu.button([80.0, 70.0, 150.0, 28.0], "John waits for Jack", Act::Host);
		self.menu.button([80.0, 125.0, 150.0, 40.0], "Join a game with Jack", Act::Search);
		// Jack può già entrare dal telefono: la partita comincia quando arriva
		if self.listen() { self.show_qr(-112.0); }
		if let Some(m) = self.goodbye.take() { self.w.gui.fading(&m, 4.0, self.w.now); }
	}
	#[cfg(target_arch = "wasm32")]
	fn listen(&mut self) -> bool { false }
	#[cfg(target_arch = "wasm32")]
	fn show_qr(&mut self, _: f32) {}
	#[cfg(not(target_arch = "wasm32"))]
	fn listen(&mut self) -> bool {
		if self.session.as_ref().is_none_or(|s| s.host.is_none()) { self.session = Session::listen(crate::web::PAGES, self.time()); }
		self.w.linked = self.session.is_some();
		self.w.linked
	}
	/// Prepara il codice con l'indirizzo di adesso; false se il computer non è in rete.
	#[cfg(not(target_arch = "wasm32"))]
	fn read_url(&mut self) -> bool {
		let url = crate::net::url().filter(|u| u.len() <= crate::qr::MAX).unwrap_or_default();
		if url != self.url && !url.is_empty() { self.view.r.put_image("qr", &crate::qr::image(&url)); }
		self.url = url;
		self.url_at = self.time() + 10.0;
		!self.url.is_empty()
	}
	/// Mentre si gioca con John il codice resta in basso a destra: Jack può entrare quando vuole.
	#[cfg(not(target_arch = "wasm32"))]
	fn corner_qr(&mut self) {
		if self.w.me != 1 || self.session.is_none() { return; }
		if self.time() > self.url_at { self.read_url(); } // la rete può arrivare dopo, o cambiare
		if self.url.is_empty() { return; }
		// un numero intero di punti per quadretto: così si legge anche piccolo; con i comandi a tocco si sposta al centro
		let side = (130.0 * self.hud.k / crate::qr::SIDE as f32).round().max(2.0) * crate::qr::SIDE as f32 / self.hud.k;
		let (at, x) = if self.controls.touched { (crate::hud::BOTTOM, -side / 2.0) } else { (crate::hud::BOTTOM_RIGHT, -side - 10.0) };
		let (white, qr) = (self.view.r.white(), self.view.r.texture("qr"));
		let q = self.hud.place(at, [x, -side - 26.0, side, side + 16.0]);
		self.hud.image(white, q, WHITE);
		let q = self.hud.place(at, [x, -side - 26.0, side, side]);
		self.hud.image(qr, [q[0].round(), q[1].round(), q[2].round(), q[3].round()], WHITE);
		let q = self.hud.place(at, [x + side / 2.0, -19.0, 0.0, 0.0]);
		self.hud.text(&mut self.view.r, "Play Jack on your phone", 12.0, [q[0], q[1]], crate::hud::Align::Center, 0.5, rgba(0.0, 0.0, 0.0, 1.0));
	}
	/// Codice da inquadrare con il telefono per giocare con Jack nel browser.
	#[cfg(not(target_arch = "wasm32"))]
	fn show_qr(&mut self, x: f32) {
		if !self.read_url() { return; }
		let url = &self.url;
		self.menu.picture([x, -175.0, 185.0, 185.0], &format!("Play Jack on your phone\n(same Wi-Fi as this {})\n{url}", if TV { "TV" } else { "PC" }));
	}
	fn stop(&mut self) {
		self.session = None;
		#[cfg(not(target_arch = "wasm32"))]
		{ self.search = None; }
		self.w.linked = false;
	}
	/// Pagina con un messaggio al centro al posto del menu.
	fn page(&mut self, message: &str) { self.menu.clear(); self.w.gui.set_text(message); }
	fn no_game(&mut self, message: &str) {
		self.stop();
		self.page(message);
		if WEB { self.menu.center([0.0, 120.0, 260.0, 80.0], "Try again", Act::Again); return; }
		if !TV { // sul televisore non c'è con che scrivere
			self.menu.input([-55.0, 100.0, 180.0, 30.0]);
			self.menu.center([85.0, 100.0, 80.0, 30.0], "Connect", Act::Connect);
		}
		self.menu.center([0.0, 145.0, 250.0, 40.0], "Search again", Act::Search);
		self.menu.center([0.0, 195.0, 250.0, 40.0], "Back", Act::Back);
	}
	fn join(&mut self, address: &str) {
		self.stop();
		self.page(&if WEB { "Looking for John ...".to_string() } else { format!("Connecting {address}") });
		match Session::join(address, self.time()) { Some(s) => self.session = Some(s), None => self.no_game("Wrong address") }
	}
	fn act(&mut self, a: Act) {
		match a {
			Act::Single => {
				// la porta resta aperta: Jack può inquadrare il codice prima e collegarsi anche a partita cominciata
				self.play(1);
			}
			Act::Alone => self.play(1),
			#[cfg(not(target_arch = "wasm32"))]
			Act::Host => {
				if !self.listen() {
					self.page("Can't open the game\n(is another one running?)");
					self.menu.center([0.0, 100.0, 250.0, 40.0], "Back", Act::Back);
					return;
				}
				if let Some(h) = self.session.as_mut().and_then(|s| s.host.as_mut()) { h.announce(); }
				// l'indirizzo serve a Jack se la ricerca automatica non trova la partita
				self.page(&format!("Waiting for Jack\n{}", crate::net::local_address().unwrap_or_default()));
				self.show_qr(0.0);
				self.menu.center([0.0, 105.0, 250.0, 40.0], "Don't wait Jack!", Act::Alone);
				self.menu.center([0.0, 155.0, 250.0, 40.0], "Back", Act::Back);
			}
			#[cfg(not(target_arch = "wasm32"))]
			Act::Search => { self.stop(); self.page("Waiting ..."); self.search = crate::net::Search::new(); if self.search.is_none() { self.no_game("No games found\n(try John)"); } }
			#[cfg(target_arch = "wasm32")]
			Act::Host | Act::Search => {}
			Act::Back => { self.stop(); self.w.gui.set_text(""); self.open_menu(); }
			Act::Join(address) => self.join(&address),
			Act::Connect => { let a = self.menu.address.clone(); self.join(&a); }
			Act::Again => self.join(""),
			// Jack lo chiede a John, che ricomincia per tutti e due
			Act::Restart => if self.w.is_client() { if let Some(s) = &mut self.session { s.restart(); } } else { self.restart(); }
		}
	}
	#[cfg(not(target_arch = "wasm32"))]
	fn searching(&mut self) {
		let Some(s) = &mut self.search else { return };
		s.update();
		if !s.done() { return; }
		let games = s.games();
		self.search = None;
		match games.len() {
			0 => self.no_game("No games found\n(try John)"),
			1 => self.join(&games[0]),
			_ => {
				self.page("");
				for (i, g) in games.iter().take(4).enumerate() { self.menu.center([0.0, -100.0 + 50.0 * i as f32, 250.0, 40.0], &format!("Game #{} ({g})", i + 1), Act::Join(g.clone())); }
				self.menu.center([0.0, 130.0, 250.0, 40.0], "Back", Act::Back);
			}
		}
	}
	fn play(&mut self, me: usize) { if self.w.me == 0 { self.menu.clear(); self.w.debug = debug(); self.w.play(me); } }

	fn network(&mut self) {
		let now = self.time();
		#[cfg(not(target_arch = "wasm32"))]
		if let Some(m) = self.session.as_ref().filter(|s| !s.ready).and_then(|s| s.host.as_ref()).and_then(|h| h.news()) { self.tell(&m, 6.0); }
		while let Some(s) = &mut self.session {
			let Some(note) = s.update(&mut self.w, now) else { break };
			let server = !self.w.is_client() && self.w.linked && !WEB && s.is_server();
			match note {
				Note::Joined if server => {
					if self.w.me != 0 { self.tell("Jack is here !", 3.0); } else { self.play(1); }
					self.w.gui.points_jack = 0;
					self.session.as_mut().unwrap().welcome(&mut self.w);
				}
				Note::Joined => self.play(2),
				Note::Restart => self.restart(),
				Note::Left(m) if server => self.tell(&m, 3.0),
				Note::Left(m) if self.w.me == 0 => self.no_game(&m),
				Note::Left(m) => {
					// la partita era di John: si torna al menu
					self.goodbye = Some(m);
					self.home();
				}
			}
		}
	}
	/// Partita nuova, senza passare dal menu e senza perdere il collegamento.
	fn restart(&mut self) {
		let (me, linked, volume, help) = (self.w.me, self.w.linked, self.w.music_volume, self.w.help);
		self.w = World::new(&self.lib, (self.time() * 1000.0) as u64 + 7);
		(self.w.linked, self.w.music_volume, self.w.help) = (linked, volume, help);
		self.view.reset();
		self.play(me);
		if me == 1 { if let Some(s) = &mut self.session { s.restart(); } }
	}
	/// A livello finito, dopo un momento, compare il pulsante per ricominciare.
	fn offer_restart(&mut self) {
		let now = self.time();
		if self.w.me == 0 || !self.w.ended { self.restart_at = 0.0; return; }
		if self.restart_at == 0.0 { self.restart_at = now + 1.5; }
		if now < self.restart_at || !self.menu.empty() { return; }
		let label = if TV { "Press OK to play again" } else if self.controls.touched { "Tap here to play again" } else { "Press R to play again" };
		self.menu.center([0.0, 205.0, 300.0, 46.0], label, Act::Restart);
	}
	/// Messaggio che passa; a livello finito resta il punteggio.
	fn tell(&mut self, m: &str, sec: f64) { if !self.w.ended { self.w.gui.fading(m, sec, self.w.now); } }
	/// Chiude la partita e torna al menu.
	fn home(&mut self) {
		self.stop();
		self.w = World::new(&self.lib, (self.time() * 1000.0) as u64 + 7);
		self.view.reset();
		self.open_menu();
	}
	/// Tasto Indietro del televisore: in partita va premuto due volte, sulla prima pagina chiude il gioco.
	fn back(&mut self) {
		let now = self.time();
		if self.menu.first_page() { crate::web::leave(); }
		else if self.w.me == 0 { self.act(Act::Back); }
		else if now < self.leave_until { self.leave_until = 0.0; self.home(); }
		else { self.leave_until = now + 3.0; self.w.gui.fading("Press BACK again\nto leave the game", 3.0, self.w.now); }
	}

	/// Disegna meno punti se il telefono o il televisore non ce la fa; se non serve (per esempio col risparmio energetico, che
	/// ferma tutto a 30) torna alla risoluzione piena.
	fn lighten(&mut self, dt: f64) {
		let s = &mut self.speed;
		if !(TV || WEB && self.controls.touched) || s.settled || self.w.me == 0 { return; }
		s.since += dt.min(0.25);
		if s.since < 0.0 { return; }
		s.frames += 1;
		if s.since < 3.0 { return; }
		let fps = s.frames as f64 / s.since;
		(s.frames, s.since) = (0, 0.0);
		if s.before > 0.0 && fps < s.before * 1.1 { s.scale = (s.scale + 0.15).min(1.0); s.settled = true; crate::web::scale(s.scale); }
		else if fps < 28.0 && s.scale > 0.6 { s.before = fps; s.scale -= 0.15; crate::web::scale(s.scale); }
		else { s.before = 0.0; }
	}
	fn tap(&mut self, x: f32, y: f32) { if let Some(a) = self.menu.click(&self.hud, v2(x, y)) { self.act(a); } }
}

/// Il programma è stato avviato con l'opzione debug: `debug`, `-debug`, `--debug` o `/debug`.
fn debug() -> bool { !WEB && std::env::args().skip(1).any(|a| a.trim_start_matches(['-', '/']).eq_ignore_ascii_case("debug")) }

#[cfg(not(target_arch = "wasm32"))]
fn script() -> Option<Script> {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let i = args.iter().position(|a| a == "--prova")?;
	Some(Script { t: 0.0, input: Input::default(), pace: None, steps: args.get(i + 1)?.split(';').filter_map(|s| { let (t, c) = s.trim().split_once(' ')?; Some((t.parse().ok()?, c.to_string())) }).collect() })
}
#[cfg(not(target_arch = "wasm32"))]
impl App {
	/// Restituisce le fotografie da fare in questo fotogramma.
	fn run_script(&mut self, dt: f64) -> Vec<String> {
		let mut pics = vec![];
		let Some(mut s) = self.script.take() else { return pics };
		s.t += dt;
		while s.steps.first().is_some_and(|q| q.0 <= s.t) {
			let (_, c) = s.steps.remove(0);
			let a: Vec<&str> = c.split_whitespace().collect();
			let n = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok());
			let on = n(1) != Some(0.0);
			match a[0] {
				"foto" => pics.push(a[1].to_string()),
				"destra" => s.input.right = on,
				"sinistra" => s.input.left = on,
				"su" => s.input.up = on,
				"giu" => s.input.down = on,
				"salta" => s.input.jump = on,
				"spara" => s.input.fire = true,
				"cambia" => s.input.switch = true,
				"vai" => { let i = self.w.players[self.w.me.max(1) - 1].obj; self.w.set_pos(i, v2(n(1).unwrap(), n(2).unwrap())); }
				"cifra" => { let k = DIGITS[n(1).unwrap() as usize][0]; self.controls.key(k, true); self.controls.key(k, false); }
				"ricomincia" => self.key_down_event(KeyCode::R, KeyMods::default(), false),
				"arma" => self.w.gui.add_weapon(n(1).unwrap() as i32),
				// fa cadere da quell'altezza la cassa più vicina a x
				"cassa" => {
					let (x, y) = (n(1).unwrap(), n(2).unwrap());
					let i = (0..self.w.o.len()).filter(|&i| matches!(self.w.o[i].kind, data::Kind::Acme { .. })).min_by_key(|&i| (self.w.o[i].pos.x - x).abs() as i32).unwrap();
					let at = v2(self.w.o[i].pos.x, y);
					self.w.set_pos(i, at);
					if let data::Kind::Acme { parked, .. } = &mut self.w.o[i].kind { *parked = false; }
					self.w.set_kinematic(i, false);
				}
				// da qui in poi ogni fotogramma dura uguale: le fotografie in sequenza vengono regolari
				"passo" => s.pace = n(1),
				"guarda" => { self.w.fixed_camera = true; self.w.cam = v2(n(1).unwrap(), n(2).unwrap()); if let Some(o) = n(3) { self.w.ortho = o; } }
				"tocca" => { let q = self.hud.place(crate::hud::TOP_LEFT, [n(1).unwrap(), n(2).unwrap(), 0.0, 0.0]); self.tap(q[0], q[1]); }
				"dito" => self.controls.touch(1, Some(v2(n(1).unwrap(), n(2).unwrap())), true),
				#[cfg(tv)]
				"tasti" => pad::signal(n(1).unwrap() as u32),
				"scrivi" => self.menu.address = a[1].to_string(),
				"stato" => {
					let p = |k: usize| { let o = &self.w.o[self.w.players[k].obj]; format!("{:.2} {:.2} {}", o.pos.x, o.pos.y, o.spr.as_ref().unwrap().sheet) };
					println!("stato {:.1} io {} John {} | Jack {} | punti {} {} | vivi {} | testo {:?}", s.t, self.w.me, p(0), p(1), self.w.gui.points, self.w.gui.points_jack, self.w.o.iter().filter(|o| o.alive).count(), self.w.gui.text);
				}
				"fine" => window::quit(),
				_ => {}
			}
		}
		self.script = Some(s);
		pics
	}
}

impl EventHandler for App {
	fn update(&mut self) { if self.asleep { std::thread::sleep(std::time::Duration::from_millis(40)); } }
	fn draw(&mut self) {
		let now = date::now();
		// il primo fotogramma prepara i modelli: quel tempo non conta
		let dt = if self.frames < 2 { 1.0 / 60.0 } else { (now - self.last).max(0.0) as f32 };
		#[cfg(not(target_arch = "wasm32"))]
		let dt = self.script.as_ref().and_then(|s| s.pace).unwrap_or(dt);
		self.last = now;
		let (w, h) = window::screen_size();
		self.hud.begin(w, h);
		#[allow(unused_mut)]
		let mut input = self.controls.read(self.w.me != 0, w, h);
		#[cfg(not(target_arch = "wasm32"))]
		let pics = self.run_script(dt as f64);
		#[cfg(not(target_arch = "wasm32"))]
		if let Some(s) = &mut self.script {
			let i = &mut s.input;
			input = Input { left: input.left | i.left, right: input.right | i.right, up: input.up | i.up, down: input.down | i.down, jump: input.jump | i.jump, fire: input.fire | std::mem::take(&mut i.fire), switch: input.switch | std::mem::take(&mut i.switch), ..input };
		}
		if self.controls.back_hit { self.back(); }
		else if !self.menu.empty() {
			// in partita c'è solo il pulsante per ricominciare, e A serve ancora a saltare; il telecomando ha solo OK
			let p = self.controls.pad_pressed();
			let p = if self.w.me == 0 || TV { p } else if p & START != 0 { self.act(Act::Restart); 0 } else { 0 };
			let step = (p & (RIGHT | DOWN) != 0) as i32 - (p & (LEFT | UP) != 0) as i32;
			if let Some(a) = self.menu.pad(step, p & (JUMP | START) != 0) { self.act(a); }
		}
		#[cfg(not(target_arch = "wasm32"))]
		self.searching();
		self.network();
		self.w.update(dt, input);
		self.offer_restart();
		let t = self.time();
		match &mut self.session { Some(s) => s.flush(&mut self.w, t), None => self.w.out.clear() }
		if self.asleep { self.w.sounds.clear(); } else { self.audio.update(&mut self.w); }

		self.view.draw(&self.w, dt);
		let front = self.w.me == 0 && !WEB && self.menu.first_page();
		self.hud.game(&mut self.view.r, &self.w.gui, self.w.me, front);
		if self.w.help { self.hud.cheats(&mut self.view.r, self.w.me); }
		#[cfg(not(target_arch = "wasm32"))]
		self.corner_qr();
		self.menu.draw(&mut self.hud, &mut self.view.r, t);
		if self.w.me != 0 { self.controls.draw(&mut self.hud, &mut self.view.r); }
		self.view.r.hud(&self.hud);
		self.view.r.finish();
		#[cfg(not(target_arch = "wasm32"))]
		for p in pics { let (w, h, px) = self.view.r.grab(); save(&p, w, h, &px); println!("{p}: {} disegni, {:.1} ms", self.view.r.draws, dt * 1000.0); }
		self.view.r.commit();
		self.frames += 1;
		if self.frames == 2 { crate::web::ready(); }
		self.lighten(dt as f64);
	}
	fn mouse_motion_event(&mut self, x: f32, y: f32) { self.menu.pointer = Some(v2(x, y)); }
	fn mouse_button_down_event(&mut self, b: MouseButton, x: f32, y: f32) { if b == MouseButton::Left { self.tap(x, y); } }
	fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
		let on = matches!(phase, TouchPhase::Started | TouchPhase::Moved);
		self.controls.touch(id, on.then_some(v2(x, y)), phase == TouchPhase::Started);
		if phase == TouchPhase::Started { self.tap(x, y); }
	}
	fn char_event(&mut self, c: char, m: KeyMods, _: bool) { if !m.ctrl { self.menu.typed(c); } }
	fn key_down_event(&mut self, k: KeyCode, m: KeyMods, repeat: bool) {
		if !WEB && !repeat && (k == KeyCode::F11 || (k == KeyCode::Enter && m.alt)) { self.full = !self.full; window::set_fullscreen(self.full); return; }
		if k == KeyCode::V && m.ctrl { if let Some(s) = window::clipboard_get() { self.menu.paste(&s); } }
		if k == KeyCode::Backspace || (k == KeyCode::Enter && !repeat) { if let Some(a) = self.menu.edit(k == KeyCode::Backspace) { self.act(a); return; } }
		if k == KeyCode::R && !repeat && self.w.ended && !self.menu.empty() { self.act(Act::Restart); return; }
		if !repeat { self.controls.key(k, true); }
	}
	fn key_up_event(&mut self, k: KeyCode, _: KeyMods) { self.controls.key(k, false); }
	fn window_minimized_event(&mut self) {
		self.controls.release();
		// sul televisore il gioco resta aperto dietro le altre app: niente musica e niente lavoro
		if TV { self.asleep = true; self.audio.silence(); }
	}
	fn window_restored_event(&mut self) { self.asleep = false; self.last = date::now(); }
}
#[cfg(not(target_arch = "wasm32"))]
fn save(path: &str, w: u32, h: u32, px: &[u8]) {
	let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w, h);
	e.set_color(png::ColorType::Rgb);
	let rgb: Vec<u8> = px.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
	e.write_header().unwrap().write_image_data(&rgb).unwrap();
}

pub fn run() {
	let conf = conf::Conf {
		window_title: if debug() { "Ramp! - debug" } else { "Ramp!" }.into(), window_width: 1280, window_height: 720, high_dpi: true, sample_count: 4, icon: icon(),
		platform: conf::Platform { webgl_version: conf::WebGLVersion::WebGL2, swap_interval: Some(1), ..Default::default() },
		..Default::default()
	};
	start(conf, || Box::new(App::new()));
}
/// L'icona della finestra nelle tre misure richieste.
fn icon() -> Option<conf::Icon> {
	if WEB { return None; }
	let i = Image::png(include_bytes!("../assets/icona.png"));
	fn size<const N: usize>(i: &Image, n: i32) -> [u8; N] {
		let mut o = [0; N];
		for y in 0..n { for x in 0..n { // media dei punti coperti
			let (x0, x1, y0, y1) = (x * i.w / n, ((x + 1) * i.w / n).max(x * i.w / n + 1), y * i.h / n, ((y + 1) * i.h / n).max(y * i.h / n + 1));
			let mut s = [0u32; 4];
			for v in y0..y1 { for u in x0..x1 { let c = i.get(u, i.h - 1 - v); for k in 0..3 { s[k] += c[k] as u32 * c[3] as u32; } s[3] += c[3] as u32; } }
			let p = ((y * n + x) * 4) as usize;
			for k in 0..3 { o[p + k] = (s[k] / s[3].max(1)) as u8; }
			o[p + 3] = (s[3] / ((x1 - x0) * (y1 - y0)) as u32) as u8;
		} }
		o
	}
	Some(conf::Icon { small: size(&i, 16), medium: size(&i, 32), big: size(&i, 64) })
}
