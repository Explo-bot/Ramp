/* Ramp! per Nintendo Switch: quello che nel browser fa il JavaScript, qui lo fa questo file.
 *
 * Il gioco è lo stesso programma Rust, compilato in WebAssembly e tradotto in C da wasm2c (vedi costruisci.sh).
 * Le funzioni Z_envZ_... sono quelle che il gioco chiama: grafica, suoni, comandi, rete. La memoria del gioco è un
 * blocco a parte, e gli indirizzi che arrivano sono posizioni al suo interno: AT li trasforma in puntatori veri.
 *
 * Lo stesso file si compila anche per Linux: serve a provare la versione senza la console. */
#include <GLES3/gl3.h>
#include <SDL.h>
#include <SDL_mixer.h>
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <stdarg.h>
#include <stdio.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>
#ifdef __SWITCH__
#include <switch.h>
#define BASE "romfs:/"
#define LOG "sdmc:/switch/Ramp.log"
#else
#include <ifaddrs.h>
#include <net/if.h>
#include <sys/random.h>
#define BASE "romfs/"
#define LOG "/dev/stderr"
#endif
#ifndef MSG_NOSIGNAL
#define MSG_NOSIGNAL 0
#endif
#include "ramp.h"

struct Z_env_instance_t { int unused; };
#define ENV struct Z_env_instance_t* env
static Z_ramp_instance_t game;
#define AT(p) ((void*)(game.w2c_memory.data + (u32)(p)))
#define AT0(p) ((p) ? AT(p) : NULL)

static void note(const char* f, ...) {
  FILE* o = fopen(LOG, "a");
  if (!o) return;
  va_list a;
  va_start(a, f);
  vfprintf(o, f, a);
  va_end(a);
  fputc('\n', o);
  fclose(o);
}

/* ---- quello che serve al programma tradotto ---- */

#define PAGE 65536u
#define STEP (32u << 20)
static size_t room;
void wasm_rt_init(void) {}
bool wasm_rt_is_initialized(void) { return true; }
void wasm_rt_free(void) {}
void wasm_rt_trap(wasm_rt_trap_t code) {
  note("Ramp! si è fermato (errore %d)", (int)code);
#ifdef __SWITCH__
  fatalThrow(MAKERESULT(Module_Libnx, 900 + code));
#endif
  exit(1);
}
static struct { u32 params, results; u8 t[24]; } types[256];
static u32 type_count;
uint32_t wasm_rt_register_func_type(uint32_t params, uint32_t results, ...) {
  u8 t[24] = {0};
  if (params + results > sizeof t || type_count == 256) wasm_rt_trap(WASM_RT_TRAP_CALL_INDIRECT);
  va_list a;
  va_start(a, results);
  for (u32 i = 0; i < params + results; i++) t[i] = va_arg(a, int);
  va_end(a);
  for (u32 i = 0; i < type_count; i++)
    if (types[i].params == params && types[i].results == results && !memcmp(types[i].t, t, sizeof t)) return i + 1;
  types[type_count].params = params;
  types[type_count].results = results;
  memcpy(types[type_count].t, t, sizeof t);
  return ++type_count;
}
static bool make_room(wasm_rt_memory_t* m, size_t size) {
  if (size <= room) return true;
  size_t want = (size + STEP - 1) / STEP * STEP;
  u8* d = realloc(m->data, want);
  if (!d) d = realloc(m->data, want = size);
  if (!d) { note("memoria finita: servivano %u MB", (unsigned)(size >> 20)); return false; }
  memset(d + room, 0, want - room);
  m->data = d;
  room = want;
  return true;
}
void wasm_rt_allocate_memory(wasm_rt_memory_t* m, uint32_t pages, uint32_t max_pages) {
  *m = (wasm_rt_memory_t){NULL, pages, max_pages, pages * PAGE};
  if (!make_room(m, m->size)) wasm_rt_trap(WASM_RT_TRAP_OOB);
}
uint32_t wasm_rt_grow_memory(wasm_rt_memory_t* m, uint32_t delta) {
  u32 old = m->pages;
  if (!delta) return old;
  size_t size = ((size_t)old + delta) * PAGE;
  if ((size_t)old + delta > m->max_pages || size > 0xFFFF0000u || !make_room(m, size)) return (u32)-1;
  m->pages = old + delta;
  m->size = size;
  return old;
}
void wasm_rt_free_memory(wasm_rt_memory_t* m) { free(m->data); }
void wasm_rt_allocate_funcref_table(wasm_rt_funcref_table_t* t, uint32_t n, uint32_t max) {
  *t = (wasm_rt_funcref_table_t){calloc(n, sizeof(wasm_rt_funcref_t)), max, n};
}
void wasm_rt_free_funcref_table(wasm_rt_funcref_table_t* t) { free(t->data); }

