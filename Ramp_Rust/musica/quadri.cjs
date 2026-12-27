// Le musiche originali dei quadri ispirati ai libri: node quadri.cjs 1..10 uscita.wav
// Strumenti e mixer sono quelli di componi.cjs; qui ci sono gli strumenti in più e gli spartiti.
const src = require('fs').readFileSync(__dirname + '/componi.cjs', 'utf8');
const head = src.slice(0, src.indexOf('// ---- 1. Passeggiata'))
	.replace("this.bar * 4 + k * 4 + b", "(this.bar + k) * this.beats + b").replace("Math.abs(b - 4)", "Math.abs(b - this.beats)")
	.replace("(this.bar + k) * 4, k", "(this.bar + k) * this.beats, k").replace("const total = this.bar * 4", "const total = this.bar * this.beats").replace("${total / 4} battute", "${this.bar} battute")
	.replace("chordAt(chords[k], b)", "chordAt(chords[k], b, this.beats)").replace("chordAt(c, b)", "chordAt(c, b, this.beats)")
	.replace("b % 2 === 0 && !c.notes", "b % (this.beats === 4 ? 2 : 3) === 0 && !c.notes").replace("b % 2 === 0 ? 1.05", "b % (this.beats === 4 ? 2 : 3) === 0 ? 1.05")
	.replace("function chordAt(s, b) {", "function chordAt(s, b, n = 4) {").replace("b >= 2 ? p[1]", "b >= n / 2 ? p[1]");
const out = {};
new Function('require', 'out', head + ';Object.assign(out,{Song,INST,MIX,make,harm,bars,hiss,pluck,hz,noise,voice,bassNote,midi,chordAt});')(require, out);
const { Song, INST, MIX, make, harm, bars, hiss, hz, noise, voice, bassNote } = out;
const TAU = Math.PI * 2;
Object.assign(INST, {
	celesta: m => bars(m, 1.6, [[1, 1, 0.5], [2, 0.12, 0.3], [4, 0.25, 0.12], [8.1, 0.05, 0.04]]),
	fiddle: (m, d) => harm(m, d, [1, 0.75, 0.6, 0.45, 0.42, 0.25, 0.2, 0.16, 0.1, 0.08], 0.035, 0.04, 0.006),
	theremin: (m, d) => harm(m, d, [1, 0.22, 0.08, 0.03], 0.07, 0.09, 0.012),
	organ: (m, d) => harm(m, d, [1, 0.8, 0.3, 0.6, 0.1, 0.25, 0.05, 0.3], 0.02, 0.05),
	mando: (m, d) => { const a = make(Math.max(d, 0.12) + 0.1, () => 0), n = Math.max(1, Math.round(d / 0.075)); for (let k = 0; k < (d > 0.2 ? n : 1); k++) { const p = INST.banjo(m, 0.3), at = Math.round(k * 0.075 * 44100); for (let i = 0; i < p.length && at + i < a.length; i++) a[at + i] += p[i] * (k ? 0.6 : 1); } return a; },
	tom: m => { const f = hz(m); return make(0.3, t => Math.sin(TAU * f * (t + 0.02 * (1 - Math.exp(-t * 30)))) * Math.exp(-t / 0.09) + noise() * 0.25 * Math.exp(-t / 0.006)); },
	horn: m => { const a = harm(m, 0.13, [1, 0.9, 0.8, 0.7, 0.5, 0.4, 0.3, 0.2, 0.15, 0.1], 0.01, 0.02), b = harm(m + 4, 0.13, [0.6, 0.6, 0.5, 0.4, 0.3, 0.2], 0.01, 0.02); return a.map((x, i) => x + (b[i] || 0)); },
	tamb: () => { const f = [5230, 6170, 7410, 8320], a = hiss(0.2, 0.04, 0.8); return a.map((x, i) => x * 0.6 + f.reduce((s, h) => s + Math.sin(TAU * h * i / 44100), 0) * 0.07 * Math.exp(-i / 44100 / 0.05)); },
	bubble: m => { const f = hz(m); let ph = 0; return make(0.14, t => { ph += f * (1 + t * 7) / 44100; return Math.sin(TAU * ph) * Math.exp(-t / 0.045) * Math.min(1, t * 400); }); },
	boom: () => make(0.9, t => (Math.sin(TAU * (40 * t + 4 * (1 - Math.exp(-t * 18)))) + noise() * 0.35 * Math.exp(-t / 0.08)) * Math.exp(-t / 0.22)),
});
Object.assign(MIX, { celesta: [0.2, 0.3, 0.32], fiddle: [0.105, -0.1, 0.24], theremin: [0.2, 0.1, 0.32], organ: [0.09, -0.2, 0.25], mando: [0.3, 0.2, 0.14], tom: [0.4, -0.35, 0.1], horn: [0.13, 0.45, 0.12], tamb: [0.22, 0.4, 0.08], bubble: [0.13, -0.4, 0.25], boom: [0.5, 0, 0.2] });

