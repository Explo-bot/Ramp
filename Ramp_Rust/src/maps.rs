//! Le mappe dei quadri dopo il primo. Le misure sono in unità di gioco, col terreno a quota 0 e il bordo sinistro a 0: il
//! personaggio è largo 6 e alto 8, salta fino a 12,5, in piano scavalca una trentina di unità da fermo e il doppio di corsa.
//! Ogni quadro si sale: si parte in basso a sinistra e la porta è in alto a destra. Lungo la strada un minigioco apre la gabbia
//! con l'oggetto che serve per l'ultimo varco. I comandi sono spiegati da `build` in stage.rs:
//!   ground x0 x1 quota [spessore]   p x0 x1 quota   wall x0 x1 y0 y1   ramp x0 quota0 x1 quota1
//!   lift x0 x1 quota modello movimento      ladder x quota0 quota1     spring modello x quota forza
//!   foe modello x quota larghezza altezza movimento            crate x quota ritardo
//!   gate modello x quota larghezza altezza oggetto "frase"     (`game`: si apre col minigioco)
//!   find oggetto x quota        posato lì                      prize oggetto x quota "frase"    in gabbia fino alla vittoria
//!   via x quota, play x quota, cross oggetto x quota           la strada, per il giocatore automatico delle prove
//! Movimenti: walk x velocità fase [dislivello], fly dx dy periodo fase, hop altezza periodo fase, swing lunghezza gradi periodo fase,
//! slide dx dy periodo fase, line vx vy ogni distanza fase.
pub struct Map { pub title: &'static str, pub map: &'static str }