/* ---- schermo ---- */

/* Si disegna in un quadro a parte, grande W x H o meno se la console fatica, con i bordi ammorbiditi; a fine
 * fotogramma lo si copia nella finestra. */
#define W 1280
#define H 720
static SDL_Window* window;
static GLuint canvas, canvas_parts[2], flat, flat_part;
static int cw = W, ch = H, next_w = W, next_h = H;
static bool quit;

static void make_canvas(void) {
  GLint most = 0;
  glGetIntegerv(GL_MAX_SAMPLES, &most);
  int samples = most >= 2 ? 2 : 0;
  if (!canvas) {
    glGenFramebuffers(1, &canvas);
    glGenFramebuffers(1, &flat);
    glGenRenderbuffers(2, canvas_parts);
    glGenRenderbuffers(1, &flat_part);
  }
  glBindRenderbuffer(GL_RENDERBUFFER, canvas_parts[0]);
  glRenderbufferStorageMultisample(GL_RENDERBUFFER, samples, GL_RGBA8, cw, ch);
  glBindRenderbuffer(GL_RENDERBUFFER, canvas_parts[1]);
  glRenderbufferStorageMultisample(GL_RENDERBUFFER, samples, GL_DEPTH24_STENCIL8, cw, ch);
  glBindRenderbuffer(GL_RENDERBUFFER, flat_part);
  glRenderbufferStorage(GL_RENDERBUFFER, GL_RGBA8, cw, ch);
  glBindRenderbuffer(GL_RENDERBUFFER, 0);
  glBindFramebuffer(GL_FRAMEBUFFER, flat);
  glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, flat_part);
  glBindFramebuffer(GL_FRAMEBUFFER, canvas);
  glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, canvas_parts[0]);
  glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_DEPTH_STENCIL_ATTACHMENT, GL_RENDERBUFFER, canvas_parts[1]);
  GLenum s = glCheckFramebufferStatus(GL_FRAMEBUFFER);
  if (s != GL_FRAMEBUFFER_COMPLETE) note("quadro non valido: %x", s);
}
static void show(void) {
  int w, h;
  SDL_GL_GetDrawableSize(window, &w, &h);
  GLboolean scissor = glIsEnabled(GL_SCISSOR_TEST);
  glDisable(GL_SCISSOR_TEST);
  glBindFramebuffer(GL_READ_FRAMEBUFFER, canvas);
  glBindFramebuffer(GL_DRAW_FRAMEBUFFER, flat);
  glBlitFramebuffer(0, 0, cw, ch, 0, 0, cw, ch, GL_COLOR_BUFFER_BIT, GL_NEAREST);
  glBindFramebuffer(GL_READ_FRAMEBUFFER, flat);
  glBindFramebuffer(GL_DRAW_FRAMEBUFFER, 0);
  glBlitFramebuffer(0, 0, cw, ch, 0, 0, w, h, GL_COLOR_BUFFER_BIT, cw == w && ch == h ? GL_NEAREST : GL_LINEAR);
  SDL_GL_SwapWindow(window);
  glBindFramebuffer(GL_FRAMEBUFFER, canvas);
  if (scissor) glEnable(GL_SCISSOR_TEST);
}

u32 Z_envZ_canvas_width(ENV) { return cw; }
u32 Z_envZ_canvas_height(ENV) { return ch; }
f32 Z_envZ_dpi_scale(ENV) { return 1; }
void Z_envZ_init_webgl(ENV, u32 v) {}
void Z_envZ_setup_canvas_size(ENV, u32 high) {}
void Z_envZ_run_animation_loop(ENV, u32 blocking) {}
void Z_envZ_sapp_set_cursor(ENV, u32 p, u32 n) {}
void Z_envZ_sapp_set_clipboard(ENV, u32 p, u32 n) {}
void Z_envZ_sapp_set_cursor_grab(ENV, u32 on) {}
void Z_envZ_sapp_set_fullscreen(ENV, u32 on) {}
u32 Z_envZ_fs_get_buffer_size(ENV, u32 id) { return 0; }
void Z_envZ_fs_take_buffer(ENV, u32 id, u32 p, u32 n) {}
void Z_envZ_ramp_ready(ENV) {}
void Z_envZ_ramp_quit(ENV) { quit = true; }
void Z_envZ_ramp_scale(ENV, f32 k) { next_w = (int)(W * k) & ~1; next_h = (int)(H * k) & ~1; }
void Z_envZ_console_log(ENV, u32 p) { note("%s", (char*)AT(p)); }

