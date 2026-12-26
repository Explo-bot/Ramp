//! Immagini PNG, con le righe dal basso in alto come le vuole OpenGL.
#[derive(Clone, Debug, Default)]
pub struct Image { pub w: i32, pub h: i32, pub px: Vec<u8> }
impl Image {
	pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
		if x < 0 || y < 0 || x >= self.w || y >= self.h { return [0; 4]; }
		let i = (y * self.w + x) as usize * 4;
		[self.px[i], self.px[i + 1], self.px[i + 2], self.px[i + 3]]
	}
	pub fn png(data: &[u8]) -> Image {
		let mut d = png::Decoder::new(std::io::Cursor::new(data));
		d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
		let mut r = d.read_info().expect("immagine rovinata");
		let mut buf = vec![0; r.output_buffer_size().unwrap()];
		let i = r.next_frame(&mut buf).expect("immagine rovinata");
		let (w, h) = (i.width as usize, i.height as usize);
		let n = i.color_type.samples();
		let mut px = Vec::with_capacity(w * h * 4);
		for y in (0..h).rev() {
			for c in buf[y * i.line_size..][..w * n].chunks(n) {
				px.extend(match n { 4 => [c[0], c[1], c[2], c[3]], 3 => [c[0], c[1], c[2], 255], 2 => [c[0], c[0], c[0], c[1]], _ => [c[0], c[0], c[0], 255] });
			}
		}
		// i pixel trasparenti prendono il colore dei vicini: niente bordi scuri quando si sfuma
		let mut m = Image { w: w as i32, h: h as i32, px };
		for _ in 0..4 {
			let old = m.clone();
			for y in 0..m.h {
				for x in 0..m.w {
					if old.get(x, y)[3] != 0 || old.get(x, y)[..3] != [0, 0, 0] { continue; }
					if let Some(c) = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|d| old.get(x + d.0, y + d.1)).find(|c| c[..3] != [0, 0, 0]) {
						let i = (y * m.w + x) as usize * 4;
						m.px[i..i + 3].copy_from_slice(&c[..3]);
					}
				}
			}
		}
		m
	}
}
