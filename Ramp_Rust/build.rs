//! Mette l'icona dentro l'exe: traduce `assets/icona.ico` in un file di risorse di Windows, che il linker accetta così com'è.
fn main() {
	// `web` è il browser, `switch` la console: tutti e due nascono dal programma in WebAssembly
	println!("cargo:rustc-check-cfg=cfg(web, switch, tv)");
	let wasm = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|a| a == "wasm32");
	if wasm { println!("cargo:rustc-cfg={}", if std::env::var("CARGO_FEATURE_SWITCH").is_ok() { "switch" } else { "web" }); }
	println!("cargo:rerun-if-changed=build.rs");
	println!("cargo:rerun-if-changed=assets/icona.ico");
	let is = |k: &str, v: &str| std::env::var(k).is_ok_and(|x| x == v);
	if !is("CARGO_CFG_TARGET_OS", "windows") || !is("CARGO_CFG_TARGET_ENV", "msvc") { return; }
	let ico = std::fs::read("assets/icona.ico").expect("icona");
	let int = |at: usize, n: usize| (0..n).fold(0usize, |s, i| s | (ico[at + i] as usize) << (8 * i));
	let mut res = vec![];
	add(&mut res, 0, 0, &[]); // ogni file di risorse comincia con una voce vuota
	let n = int(4, 2);
	let mut group = ico[..6].to_vec();
	for i in 0..n {
		let e = 6 + 16 * i;
		let (size, at) = (int(e + 8, 4), int(e + 12, 4));
		add(&mut res, 3, i as u16 + 1, &ico[at..at + size]);
		// stessa voce del file .ico, con il numero dell'immagine al posto della posizione
		group.extend(&ico[e..e + 12]);
		group.extend((i as u16 + 1).to_le_bytes());
	}
	add(&mut res, 14, 1, &group);
	let path = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icona.res");
	std::fs::write(&path, res).expect("risorse");
	println!("cargo:rustc-link-arg-bins={}", path.display());
}
/// Una risorsa: tipo 3 = immagine di un'icona, tipo 14 = l'icona con tutte le sue misure.
fn add(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
	res.extend((data.len() as u32).to_le_bytes());
	res.extend(32u32.to_le_bytes());
	for v in [0xFFFF, kind, 0xFFFF, name] { res.extend(v.to_le_bytes()); }
	res.extend(0u32.to_le_bytes());
	res.extend((if kind == 0 { 0u16 } else { 0x1010 }).to_le_bytes());
	res.extend([0; 10]);
	res.extend(data);
	while res.len() % 4 != 0 { res.push(0); }
}