static double step; /* solo nelle prove: ogni fotogramma dura sempre uguale */
static unsigned frames;
f64 Z_envZ_now(ENV) {
  static double zero;
  if (!zero) zero = (double)time(NULL) - (double)SDL_GetPerformanceCounter() / SDL_GetPerformanceFrequency();
  if (step > 0) return 1e9 + frames * step;
  return zero + (double)SDL_GetPerformanceCounter() / SDL_GetPerformanceFrequency();
}

/* ---- grafica: quasi tutte passano così come sono ---- */

#define GL1(n) void Z_envZ_##n(ENV, u32 a) { n(a); }
#define GL2(n) void Z_envZ_##n(ENV, u32 a, u32 b) { n(a, b); }
#define GL3(n) void Z_envZ_##n(ENV, u32 a, u32 b, u32 c) { n(a, b, c); }
#define GL4(n) void Z_envZ_##n(ENV, u32 a, u32 b, u32 c, u32 d) { n(a, b, c, d); }
#define GL5(n) void Z_envZ_##n(ENV, u32 a, u32 b, u32 c, u32 d, u32 e) { n(a, b, c, d, e); }
#define GLS(n) void Z_envZ_##n(ENV, u32 a, u32 p) { n(a, AT(p)); }
#define GLV(n) void Z_envZ_##n(ENV, u32 at, u32 k, u32 p) { n(at, k, AT(p)); }
GL1(glActiveTexture) GL1(glBindVertexArray) GL1(glClear) GL1(glClearStencil) GL1(glCompileShader) GL1(glCullFace)
GL1(glDeleteProgram) GL1(glDeleteShader) GL1(glDepthFunc) GL1(glDisable) GL1(glDisableVertexAttribArray) GL1(glEnable)
GL1(glEnableVertexAttribArray) GL1(glFrontFace) GL1(glGenerateMipmap) GL1(glLinkProgram) GL1(glReadBuffer) GL1(glUseProgram)
GL2(glAttachShader) GL2(glBindBuffer) GL2(glBindFramebuffer) GL2(glBindRenderbuffer) GL2(glBindTexture) GL2(glBlendEquationSeparate)
GL2(glBlendFunc) GL2(glDetachShader) GL2(glPixelStorei) GL2(glStencilMaskSeparate) GL2(glUniform1i) GL2(glVertexAttribDivisor)
GL3(glTexParameteri)
GL4(glBlendFuncSeparate) GL4(glColorMask) GL4(glFramebufferRenderbuffer) GL4(glScissor) GL4(glStencilFuncSeparate)
GL4(glStencilOpSeparate) GL4(glViewport)
GL5(glFramebufferTexture2D) GL5(glRenderbufferStorageMultisample)
GLS(glDeleteBuffers) GLS(glDeleteFramebuffers) GLS(glDeleteRenderbuffers) GLS(glDeleteTextures) GLS(glDrawBuffers)
GLS(glGenBuffers) GLS(glGenFramebuffers) GLS(glGenRenderbuffers) GLS(glGenTextures) GLS(glGenVertexArrays) GLS(glGetIntegerv)
GLV(glUniform1fv) GLV(glUniform2fv) GLV(glUniform3fv) GLV(glUniform4fv)
GLV(glUniform1iv) GLV(glUniform2iv) GLV(glUniform3iv) GLV(glUniform4iv) GLV(glGetProgramiv) GLV(glGetShaderiv)
u32 Z_envZ_glCheckFramebufferStatus(ENV, u32 t) { return glCheckFramebufferStatus(t); }
u32 Z_envZ_glCreateProgram(ENV) { return glCreateProgram(); }
u32 Z_envZ_glCreateShader(ENV, u32 t) { return glCreateShader(t); }
u32 Z_envZ_glGetAttribLocation(ENV, u32 p, u32 name) { return glGetAttribLocation(p, AT(name)); }
u32 Z_envZ_glGetUniformLocation(ENV, u32 p, u32 name) { return glGetUniformLocation(p, AT(name)); }
void Z_envZ_glClearColor(ENV, f32 r, f32 g, f32 b, f32 a) { glClearColor(r, g, b, a); }
void Z_envZ_glClearDepthf(ENV, f32 d) { glClearDepthf(d); }
void Z_envZ_glBlitFramebuffer(ENV, u32 a, u32 b, u32 c, u32 d, u32 e, u32 f, u32 g, u32 h, u32 mask, u32 filter) { glBlitFramebuffer(a, b, c, d, e, f, g, h, mask, filter); }
void Z_envZ_glBufferData(ENV, u32 t, u32 n, u32 p, u32 use) { glBufferData(t, n, AT0(p), use); }
void Z_envZ_glBufferSubData(ENV, u32 t, u32 at, u32 n, u32 p) { glBufferSubData(t, at, n, AT(p)); }
static int blind; /* solo nelle prove: non disegna, che senza una scheda video vera è la parte lenta */
void Z_envZ_glDrawElementsInstanced(ENV, u32 mode, u32 n, u32 type, u32 at, u32 count) { if (!blind) glDrawElementsInstanced(mode, n, type, (void*)(uintptr_t)at, count); }
void Z_envZ_glGetProgramInfoLog(ENV, u32 o, u32 n, u32 len, u32 p) { glGetProgramInfoLog(o, n, AT0(len), AT(p)); }
void Z_envZ_glGetShaderInfoLog(ENV, u32 o, u32 n, u32 len, u32 p) { glGetShaderInfoLog(o, n, AT0(len), AT(p)); }
void Z_envZ_glReadPixels(ENV, u32 x, u32 y, u32 w, u32 h, u32 f, u32 t, u32 p) { glReadPixels(x, y, w, h, f, t, AT(p)); }
void Z_envZ_glUniformMatrix4fv(ENV, u32 at, u32 n, u32 turn, u32 p) { glUniformMatrix4fv(at, n, turn, AT(p)); }
void Z_envZ_glVertexAttribIPointer(ENV, u32 i, u32 n, u32 type, u32 stride, u32 at) { glVertexAttribIPointer(i, n, type, stride, (void*)(uintptr_t)at); }
void Z_envZ_glVertexAttribPointer(ENV, u32 i, u32 n, u32 type, u32 norm, u32 stride, u32 at) { glVertexAttribPointer(i, n, type, norm, stride, (void*)(uintptr_t)at); }
void Z_envZ_glShaderSource(ENV, u32 shader, u32 count, u32 strings, u32 lengths) {
  const char* s[8];
  u32* at = AT(strings);
  if (count > 8) count = 8;
  for (u32 i = 0; i < count; i++) s[i] = AT(at[i]);
  glShaderSource(shader, count, s, AT0(lengths));
}
u32 Z_envZ_glGetString(ENV, u32 name) {
  /* il gioco si aspetta quello che direbbe un browser */
  const char* s = name == GL_VERSION ? "WebGL 2.0 (OpenGL ES 3.0)" : (const char*)glGetString(name);
  if (!s) s = "";
  size_t n = strlen(s) + 1;
  u32 p = Z_rampZ_allocate_vec_u8(&game, n);
  memcpy(AT(p), s, n);
  return p;
}
void Z_envZ_glTexImage2D(ENV, u32 target, u32 level, u32 internal, u32 w, u32 h, u32 border, u32 format, u32 type, u32 p) {
  /* il formato di profondità, che serve alle ombre, vuole la misura */
  if (internal == GL_DEPTH_COMPONENT) { internal = GL_DEPTH_COMPONENT24; type = GL_UNSIGNED_INT; }
  glTexImage2D(target, level, internal, w, h, border, format, type, AT0(p));
}
void Z_envZ_glTexSubImage2D(ENV, u32 target, u32 level, u32 x, u32 y, u32 w, u32 h, u32 format, u32 type, u32 p) { glTexSubImage2D(target, level, x, y, w, h, format, type, AT0(p)); }

