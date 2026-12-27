//! Le mappe dei quadri dopo il primo. Le misure sono in unità di gioco, col terreno a quota 0 e il bordo sinistro a 0: il
//! personaggio è largo 6 e alto 8, salta fino a 12,5, in piano scavalca una trentina di unità da fermo e il doppio di corsa.
//! I comandi sono spiegati da `build` in stage.rs:
//!   ground/p/wall x0 x1 ...   terreno, piattaforma, muro       lift x0 x1 quota modello movimento
//!   foe modello x quota larghezza altezza movimento            crate x quota ritardo
//!   gate modello x quota larghezza altezza oggetto "frase"     (`game`: si apre col minigioco)
//!   until oggetto x                                            quell'oggetto serve solo prima di x
//! Movimenti: walk x velocità fase, fly dx dy periodo fase, hop altezza periodo fase, swing lunghezza gradi periodo fase,
//! slide dx dy periodo fase, line vx vy ogni distanza fase.
pub struct Map { pub title: &'static str, pub map: &'static str }

pub const MAPS: [Map; 10] = [
	Map { title: "Alice's Adventures in Wonderland", map: r#"
size 330 64
start 14 0
back 4 0
needs key flamingo
junk coin barrel grog umbrella bomb
game roses
ground -6 96 0
ground 124 216 0
ground 244 336 0
water 96 124 -5
npc cheshire 24 0 "Welcome to Wonderland! We're all mad here. The little door wants a golden key: catch the crates."
p 32 48 9
p 54 68 18
p 70 82 9
crate 40 9 2
crate 61 18 4
crate 76 9 7
foe card 46 0 4 8 walk 70 7 0
foe teapot 44 28 6 4 fly 16 3 7 0
diamond Green 36 12
diamond Green 44 12
diamond Blue 58 21
diamond Yellow 64 21
gate littledoor 90 0 5 14 key "The little door is locked. You need the GOLDEN KEY: select it and press FIRE."
wall 87.5 92.5 14 64
lift 102 112 0 saucer slide 8 0 6 0
foe hop_frog 113 -5 4 4 hop 15 4 0
diamond Red 110 11
crate 130 0 4
npc cardpainter 199 0 "We planted white roses by mistake! Paint them ALL red. Every rose you touch changes its neighbours too."
panel rose 0 138 0 "Press DOWN to paint this rose and its neighbours."
panel rose 1 150 0 "Press DOWN to paint this rose and its neighbours."
panel rose 2 162 0 "Press DOWN to paint this rose and its neighbours."
panel rose 3 174 0 "Press DOWN to paint this rose and its neighbours."
panel rose 4 186 0 "Press DOWN to paint this rose and its neighbours."
p 146 162 11
p 166 182 20
diamond Blue 150 14
diamond Blue 158 14
diamond Red 174 23
foe teapot 156 32 6 4 fly 18 3 8 2
gate hedge 208 0 6 14 game "The hedge opens only when every rose is red."
wall 205 211 14 64
foe teapot 230 6 6 4 hop 14 5 1
diamond Yellow 230 14
p 252 266 9
p 272 288 17
crate 259 9 3
crate 280 17 6
foe hedgehog 248 0 4 4 walk 284 13 0
foe card 282 0 4 8 walk 250 6 4
diamond Green 256 12
diamond Red 276 20
diamond Red 284 20
gate queen 304 0 6 14 flamingo "Off with their heads! Only who plays croquet with a FLAMINGO MALLET may pass."
wall 301 307 14 64
door 322 0
deco bigmushroom 18 0 6 1.4
deco bigmushroom 132 0 6 1
deco teatable 262 0 6 1
deco whiterabbit 316 0 3.5 1
deco alice 272 0 5 1
place 90 0 "Little door"
place 160 0 "White roses"
place 296 0 "Queen of Hearts"
"# },
	Map { title: "Peter Pan and Wendy", map: r#"
size 370 66
start 14 0
back 4 0
needs dust clock
until dust 192
junk rock coin barrel umbrella goldfish
ground -6 82 0
ground 192 256 0
ground 280 376 0
water 82 192 -5
water 256 280 -5
npc wendy 24 0 "Neverland is beyond the lagoon. With FAIRY DUST you can fly: use it here, then hold UP. It lasts 12 seconds!"
p 30 44 9
p 50 64 18
crate 37 9 2
crate 57 18 4
crate 72 0 7
foe pirate 40 0 4 8 walk 66 7 0
foe seagull 52 30 5 4 fly 18 3 6 0
diamond Green 34 12
diamond Blue 57 27
diamond Yellow 104 14
diamond Red 124 22
diamond Yellow 144 12
diamond Red 164 22
foe seagull 112 16 5 4 fly 6 8 5 0
foe seagull 152 14 5 4 fly 7 9 6 2
foe crocodile 134 -5 12 5 slide 26 0 9 0
deco mermaidrock 176 -6 5 1
p 204 218 9
p 226 242 18
crate 211 9 3
crate 234 18 5
foe pirate 216 0 4 8 walk 246 8 0
foe cannonball 252 5 3 3 line -20 0 4 34 0
diamond Green 208 12
diamond Red 230 21
diamond Red 238 21
lift 260 270 0 rowboat slide 6 0 5 0
p 290 304 10
p 310 324 20
ladder 307 0 10
crate 317 20 4
crate 297 10 8
foe pirate 286 0 4 8 walk 320 9 0
foe hookrope 300 24 4 4 swing 12 60 4 0
diamond Yellow 294 13
diamond Blue 314 23
gate hook 340 0 6 14 clock "Captain Hook fears only the crocodile that swallowed an ALARM CLOCK. Tick, tock..."
wall 337 343 14 66
door 360 0
deco palm 20 0 6 1.2
deco palm 246 0 6 1
deco mast 300 0 8 1
deco lostboys 212 0 5 1
deco peterpan 222 0 5 1
place 74 0 "The lagoon"
place 200 0 "Neverland"
place 332 0 "Captain Hook"
"# },
	Map { title: "The Wonderful Wizard of Oz", map: r#"
size 350 74
start 14 0
back 4 0
needs oilcan bucket
junk corn coin bomb umbrella barrel
ground -6 112 0
ground 156 246 0
ground 270 356 0
water 112 156 -5
water 246 270 -5
npc scarecrowoz 24 0 "Follow the yellow brick road! But the Tin Woodman is rusted stiff: an OIL CAN would help him move."
p 34 48 9
p 54 70 18
crate 41 9 2
crate 62 18 4
crate 78 0 7
foe crow 50 28 5 4 fly 18 4 6 0
foe apple 84 12 3 3 line -16 0 3.5 52 0
diamond Green 38 12
diamond Green 45 12
diamond Blue 60 21
deco appletree 90 0 4 1
gate tinman 100 0 6 14 oilcan "Creak... The Tin Woodman is rusted! Give him some oil from the OIL CAN."
wall 97 103 14 74
wind 114 128 -8 34 17 tornado
p 134 152 30
diamond Red 121 20
diamond Red 138 33
diamond Red 148 33
foe monkey 143 44 5 5 fly 10 3 6 0
p 166 180 9
p 188 204 18
p 212 226 9
crate 173 9 3
crate 196 18 5
crate 236 0 8
foe winkie 162 0 4 8 walk 206 8 0
foe winkie 240 0 4 8 walk 210 7 2
foe monkey 196 32 5 5 fly 20 5 7 1
diamond Yellow 170 12
diamond Blue 192 21
diamond Yellow 216 12
lift 250 260 2 hotairbasket slide 6 0 5 0
foe monkey 258 18 5 5 fly 8 6 5 0
p 278 292 9
crate 285 9 5
foe winkie 276 0 4 8 walk 296 7 0
diamond Red 288 12
gate witch 316 0 6 14 bucket "I'll get you! ... but keep that BUCKET OF WATER away from me, or I'll melt!"
wall 313 319 14 74
door 338 0
deco poppies 60 0 6 1.2
deco poppies 176 0 6 1.4
deco cornfield 30 0 7 1
deco lion 230 0 4 1
deco dorothy 222 0 4 1
place 92 0 "Tin Woodman"
place 162 0 "Winkie country"
place 306 0 "Wicked Witch"
"# },
	Map { title: "The Adventures of Pinocchio", map: r#"
size 350 64
start 14 0
back 4 0
needs coin pepper
junk rock barrel corn goldfish umbrella
game cups
ground -6 126 0
ground 126 206 0
ground 262 356 0
water 206 262 -5
npc cricket 24 0 "I am the Talking Cricket. Fire-Eater wants a GOLD COIN to let you through his puppet theatre."
p 32 46 9
p 52 66 18
crate 39 9 2
crate 59 18 4
crate 74 0 7
foe gendarme 44 0 4 8 walk 74 8 0
foe puppet 48 24 4 6 swing 14 50 4.5 0
diamond Green 36 12
diamond Green 43 12
diamond Blue 56 21
diamond Yellow 63 21
gate fireeater 94 0 7 14 coin "I am Fire-Eater! Pay a GOLD COIN and enter my theatre. Or be firewood!"
wall 90.5 97.5 14 64
foe donkey 112 0 5 6 hop 9 3 0
diamond Red 112 16
npc fox 130 0 "Watch the coin under the cup, my friend! Find it when the cups stop, and we'll let you pass."
panel cup 0 142 0 "Press DOWN to choose this cup, when they stop."
panel cup 1 156 0 "Press DOWN to choose this cup, when they stop."
panel cup 2 170 0 "Press DOWN to choose this cup, when they stop."
npc cat 180 0 "...my friend!"
gate toylandgate 194 0 6 14 game "The Fox and the Cat keep this gate shut: win their game of cups."
wall 191 197 14 64
lift 212 222 0 raft slide 8 0 6 0
lift 238 248 3 raft slide 8 0 7 2
foe fish 230 -8 5 5 hop 19 4 0
foe fish 256 -8 5 5 hop 17 5 2
diamond Red 230 14
p 270 284 10
p 290 304 19
crate 277 10 3
crate 297 19 5
crate 310 0 8
foe donkey 288 0 5 6 walk 268 9 0
foe puppet 292 30 4 6 swing 12 55 4 1
diamond Green 274 13
diamond Blue 294 22
diamond Red 300 22
gate whale 322 0 8 14 pepper "The great Whale keeps its mouth shut. A lot of PEPPER would make it sneeze!"
wall 318 326 14 64
door 342 0
deco workbench 16 0 6 1
deco puppettheatre 106 0 8 1
deco pinocchio 118 0 5 1
deco toytree 212 -6 9 1
deco bigfish 246 -8 9 1
place 84 0 "Fire-Eater"
place 136 0 "Fox and Cat"
place 312 0 "The Whale"
"# },
	Map { title: "The Jungle Book", map: r#"
size 360 70
start 14 0
back 4 0
needs banana torch
junk rock coin barrel bomb umbrella
game echo
ground -6 102 0
ground 154 238 0
ground 238 366 0
water 102 154 -5
npc bear 24 0 "Good hunting, man-cub! The Monkey-People block the way. They would leave for some BANANAS."
p 32 46 9
p 52 68 19
crate 39 9 2
crate 60 19 4
crate 76 0 7
foe snake 44 0 6 3 walk 73 9 0
foe bat 50 29 5 4 fly 18 4 6 0
diamond Green 36 12
diamond Green 43 12
diamond Blue 56 22
diamond Yellow 64 22
gate monkeys 94 0 7 14 banana "We are the Monkey-People! Nobody passes... unless he brings BANANAS."
wall 90.5 97.5 14 70
lift 108 118 0 log slide 7 0 5 0
lift 132 142 2 log slide 8 0 6 1
foe crocodile2 125 -6 6 6 hop 11 4 0
foe bat 134 14 5 4 fly 14 4 6 2
diamond Red 128 13
npc drummer 160 0 "The old temple opens to who repeats the song of the drums. Listen, then play the same notes."
panel drum 0 172 0 "Press DOWN to play this drum."
panel drum 1 184 0 "Press DOWN to play this drum."
panel drum 2 196 0 "Press DOWN to play this drum."
panel drum 3 208 0 "Press DOWN to play this drum."
gate templedoor 226 0 7 14 game "The stone door listens to the drums. Repeat their song without mistakes."
wall 222.5 229.5 14 70
p 240 254 9
p 260 276 18
p 282 296 9
crate 247 9 3
crate 268 18 5
crate 289 9 8
foe snake 244 0 6 3 walk 298 10 0
foe coconut 268 40 3 3 line 0 -16 2.6 20 0
foe monkeyfoe 276 28 5 5 fly 14 3 5 0
foe wolf 298 0 6 5 walk 252 7 3
diamond Yellow 244 12
diamond Red 264 21
diamond Red 272 21
diamond Blue 286 12
gate tiger 320 0 8 14 torch "Shere Khan fears nothing but the RED FLOWER, which men call fire."
wall 316 324 14 70
door 346 0
deco vines 84 0 6 1
deco vines 300 0 6 1.2
deco ruins 214 0 7 1
deco elephant 256 0 9 1
deco mowgli 272 0 5 1
place 84 0 "Monkey-People"
place 190 0 "The drums"
place 310 0 "Shere Khan"
"# },
	Map { title: "The Wind in the Willows", map: r#"
size 440 64
start 14 0
back 4 0
needs bonnet cudgel
junk coin barrel umbrella goldfish rock
game car
ground -6 40 0
ground 66 330 0
ground 330 446 0
water 40 66 -5
npc rat 24 0 "Toad is in trouble again! To get past the jailer, dress up with a WASHERWOMAN'S BONNET."
lift 44 54 0 boat slide 8 0 5 0
foe pike 57 -7 4 5 hop 15 4 1
diamond Blue 53 12
p 72 86 9
p 92 106 18
crate 79 9 2
crate 99 18 4
crate 112 0 7
foe weasel 74 0 5 6 walk 106 9 0
foe owl 98 28 5 5 fly 18 4 7 0
diamond Green 76 12
diamond Green 83 12
diamond Yellow 96 21
gate jailer 126 0 6 14 bonnet "Halt! Nobody leaves the prison. Except the washerwoman, of course... in her BONNET."
wall 123 129 14 64
npc toad 138 0 "Poop-poop! Take my motor car and drive to the end of the road. Jump over everything!"
ride car 148 0 316 0
hurdle barrow 184 0 5 4
hurdle sheep 222 0 5 4 hop 1 1.2 0
hurdle barrow 256 0 5 4
hurdle sheep 288 0 5 4 hop 1 1.4 0
diamond Yellow 184 12
diamond Red 222 12
diamond Yellow 256 12
diamond Red 288 12
gate tollgate 304 0 5 14 game "The toll gate opens only for motor cars. Go back and take Toad's!"
wall 301.5 306.5 14 64
p 334 348 9
p 354 370 18
p 376 388 9
crate 341 9 3
crate 362 18 5
crate 382 9 8
foe stoat 336 0 5 6 walk 384 11 0
foe stoat 382 0 5 6 walk 350 7 3
foe owl 360 30 5 5 fly 20 3 6 1
diamond Blue 338 12
diamond Red 358 21
diamond Red 366 21
gate weasels 404 0 7 14 cudgel "The weasels have taken Toad Hall! Only a good CUDGEL will drive them out."
wall 400.5 407.5 14 64
door 428 0
deco willow 28 0 7 1.2
deco willow 116 0 8 1
deco mole 334 0 4 1
deco willow 326 0 9 1
place 118 0 "The jailer"
place 140 0 "Motor car"
place 396 0 "Toad Hall"
"# },
	Map { title: "The Tale of Peter Rabbit", map: r#"
size 340 60
start 14 0
back 4 0
needs goldfish jacket
junk corn coin barrel umbrella bomb
game statues
ground -6 100 0
ground 124 346 0
water 100 124 -5
npc motherrabbit 24 0 "Don't go into Mr. McGregor's garden! ... If you must, bring a GOLDFISH for his white cat."
p 32 46 9
p 52 66 18
crate 39 9 2
crate 59 18 4
crate 74 0 7
foe wheelbarrow 44 0 6 5 walk 70 9 0
foe sparrow 48 28 5 4 fly 17 4 6 0
diamond Green 36 12
diamond Green 43 12
diamond Blue 56 21
diamond Yellow 63 21
gate whitecat 90 0 6 14 goldfish "The white cat stares at you, and her tail twitches. She would rather have a GOLDFISH."
wall 87 93 14 60
foe hop_frog 112 -5 4 4 hop 15 3.6 0
diamond Red 112 15
npc mouse 132 0 "Psst! Mr. McGregor is hoeing his cabbages. Stop when he turns round, run when he works!"
watch 146 214 180 0 gardener
deco cabbages 154 0 -3.6 1
deco cabbages 170 0 -3.6 1
deco cabbages 194 0 -3.6 1
deco cabbages 208 0 -3.6 1
diamond Yellow 158 3
diamond Red 180 3
diamond Yellow 202 3
p 226 240 9
p 246 262 18
p 268 282 9
crate 233 9 3
crate 254 18 5
crate 275 9 8
foe flowerpot 254 38 4 4 line 0 -15 2.8 18 0
foe wheelbarrow 226 0 6 5 walk 278 11 0
foe rake 286 0 3 9 hop 0.01 3 0
foe sparrow 256 30 5 4 fly 20 3 5 1
diamond Blue 230 12
diamond Red 250 21
diamond Red 258 21
gate scarecrow 304 0 6 14 jacket "The scarecrow wears your shoes and waits for the BLUE JACKET with brass buttons."
wall 301 307 14 60
door 326 0
deco firtree 14 0 7 1
deco carrots 60 0 4 1.2
deco carrots 246 0 4 1.2
deco wateringcan 220 0 4 1
deco peterrabbit 317 0 4 1
deco fence 282 0 6 1
place 80 0 "White cat"
place 136 0 "Mr. McGregor"
place 294 0 "The scarecrow"
"# },
	Map { title: "Jules Verne Adventures", map: r#"
size 500 96
start 14 0
back 4 0
needs harpoon powder
junk coin barrel goldfish umbrella rock
game cannon
ground -6 168 0
ground 168 262 0
ground 366 506 0
water 262 366 -5
zone -6 166 -20 96 0.4 0.8
zone 330 506 -20 96 0.4 0.8
npc nemo 24 0 "Welcome under the sea. A giant squid grips the Nautilus: only a HARPOON will free it."
p 34 48 12
p 56 72 24
p 82 96 14
crate 41 12 2
crate 64 24 4
crate 89 14 7
foe jellyfish 50 8 5 6 hop 22 6 0
foe jellyfish 77 8 5 6 hop 26 7 2
foe shark 60 36 9 4 fly 24 4 8 0
foe crab 44 0 5 3 walk 96 9 0
foe jellyfish 112 6 5 6 hop 24 6 3
foe shark 118 22 9 4 fly 14 5 7 3
diamond Green 38 15
diamond Blue 60 27
diamond Yellow 68 27
diamond Green 86 17
diamond Red 77 38
gate squid 144 0 9 18 harpoon "The giant squid holds the hatch with all its arms. Use the HARPOON!"
wall 139.5 148.5 18 96
wall 164 169 20 96
npc barbicane 180 0 "Columbiad ready! Load it with GUNPOWDER, climb in and shoot yourself to the Moon."
p 190 204 10
crate 197 10 3
crate 212 0 6
crate 184 0 9
foe gunner 188 0 4 8 walk 209 8 0
diamond Yellow 197 19
helper powderkeg 228 0 5 5 powder "The great cannon is empty: it needs GUNPOWDER."
cannon 248 0 330 52 376 0
stop 262 268 -5 38
diamond Red 280 38
diamond Red 296 48
diamond Red 312 52
p 388 402 12
p 412 428 24
p 438 452 12
crate 420 24 5
foe selenite 384 0 4 7 walk 440 8 0
foe selenite 450 0 4 7 hop 10 3 1
foe meteor 436 54 4 4 line -14 -14 3.5 56 0
foe meteor 408 58 4 4 line -12 -16 4.5 60 2
diamond Blue 395 15
diamond Red 416 27
diamond Red 424 27
diamond Blue 445 15
door 486 0
deco seaweed 30 0 5 1.2
deco seaweed 100 0 5 1.4
deco coral 74 0 6 1.2
deco nautilus 124 24 14 1
deco seaweed 128 0 5 1
deco moonrock 400 0 6 1.2
deco moonrock 462 0 6 1
deco shell 374 0 5 1
place 134 0 "Giant squid"
place 174 0 "Columbiad"
place 376 0 "The Moon"
"# },
	Map { title: "The Wonderful Adventures of Nils", map: r#"
size 470 72
start 14 0
back 4 0
needs corn flute
junk coin barrel rock umbrella bomb
game goose
ground -6 104 0
ground 270 476 0
water 104 270 -5
npc akka 24 0 "The white goose will carry you north with Akka's flock. But first she wants some CORN."
p 32 46 9
p 52 66 18
crate 39 9 2
crate 59 18 4
crate 74 0 7
foe fox 42 0 7 5 walk 65 11 0
foe crow 50 28 5 4 fly 17 4 6 0
diamond Green 36 12
diamond Green 43 12
diamond Blue 56 21
diamond Yellow 63 21
helper trough 84 0 5 4 corn "The white goose is hungry. Give her some CORN and she will fly with you."
ride goose 98 0 282 0
hurdle steeple 134 0 6 17
hurdle eagle 160 24 7 5 fly 4 12 5 0
hurdle steeple 186 0 6 13
hurdle stormcloud 208 27 12 8 slide 0 10 5 0
hurdle eagle 232 14 7 5 fly 5 10 4 1
hurdle steeple 254 0 6 15
diamond Yellow 134 25
diamond Red 172 14
diamond Yellow 196 24
diamond Red 220 14
diamond Yellow 254 24
p 296 310 9
p 316 332 18
p 338 352 9
crate 303 9 3
crate 324 18 5
crate 345 9 8
foe fox 294 0 7 5 walk 354 12 0
foe crow 324 30 5 4 fly 20 4 6 1
foe icicle 334 40 3 5 line 0 -18 3 16 0
diamond Blue 300 12
diamond Red 320 21
diamond Red 328 21
gate rats 374 0 7 14 flute "Hundreds of black rats guard Glimminge Castle. They would follow the magic PIPE."
wall 370.5 377.5 14 72
p 392 406 10
foe fox 388 0 7 5 walk 430 13 0
foe icicle 420 24 3 5 line 0 -18 2.6 18 1
diamond Yellow 399 13
door 456 0
deco birch 20 0 6 1.2
deco farmhouse 60 0 12 1
deco nils 91 0 4 1
deco birch 292 0 7 1
deco birch 364 0 7 1.2
deco castle 410 0 14 1
place 76 0 "White goose"
place 284 0 "Lapland"
place 364 0 "Black rats"
"# },
	Map { title: "Little Nemo in Slumberland", map: r#"
size 420 84
start 14 0
back 4 0
needs umbrella sceptre
until umbrella 206
junk coin barrel goldfish rock bomb
ground -6 100 0
ground 206 270 0
ground 296 426 0
water 100 206 -5
water 270 296 -5
npc flip 24 0 "Wake up! ... No, not yet. Open an UMBRELLA over the abyss of clouds: the wind will carry you."
spring bigcap 44 0 24
p 52 66 20
p 72 86 28
crate 59 20 2
crate 79 28 5
crate 34 0 8
foe clown 54 0 4 8 walk 86 8 0
foe raspberry 68 48 5 5 line 0 -15 3 26 0
diamond Blue 44 24
diamond Green 56 23
diamond Yellow 75 31
diamond Yellow 83 31
wind 108 124 -8 36 15 stars umbrella
wind 142 158 -8 40 15 stars umbrella
wind 176 192 -8 36 15 stars umbrella
diamond Red 116 26
diamond Red 150 30
diamond Red 184 26
foe starfish 133 24 5 5 fly 3 10 5 0
foe starfish 167 22 5 5 fly 3 11 6 2
p 214 228 9
p 234 250 18
crate 221 9 3
crate 242 18 5
crate 260 0 8
foe clown 228 0 4 8 walk 262 9 0
foe raspberry 232 40 5 5 line 0 -16 2.8 20 0
diamond Green 218 12
diamond Blue 238 21
diamond Blue 246 21
lift 274 284 0 walkingbed slide 8 0 5 0
foe raspberry 292 40 5 5 line 0 -18 3.2 48 1
spring bigcap 306 0 24
p 316 330 22
p 338 352 30
crate 323 22 4
crate 345 30 7
foe house 314 0 6 10 walk 348 6 0
diamond Red 306 24
diamond Yellow 320 25
diamond Yellow 342 33
gate dragon 370 0 8 14 sceptre "The dragon guards the palace of King Morpheus. Show it the STAR SCEPTRE."
wall 366 374 14 84
door 400 0
deco moonsmile 60 42 40 1
deco candyarch 210 0 7 1
deco palace 392 0 12 1
deco littlenemo 385 0 4 1
deco bigmushroom 24 0 7 1.3
deco bigmushroom 254 0 7 1
place 92 0 "Abyss of clouds"
place 212 0 "Slumberland"
place 360 0 "The dragon"
"# },
];