/// La mappa di un quadro. Provando, si può leggere da un file senza ricompilare: MAPPE è la copia di questo sorgente.
pub fn map(n: usize) -> &'static str {
	#[cfg(debug_assertions)]
	if let Ok(f) = std::env::var("MAPPE") { let s: &'static str = Box::leak(std::fs::read_to_string(f).unwrap().into_boxed_str()); return s.split("map: r#\"").nth(n).unwrap().split("\"#").next().unwrap(); }
	MAPS[n - 1].map
}
pub const MAPS: [Map; 10] = [
	Map { title: "Alice's Adventures in Wonderland", map: r#"
size 214 118
start 14 0
back 4 0
needs key flamingo
junk coin barrel grog umbrella bomb
game roses
ground -6 78 0
ground 78 172 30 56
ground 172 220 0
npc cheshire 24 0 "Welcome to Wonderland! The way out is up, at the very top. Climb: the GOLDEN KEY is on a high shelf."
p 34 50 10
p 56 70 20
p 32 46 30
p 8 26 40
via 42 10
via 62 20
via 40 30
find key 14 40
crate 63 20 3
foe card 46 0 4 8 walk 70 7 0
foe teapot 52 40 6 4 fly 12 3 7 0
diamond Green 38 13
diamond Green 46 13
diamond Blue 60 23
diamond Yellow 66 23
diamond Red 36 33
via 62 20
gate littledoor 91 30 5 14 key "The little door is locked. You need the GOLDEN KEY: select it and press FIRE."
wall 88.5 93.5 44 66
npc cardpainter 99 30 "We planted white roses by mistake! Paint them ALL red and the cage opens. Every rose changes its neighbours too."
panel rose 0 108 30 "Press DOWN to paint this rose and its neighbours."
panel rose 1 119 30 "Press DOWN to paint this rose and its neighbours."
panel rose 2 130 30 "Press DOWN to paint this rose and its neighbours."
panel rose 3 141 30 "Press DOWN to paint this rose and its neighbours."
panel rose 4 152 30 "Press DOWN to paint this rose and its neighbours."
play 130 30
prize flamingo 164 30 "The gardeners will open the cage when all five roses are red."
spring bigcap 178 0 27
crate 202 0 6
foe hedgehog 188 0 4 4 walk 212 9 0
diamond Yellow 208 3
diamond Yellow 194 3
p 178 194 40
p 156 170 50
ramp 114 62 156 50
p 98 114 62
p 120 134 72
ramp 134 72 168 84
ground 168 220 84 18
via 186 40
via 163 50
via 106 62
via 127 72
foe hedgehog 118 60.86 4 4 walk 152 9 0 -9.72
foe teapot 182 57 6 4 fly 14 3 8 2
foe teapot 118 85 6 4 fly 16 3 7 1
diamond Blue 182 43
diamond Blue 190 43
diamond Red 163 53
diamond Green 102 65
diamond Red 127 75
diamond Red 150 81
gate queen 182 84 6 14 flamingo "Off with their heads! Only who plays croquet with a FLAMINGO MALLET may pass."
wall 179 185 98 118
door 204 84
deco bigmushroom 18 0 6 1.4
deco bigmushroom 72 0 6 1
deco teatable 208 0 6 1
deco alice 171 84 5 1
deco whiterabbit 193 84 3.5 1
place 82 30 "Little door"
place 124 30 "White roses"
place 172 84 "Queen of Hearts"
"# },
	Map { title: "Peter Pan and Wendy", map: r#"
size 206 116
start 14 0
back 4 0
needs dust clock
junk rock coin barrel umbrella goldfish
game fairy
ground -6 98 0
water 98 128 -5
ground 128 212 54 80
npc wendy 20 0 "Tinker Bell is teasing you! Catch her THREE times: she rests on the bellflowers, then darts away."
p 26 40 20
p 46 60 10
p 68 82 20
fairy 33 20
fairy 40 0
fairy 53 10
fairy 66 0
fairy 75 20
crate 53 10 3
foe pirate 34 0 4 8 walk 58 6 0
diamond Green 30 23
diamond Blue 37 23
diamond Yellow 71 23
diamond Yellow 79 23
play 53 0
prize dust 88 0 "Tinker Bell keeps the FAIRY DUST in here. Catch her three times!"
npc wendy 95 0 "Never Land is up there. Use the FAIRY DUST, then hold UP to fly. It lasts 12 seconds!"
via 92 0
cross dust 134 54
foe seagull 104 24 5 4 fly 8 6 5 0
foe seagull 116 44 5 4 fly 7 7 6 2
foe cannonball 126 34 3 3 line -20 0 4 34 0
diamond Red 106 16
diamond Yellow 114 30
diamond Red 122 46
p 146 160 64
p 118 136 74
ramp 136 74 164 86
ground 164 212 86 16
via 153 64
find clock 124 74
foe pirate 150 54 4 8 walk 200 8 0
foe hookrope 178 44 4 4 swing 10 50 4 0
foe seagull 140 94 5 4 fly 14 3 6 1
crate 196 54 6
diamond Green 150 67
diamond Blue 131 77
diamond Red 188 57
diamond Red 204 57
gate hook 178 86 6 14 clock "Captain Hook fears only the crocodile that swallowed an ALARM CLOCK. Tick, tock..."
wall 175 181 100 116
door 198 86
deco palm 14 0 6 1.2
deco palm 170 54 6 1
deco mermaidrock 112 -6 5 1
deco mast 186 54 8 0.6
deco lostboys 206 54 5 1
deco peterpan 167 86 5 1
place 88 0 "Fairy dust"
place 134 54 "Never Land"
place 170 86 "Captain Hook"
"# },
	Map { title: "The Wonderful Wizard of Oz", map: r#"
size 214 122
start 14 0
back 4 0
needs oilcan bucket
junk corn coin bomb umbrella barrel
game jugs
ground -6 112 0
ground 112 182 40 66
water 182 220 -5
npc scarecrowoz 22 0 "Follow the yellow brick road, up and up! The Tin Woodman is rusted stiff: find the OIL CAN."
ramp 32 0 58 10
p 58 72 10
p 38 52 20
p 10 28 30
via 65 10
via 45 20
find oilcan 16 30
crate 65 10 3
foe crow 42 40 5 4 fly 18 4 6 0
foe apple 76 13 3 3 line -16 0 3.5 40 0
diamond Green 62 13
diamond Green 69 13
diamond Blue 45 23
diamond Yellow 24 33
gate tinman 84 0 6 14 oilcan "Creak... The Tin Woodman is rusted! Give him some oil from the OIL CAN."
wall 81 87 14 56
wind 95 110 -8 46 17 tornado
diamond Red 102 18
diamond Red 102 32
npc scarecrowoz 117 40 "The Witch melts in water, but this bucket wants exactly 4 GALLONS. Fill, empty and pour the two jugs!"
panel jug 0 127 40 "The big jug holds 5 gallons. Press DOWN to fill it, or to empty it when it is full."
panel pour 2 137 40 "Press DOWN to pour from the big jug into the small one."
panel pour 3 147 40 "Press DOWN to pour from the small jug into the big one."
panel jug 1 157 40 "The small jug holds 3 gallons. Press DOWN to fill it, or to empty it when it is full."
play 137 40
prize bucket 171 40 "The cage opens when the big jug holds exactly 4 gallons."
p 188 204 50
p 162 178 60
ramp 122 72 162 60
p 106 122 72
p 128 142 82
ramp 142 82 172 92
ground 172 220 92 18
via 196 50
via 170 60
via 114 72
via 135 82
foe winkie 126 70.8 4 8 walk 156 8 0 -9
foe monkey 86 82 5 5 fly 12 5 6 0
foe monkey 116 94 5 5 fly 16 5 7 1
diamond Yellow 192 53
diamond Yellow 200 53
diamond Blue 170 63
diamond Green 110 75
diamond Red 135 85
diamond Red 158 90
crate 196 50 7
gate witch 186 92 6 14 bucket "I'll get you! ... but keep that BUCKET OF WATER away from me, or I'll melt!"
wall 183 189 106 122
door 206 92
deco appletree 88 0 6 1
deco poppies 50 0 6 1.2
deco poppies 178 40 6 0.8
deco cornfield 14 0 7 1
deco lion 74 0 4 1
deco dorothy 176 92 4 1
place 76 0 "Tin Woodman"
place 132 40 "Two jugs"
place 176 92 "Wicked Witch"
"# },
	Map { title: "The Adventures of Pinocchio", map: r#"
size 210 114
start 14 0
back 4 0
needs coin pepper
junk rock barrel corn goldfish umbrella
game cups
ground -6 58 0
water 58 136 -5
ground 136 216 22 48
npc cricket 22 0 "I am the Talking Cricket. Climb, but beware of the Fox and the Cat... though they do have a GOLD COIN."
ladder 50 0 22
p 24 47 22
p 53 136 22
via 50 22
foe gendarme 30 0 4 8 walk 44 6 0
crate 34 22 3
diamond Green 28 25
diamond Green 40 25
diamond Blue 56 25
npc fox 66 22 "Watch the coin under the cup, my friend! Find it when the cups stop, and it is yours."
panel cup 0 80 22 "Press DOWN to choose this cup, when they stop."
panel cup 1 94 22 "Press DOWN to choose this cup, when they stop."
panel cup 2 108 22 "Press DOWN to choose this cup, when they stop."
npc cat 119 22 "...my friend!"
play 94 22
prize coin 129 22 "The GOLD COIN is yours if you find it under the cups."
foe fish 72 -8 5 5 hop 19 4 0
foe fish 112 -8 5 5 hop 19 5 2
gate fireeater 149 22 7 14 coin "I am Fire-Eater! Pay a GOLD COIN and enter my theatre. Or be firewood!"
wall 145.5 152.5 36 51
p 160 174 32
p 182 196 42
p 160 174 52
ramp 124 63 160 52
p 100 124 63
p 130 146 73
ramp 146 73 170 82
ground 170 216 82 16
via 167 32
via 189 42
via 167 52
find pepper 106 63
via 138 73
foe donkey 180 22 5 6 walk 206 8 0
foe puppet 206 50 4 6 swing 8 40 4.5 0
foe puppet 118 80 4 6 swing 12 55 4 1
crate 138 72 6
diamond Yellow 167 35
diamond Blue 189 45
diamond Red 142 61
diamond Red 118 66
diamond Green 138 76
gate whale 185 82 8 14 pepper "The great Whale keeps its mouth shut. A lot of PEPPER would make it sneeze!"
wall 181 189 96 114
door 203 82
deco workbench 12 0 6 1
deco puppettheatre 206 22 8 0.9
deco pinocchio 174 82 5 1
deco toytree 191 22 8 0.9
deco bigfish 126 -8 9 1
place 60 22 "Fox and Cat"
place 141 22 "Fire-Eater"
place 173 82 "The Whale"
"# },
	Map { title: "The Jungle Book", map: r#"
size 208 124
start 14 0
back 4 0
needs banana torch
junk rock coin barrel bomb umbrella
game echo
ground -6 86 0
ground 86 162 22 48
water 162 214 -5
npc bear 22 0 "Good hunting, man-cub! Climb the trees: the Monkey-People leave the way only for some BANANAS."
p 34 48 10
p 56 70 20
p 32 46 30
ramp 14 40 32 30
p 4 14 40
via 41 10
via 63 20
via 39 30
find banana 8 40
via 63 20
crate 63 20 3
foe snake 40 0 6 3 walk 76 9 0
foe bat 52 37 5 4 fly 14 4 6 0
diamond Green 38 13
diamond Green 45 13
diamond Blue 60 23
diamond Yellow 66 23
diamond Red 24 38
gate monkeys 98 22 7 14 banana "We are the Monkey-People! Nobody passes... unless he brings BANANAS."
wall 94.5 101.5 36 60
npc drummer 107 22 "The Red Flower burns in the temple. Listen to the song of the drums, then play the same notes: it is yours."
panel drum 0 116 22 "Press DOWN to play this drum."
panel drum 1 125 22 "Press DOWN to play this drum."
panel drum 2 134 22 "Press DOWN to play this drum."
panel drum 3 143 22 "Press DOWN to play this drum."
play 130 22
prize torch 154 22 "The cage opens to who repeats the song of the drums without mistakes."
lift 168 180 22 log slide 0 30 8 0
p 186 202 52
p 152 166 62
ramp 112 74 152 62
p 96 112 74
p 120 134 84
ramp 134 84 162 93
ground 162 214 93 18
via 194 52
via 159 62
via 104 74
via 127 84
foe crocodile2 194 -6 6 6 hop 11 4 0
foe bat 178 73 5 4 fly 12 5 6 2
foe coconut 104 109 3 3 line 0 -16 2.8 34 0
foe monkeyfoe 140 99 5 5 fly 10 3 5 0
diamond Yellow 190 55
diamond Yellow 198 55
diamond Blue 159 65
diamond Red 130 71
diamond Red 127 87
gate tiger 178 93 8 14 torch "Shere Khan fears nothing but the RED FLOWER, which men call fire."
wall 174 182 107 124
door 200 93
deco vines 80 0 6 1
deco ruins 128 22 7 1
deco elephant 74 0 9 0.8
deco mowgli 166 93 5 1
place 90 22 "Monkey-People"
place 111 22 "The drums"
place 167 93 "Shere Khan"
"# },
	Map { title: "The Wind in the Willows", map: r#"
size 250 122
start 14 0
back 4 0
needs bonnet cudgel
junk coin barrel umbrella goldfish rock
game car
ground -6 104 0
water 104 208 -5
ground 208 256 28 54
npc rat 20 0 "Toad is in trouble again! To get past the jailer, dress up with the WASHERWOMAN'S BONNET: it hangs up there."
p 30 44 10
p 50 64 20
p 28 42 30
via 37 10
via 57 20
find bonnet 34 30
crate 57 20 3
foe weasel 28 0 5 6 walk 56 8 0
foe owl 48 42 5 5 fly 14 4 7 0
diamond Green 34 13
diamond Green 41 13
diamond Yellow 54 23
diamond Yellow 61 23
gate jailer 76 0 6 14 bonnet "Halt! Nobody leaves the prison. Except the washerwoman, of course... in her BONNET."
wall 73 79 14 54
npc toad 86 0 "Poop-poop! Take my motor car up the hill. Jump over everything, and win the CUDGEL!"
ride car 96 0 222 28
ramp 104 0 208 28
hurdle barrow 128 6.4 5 4
hurdle sheep 156 14 5 4 hop 1 1.2 0
hurdle barrow 184 21.4 5 4
diamond Yellow 128 17
diamond Red 156 24
diamond Yellow 184 32
gate tollgate 213 28 5 14 game "The toll gate opens only for motor cars. Go back and take Toad's!"
wall 210.5 215.5 42 47
prize cudgel 231 28 "A good CUDGEL, for who drives Toad's car to the top of the hill."
p 238 250 38
p 220 234 48
ramp 178 60 220 48
p 160 178 60
p 134 150 70
p 160 174 80
ramp 174 80 212 91
ground 212 256 91 18
via 244 38
via 227 48
via 169 60
via 142 70
via 167 80
foe stoat 182 58.86 5 6 walk 214 8 0 -9.14
foe owl 148 92 5 5 fly 14 3 6 1
foe owl 200 70 5 5 fly 12 4 7 3
crate 142 70 6
diamond Blue 241 41
diamond Red 227 51
diamond Red 200 56
diamond Green 164 63
diamond Blue 138 73
diamond Red 192 88
gate weasels 226 91 7 14 cudgel "The weasels have taken Toad Hall! Only a good CUDGEL will drive them out."
wall 222.5 229.5 105 122
door 243 91
deco willow 14 0 7 1
deco willow 66 0 8 1
deco mole 48 0 4 1
deco willow 250 28 9 0.8
place 68 0 "The jailer"
place 90 0 "Motor car"
place 216 91 "Toad Hall"
"# },
	Map { title: "The Tale of Peter Rabbit", map: r#"
size 208 108
start 14 0
back 4 0
needs goldfish jacket
junk corn coin barrel umbrella bomb
game carrots
ground -6 76 0
ground 76 172 22 48
ground 172 214 11 37
npc motherrabbit 20 0 "Don't go into Mr. McGregor's garden! ... If you must, take the GOLDFISH up there for his white cat."
ladder 64 0 22
p 40 61 22
p 67 76 22
p 14 32 32
via 64 22
via 50 22
find goldfish 20 32
via 71 22
crate 46 22 3
foe wheelbarrow 30 0 6 5 walk 56 8 0
foe sparrow 38 42 5 4 fly 16 4 6 0
diamond Green 44 25
diamond Green 56 25
diamond Blue 28 35
diamond Yellow 72 25
gate whitecat 87 22 6 14 goldfish "The white cat stares at you, and her tail twitches. She would rather have a GOLDFISH."
wall 84 90 36 56
npc mouse 96 22 "Pull up the FOUR CARROTS and I'll open the cage. Stand still when Mr. McGregor turns round!"
watch 104 154 129 22 gardener
panel carrot 0 110 22 "Press DOWN to pull up the carrot, when Mr. McGregor is not looking."
panel carrot 1 122 22 "Press DOWN to pull up the carrot, when Mr. McGregor is not looking."
panel carrot 2 136 22 "Press DOWN to pull up the carrot, when Mr. McGregor is not looking."
panel carrot 3 148 22 "Press DOWN to pull up the carrot, when Mr. McGregor is not looking."
play 100 22
prize jacket 163 22 "Peter's BLUE JACKET: the mouse wants four carrots for it."
deco cabbages 116 22 5 1
deco cabbages 142 22 5 1
p 180 196 32
p 200 208 42
ramp 160 55 200 42
p 142 160 55
p 114 130 65
ramp 130 65 164 77
ground 164 214 76 16
via 188 32
via 204 42
via 151 55
via 122 65
foe wheelbarrow 178 11 6 5 walk 202 8 0
foe sparrow 176 62 5 4 fly 14 3 5 1
foe flowerpot 151 89 4 4 line 0 -15 2.8 34 0
foe sparrow 106 83 5 4 fly 14 4 6 3
crate 122 65 6
diamond Blue 184 35
diamond Blue 192 35
diamond Red 180 51
diamond Green 146 58
diamond Red 122 68
diamond Red 148 74
gate scarecrow 178 76 6 14 jacket "The scarecrow waits for the BLUE JACKET with brass buttons. He is cold up here."
wall 175 181 90 108
door 200 76
deco firtree 12 0 7 1
deco carrots 36 0 4 1.2
deco wateringcan 98 22 6 1
deco peterrabbit 168 76 4 1
deco fence 206 11 6 1
place 80 22 "White cat"
place 98 22 "Mr. McGregor"
place 168 76 "The scarecrow"
"# },
	Map { title: "Jules Verne Adventures", map: r#"
size 220 176
start 14 0
back 4 0
needs harpoon powder moonstone
junk coin barrel goldfish umbrella rock
game cannon
ground -6 226 0
ground -6 84 60 16
zone -6 226 -20 56 0.4 0.8
zone 128 226 108 176 0.4 0.8
surface 84 226 55
npc nemo 22 0 "Welcome under the sea. A giant squid bars the way to the surface: take the HARPOON on the rocks."
p 38 52 13
p 62 78 26
via 45 13
find harpoon 71 26
foe jellyfish 56 5 5 6 hop 14 6 0
foe crab 34 0 5 3 walk 60 7 0
foe shark 94 30 9 4 fly 10 6 8 0
diamond Green 42 16
diamond Blue 49 16
diamond Yellow 94 14
gate squid 112 0 9 18 harpoon "The giant squid holds the way with all its arms. Use the HARPOON!"
wall 107.5 116.5 18 52
p 132 148 14
p 162 178 28
p 190 206 42
p 160 176 52
lift 130 142 58 rowboat slide -30 0 9 0
via 140 14
via 170 28
via 198 42
via 168 52
via 78 60
foe jellyfish 155 6 5 6 hop 24 6 3
foe shark 184 16 9 4 fly 18 5 7 3
foe crab 124 0 5 3 walk 210 10 0
crate 198 42 6
diamond Yellow 136 17
diamond Yellow 144 17
diamond Red 170 31
diamond Red 194 45
diamond Red 202 45
npc barbicane 74 60 "The Columbiad is ready! Load it with GUNPOWDER, climb in and shoot yourself to the Moon."
p 24 38 70
p 2 18 80
via 31 70
find powder 8 80
foe gunner 6 60 4 8 walk 22 6 0
diamond Yellow 28 73
diamond Yellow 35 73
helper powderkeg 58 60 5 5 powder "The great cannon is empty: it needs GUNPOWDER."
cannon 44 60 138 126 160 118
ground 150 226 118 18
prize moonstone 170 118 "Hit the Moon with the great cannon, and the MOONSTONE is yours."
p 184 198 131
p 158 174 145
p 184 192 157
ground 192 226 157 14
via 191 131
via 166 145
foe selenite 180 118 4 7 walk 214 7 0
foe meteor 180 172 4 4 line -14 -14 3.5 40 0
foe meteor 214 150 4 4 line -12 -16 4.5 38 2
diamond Blue 188 134
diamond Blue 194 134
diamond Red 162 148
diamond Red 170 148
gate moondoor 202 157 5 14 moonstone "The Selenites open the crystal gate only to who carries a MOONSTONE."
wall 199.5 204.5 171 176
door 213 157
deco seaweed 28 0 5 1.2
deco seaweed 88 0 5 1.4
deco coral 80 0 6 1.2
deco nautilus 150 34 14 1
deco seaweed 184 0 5 1
deco coral 214 0 6 1
deco moonrock 206 118 6 1.2
deco moonrock 162 145 6 0.6
deco shell 154 118 5 1
place 98 0 "Giant squid"
place 68 60 "Columbiad"
place 162 118 "The Moon"
"# },
	Map { title: "The Wonderful Adventures of Nils", map: r#"
size 232 126
start 14 0
back 4 0
needs corn flute
junk coin barrel rock umbrella bomb
game goose
ground -6 88 0
water 88 184 -5
ground 184 238 52 78
npc akka 20 0 "The white goose will carry you up to Lapland, for the magic PIPE. But first she wants some CORN."
p 30 44 10
p 50 66 20
p 26 40 30
via 37 10
via 58 20
find corn 32 30
crate 58 20 3
foe fox 36 0 7 5 walk 60 11 0
foe crow 46 42 5 4 fly 14 4 6 0
diamond Green 34 13
diamond Green 41 13
diamond Blue 54 23
diamond Yellow 62 23
helper trough 74 0 5 4 corn "The white goose is hungry. Give her some CORN and she will fly with you."
ride goose 83 0 194 52
hurdle steeple 114 0 6 17
hurdle eagle 130 50 7 5 fly 4 6 5 0
hurdle steeple 148 0 6 36
hurdle stormcloud 170 62 12 8 slide 0 8 5 0
diamond Yellow 114 27
diamond Red 130 32
diamond Yellow 148 44
diamond Red 170 50
prize flute 206 52 "Akka's flock keeps the magic PIPE for who flies up here on the goose."
p 218 230 62
p 196 210 72
ramp 158 84 196 72
p 140 158 84
p 166 180 94
ramp 180 94 194 99
ground 194 238 99 16
via 224 62
via 203 72
via 149 84
via 173 94
foe fox 210 52 7 5 walk 234 11 0
foe crow 176 108 5 4 fly 14 4 6 1
foe icicle 143 102 3 5 line 0 -18 3 18 0
foe icicle 234 84 3 5 line 0 -18 2.8 32 1
diamond Blue 221 65
diamond Blue 227 65
diamond Red 203 75
diamond Red 178 80
diamond Green 144 87
diamond Yellow 173 97
crate 146 84 6
gate rats 206 99 7 14 flute "Hundreds of black rats guard Glimminge Castle. They would follow the magic PIPE."
wall 202.5 209.5 113 126
door 223 99
deco birch 14 0 6 1.2
deco farmhouse 58 0 12 1
deco nils 78 0 4 1
deco birch 214 52 7 1
deco castle 226 52 14 0.7
place 70 0 "White goose"
place 190 52 "Lapland"
place 197 99 "Black rats"
"# },
	Map { title: "Little Nemo in Slumberland", map: r#"
size 212 142
start 14 0
back 4 0
needs umbrella sceptre
junk coin barrel goldfish rock bomb
game stars
ground -6 72 0
water 72 218 -5
npc flip 22 0 "Wake up! ... No, not yet. Find the UMBRELLA and open it over the abyss: the wind will carry you up."
spring bigcap 42 0 26
p 50 66 24
p 24 38 34
via 58 24
find umbrella 30 34
crate 58 24 3
foe clown 28 0 4 8 walk 36 4 0
foe raspberry 58 60 5 5 line 0 -15 3 32 0
diamond Blue 42 26
diamond Green 54 27
diamond Yellow 62 27
via 66 0
wind 74 90 -8 30 15 stars umbrella
wind 94 110 8 56 15 stars umbrella
wind 114 130 34 84 15 stars umbrella
cross umbrella 138 70
diamond Red 82 20
diamond Red 102 44
diamond Red 122 68
foe starfish 92 38 5 5 fly 3 8 5 0
foe starfish 112 26 5 5 fly 3 9 6 2
ground 132 218 70 24
npc flip 137 70 "Catch SIX falling stars, and King Morpheus will give you his STAR SCEPTRE."
sky 146 194 70 96
play 160 70
foe raspberry 158 93 5 5 line 0 -13 5.2 24 1
foe raspberry 184 93 5 5 line 0 -13 6.1 24 3
prize sceptre 204 70 "The STAR SCEPTRE is made of six falling stars. Catch them!"
p 128 138 80
ramp 98 91 128 80
p 82 98 91
p 106 120 101
ramp 120 101 156 112
ground 156 218 112 15
via 133 80
via 90 91
via 113 101
foe raspberry 113 129 5 5 line 0 -18 3.2 28 1
diamond Green 133 83
diamond Yellow 112 90
diamond Blue 88 94
diamond Yellow 113 104
diamond Red 138 110
gate dragon 174 112 8 14 sceptre "The dragon guards the palace of King Morpheus. Show it the STAR SCEPTRE."
wall 170 178 126 142
door 202 112
deco moonsmile 40 89 40 1
deco candyarch 140 70 7 0.7
deco palace 192 112 12 0.8
deco littlenemo 186 112 4 1
deco bigmushroom 12 0 7 1.3
deco bigmushroom 210 70 7 1
place 66 0 "Abyss of clouds"
place 138 70 "Falling stars"
place 162 112 "The dragon"
"# },
];