/* ---- suoni ---- */

#define SOUNDS 64
/* state: 0 da leggere, 1 in lettura, 2 pronto */
static struct { char name[24]; Mix_Chunk* data; SDL_atomic_t state; int channel; float volume; } snd[SOUNDS];
static int snd_count, snd_now;
static SDL_sem* snd_work;
static bool snd_on;

/* legge i file su un filo a parte: cambiare musica non ferma il gioco */
static int snd_reader(void* _) {
  while (!SDL_SemWait(snd_work)) {
    for (int i = 0; i < snd_count; i++) {
      if (SDL_AtomicGet(&snd[i].state) != 1) continue;
      char path[64];
      snprintf(path, sizeof path, BASE "snd/%s.ogg", snd[i].name);
      snd[i].data = Mix_LoadWAV(path);
      if (!snd[i].data) note("%s: %s", path, Mix_GetError());
      SDL_AtomicSet(&snd[i].state, 2);
    }
  }
  return 0;
}
static void snd_ask(int i) { if (snd_on && SDL_AtomicCAS(&snd[i].state, 0, 1)) SDL_SemPost(snd_work); }
static int loud(float v) { return v <= 0 ? 0 : v >= 1 ? MIX_MAX_VOLUME : (int)(v * MIX_MAX_VOLUME + 0.5f); }
void Z_envZ_ramp_snd_load(ENV, u32 p, u32 n, u32 now) {
  char* names = strndup(AT(p), n);
  for (char* s = strtok(names, " "); s && snd_count < SOUNDS; s = strtok(NULL, " ")) {
    snprintf(snd[snd_count].name, sizeof snd[0].name, "%s", s);
    snd[snd_count].channel = -1;
    snd[snd_count++].volume = -1;
  }
  free(names);
  snd_now = now;
  if (!snd_on) return;
  snd_work = SDL_CreateSemaphore(0);
  SDL_DetachThread(SDL_CreateThread(snd_reader, "suoni", NULL));
  for (int i = 0; i < snd_now; i++) snd_ask(i);
}
void Z_envZ_ramp_snd_play(ENV, u32 i, f32 v) {
  if (i >= (u32)snd_count || SDL_AtomicGet(&snd[i].state) != 2 || !snd[i].data || loud(v) == 0) return;
  int c = Mix_PlayChannel(-1, snd[i].data, 0);
  if (c >= 0) Mix_Volume(c, loud(v));
}
/* volume negativo: fermo */
void Z_envZ_ramp_snd_loop(ENV, u32 i, f32 v) {
  if (i >= (u32)snd_count) return;
  snd[i].volume = v;
  if (v < 0 && snd[i].channel >= 0) { Mix_HaltChannel(snd[i].channel); snd[i].channel = -1; }
  if (v >= 0 && snd[i].channel >= 0) Mix_Volume(snd[i].channel, loud(v));
  if (v >= 0) snd_ask(i);
}
static void snd_update(void) {
  for (int i = 0; i < snd_count; i++) {
    if (SDL_AtomicGet(&snd[i].state) != 2) continue;
    if (snd[i].volume >= 0 && snd[i].channel < 0 && snd[i].data) {
      snd[i].channel = Mix_PlayChannel(-1, snd[i].data, -1);
      if (snd[i].channel >= 0) Mix_Volume(snd[i].channel, loud(snd[i].volume));
    } else if (snd[i].volume < 0 && i >= snd_now) { /* le musiche dei quadri occupano molto: finite, si tolgono */
      if (snd[i].data) Mix_FreeChunk(snd[i].data);
      snd[i].data = NULL;
      SDL_AtomicSet(&snd[i].state, 0);
    }
  }
}

