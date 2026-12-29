# Divide in più file il C prodotto da wasm2c, per compilarli insieme: 800 mila righe in un colpo solo sono troppe.
# Uso: awk -v dir=gen -v parti=9 -f dividi.awk gen/ramp.c
BEGIN {
	testa = dir "/comune.h"; base = dir "/parte0.c"
	for (i = 0; i < parti; i++) print "#include \"comune.h\"" > (dir "/parte" i ".c")
	dove = "testa"; n = 1
}
# questa istruzione serve solo a chi non si fida del programma tradotto, e rallenta ogni lettura
/^#define wasm_asm __asm__/ { print "#define wasm_asm(...)" > testa; next }
/^static bool s_module_initialized/ { print > base; next }
/^static u32 func_types\[/ { sub(/^static /, ""); print > base; print "extern " $0 > testa; next }
/^static void init_func_types/ { dove = "tipi" }
/^static void init_globals/ { dove = "base" }
dove == "tipi" { print > base; if ($0 == "}") dove = "nomi"; next }
# le funzioni si chiamano fra loro da un file all'altro
dove == "nomi" { sub(/^static /, ""); print > testa; next }
# anche quelle con un elenco di parametri che va a capo
dove == "base" && /^static [a-z0-9]+ w2c_.*\(Z_ramp_instance_t\* instance/ { sub(/^static /, ""); dove = "funzione" }
dove == "funzione" {
	print > (dir "/parte" n ".c"); conta++
	if ($0 == "}") { dove = "base"; if (conta > 100000) { conta = 0; n = n % (parti - 1) + 1 } }
	next
}
dove == "base" { print > base; next }
{ print > testa }
