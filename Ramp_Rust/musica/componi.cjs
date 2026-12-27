// Musiche originali per Ramp!: spartiti e strumenti sono tutti qui dentro.
//   node componi.cjs 1|2|3 uscita.wav
// Ogni brano gira in tondo: la coda delle note e del riverbero finisce sull'inizio.
const fs = require('fs');
const SR = 44100, TAU = Math.PI * 2;
let seed = 7;
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
const noise = () => rnd() * 2 - 1;
const NAMES = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
const midi = s => { const m = /^([A-G])([#b]?)(\d)$/.exec(s); if (!m) throw 'nota ' + s; return NAMES[m[1]] + (m[2] === '#' ? 1 : m[2] === 'b' ? -1 : 0) + 12 * (+m[3] + 1); };
const hz = m => 440 * 2 ** ((m - 69) / 12);

// ---- strumenti: (altezza midi, durata in secondi) -> campioni ----
const make = (sec, f) => { const n = Math.floor(sec * SR), a = new Float32Array(n); for (let i = 0; i < n; i++) a[i] = f(i / SR, i); const e = Math.min(n, 300); for (let i = 0; i < e; i++) a[n - 1 - i] *= i / e; return a; };
const gate = (t, d, a, r) => t < a ? t / a : t < d ? 1 : Math.exp(-(t - d) / r);
// corda pizzicata (Karplus-Strong)
function pluck(m, sec, bright, damp) {
	const f = hz(m), per = SR / f, n = Math.floor(per - 0.5), frac = per - 0.5 - n, buf = new Float32Array(n + 2);
	let lp = 0; for (let i = 0; i < buf.length; i++) { lp += (noise() - lp) * bright; buf[i] = lp; }
	const mean = buf.reduce((a, b) => a + b) / buf.length; for (let i = 0; i < buf.length; i++) buf[i] -= mean;
	let p = 0, last = 0, ap = 0, apIn = 0; const c = (1 - frac) / (1 + frac), L = n;
	return make(sec, t => {
		const x = buf[p], y = (x + last) * 0.5 * damp; last = x;
		ap = c * (y - ap) + apIn; apIn = y; buf[p] = ap; p = (p + 1) % L;
		return x * Math.min(1, t * 900);
	});
}
const bars = (m, sec, parts) => { const f = hz(m); return make(sec, t => parts.reduce((s, [k, a, d]) => f * k < 18000 ? s + a * Math.sin(TAU * f * k * t) * Math.exp(-t / d) : s, 0) * Math.min(1, t * 1500)); };
const harm = (m, d, amps, att, rel, vib = 0, extra = 1) => { const f = hz(m); let ph = 0; return make(d + rel * 6, t => { ph += f * (1 + vib * Math.min(1, Math.max(0, t - 0.15) * 4) * Math.sin(TAU * 5.4 * t)) / SR; let s = 0; for (let k = 0; k < amps.length; k++) if (f * (k + 1) < 16000) s += amps[k] * Math.sin(TAU * ph * (k + 1)); return s * gate(t, d, att, rel) * (extra + (1 - extra) * Math.exp(-t * 9)); }); };
// onda quadra senza fischi (polyBLEP)
function pulse(m, d, duty, vib, decay) {
	const f = hz(m); let ph = 0;
	const blep = (t, dt) => t < dt ? (t /= dt, t + t - t * t - 1) : t > 1 - dt ? (t = (t - 1) / dt, t * t + t + t + 1) : 0;
	return make(d + 0.05, t => { const dt = f * (1 + vib * Math.min(1, Math.max(0, t - 0.18) * 5) * Math.sin(TAU * 6 * t)) / SR; ph = (ph + dt) % 1; return ((ph < duty ? 1 : -1) + blep(ph, dt) - blep((ph - duty + 1) % 1, dt) - (2 * duty - 1)) * gate(t, d, 0.002, 0.008) * (decay ? 0.25 + 0.75 * Math.exp(-t * decay) : 1); });
}
const tri = (m, d) => { const f = hz(m); let ph = 0; return make(d + 0.03, t => { ph = (ph + f / SR) % 1; return (Math.round((4 * Math.abs(ph - 0.5) - 1) * 8) / 8 * 0.6 + (4 * Math.abs(ph - 0.5) - 1) * 0.4) * gate(t, d, 0.003, 0.006); }); };
const hiss = (sec, dec, hp, tone = 0, tf = 190) => { let l = 0; return make(sec, t => { const x = noise(); l += (x - l) * hp; return (x - l) * Math.exp(-t / dec) + (tone ? tone * Math.sin(TAU * tf * t) * Math.exp(-t / 0.05) : 0); }); };
const INST = {
	uke: (m, d) => pluck(m, Math.min(d + 0.25, 1.1), 0.55, 0.985),
	pizz: (m, d) => pluck(m, 0.55, 0.35, 0.965),
	banjo: (m, d) => pluck(m, 0.35, 0.85, 0.972),
	bass: (m, d) => harm(m, Math.min(d, 0.55), [1, 0.45, 0.18, 0.07], 0.008, 0.07, 0, 0.5),
	tuba: (m, d) => harm(m, Math.min(d, 0.3), [1, 0.75, 0.5, 0.28, 0.14, 0.07], 0.016, 0.05, 0, 0.6),
	glock: (m, d) => bars(m, 1.4, [[1, 1, 0.45], [2.76, 0.35, 0.16], [5.4, 0.12, 0.06]]),
	xylo: (m, d) => bars(m, 0.5, [[1, 1, 0.1], [3, 0.4, 0.05], [6.2, 0.18, 0.02]]),
	marimba: (m, d) => bars(m, 0.7, [[1, 1, 0.2], [3.95, 0.25, 0.05], [9.2, 0.06, 0.02]]),
	whistle: (m, d) => { const f = hz(m); let ph = 0, lp = 0; return make(d + 0.25, t => { const scoop = 1 - 0.035 * Math.exp(-t * 38); ph += f * scoop * (1 + 0.006 * Math.min(1, Math.max(0, t - 0.16) * 5) * Math.sin(TAU * 5.6 * t)) / SR; lp += (noise() - lp) * 0.3; return (Math.sin(TAU * ph) + 0.09 * Math.sin(2 * TAU * ph) + 0.03 * Math.sin(3 * TAU * ph) + lp * 0.05) * gate(t, d, 0.025, 0.04); }); },
	clar: (m, d) => harm(m, d, [1, 0.04, 0.55, 0.05, 0.3, 0.04, 0.14, 0.02, 0.07], 0.014, 0.025, 0.0035, 0.75),
	accord: (m, d) => { const a = harm(m + 0.07, d, [1, 0.6, 0.45, 0.3, 0.2, 0.12, 0.08], 0.03, 0.04), b = harm(m - 0.07, d, [1, 0.6, 0.45, 0.3, 0.2, 0.12, 0.08], 0.03, 0.04); return a.map((x, i) => (x + b[i]) * 0.5); },
	lead: (m, d) => pulse(m, d, 0.25, 0.006, 0),
	lead2: (m, d) => pulse(m, d, 0.5, 0.004, 5),
	arp: (m, d) => pulse(m, d, 0.125, 0, 14),
	tri: (m, d) => tri(m, d),
	kick: () => make(0.22, t => Math.sin(TAU * (48 * t + 5.2 * (1 - Math.exp(-t * 34)))) * Math.exp(-t / 0.075)),
	snare: () => hiss(0.2, 0.05, 0.25, 0.6),
	brush: () => hiss(0.16, 0.045, 0.45),
	hat: () => hiss(0.06, 0.014, 0.85),
	shaker: () => { const a = hiss(0.09, 0.03, 0.75); return a.map((x, i) => x * Math.min(1, i / 700)); },
	clap: () => { const a = hiss(0.22, 0.045, 0.3); return a.map((x, i) => { const t = i / SR; return x * (t < 0.026 ? (t % 0.011 < 0.006 ? 0.9 : 0.15) : 1); }); },
	wood: m => bars(m, 0.12, [[1, 1, 0.022], [2.4, 0.5, 0.012]]),
	bit: () => { let v = 0; return make(0.12, (t, i) => { if (i % 5 === 0) v = noise(); return v * Math.exp(-t / 0.035); }); },
	bithat: () => { let v = 0; return make(0.04, (t, i) => { if (i % 2 === 0) v = noise(); return v * Math.exp(-t / 0.01); }); },
	cymbal: () => hiss(1.3, 0.35, 0.8),
};
// volume, posizione (-1 sinistra, 1 destra), riverbero
const MIX = {
	uke: [0.44, -0.3, 0.16], pizz: [0.5, 0.3, 0.2], banjo: [0.42, 0.35, 0.1], bass: [0.4, 0, 0.03], tuba: [0.3, -0.1, 0.08], glock: [0.15, 0.35, 0.3], xylo: [0.3, 0.3, 0.15],
	marimba: [0.3, -0.25, 0.18], whistle: [0.22, 0.05, 0.28], clar: [0.2, -0.05, 0.16], accord: [0.11, 0.2, 0.15], lead: [0.15, 0.05, 0.12], lead2: [0.09, -0.35, 0.15],
	arp: [0.09, 0.4, 0.12], tri: [0.33, 0, 0], kick: [0.5, 0, 0.02], snare: [0.26, 0.05, 0.1], brush: [0.26, 0.1, 0.1], hat: [0.42, 0.25, 0.03], shaker: [0.4, 0.4, 0.05],
	clap: [0.36, -0.1, 0.2], wood: [0.28, 0.4, 0.15], bit: [0.17, 0, 0.05], bithat: [0.12, 0.2, 0], cymbal: [0.2, -0.3, 0.2],
};

// ---- spartito ----
const CH = { '': [0, 4, 7], m: [0, 3, 7], 7: [0, 4, 7, 10] };
const chord = s => { const m = /^([A-G][#b]?)(m|7)?$/.exec(s); const root = midi(m[1] + '3'); return { root, notes: CH[m[2] || ''].map(k => root + k) }; };
// accordo in posizione stretta, con la nota più bassa da `low` in su
const voice = (c, low) => c.notes.map(n => { let x = n % 12 + 12 * Math.floor(low / 12); while (x < low) x += 12; return x; }).sort((a, b) => a - b);
const bassNote = (c, low = 36) => { let x = c.root % 12 + 12 * Math.floor(low / 12); while (x < low) x += 12; return x; };
class Song {
	constructor(bpm, swing = 0.5) { this.bpm = bpm; this.swing = swing; this.ev = []; this.bar = 0; this.warn = []; }
	time(b) { const i = Math.floor(b + 1e-6), f = b - i; const s = this.swing; return (i + (f <= 0.5 ? f * 2 * s : s + (f - 0.5) * 2 * (1 - s))) * 60 / this.bpm; }
	put(inst, m, beat, dur, vel = 1) { this.ev.push([inst, m, beat, dur, vel]); }
	// melodia: una stringa per battuta; controlla che la battuta torni e che sui tempi forti ci siano note dell'accordo
	tune(inst, lines, chords, { shift = 0, vel = 1, legato = 0.9 } = {}) {
		lines.forEach((l, k) => {
			let b = 0;
			for (const w of l.trim().split(/\s+/)) {
				const [n, d] = w.split(':'), dur = +d;
				if (n !== 'r') {
					const m = midi(n), c = chordAt(chords[k], b);
					if (dur >= 1 && b % 2 === 0 && !c.notes.some(x => (x - m) % 12 === 0)) this.warn.push(`battuta ${this.bar + k + 1}: ${n} su ${chords[k]}`);
					const start = this.bar * 4 + k * 4 + b;
					this.put(inst, m + shift, start, dur * legato, vel * (b % 2 === 0 ? 1.05 : b % 1 === 0 ? 0.97 : 0.88));
				}
				b += dur;
			}
			if (Math.abs(b - 4) > 1e-6) throw `battuta ${k + 1} lunga ${b}: ${l}`;
		});
	}
	each(chords, f) { chords.forEach((c, k) => f(b => chordAt(c, b), (this.bar + k) * 4, k)); }
	render(file) {
		const total = this.bar * 4, L = Math.round(this.time(total) * SR), dry = [new Float32Array(L), new Float32Array(L)], send = [new Float32Array(L), new Float32Array(L)], cache = {};
		for (const [inst, m, beat, dur, vel] of this.ev) {
			const sec = this.time(beat + dur) - this.time(beat), v = Math.floor(rnd() * 3), key = [inst, m, sec.toFixed(3), v].join();
			const s = cache[key] ??= INST[inst](m, sec), [g, pan, wet] = MIX[inst];
			const chip = inst === 'lead' || inst === 'lead2' || inst === 'arp' || inst === 'tri' || inst.startsWith('bit');
			const at = Math.round((this.time(beat) + (chip ? 0 : rnd() * 0.007)) * SR), a = g * vel * (chip ? 1 : 0.92 + rnd() * 0.16);
			const gl = a * Math.cos((pan + 1) * Math.PI / 4) * 1.414, gr = a * Math.sin((pan + 1) * Math.PI / 4) * 1.414;
			for (let i = 0; i < s.length; i++) { const p = (at + i) % L; dry[0][p] += s[i] * gl; dry[1][p] += s[i] * gr; send[0][p] += s[i] * gl * wet; send[1][p] += s[i] * gr * wet; }
		}
		// riverbero: due giri, si tiene il secondo, così la coda passa dalla fine all'inizio
		for (let c = 0; c < 2; c++) {
			const combs = [1116, 1188, 1277, 1356, 1422, 1491].map(n => ({ b: new Float32Array(n + c * 23), p: 0, l: 0 })), alls = [556, 441, 341].map(n => ({ b: new Float32Array(n + c * 23), p: 0 }));
			for (let i = 0; i < 2 * L; i++) {
				const x = send[c][i % L]; let y = 0;
				for (const k of combs) { const o = k.b[k.p]; k.l = o * 0.7 + k.l * 0.3; k.b[k.p] = x + k.l * 0.8; k.p = (k.p + 1) % k.b.length; y += o; }
				for (const k of alls) { const o = k.b[k.p], v = y + o * 0.5; k.b[k.p] = v; k.p = (k.p + 1) % k.b.length; y = o - v * 0.5; }
				if (i >= L) dry[c][i - L] += y * 0.32;
			}
		}
		let peak = 0; for (const c of dry) for (let i = 0; i < L; i++) { c[i] = Math.tanh(c[i] * 0.9); peak = Math.max(peak, Math.abs(c[i])); }
		const out = Buffer.alloc(44 + L * 4); out.write('RIFF', 0); out.writeUInt32LE(36 + L * 4, 4); out.write('WAVEfmt ', 8); out.writeUInt32LE(16, 16); out.writeUInt16LE(1, 20); out.writeUInt16LE(2, 22); out.writeUInt32LE(SR, 24); out.writeUInt32LE(SR * 4, 28); out.writeUInt16LE(4, 32); out.writeUInt16LE(16, 34); out.write('data', 36); out.writeUInt32LE(L * 4, 40);
		for (let i = 0; i < L; i++) for (let c = 0; c < 2; c++) out.writeInt16LE(Math.round(dry[c][i] / peak * 29000), 44 + i * 4 + c * 2);
		fs.writeFileSync(file, out);
		console.log(`${file}: ${total / 4} battute, ${(L / SR).toFixed(1)} s, ${this.ev.length} note, picco prima ${peak.toFixed(2)}${this.warn.length ? '\n  da guardare: ' + this.warn.join('; ') : ''}`);
	}
}
// "F G" = metà battuta ciascuno
function chordAt(s, b) { const p = s.split(' '); return chord(p.length > 1 && b >= 2 ? p[1] : p[0]); }

// ---- 1. Passeggiata: ukulele, fischio, campanelli ----
function walk() {
	const s = new Song(112, 0.6);
	const A = ['C', 'Am', 'F', 'G', 'C', 'Am', 'F G', 'C'], B = ['F', 'C', 'Dm', 'Am', 'F', 'C', 'D7', 'G7'], C = ['C', 'C', 'F', 'G', 'C', 'Am', 'Dm G7', 'C'];
	const a = ['G5:1 E5:.5 G5:.5 C6:1.5 G5:.5', 'A5:1 E5:.5 A5:.5 C6:1 r:1', 'A5:.5 C6:.5 A5:.5 F5:.5 A5:1 C6:1', 'B5:1 A5:.5 G5:.5 D5:1 r:1', 'G5:1 E5:.5 G5:.5 C6:1.5 D6:.5', 'E6:1 D6:.5 C6:.5 A5:1 r:1', 'A5:.5 C6:.5 A5:.5 F5:.5 G5:.5 B5:.5 D6:.5 B5:.5', 'C6:1.5 G5:.5 C6:1 r:1'];
	const b = ['C6:1.5 A5:.5 F5:1 A5:1', 'G5:1.5 E5:.5 C5:1 r:1', 'F5:.5 A5:.5 D6:1 C6:.5 A5:.5 F5:1', 'E5:1 A5:1 C6:1 r:1', 'C6:1.5 A5:.5 F5:1 A5:1', 'G5:.5 C6:.5 E6:1 D6:.5 C6:.5 G5:1', 'F#5:.5 A5:.5 C6:.5 A5:.5 D6:1 C6:1', 'B5:1 D6:1 G5:1 r:1'];
	const c = ['C5:.5 r:.5 E5:.5 r:.5 G5:.5 G5:.5 E5:1', 'r:4', 'F5:.5 r:.5 A5:.5 r:.5 C6:.5 C6:.5 A5:1', 'r:4', 'C5:.5 r:.5 E5:.5 r:.5 G5:.5 G5:.5 E5:1', 'r:4', 'D5:.5 F5:.5 A5:.5 F5:.5 G5:.5 B5:.5 D6:.5 F6:.5', 'E6:.5 D6:.5 C6:1 r:2'];
	const reply = ['r:4', 'C6:.5 r:.5 G5:.5 r:.5 E5:1 r:1', 'r:4', 'D6:.5 r:.5 B5:.5 r:.5 G5:1 r:1', 'r:4', 'E6:.5 r:.5 C6:.5 r:.5 A5:1 r:1', 'r:4', 'r:2 G5:.5 C6:.5 r:1'];
	const back = (ch, o) => s.each(ch, (at, t, k) => {
		for (const [x, v] of [[0, 1], [1, 0.7], [1.5, 0.6], [2.5, 0.75], [3, 0.8], [3.5, 0.55]]) voice(at(x), 60).forEach((n, i) => s.put('uke', n, t + x + i * 0.02, 0.45, v * (o.soft ? 0.75 : 1)));
		s.put('bass', bassNote(at(0)), t, 0.9); s.put('bass', bassNote(at(2)) + (at(2).root === at(0).root ? 7 : 0) - (bassNote(at(2)) > 43 && at(2).root === at(0).root ? 12 : 0), t + 2, 0.9, 0.9);
		if (o.drums) { s.put('kick', 0, t, 1, 0.7); s.put('kick', 0, t + 2, 1, 0.6); s.put('brush', 0, t + 1, 1); s.put('brush', 0, t + 3, 1); for (let x = 0; x < 4; x += 0.5) s.put('shaker', 0, t + x, 1, x % 1 ? 1 : 0.6); }
		if (o.claps) { s.put('clap', 0, t + 1, 1, 0.8); s.put('clap', 0, t + 3, 1); if (k % 4 === 3) s.put('clap', 0, t + 3.5, 1, 0.7); }
		if (o.bells) voice(at(0), 72).slice(0, 3).forEach((n, i) => s.put('glock', at(2.5).root === at(0).root || i < 1 ? n : voice(at(2.5), 72)[i], t + [0.5, 1.5, 2.5][i], 0.5, 0.45));
		if (k === 7) s.put('wood', 84, t + 3, 1), s.put('wood', 79, t + 3.5, 1);
	});
	const part = (ch, o, f) => { f(); back(ch, o); s.bar += 8; };
	part(A, { drums: 0 }, () => s.tune('whistle', a, A));
	part(A, { drums: 1, bells: 1 }, () => s.tune('whistle', a, A));
	part(B, { drums: 1 }, () => { s.tune('glock', b, B, { vel: 1.35 }); s.tune('marimba', b, B, { shift: -12, vel: 0.8 }); });
	part(A, { drums: 1, claps: 1, bells: 1 }, () => { s.tune('whistle', a, A); s.tune('marimba', a, A, { shift: -12, vel: 0.5 }); });
	part(C, { drums: 0, claps: 1, soft: 1 }, () => { s.tune('pizz', c, C, { vel: 1.3 }); s.tune('whistle', reply, C, { vel: 0.9 }); });
	part(A, { drums: 1, claps: 1, bells: 1 }, () => { s.tune('whistle', a, A); s.tune('glock', a, A, { shift: 0, vel: 0.5 }); });
	return s;
}

// ---- 2. La banda storta: basso tuba, banjo, clarinetto, xilofono ----
function band() {
	const s = new Song(132);
	const A = ['F', 'F', 'C7', 'F', 'F', 'Bb', 'C7', 'F'], B = ['Dm', 'A7', 'Dm', 'A7', 'Gm', 'Dm', 'G7', 'C7'], C = ['Bb', 'F7', 'Bb', 'Bb7', 'Eb', 'Bb', 'F7', 'Bb'], C2 = [...C.slice(0, 7), 'Bb C7'];
	const a = ['C5:.5 F5:.5 A5:.5 F5:.5 C6:1 A5:1', 'C6:.5 B5:.5 C6:.5 A5:.5 F5:1 r:1', 'Bb5:.5 A5:.5 Bb5:.5 G5:.5 E5:1 G5:1', 'A5:.5 G#5:.5 A5:.5 F5:.5 C5:1 r:1', 'C5:.5 F5:.5 A5:.5 F5:.5 C6:1 A5:1', 'D6:.5 C#6:.5 D6:.5 Bb5:.5 F5:1 D6:1', 'C6:.5 Bb5:.5 G5:.5 E5:.5 C5:.5 D5:.5 E5:.5 G5:.5', 'F5:1 C5:.5 r:.5 F5:1 r:1'];
	const b = ['D5:.5 r:.5 F5:.5 r:.5 A5:.5 G#5:.5 A5:1', 'G5:.5 r:.5 E5:.5 r:.5 C#5:1 r:1', 'D5:.5 r:.5 F5:.5 r:.5 A5:.5 C#6:.5 D6:1', 'E6:.5 r:.5 C#6:.5 r:.5 A5:1 r:1', 'Bb5:.5 D6:.5 Bb5:.5 G5:.5 D5:1 G5:1', 'A5:.5 D6:.5 A5:.5 F5:.5 D5:1 F5:1', 'G5:.5 B5:.5 D6:.5 B5:.5 F5:1 G5:1', 'E5:.5 G5:.5 Bb5:.5 C6:.5 E6:1 r:1'];
	const c = ['D6:1.5 C6:.5 Bb5:1 F5:1', 'A5:1.5 C6:.5 Eb6:1 C6:1', 'D6:1 Bb5:.5 D6:.5 F6:1 r:1', 'Ab5:1 Bb5:.5 D6:.5 F6:1 D6:1', 'G5:1.5 Bb5:.5 Eb6:1 Bb5:1', 'F5:1.5 Bb5:.5 D6:1 Bb5:1', 'C6:.5 D6:.5 Eb6:.5 C6:.5 A5:.5 G5:.5 F5:.5 A5:.5', 'Bb5:1 F5:.5 r:.5 Bb5:1 r:1'];
	const c2 = [...c.slice(0, 7), 'Bb5:1 r:1 C6:.5 Bb5:.5 G5:.5 E5:.5'];
	const back = (ch, o) => s.each(ch, (at, t, k) => {
		for (const x of [0, 2]) { const low = bassNote(at(x), 34), fifth = low + 7 > 45 ? low - 5 : low + 7; s.put(o.sneak ? 'pizz' : 'tuba', x && at(x).root === at(0).root ? fifth : low, t + x, 0.6, o.sneak ? 1.4 : 1); }
		for (const x of [1, 3]) voice(at(x), 57).forEach((n, i) => s.put(o.lyric ? 'accord' : 'banjo', n, t + x + (o.lyric ? 0 : i * 0.015), 0.35, o.lyric ? 0.9 : 0.85));
		if (o.lyric) for (let x = 0.5; x < 4; x++) s.put('banjo', voice(at(x), 60)[Math.floor(x) % 3], t + x, 0.3, 0.7);
		s.put('kick', 0, t, 1, 0.55); s.put('kick', 0, t + 2, 1, 0.55);
		if (!o.sneak) { for (const x of [1, 3]) s.put('snare', 0, t + x, 1, 0.7); s.put('snare', 0, t + 3.5, 1, 0.35); for (let x = 0.5; x < 4; x++) s.put('hat', 0, t + x, 1); } else { s.put('wood', 76, t + 1, 1, 0.8); s.put('wood', 71, t + 3, 1, 0.8); }
		if (k === 0 && o.crash) s.put('cymbal', 0, t, 1);
		if (k === 7 && !o.sneak) [3, 3.25, 3.5, 3.75].forEach((x, i) => s.put('snare', 0, t + x, 1, 0.3 + i * 0.15));
	});
	const part = (ch, o, f) => { f(); back(ch, o); s.bar += 8; };
	part(A, { crash: 1 }, () => s.tune('clar', a, A, { legato: 0.72 }));
	part(A, {}, () => { s.tune('clar', a, A, { legato: 0.72 }); s.tune('xylo', a, A, { shift: 12, vel: 0.7 }); });
	part(B, { sneak: 1 }, () => { s.tune('clar', b, B, { shift: -12, legato: 0.6, vel: 1.1 }); s.tune('xylo', b, B, { vel: 0.9 }); });
	part(A, { crash: 1 }, () => { s.tune('clar', a, A, { legato: 0.72 }); s.tune('xylo', a, A, { shift: 12, vel: 0.7 }); });
	part(C, { lyric: 1, crash: 1 }, () => s.tune('accord', c, C, { vel: 2 }));
	part(C2, { lyric: 1 }, () => { s.tune('accord', c2, C2, { vel: 1.8 }); s.tune('glock', c2, C2, { vel: 0.8 }); });
	return s;
}

// ---- 3. Gettone: sala giochi a 8 bit ----
function coin() {
	const s = new Song(144);
	const A = ['D', 'Bm', 'G', 'A', 'D', 'Bm', 'G A', 'D'], B = ['G', 'A', 'F#m', 'Bm', 'G', 'A', 'D', 'A7'], C = ['Bb', 'C', 'D', 'D', 'Bb', 'C', 'A', 'A7'];
	const a = ['D5:.5 F#5:.5 A5:.5 D6:1 A5:.5 F#5:.5 A5:.5', 'B5:.5 r:.25 B5:.25 A5:.5 F#5:1 D5:.5 F#5:1', 'G5:.5 B5:.5 D6:.5 B5:1 G5:.5 B5:1', 'C#6:.5 r:.25 C#6:.25 B5:.5 A5:1 E5:.5 r:1', 'D5:.5 F#5:.5 A5:.5 D6:1 A5:.5 D6:.5 E6:.5', 'F#6:.5 r:.25 F#6:.25 E6:.5 D6:1 B5:.5 D6:1', 'G5:.5 B5:.5 D6:.5 G6:.5 E6:.5 C#6:.5 A5:.5 C#6:.5', 'D6:1 r:.5 A5:.5 D6:1 r:1'];
	const b = ['B5:1 D6:.5 G6:1 F#6:.5 D6:1', 'C#6:1 E6:.5 A6:1 E6:.5 C#6:1', 'A5:1 C#6:.5 F#6:1 E6:.5 C#6:1', 'D6:1.5 C#6:.5 B5:1 F#5:1', 'B5:.5 B5:.5 D6:.5 G6:1 D6:.5 B5:1', 'C#6:.5 C#6:.5 E6:.5 A6:1 E6:.5 C#6:1', 'F#6:1 D6:.5 A5:1 D6:.5 F#6:1', 'E6:.5 C#6:.5 A5:.5 E5:.5 A5:1 r:1'];
	const c = ['D5:.5 F5:.5 Bb5:.5 D6:.5 r:.5 D6:.5 Bb5:1', 'E5:.5 G5:.5 C6:.5 E6:.5 r:.5 E6:.5 C6:1', 'F#5:.5 A5:.5 D6:.5 F#6:.5 r:.5 F#6:.5 D6:1', 'A5:.5 F#5:.5 D5:.5 F#5:.5 A5:1 r:1', 'D5:.5 F5:.5 Bb5:.5 D6:.5 r:.5 D6:.5 Bb5:1', 'E5:.5 G5:.5 C6:.5 E6:.5 r:.5 E6:.5 C6:1', 'E6:1 C#6:.5 A5:1 C#6:.5 E6:1', 'G6:.5 E6:.5 C#6:.5 A5:.5 r:2'];
	const back = (ch, o) => s.each(ch, (at, t, k) => {
		const walk = o.half ? [[0, 0, 0.9], [1.5, 0, 0.4], [2, 7, 0.9], [3.5, 12, 0.4]] : [[0, 0, 0.45], [0.5, 12, 0.35], [1, 0, 0.45], [1.5, 12, 0.35], [2, 0, 0.45], [2.5, 12, 0.35], [3, 7, 0.45], [3.5, 12, 0.35]];
		for (const [x, up, d] of walk) s.put('tri', bassNote(at(x), 38) + up, t + x, d);
		if (o.arp) for (let i = 0; i < 16; i++) { const v = voice(at(i / 4), 69), n = [...v.slice(0, 3), v[1]][i % 4]; s.put('arp', n, t + i / 4, 0.22, i % 4 ? 0.8 : 1); }
		if (!o.nodrums) {
			for (const x of o.half ? [0, 2.5] : [0, 1.5, 2]) s.put('kick', 0, t + x, 1, 0.6);
			for (const x of o.half ? [2] : [1, 3]) s.put('bit', 0, t + x, 1);
			for (let x = 0; x < 4; x += 0.5) s.put('bithat', 0, t + x, 1, x % 1 ? 1 : 0.6);
			if (k === 7) [3, 3.25, 3.5, 3.75].forEach(x => s.put('bit', 0, t + x, 1, 0.75));
		}
	});
	const third = (lines, ch) => s.each(ch, (at, t, k) => { // seconda voce: la nota dell'accordo sotto la melodia
		let b = 0; for (const w of lines[k].split(' ')) { const [n, d] = w.split(':'); if (n !== 'r') { const m = midi(n), low = [...Array(9).keys()].map(i => m - 3 - i).find(x => at(b).notes.some(q => (q - x) % 12 === 0)); s.put('lead2', low, t + b, +d * 0.85); } b += +d; }
	});
	const part = (ch, o, f) => { f(); back(ch, o); s.bar += 8; };
	part(A, { arp: 0 }, () => s.tune('lead', a, A, { legato: 0.85 }));
	part(A, { arp: 1 }, () => { s.tune('lead', a, A, { legato: 0.85 }); third(a, A); });
	part(B, { arp: 1 }, () => { s.tune('lead', b, B, { legato: 0.9 }); third(b, B); });
	part(A, { arp: 1 }, () => { s.tune('lead', a, A, { legato: 0.85 }); third(a, A); });
	part(C, { arp: 1, half: 1 }, () => s.tune('lead', c, C, { legato: 0.8 }));
	part(B, { arp: 1 }, () => { s.tune('lead', b, B, { legato: 0.9 }); third(b, B); });
	return s;
}
const [, , which, file] = process.argv;
[walk, band, coin][which - 1]().render(file);