/* ---- comandi ---- */

enum { LEFT = 1, RIGHT = 2, UP = 4, DOWN = 8, JUMP = 16, FIRE = 32, SWITCH = 64, START = 128, BACK = 256, CANCEL = 1024 };
#ifdef __SWITCH__
static PadState pad;
u32 Z_envZ_ramp_pad(ENV) {
  padUpdate(&pad);
  u64 k = padGetButtons(&pad);
  u32 m = 0;
  if (k & HidNpadButton_AnyLeft) m |= LEFT;
  if (k & HidNpadButton_AnyRight) m |= RIGHT;
  if (k & HidNpadButton_AnyUp) m |= UP;
  if (k & HidNpadButton_AnyDown) m |= DOWN;
  if (k & HidNpadButton_A) m |= JUMP;
  if (k & HidNpadButton_B) m |= CANCEL;
  if (k & (HidNpadButton_Y | HidNpadButton_ZR | HidNpadButton_R)) m |= FIRE;
  if (k & (HidNpadButton_X | HidNpadButton_ZL | HidNpadButton_L)) m |= SWITCH;
  if (k & HidNpadButton_Plus) m |= START;
  if (k & HidNpadButton_Minus) m |= BACK;
  return m;
}
#else
static u32 script_pad;
u32 Z_envZ_ramp_pad(ENV) { return script_pad; }
#endif
u32 Z_envZ_ramp_touch(ENV) { return 0; }

