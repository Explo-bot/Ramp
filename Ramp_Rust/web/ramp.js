// La parte di Ramp! che nel browser tocca al JavaScript: suoni, gamepad, WebSocket, schermo.
// Tutto il resto (regole, fisica, grafica) è lo stesso programma Rust del PC, compilato in WebAssembly.
"use strict";
const ramp = { scale: 1, sounds: [], loops: [], audio: null, socket: null, inbox: [] };

// Oltre due punti per pixel si consuma solo batteria.
const realRatio = () => Math.min(ramp.ratio(), 2) * ramp.scale;
{
	const d = Object.getOwnPropertyDescriptor(window, "devicePixelRatio");
	ramp.ratio = () => (d && d.get ? d.get.call(window) : 1) || 1;
	Object.defineProperty(window, "devicePixelRatio", { get: realRatio, configurable: true });
}

// Va chiamata durante un tocco: solo allora il browser concede l'audio.
ramp.unlock = () => {
	if (!ramp.audio) ramp.audio = new (window.AudioContext || window.webkitAudioContext)();
	if (ramp.audio.state !== "running") ramp.audio.resume().catch(() => { });
};
for (const e of ["pointerdown", "touchend", "keydown"]) addEventListener(e, () => ramp.audio && ramp.unlock(), true);
// Con la pagina nascosta il gioco si ferma: si fermano anche i suoni.
document.addEventListener("visibilitychange", () => { if (ramp.audio) document.hidden ? ramp.audio.suspend() : ramp.unlock(); });

function loadSounds(names, now) {
	ramp.names = names;
	for (let i = 0; i < now; i++) loadSound(i);
}
// le musiche dei quadri si scaricano quando servono
async function loadSound(i) {
		const n = ramp.names[i];
		try {
			const data = await (await fetch("snd/" + n + ".mp3")).arrayBuffer();
			// con le funzioni di ritorno, per i browser più vecchi
			ramp.sounds[i] = await new Promise((yes, no) => ramp.audio.decodeAudioData(data, yes, no));
			const l = ramp.loops[i];
			if (l && !l.node) startLoop(i, l.volume); // era già richiesto
		} catch (e) { console.warn("Sound " + n + ": " + e); }
}
function source(i, volume, loop) {
	const s = ramp.audio.createBufferSource(), g = ramp.audio.createGain();
	s.buffer = ramp.sounds[i];
	s.loop = loop;
	g.gain.value = volume;
	s.connect(g).connect(ramp.audio.destination);
	s.start();
	return { node: s, gain: g, volume };
}
function startLoop(i, volume) { if (!ramp.sounds[i] && i >= ramp.now && !ramp.asked[i]) { ramp.asked[i] = true; loadSound(i); } ramp.loops[i] = ramp.sounds[i] ? source(i, volume, true) : { volume }; }

const bytes = (p, n) => new Uint8Array(wasm_memory.buffer, p, n);

miniquad_add_plugin({
	name: "ramp", version: 1, on_init: () => { },
	register_plugin: o => Object.assign(o.env, {
		// WebGL 2 vuole il formato di profondità con la misura; serve alle ombre
		glTexImage2D: (old => (target, level, internal, w, h, border, format, type, pixels) =>
			internal === 0x1902 ? gl.texImage2D(target, level, 0x81A6, w, h, border, format, 0x1405, null)
				: old(target, level, internal, w, h, border, format, type, pixels))(o.env.glTexImage2D),
		ramp_touch: () => matchMedia("(pointer: coarse)").matches ? 1 : 0,
		ramp_ready: () => ramp.ready && ramp.ready(),
		// dopo il fotogramma: il programma non può essere richiamato mentre sta lavorando
		ramp_scale: k => { ramp.scale = k; setTimeout(() => dispatchEvent(new Event("resize"))); },

		ramp_snd_load: (p, n, now) => { ramp.unlock(); ramp.now = now; ramp.asked = []; loadSounds(new TextDecoder().decode(bytes(p, n)).trim().split(" "), now); },
		ramp_snd_play: (i, v) => { if (ramp.sounds[i] && ramp.audio.state === "running") source(i, v, false); },
		ramp_snd_loop: (i, v) => {
			const l = ramp.loops[i];
			if (v < 0) { if (l && l.node) l.node.stop(); ramp.loops[i] = null; }
			else if (!l) startLoop(i, v);
			else { l.volume = v; if (l.gain) l.gain.gain.value = v; }
		},

		ramp_ws_open: () => {
			ramp.inbox = [];
			const s = ramp.socket = new WebSocket((location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/ws");
			s.binaryType = "arraybuffer";
			s.onmessage = e => { if (ramp.socket === s && e.data instanceof ArrayBuffer && e.data.byteLength) ramp.inbox.push(new Uint8Array(e.data)); };
		},
		ramp_ws_close: () => { if (ramp.socket) ramp.socket.close(); ramp.socket = null; ramp.inbox = []; },
		ramp_ws_state: () => !ramp.socket ? 2 : Math.min(ramp.socket.readyState, 2),
		ramp_ws_busy: () => ramp.socket && ramp.socket.bufferedAmount > 4000 ? 1 : 0,
		ramp_ws_send: (p, n) => { if (ramp.socket && ramp.socket.readyState === 1) ramp.socket.send(bytes(p, n).slice()); },
		ramp_ws_next: () => ramp.inbox.length ? ramp.inbox[0].length : 0,
		ramp_ws_take: p => { const m = ramp.inbox.shift(); bytes(p, m.length).set(m); },

		// sinistra 1, destra 2, su 4, giù 8, salta 16, spara 32, cambia arma 64, start 128
		ramp_pad: () => {
			let m = 0;
			for (const g of navigator.getGamepads ? navigator.getGamepads() : []) {
				if (!g || !g.connected) continue;
				const b = i => g.buttons[i] && g.buttons[i].pressed, a = i => g.axes[i] || 0;
				const std = g.mapping === "standard";
				if (a(0) < -.5 || std && b(14)) m |= 1;
				if (a(0) > .5 || std && b(15)) m |= 2;
				if (a(1) < -.5 || std && b(12)) m |= 4;
				if (a(1) > .5 || std && b(13)) m |= 8;
				if (b(0)) m |= 16;
				if (std ? b(2) || b(7) : b(1)) m |= 32;
				if (std ? b(3) || b(6) : b(2)) m |= 64;
				if (std && b(9)) m |= 128;
			}
			return m;
		},
	}),
});

// Col telefono in verticale la pagina ruota il disegno di 90 gradi (index.html): ruotano anche i tocchi.
const sideways = matchMedia("(orientation: portrait) and (pointer: coarse)");
const straight = mouse_relative_position;
mouse_relative_position = (x, y) => {
	if (!sideways.matches) return straight(x, y);
	const r = canvas.getBoundingClientRect(), k = canvas.width / canvas.clientWidth;
	return { x: (y - r.top) * k, y: (r.right - x) * k };
};