const swap = (s, ch, f) => s.each(ch, f);
const chordOn = (s, inst, at, t, xs, low, d, v) => { for (const x of xs) voice(at(x), low).forEach((n, i) => s.put(inst, n, t + x + i * 0.015, d, v)); };
const low = (at, x, l = 36) => bassNote(at(x), l);
const fifth = (n, l = 36) => n + 7 > l + 12 ? n - 5 : n + 7;
const oom = (s, at, t, inst, l = 34, d = 0.6) => { const n = low(at, 0, l); s.put(inst, n, t, d); s.put(inst, low(at, 2, l) !== n ? low(at, 2, l) : fifth(n, l), t + 2, d, 0.9); };
const drums = (s, t, o) => { for (const [k, xs] of Object.entries(o)) for (const x of xs) Array.isArray(x) ? s.put(k, x[2] || 0, t + x[0], 1, x[1]) : s.put(k, 0, t + x, 1, 0.7); };
const OFF = [0.5, 1.5, 2.5, 3.5], ALL = [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5];
const play = (s, parts) => { for (const [ch, voices, back] of parts) { for (const [inst, lines, o] of voices) s.tune(inst, lines, ch, o); s.each(ch, back); s.bar += ch.length; } return s; };
const song = (bpm, swing, beats) => Object.assign(new Song(bpm, swing), { beats });