/* ---- rete: ogni presa risponde subito, anche quando non c'è niente da fare ---- */

static int prepare(int fd) {
  if (fd < 0) return -1;
  fcntl(fd, F_SETFL, fcntl(fd, F_GETFL, 0) | O_NONBLOCK);
  return fd;
}
static struct sockaddr_in place(u32 ip, u32 port) {
  return (struct sockaddr_in){.sin_family = AF_INET, .sin_port = htons(port), .sin_addr.s_addr = htonl(ip)};
}
static bool wait_later(void) { return errno == EAGAIN || errno == EWOULDBLOCK || errno == EINTR; }
static void quick(int fd) { int on = 1; setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &on, sizeof on); }
u32 Z_envZ_ramp_net_listen(ENV, u32 port) {
  int fd = prepare(socket(AF_INET, SOCK_STREAM, 0)), on = 1;
  if (fd < 0) return -1;
  struct sockaddr_in a = place(INADDR_ANY, port);
  setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &on, sizeof on);
  if (bind(fd, (void*)&a, sizeof a) || listen(fd, 16)) { close(fd); return -1; }
  return fd;
}
u32 Z_envZ_ramp_net_accept(ENV, u32 l, u32 ip) {
  struct sockaddr_in a;
  socklen_t n = sizeof a;
  int fd = prepare(accept((int)l, (void*)&a, &n));
  if (fd < 0) return -1;
  quick(fd);
  *(u32*)AT(ip) = ntohl(a.sin_addr.s_addr);
  return fd;
}
u32 Z_envZ_ramp_net_connect(ENV, u32 ip, u32 port) {
  int fd = prepare(socket(AF_INET, SOCK_STREAM, 0));
  if (fd < 0) return -1;
  quick(fd);
  struct sockaddr_in a = place(ip, port);
  if (connect(fd, (void*)&a, sizeof a) && errno != EINPROGRESS && !wait_later()) { close(fd); return -1; }
  return fd;
}
u32 Z_envZ_ramp_net_ready(ENV, u32 fd) {
  struct pollfd p = {.fd = (int)fd, .events = POLLOUT};
  if (poll(&p, 1, 0) <= 0) return 0;
  int e = 0;
  socklen_t n = sizeof e;
  if (getsockopt((int)fd, SOL_SOCKET, SO_ERROR, &e, &n) || e || !(p.revents & POLLOUT)) return -1;
  return 1;
}
u32 Z_envZ_ramp_net_send(ENV, u32 fd, u32 p, u32 n) {
  ssize_t k = send((int)fd, AT(p), n, MSG_NOSIGNAL);
  return k >= 0 ? (u32)k : wait_later() ? 0 : -1;
}
u32 Z_envZ_ramp_net_receive(ENV, u32 fd, u32 p, u32 n) {
  ssize_t k = recv((int)fd, AT(p), n, 0);
  return k > 0 ? (u32)k : k < 0 && wait_later() ? 0 : -1;
}
void Z_envZ_ramp_net_close(ENV, u32 fd) {
  if ((int)fd < 0) return;
  shutdown((int)fd, SHUT_WR);
  close((int)fd);
}
u32 Z_envZ_ramp_net_udp(ENV, u32 port) {
  int fd = prepare(socket(AF_INET, SOCK_DGRAM, 0)), on = 1;
  if (fd < 0) return -1;
  struct sockaddr_in a = place(INADDR_ANY, port);
  setsockopt(fd, SOL_SOCKET, SO_BROADCAST, &on, sizeof on);
  if (bind(fd, (void*)&a, sizeof a)) { close(fd); return -1; }
  return fd;
}
void Z_envZ_ramp_net_send_to(ENV, u32 fd, u32 ip, u32 port, u32 p, u32 n) {
  struct sockaddr_in a = place(ip, port);
  sendto((int)fd, AT(p), n, MSG_NOSIGNAL, (void*)&a, sizeof a);
}
u32 Z_envZ_ramp_net_receive_from(ENV, u32 fd, u32 p, u32 n, u32 ip, u32 port) {
  struct sockaddr_in a;
  socklen_t len = sizeof a;
  ssize_t k = recvfrom((int)fd, AT(p), n, 0, (void*)&a, &len);
  if (k < 0) return -1;
  *(u32*)AT(ip) = ntohl(a.sin_addr.s_addr);
  *(u32*)AT(port) = ntohs(a.sin_port);
  return k;
}
u32 Z_envZ_ramp_net_card(ENV, u32 ip, u32 mask) {
  u32 a = 0, m = 0;
#ifdef __SWITCH__
  u32 gate, dns1, dns2;
  if (R_FAILED(nifmGetCurrentIpConfigInfo(&a, &m, &gate, &dns1, &dns2))) return 0;
#else
  struct ifaddrs *all, *i;
  if (getifaddrs(&all)) return 0;
  for (i = all; i; i = i->ifa_next)
    if (i->ifa_addr && i->ifa_addr->sa_family == AF_INET && !(i->ifa_flags & IFF_LOOPBACK)) {
      a = ((struct sockaddr_in*)i->ifa_addr)->sin_addr.s_addr;
      m = ((struct sockaddr_in*)i->ifa_netmask)->sin_addr.s_addr;
      break;
    }
  freeifaddrs(all);
#endif
  *(u32*)AT(ip) = ntohl(a);
  *(u32*)AT(mask) = ntohl(m);
  return a != 0;
}
void Z_envZ_ramp_random(ENV, u32 p, u32 n) {
#ifdef __SWITCH__
  randomGet(AT(p), n);
#else
  if (getrandom(AT(p), n, 0) < 0) note("numeri a caso: errore");
#endif
}

/* ---- la pagina web per il telefono: file dentro Ramp.nro ---- */

static FILE* web_file(u32 p, u32 n) {
  char path[96];
  snprintf(path, sizeof path, BASE "web%.*s", (int)(n > 64 ? 64 : n), (char*)AT(p));
  return fopen(path, "rb");
}
u32 Z_envZ_ramp_file_size(ENV, u32 p, u32 n) {
  FILE* f = web_file(p, n);
  if (!f) return -1;
  fseek(f, 0, SEEK_END);
  long size = ftell(f);
  fclose(f);
  return size;
}
void Z_envZ_ramp_file_read(ENV, u32 p, u32 n, u32 to, u32 size) {
  FILE* f = web_file(p, n);
  if (!f) return;
  if (fread(AT(to), 1, size, f) != size) note("file della pagina web incompleto");
  fclose(f);
}

/* ---- prove su Linux: comandi a tempo e fotografie ----
 * RAMP_PROVA="2 pad 16;2.2 pad 0;4 foto a.ppm;6 tocca 640 360;9 fine"; RAMP_PASSO=0.0166 per un tempo sempre uguale;
 * RAMP_SVELTA=1 disegna solo i fotogrammi da fotografare. */
#ifndef __SWITCH__
static void photo(const char* path) {
  u8* px = malloc(cw * ch * 4);
  glBindFramebuffer(GL_READ_FRAMEBUFFER, canvas);
  glBindFramebuffer(GL_DRAW_FRAMEBUFFER, flat);
  glDisable(GL_SCISSOR_TEST);
  glBlitFramebuffer(0, 0, cw, ch, 0, 0, cw, ch, GL_COLOR_BUFFER_BIT, GL_NEAREST);
  glBindFramebuffer(GL_READ_FRAMEBUFFER, flat);
  glReadPixels(0, 0, cw, ch, GL_RGBA, GL_UNSIGNED_BYTE, px);
  glBindFramebuffer(GL_FRAMEBUFFER, canvas);
  FILE* f = fopen(path, "wb");
  if (f) {
    fprintf(f, "P6 %d %d 255\n", cw, ch);
    for (int y = ch - 1; y >= 0; y--) for (int x = 0; x < cw; x++) fwrite(px + (y * cw + x) * 4, 1, 3, f);
    fclose(f);
  }
  free(px);
  printf("%s %dx%d errore gl %x, memoria %u MB, fotogrammi %u, suoni accesi", path, cw, ch, glGetError(), game.w2c_memory.size >> 20, frames);
  for (int i = 0; i < snd_count; i++) if (snd[i].channel >= 0) printf(" %s(%d)", snd[i].name, Mix_Volume(snd[i].channel, -1));
  printf("\n");
  fflush(stdout);
}
static void run_script(void) {
  static const char* s;
  static bool ready; /* il fotogramma appena finito è stato disegnato */
  ready = !blind;
  blind = getenv("RAMP_SVELTA") && frames > 3;
  static double zero;
  if (!zero) { zero = Z_envZ_now(NULL); s = getenv("RAMP_PROVA"); }
  while (s && *s) {
    double t;
    char what[16], arg[80] = "";
    if (sscanf(s, "%lf %15[a-z] %79[^;]", &t, what, arg) < 2 || Z_envZ_now(NULL) - zero < t) return;
    if (!strcmp(what, "foto") && !ready) { blind = 0; return; } /* si fotografa il prossimo */
    float x = 0, y = 0;
    sscanf(arg, "%f %f", &x, &y);
    if (!strcmp(what, "pad")) script_pad = x;
    if (!strcmp(what, "foto")) photo(arg);
    if (!strcmp(what, "scala")) Z_envZ_ramp_scale(NULL, x);
    if (!strcmp(what, "tocca")) { Z_rampZ_touch(&game, 0, 1, x, y); Z_rampZ_touch(&game, 2, 1, x, y); }
    if (!strcmp(what, "fine")) quit = true;
    s = strchr(s, ';');
    if (s) s++;
    if (!strcmp(what, "pad")) return; /* il gioco deve vederlo almeno per un fotogramma */
  }
}
#endif