const SONGS = [
	function alice() { // valzer un po' storto, da carillon
		const A = ['C', 'C', 'F', 'C', 'Am', 'D7', 'G7', 'G7', 'C', 'C7', 'F', 'Fm', 'C', 'Ab', 'G7', 'C'], B = ['Ab', 'Ab', 'Db', 'Ab', 'Fm', 'Bb7', 'Eb', 'Eb', 'E', 'E', 'A', 'E', 'Am', 'D7', 'G7', 'G7'];
		const a = ['E5:1 G5:1 C6:1', 'B5:.5 C6:.5 G5:2', 'A5:1 C6:1 F6:1', 'E6:2 C6:1', 'C6:.5 B5:.5 A5:1 E5:1', 'F#5:1 A5:1 D6:1', 'B5:.5 C6:.5 D6:1 F6:1', 'D6:2 r:1', 'E6:1 C6:1 G5:1', 'Bb5:.5 C6:.5 E6:2', 'F6:1 C6:1 A5:1', 'Ab5:1 C6:1 F6:1', 'E6:1.5 D6:.5 C6:1', 'Eb6:1 C6:1 Ab5:1', 'B5:.5 D6:.5 G5:1 B5:1', 'C6:1 r:.5 G5:.5 C5:1'];
		const b = ['C6:1 Eb5:1 Ab5:1', 'C6:.5 Db6:.5 C6:2', 'Db6:1 F5:1 Ab5:1', 'C6:2 Ab5:1', 'Ab5:1 C6:1 F6:1', 'D6:1 Bb5:1 F5:1', 'G5:.5 Ab5:.5 Bb5:1 Eb6:1', 'Eb6:2 r:1', 'E6:1 G#5:1 B5:1', 'E6:.5 F#6:.5 E6:2', 'C#6:1 E5:1 A5:1', 'B5:2 G#5:1', 'A5:1 C6:1 E6:1', 'D6:1 F#5:1 A5:1', 'B5:.5 C6:.5 D6:.5 E6:.5 F6:.5 D6:.5', 'G6:1 r:2'];
		const back = o => (at, t, k) => { s.put(o ? 'pizz' : 'tuba', low(at, 0, 34), t, 0.7, o ? 1.3 : 0.8); chordOn(s, o ? 'uke' : 'accord', at, t, [1, 2], 58, 0.35, 0.8); drums(s, t, { brush: [1, 2], wood: k % 4 === 3 ? [[1.5, 0.8, 84], [2, 1, 79], [2.5, 0.8, 84]] : [] }); };
		const s = song(196, 0.5, 3);
		return play(s, [[A, [['clar', a, { legato: 0.75 }]], back(0)], [A, [['clar', a, { legato: 0.75 }], ['glock', a, { vel: 1 }]], back(0)], [B, [['celesta', b, { vel: 1.2 }], ['pizz', b, { shift: -12 }]], back(1)]]);
	},
	function peterpan() { // giga da pirati, in sei ottavi
		const A = ['Dm', 'Dm', 'C', 'Am', 'Dm', 'F', 'C', 'Dm'], B = ['F', 'C', 'Dm', 'Am', 'Bb', 'F', 'Gm', 'A7'];
		const a = ['D5:2 F5:1 A5:2 F5:1', 'A5:1 B5:1 A5:1 F5:2 D5:1', 'C5:2 E5:1 G5:2 E5:1', 'E5:1 F5:1 E5:1 C5:2 A4:1', 'D5:2 F5:1 A5:2 D6:1', 'C6:1 D6:1 C6:1 A5:2 F5:1', 'G5:2 E5:1 C5:1 D5:1 E5:1', 'D5:3 D5:2 r:1'];
		const b = ['C6:2 A5:1 F5:2 A5:1', 'G5:2 C6:1 E6:3', 'F6:2 E6:1 D6:2 A5:1', 'C6:2 B5:1 A5:3', 'D6:2 C6:1 Bb5:2 D6:1', 'C6:2 A5:1 F5:3', 'G5:1 A5:1 Bb5:1 D6:2 Bb5:1', 'A5:2 C#6:1 E6:2 r:1'];
		const back = o => (at, t, k) => { s.put('tuba', low(at, 0, 34), t, 1.4); s.put('tuba', fifth(low(at, 0, 34), 34), t + 3, 1.4, 0.8); chordOn(s, 'banjo', at, t, [2, 5], 57, 0.8, 0.8); drums(s, t, { kick: [0, 3], snare: o ? [[2, 0.5], [5, 0.7]] : [], clap: o === 2 ? [3] : [], tamb: [[0, 0.5], [2, 0.8], [3, 0.5], [5, 0.8]] }); if (k === 0 && o) s.put('cymbal', 0, t, 1); };
		const s = song(372, 0.5, 6);
		return play(s, [[A, [['accord', a, { vel: 2 }]], back(0)], [A, [['accord', a, { vel: 1.8 }], ['whistle', a, { shift: 12, vel: 0.6 }]], back(1)], [B, [['fiddle', b, { vel: 1.4 }], ['accord', b, { shift: -12, vel: 1 }]], back(1)], [B, [['fiddle', b, { vel: 1.3 }], ['whistle', b, { vel: 0.8 }]], back(2)], [A, [['accord', a, { vel: 1.8 }], ['fiddle', a, { vel: 0.9 }]], back(2)]]);
	},
	function oz() { // si cammina di buon passo sulla strada gialla
		const A = ['G', 'Em', 'C', 'D7', 'G', 'C', 'D7', 'G'], B = ['Em', 'Bm', 'C', 'G', 'Am', 'Em', 'A7', 'D7'];
		const a = ['B4:.5 D5:.5 G5:1 D5:.5 G5:.5 B5:1', 'B5:.5 A5:.5 G5:1 E5:1 r:1', 'C5:.5 E5:.5 G5:1 E5:.5 G5:.5 C6:1', 'A5:.5 B5:.5 A5:1 F#5:1 r:1', 'D5:.5 G5:.5 B5:1 G5:.5 B5:.5 D6:1', 'E6:.5 D6:.5 C6:1 G5:1 r:1', 'A5:.5 B5:.5 C6:.5 A5:.5 F#5:1 D5:1', 'G5:1 B5:.5 A5:.5 G5:1 r:1'];
		const b = ['E5:1.5 F#5:.5 G5:1 B5:1', 'D6:1.5 C#6:.5 B5:1 F#5:1', 'E5:1.5 G5:.5 C6:1 E6:1', 'D6:2 B5:1 r:1', 'C6:1.5 B5:.5 A5:1 E5:1', 'G5:1.5 F#5:.5 E5:1 B5:1', 'C#6:.5 D6:.5 E6:1 C#6:1 A5:1', 'D6:1 C6:1 A5:1 F#5:1'];
		const back = o => (at, t, k) => { oom(s, at, t, 'bass'); chordOn(s, o === 2 ? 'uke' : 'banjo', at, t, [1, 3], 58, 0.4, 0.8); if (o === 2) for (const x of OFF) s.put('celesta', voice(at(x), 72)[Math.floor(x) % 3], t + x, 0.5, 0.7); drums(s, t, { kick: [0, 2], brush: [1, 3], wood: o === 1 ? [[0, 0.7, 72], [1, 0.9, 79], [2, 0.7, 72], [3, 0.9, 79]] : [], shaker: OFF }); };
		const s = song(126, 0.62, 4);
		return play(s, [[A, [['whistle', a, {}]], back(0)], [A, [['whistle', a, {}], ['xylo', a, { shift: 12, vel: 0.5 }]], back(1)], [B, [['clar', b, { vel: 1.1 }]], back(2)]]);
	},
	function pinocchio() { // tarantella con il mandolino
		const A = ['Am', 'Am', 'E7', 'Am', 'Dm', 'Am', 'E7', 'Am'], B = ['C', 'G7', 'G7', 'C', 'F', 'C', 'G7', 'C E7'];
		const a = ['A5:1 B5:1 C6:1 E6:1 D6:1 C6:1', 'C6:1 B5:1 A5:1 E5:2 r:1', 'G#5:1 A5:1 B5:1 D6:1 C6:1 B5:1', 'C6:1 B5:1 A5:1 A5:2 r:1', 'D6:1 E6:1 F6:1 F6:1 E6:1 D6:1', 'E6:1 D6:1 C6:1 A5:2 C6:1', 'B5:1 C6:1 B5:1 G#5:1 A5:1 B5:1', 'A5:2 E5:1 A5:2 r:1'];
		const b = ['G5:1 C6:1 E6:1 G6:2 E6:1', 'F6:1 E6:1 D6:1 B5:2 G5:1', 'G5:1 B5:1 D6:1 F6:2 D6:1', 'E6:1 D6:1 C6:1 G5:2 r:1', 'A5:1 C6:1 F6:1 A6:2 F6:1', 'G6:1 F6:1 E6:1 C6:2 G5:1', 'F5:1 G5:1 B5:1 D6:1 C6:1 B5:1', 'C6:2 G5:1 E6:2 r:1'];
		const back = o => (at, t, k) => { s.put('bass', low(at, 0), t, 1.4); s.put('bass', at(3).root === at(0).root ? fifth(low(at, 0)) : low(at, 3), t + 3, 1.4, 0.85); chordOn(s, 'uke', at, t, [1, 2, 4, 5], 57, 0.6, 0.6); if (o) voice(at(0), 57).forEach(n => s.put('accord', n, t, 5, 0.35)); drums(s, t, { kick: [0, 3], tamb: [[0, 1], [1, 0.5], [2, 0.6], [3, 1], [4, 0.5], [5, 0.6]], clap: o === 2 ? [3] : [] }); };
		const s = song(414, 0.5, 6);
		return play(s, [[A, [['mando', a, {}]], back(0)], [A, [['mando', a, {}], ['accord', a, { vel: 1.1 }]], back(1)], [B, [['mando', b, {}], ['glock', b, { vel: 0.6 }]], back(1)], [B, [['accord', b, { vel: 1.8 }], ['mando', b, { vel: 0.6 }]], back(2)], [A, [['mando', a, {}], ['clar', a, { shift: -12, vel: 0.8 }]], back(2)], [A, [['mando', a, {}], ['accord', a, { vel: 1.1 }], ['xylo', a, { vel: 0.5 }]], back(2)]]);
	},
	function jungle() { // passo dondolante, marimba e tamburi
		const A = ['Dm', 'Dm', 'A7', 'Dm', 'Dm', 'Gm', 'A7', 'Dm'], B = ['F', 'C7', 'F', 'D7', 'Gm', 'Dm', 'E7', 'A7'];
		const a = ['D5:.5 r:.5 F5:.5 D5:.5 r:.5 A5:.5 G#5:.5 A5:.5', 'C6:.5 A5:.5 F5:1 D5:1 r:1', 'E5:.5 r:.5 G5:.5 E5:.5 r:.5 C#6:.5 A5:1', 'F5:.5 E5:.5 D5:1 A4:1 r:1', 'D5:.5 r:.5 F5:.5 D5:.5 r:.5 A5:.5 G#5:.5 A5:.5', 'D6:.5 Bb5:.5 G5:1 Bb5:1 r:1', 'A5:.5 C#6:.5 E6:.5 C#6:.5 A5:.5 G5:.5 E5:1', 'D5:1 r:.5 A5:.5 D5:1 r:1'];
		const b = ['A5:1.5 C6:.5 A5:1 F5:1', 'E5:1.5 G5:.5 Bb5:1 G5:1', 'A5:1 C6:.5 D6:.5 F6:1 r:1', 'F#6:1 D6:1 C6:.5 A5:.5 F#5:1', 'G5:1.5 Bb5:.5 D6:1 Bb5:1', 'A5:1.5 F5:.5 D5:1 F5:1', 'E5:.5 G#5:.5 B5:.5 D6:.5 E6:1 D6:1', 'C#6:1 A5:.5 r:.5 E5:1 r:1'];
		const back = o => (at, t, k) => { oom(s, at, t, 'tuba', 33, 0.7); s.put('tuba', low(at, 3, 33), t + 3.5, 0.3, 0.6); chordOn(s, 'marimba', at, t, [1, 2.5, 3], 55, 0.4, 0.55); drums(s, t, { tom: [[0, 1, 45], [1, 0.5, 52], [1.5, 0.7, 50], [2, 0.8, 45], [3, 0.6, 52], [3.5, 0.9, 50], ...(k % 4 === 3 ? [[2.5, 0.8, 55], [2.75, 0.8, 52]] : [])], shaker: ALL.map(x => [x, x % 1 ? 1 : 0.5]), wood: o ? [[1, 0.8, 76], [2.5, 0.7, 81]] : [] }); };
		const s = song(140, 0.66, 4);
		return play(s, [[A, [['marimba', a, { vel: 1.4 }]], back(0)], [A, [['clar', a, { shift: -12, legato: 0.6, vel: 1.2 }], ['marimba', a, { vel: 1.1 }]], back(1)], [B, [['clar', b, { vel: 1.1 }]], back(1)]]);
	},
	function willows() { // ragtime in automobile, con la trombetta
		const A = ['Bb', 'G7', 'C7', 'F7', 'Bb', 'G7', 'C7 F7', 'Bb'], B = ['Eb', 'Eb', 'Bb', 'Bb', 'C7', 'C7', 'F7', 'F7'];
		const a = ['F5:.5 Bb5:1 D6:.5 Bb5:.5 D6:1 F5:.5', 'G5:.5 B5:1 D6:.5 F6:.5 D6:.5 B5:1', 'E5:.5 G5:1 C6:.5 Bb5:.5 C6:1 G5:.5', 'A5:.5 C6:.5 Eb6:.5 C6:.5 A5:1 r:1', 'F5:.5 Bb5:1 D6:.5 Bb5:.5 D6:1 F6:.5', 'G6:.5 F6:.5 D6:.5 B5:.5 G5:1 B5:1', 'C6:.5 E6:.5 D6:.5 C6:.5 A5:.5 C6:.5 Eb6:1', 'D6:.5 Bb5:.5 F5:.5 D5:.5 Bb5:1 r:1'];
		const b = ['G5:1 Bb5:.5 Eb6:.5 r:2', 'G6:1 Eb6:.5 Bb5:.5 r:2', 'F5:1 Bb5:.5 D6:.5 r:2', 'F6:1 D6:.5 Bb5:.5 r:2', 'E5:1 G5:.5 C6:.5 E6:1 C6:1', 'Bb5:1 G5:.5 E5:.5 C5:1 r:1', 'F5:.5 A5:.5 C6:.5 Eb6:.5 F6:1 Eb6:1', 'C6:1 A5:1 F5:1 r:1'];
		const back = o => (at, t, k) => { oom(s, at, t, 'tuba'); chordOn(s, 'banjo', at, t, [1, 3], 57, 0.3, 0.9); drums(s, t, { kick: [0, 2], snare: [[1, 0.5], [3, 0.6]], hat: OFF }); if (o === 2 && k < 4) { s.put('horn', 58, t + 2, 0.2); s.put('horn', 58, t + 3, 0.2); } if (o === 1 && k === 7) s.put('horn', 58, t + 3, 0.2), s.put('horn', 58, t + 3.5, 0.2); };
		const s = song(168, 0.5, 4);
		return play(s, [[A, [['xylo', a, {}], ['pizz', a, { shift: -12, vel: 0.8 }]], back(0)], [A, [['clar', a, { legato: 0.7 }], ['xylo', a, { vel: 0.7 }]], back(1)], [B, [['clar', b, { legato: 0.75, vel: 1.1 }]], back(2)], [A, [['clar', a, { legato: 0.7 }], ['fiddle', a, { shift: -12, vel: 0.8, legato: 0.7 }], ['xylo', a, { vel: 0.6 }]], back(1)]]);
	},
	function peterrabbit() { // in punta di piedi nell'orto
		const A = ['F', 'C7', 'F', 'Bb', 'F', 'Dm', 'Gm C7', 'F'], B = ['Bb', 'F', 'C7', 'F', 'Bb', 'F', 'G7', 'C7'];
		const a = ['C5:.5 r:.5 F5:.5 r:.5 A5:.5 G5:.5 F5:1', 'G5:.5 r:.5 Bb5:.5 r:.5 E5:1 r:1', 'A5:.5 r:.5 C6:.5 r:.5 F6:.5 E6:.5 C6:1', 'D6:.5 C6:.5 Bb5:.5 A5:.5 Bb5:1 r:1', 'C6:.5 r:.5 A5:.5 r:.5 F5:.5 G5:.5 A5:1', 'D6:.5 r:.5 A5:.5 r:.5 F5:1 D5:1', 'G5:.5 A5:.5 Bb5:.5 D6:.5 C6:.5 Bb5:.5 G5:.5 E5:.5', 'F5:1 C5:.5 r:.5 F5:1 r:1'];
		const b = ['D6:1.5 C6:.5 Bb5:1 F5:1', 'A5:1.5 Bb5:.5 C6:1 F5:1', 'E5:.5 G5:.5 Bb5:.5 G5:.5 E5:1 C5:1', 'F5:.5 A5:.5 C6:.5 A5:.5 F6:1 r:1', 'D6:.5 F6:.5 D6:.5 Bb5:.5 F5:1 Bb5:1', 'C6:.5 F6:.5 C6:.5 A5:.5 F5:1 A5:1', 'B5:.5 D6:.5 G5:.5 B5:.5 D6:1 F6:1', 'E6:1 C6:1 r:2'];
		const back = o => (at, t, k) => { oom(s, at, t, 'pizz', 41); if (o) chordOn(s, 'uke', at, t, [1, 3], 60, 0.3, 0.7); drums(s, t, { wood: [[1, 0.5, 88], [3, 0.5, 84]], shaker: o ? OFF : [], brush: o ? [[1, 0.5], [3, 0.5]] : [] }); if (o === 2) voice(at(0), 72).slice(0, 3).forEach((n, i) => s.put('glock', n, t + 1 + i * 0.5, 0.5, 0.5)); };
		const s = song(124, 0.5, 4);
		return play(s, [[A, [['pizz', a, { vel: 1.2 }]], back(0)], [A, [['whistle', a, { legato: 0.7 }], ['pizz', a, { vel: 0.7 }]], back(1)], [B, [['whistle', b, {}], ['fiddle', b, { shift: -12, vel: 0.8 }]], back(2)]]);
	},
	function verne() { // il mare, il cannone e la Luna
		const A = ['Dm', 'Bb', 'Gm', 'A7', 'Dm', 'Bb', 'Gm A7', 'Dm'], B = ['D', 'G', 'D', 'A7', 'D', 'G', 'Em A7', 'D'], C = ['Bb', 'C', 'D', 'D', 'Bb', 'C', 'A7', 'A7'];
		const a = ['D5:2 A5:2', 'F5:1.5 A5:.5 Bb5:2', 'Bb5:1 A5:1 G5:1 D5:1', 'E5:2 C#5:1 r:1', 'D5:2 A5:2', 'D6:1.5 C6:.5 Bb5:2', 'G5:1 Bb5:1 C#6:1 E6:1', 'D6:3 r:1'];
		const b = ['D5:.75 D5:.25 F#5:1 A5:1 D6:1', 'B5:1.5 A5:.5 G5:1 r:1', 'A5:.75 A5:.25 F#5:1 D5:1 F#5:1', 'E5:1.5 F#5:.5 E5:1 r:1', 'D5:.75 D5:.25 F#5:1 A5:1 D6:1', 'G6:1.5 F#6:.5 D6:1 B5:1', 'E6:.5 D6:.5 B5:.5 G5:.5 A5:.5 C#6:.5 E6:1', 'D6:1 D6:.5 D6:.5 D6:1 r:1'];
		const c = ['D6:1 F6:1 Bb5:2', 'E6:1 G6:1 C6:2', 'F#6:1 D6:1 A5:2', 'r:4', 'D6:1 Bb5:1 F5:2', 'E6:1 C6:1 G5:2', 'C#6:1 E6:1 A6:2', 'r:4'];
		const sea = (at, t, k) => { s.put('bass', low(at, 0), t, 1.8); s.put('bass', low(at, 2), t + 2, 1.8, 0.8); voice(at(0), 55).forEach(n => s.put('organ', n, t, 1.9, 0.8)); voice(at(2), 55).forEach(n => s.put('organ', n, t + 2, 1.9, 0.8)); for (let i = 0; i < 8; i++) s.put('marimba', voice(at(i / 2), 62)[[0, 1, 2, 1][i % 4]], t + i / 2, 0.4, 0.7); for (const x of [0.5, 0.75, 3.25]) s.put('bubble', 79 + (k * 5 + x * 8) % 12, t + x, 0.2, 0.8); drums(s, t, { brush: [[2, 0.4]] }); };
		const gun = (at, t, k) => { oom(s, at, t, 'tuba'); chordOn(s, 'accord', at, t, [1, 3], 57, 0.4, 0.9); drums(s, t, { snare: [[0, 0.5], [0.75, 0.25], [1, 0.5], [2, 0.5], [2.75, 0.25], [3, 0.5], [3.5, 0.3]], kick: [0, 2], boom: k % 4 === 3 ? [[3, 1]] : [] }); if (k === 0) s.put('cymbal', 0, t, 1); };
		const moon = (at, t, k) => { s.put('bass', low(at, 0), t, 2.5, 0.8); for (let i = 0; i < 8; i++) s.put('celesta', voice(at(i / 2), 67 + (i > 3 ? 12 : 0))[i % 3], t + i / 2, 0.5, 0.6); if (k % 4 === 3) [0, 0.5, 1, 1.5].forEach((x, i) => s.put('lead2', voice(at(0), 74)[i % 3], t + 1 + x, 0.3, 0.7)); drums(s, t, { hat: [[1, 0.5], [3, 0.5]] }); };
		const s = song(132, 0.5, 4);
		return play(s, [[A, [['theremin', a, { vel: 1.3 }]], sea], [B, [['clar', b, { vel: 1.1 }], ['xylo', b, { shift: 12, vel: 0.6 }]], gun], [C, [['theremin', c, { vel: 1.1 }], ['glock', c, { vel: 0.9 }]], moon]]);
	},
	function nils() { // polska scandinava, col violino
		const A = ['D', 'D', 'G', 'A7', 'Bm', 'G', 'A7', 'D'], B = ['G', 'D', 'Em', 'Bm', 'G', 'D', 'Em', 'A7'];
		const a = ['D5:.5 F#5:.5 A5:1 D6:1', 'C#6:.5 D6:.5 A5:1 F#5:1', 'B5:.5 D6:.5 G6:1 D6:1', 'C#6:.5 B5:.5 A5:1 r:1', 'D6:.5 C#6:.5 B5:1 F#5:1', 'G5:.5 A5:.5 B5:1 D6:1', 'E6:.5 C#6:.5 A5:1 C#6:1', 'D6:2 r:1'];
		const b = ['B5:1.5 D6:.5 G6:1', 'F#6:2 D6:1', 'G6:1.5 F#6:.5 E6:1', 'D6:2 B5:1', 'B5:1.5 D6:.5 G6:1', 'A6:2 F#6:1', 'E6:1 G6:1 F#6:1', 'E6:2 r:1'];
		const back = o => (at, t, k) => { s.put('bass', low(at, 0), t, o ? 2.4 : 0.8); if (o) for (let i = 0; i < 6; i++) s.put('uke', [...voice(at(0), 57), ...voice(at(0), 69)][i], t + i / 2, 0.6, 0.7); else chordOn(s, 'uke', at, t, [1, 2], 57, 0.35, 0.8); if (o) voice(at(0), 57).forEach(n => s.put('accord', n, t, 2.8, 0.4)); drums(s, t, { kick: [0], clap: o ? [] : [[2, 0.5]], tamb: [[0, 0.7], [1, 0.4], [2, 0.7]] }); };
		const s = song(156, 0.5, 3);
		return play(s, [[A, [['fiddle', a, { vel: 1.4 }]], back(0)], [A, [['fiddle', a, { vel: 1.3 }], ['glock', a, { vel: 0.7 }]], back(0)], [B, [['whistle', b, {}], ['fiddle', b, { shift: -12, vel: 1 }]], back(1)], [B, [['fiddle', b, { vel: 1.3 }], ['whistle', b, { vel: 0.7 }]], back(1)], [A, [['fiddle', a, { vel: 1.3 }], ['clar', a, { shift: -12, vel: 0.8 }]], back(0)]]);
	},
	function nemo() { // ninna nanna e parata nel paese dei sogni
		const A = ['Eb', 'Cm', 'Fm', 'Bb7', 'Eb', 'Ab', 'Fm Bb7', 'Eb'], B = ['Cm', 'G7', 'Cm', 'Bb7', 'Ab', 'Eb', 'F7', 'Bb7'];
		const a = ['G5:1.5 Bb5:.5 Eb6:1 Bb5:1', 'C6:1.5 Bb5:.5 G5:2', 'Ab5:1 C6:.5 Eb6:.5 F6:1 C6:1', 'D6:1.5 C6:.5 Bb5:2', 'G5:1.5 Bb5:.5 Eb6:1 G6:1', 'Eb6:1 C6:1 Ab5:2', 'F5:.5 Ab5:.5 C6:1 Bb5:1 D6:1', 'Eb6:2 r:2'];
		const b = ['C5:.5 Eb5:.5 G5:.5 Eb5:.5 C6:1 G5:1', 'B5:.5 C6:.5 D6:.5 B5:.5 G5:1 r:1', 'C6:.5 Eb6:.5 C6:.5 G5:.5 Eb5:1 G5:1', 'F5:.5 Ab5:.5 Bb5:.5 D6:.5 F6:1 r:1', 'Eb6:1 C6:.5 Ab5:.5 Eb5:1 Ab5:1', 'G5:1 Bb5:.5 Eb6:.5 G6:1 r:1', 'F6:1 Eb6:.5 C6:.5 A5:1 C6:1', 'D6:1 Bb5:1 r:2'];
		const dream = o => (at, t, k) => { s.put('bass', low(at, 0), t, 1.8, 0.8); s.put('bass', low(at, 2), t + 2, 1.8, 0.7); for (let i = 0; i < 8; i++) s.put('pizz', voice(at(i / 2), 58)[[0, 1, 2, 1][i % 4]], t + i / 2, 0.4, 0.6); if (o) { voice(at(0), 55).forEach(n => s.put('accord', n, t, 1.9, 0.4)); voice(at(2), 55).forEach(n => s.put('accord', n, t + 2, 1.9, 0.4)); drums(s, t, { brush: [[1, 0.5], [3, 0.5]], shaker: OFF }); } if (k === 7) [0, 0.25, 0.5, 0.75, 1, 1.25].forEach((x, i) => s.put('glock', [75, 79, 82, 87, 91, 94][i], t + 2 + x, 0.5, 0.6)); };
		const parade = (at, t, k) => { oom(s, at, t, 'tuba'); chordOn(s, 'accord', at, t, [1, 3], 57, 0.4, 0.8); drums(s, t, { kick: [0, 2], snare: [[1, 0.5], [3, 0.5], [3.5, 0.3]], tamb: OFF }); if (k === 0) s.put('cymbal', 0, t, 1); };
		const s = song(112, 0.6, 4);
		return play(s, [[A, [['celesta', a, { vel: 1.4 }]], dream(0)], [A, [['whistle', a, { vel: 0.9 }], ['celesta', a, { vel: 0.9 }]], dream(1)], [B, [['clar', b, { legato: 0.75 }], ['xylo', b, { vel: 0.6 }]], parade]]);
	},
];
const [, , which, file] = process.argv;
SONGS[which - 1]().render(file);