/* ---- avvio ---- */

static void finger(SDL_TouchFingerEvent* e, u32 phase) { Z_rampZ_touch(&game, phase, (u32)e->fingerId, e->x * cw, e->y * ch); }

static int run(void) {
  SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_ES);
  SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, 3);
  SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, 0);
  SDL_GL_SetAttribute(SDL_GL_RED_SIZE, 8);
  SDL_GL_SetAttribute(SDL_GL_GREEN_SIZE, 8);
  SDL_GL_SetAttribute(SDL_GL_BLUE_SIZE, 8);
  SDL_GL_SetAttribute(SDL_GL_ALPHA_SIZE, 8);
  SDL_GL_SetAttribute(SDL_GL_DOUBLEBUFFER, 1);
  window = SDL_CreateWindow("Ramp!", SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, W, H, SDL_WINDOW_OPENGL | SDL_WINDOW_SHOWN);
  SDL_GLContext gl = window ? SDL_GL_CreateContext(window) : NULL;
  if (!gl) { note("schermo: %s", SDL_GetError()); return 1; }
  SDL_GL_SetSwapInterval(1);
  make_canvas();
  snd_on = !Mix_OpenAudio(48000, AUDIO_S16SYS, 2, 1024);
  if (snd_on) Mix_AllocateChannels(32);
  else note("audio: %s", Mix_GetError());

  static struct Z_env_instance_t env;
  wasm_rt_init();
  Z_ramp_init_module();
  Z_ramp_instantiate(&game, &env);
  Z_rampZ_main(&game, 0, 0);
  while (!quit) {
    SDL_Event e;
    while (SDL_PollEvent(&e)) switch (e.type) {
      case SDL_QUIT: quit = true; break;
      case SDL_FINGERDOWN: finger(&e.tfinger, 0); break;
      case SDL_FINGERMOTION: finger(&e.tfinger, 1); break;
      case SDL_FINGERUP: finger(&e.tfinger, 2); break;
    }
#ifdef __SWITCH__
    static AppletFocusState seen = AppletFocusState_InFocus;
    if (!appletMainLoop()) break;
    AppletFocusState focus = appletGetFocusState();
    if (focus != seen) { seen = focus; Z_rampZ_focus(&game, focus == AppletFocusState_InFocus); }
#endif
    Z_rampZ_frame(&game);
    snd_update();
#ifndef __SWITCH__
    run_script();
#endif
    show();
    frames++;
    if (next_w != cw || next_h != ch) { cw = next_w; ch = next_h; make_canvas(); Z_rampZ_resize(&game, cw, ch); }
  }
  if (snd_on) { Mix_HaltChannel(-1); Mix_CloseAudio(); }
  SDL_GL_DeleteContext(gl);
  SDL_DestroyWindow(window);
  return 0;
}

int main(int argc, char** argv) {
#ifdef __SWITCH__
  romfsInit();
  socketInitializeDefault();
  nifmInitialize(NifmServiceType_User);
  padConfigureInput(1, HidNpadStyleSet_NpadStandard);
  padInitializeDefault(&pad);
#else
  const char* s = getenv("RAMP_PASSO");
  if (s) step = atof(s);
#endif
  int r = 1;
  if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO)) note("SDL: %s", SDL_GetError());
  else r = run();
  SDL_Quit();
#ifdef __SWITCH__
  nifmExit();
  socketExit();
  romfsExit();
#endif
  return r;
}
