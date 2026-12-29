# Ramp!

**English** | [Italiano](README.it.md)

*A 2D platformer from 2014, not much to look at but honest, brought back to life three times.*

![Ramp! in its Rust version](docs/rust-birra.jpg)

**[⬇ Download Ramp! for Windows](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp!%20Rust.exe)** (21 MB): a single file, nothing to install.<br>
**[⬇ Download Ramp! for Amazon Fire TV](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk)** (APK, 37 MB): [how to install it](#installing-the-apk-on-fire-tv).<br>
**[⬇ Download Ramp! for Nintendo Switch](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp.nro)** (homebrew, 27 MB), for consoles that can run homebrew: [how to install it](#homebrew-for-nintendo-switch).

They are all the Rust version, and they all include the one that runs in your phone's browser.

## The story

In 2014, on a sudden whim, I decided to attend the **[Online Game Design](https://www.unimi.it/it/corsi/insegnamenti-dei-corsi-di-laurea/2026/online-game-design-0)** course at Unimi, the University of Milan. The course led me to make a simple 2D platformer (looking at it years later, I can also say a rather ugly one), built with Unity, which was at version 4.x back then. The production studio was called *One-Man Games*, and the name already says everything about the headcount.

Once the course was over, the game lay forgotten on my hard disk for a dozen years, with many ideas still not implemented and a single level. Then I found it again and wondered whether it could still be made to run. The answer is in this repository, which contains **the same game in three versions**: first ported to today's Unity, with the added option of playing from a smartphone through a QR code, then redrawn in 3D, and finally rewritten from scratch in Rust, without Unity.
The recovery work was carried out with the **essential support of Claude Code**, which handled all the technical aspects of the conversions and of the later developments.

How it went, request by request, is told in **[the prompts and the decision diary](docs/diary.md)**: what was asked, what was chosen and why, and what went wrong.

| 2014, Unity 4 | Unity 6, 2D |
|:---:|:---:|
| ![The original version](docs/originale-2014.jpg) | ![The ported version](docs/unity6-2d.jpg) |
| **Unity 6, 3D graphics** | **Rust, no Unity** |
| ![The version with 3D graphics](docs/unity6-3d.jpg) | ![The Rust version](docs/rust-robot.jpg) |

## The game

John, alone or with Jack, has to cross a weird dream and reach the **OMG** door at the top of the level.
In the Rust version that door is no longer the end: behind it there are [ten more levels](#the-levels).
Along the way you collect diamonds and ACME crates that parachute down from the sky, and you meet:

- **Mr ROB**, a robot to steer clear of, with a weakness for cans of Grog;
- **a pig** shooting arrows while hanging from a rope;
- **an arcade cabinet**, a remote control and a starship to face an old acquaintance from the world of video games;
- **the coloured cubes**, a small puzzle solved by pushing rows and columns;
- **a mug of beer** with a *Drink me* sign, which costs points and has its consequences.

The level is full of tributes to the arcade classics. Some weapons, on the other hand, still answer *N Y I*
(*not yet implemented*): in 2014 time had run out, and it felt right to leave them that way.

### Controls

| | Keyboard | Gamepad | Fire TV remote |
|---|---|---|---|
| Move, climb up and down | Arrow keys | Stick or D-pad | Ring |
| Jump | Space | A | OK or Play/Pause |
| Use the weapon | Enter | X or right trigger | Fast forward |
| Switch weapon | Tab | Y or left trigger | Rewind |
| See the whole level, and go back to the character | M | Start | Menu |
| Restart from the level, after dying | R or click | A | OK |
| Restart from the beginning, after dying | N or click | A, after selecting it | OK, after selecting it |
| Play again, once the game is over | R or click | Start (A on Fire TV) | OK |
| Exit | Esc | Select (Back) | Back |

During a game **Esc** opens the *Wake up?* panel, and meanwhile the dream stops: you can keep dreaming, go back to the menu or close
the game. Press it again and you pick up where you left off. In the main menu it closes the game. On Fire TV the Back button on the
remote does the same, and the menu also has an *Exit the game* button. With Jack in the same level nothing stops while you decide, and
if John is the one who leaves, Jack's game ends too.

On Nintendo Switch: left stick or arrows, **A** or **B** to jump, **Y** or **ZR** for the weapon, **X** or **ZL** to switch it, **+** for the
whole level, **-** to exit. The touch screen works like the phone's.

On the phone the buttons appear on the screen. On Fire TV the Bluetooth controller is paired from the TV settings: there is nothing
to configure in the game.

The M key, leaving with Esc, the choice after dying and the levels from the second one onwards exist only in the Rust version.

To try out the levels there is a debug mode. In every Rust version **hold down for three seconds** the button that shows the whole level
(M, Start, Menu on the remote, MAP on the phone, + on Switch): a list opens, to be browsed with up and down and confirmed with the jump
button, or tapped. On a keyboard the number keys work too. In the main menu the same button turns the mode on and off.

On a PC there is also the `debug` option (used by [`Ramp! Rust debug.bat`](Ramp_Rust/Build/Ramp!%20Rust%20debug.bat), to be kept next to the exe): the `0` key shows
and hides the list of keys; `1` to `4` take you to the cubes, the platform before the pig, the one with the space invaders
and the final door; `5` to `8` add a coin, a starship, a rock and invulnerability. In the other levels
the list changes, and a number after `debug` starts the game right there: `"Ramp! Rust.exe" debug 4` opens level 4, the Oz one.

### Two players

- **Two PCs** on the same network: one chooses *John waits for Jack*, the other *Join a game with Jack*. It also works if John is already playing.
- **PC, Fire TV or Switch and phone**: scan the QR code in the menu and play as Jack in the browser, with nothing to install. The page is
  served by the game itself, so the phone must be on the **same Wi-Fi**.
- **PC, Fire TV and Switch**, with the Rust version, find each other just like two PCs.

In the Rust version Jack joins the level John is in, but from then on each goes their own way: whoever dies and restarts from the
beginning does not drag the other along, who carries on from the level they had reached. Whoever falls behind can catch up.

Both players must use the same version of the game: the Unity versions and the Rust one do not talk to each other.
On the first run Windows asks for permission to use the network.

## The levels

There are eleven levels: the first is the one from 2014, the other ten are new, exist only in the Rust version and are inspired by classics of children's literature and comics.

- The game is called Ramp!, so **you climb**: you start at the bottom left and the exit door is at the top right. In between there are
  ramps, ladders, springs, winds, lifts and platforms.
- To get through you need some **items**. One or two are found along the way, on a pedestal; the decisive one is **locked in a cage
  that opens when you win the level's minigame**. The lights above the cage show how far along you are.
- The ACME crates bring nothing essential: junk and, every now and then, invulnerability.
- With two players the minigame is played together, and when the cage opens there is one item for each.
- You move to the next level through a themed door, and **you lose all your items**. The door you came in from is barred:
  there is no going back.
- Whoever dies chooses whether to restart **from that level** or **from the beginning**.
- The **M** key shows the whole level, as in the pictures below; press it again to go back to the character.
- Every level has its own music, written for it.

### 1. Insert Coin: a night at the arcade, 1984

![Level 1 in full](docs/quadro-1.jpg)

The 2014 level, a tribute to the arcades of the '80s. Among diamonds, ACME crates and daisies there are a robot that drinks Grog, a pig that shoots arrows, an arcade cabinet switched on and an old acquaintance coming down from the sky in formation. You reach the top and leave through the **OMG** door.

- **Minigame**: the coloured cubes and the space invaders.
- **Items you need**: none is mandatory, but a starship helps.
- **Music**: "La banda storta" (The Crooked Band), from the arcade cabinet.

### 2. Alice's Adventures in Wonderland

![Level 2 in full](docs/quadro-2.jpg)

*after Lewis Carroll.* From the meadow you climb from book to book, among mushrooms, playing cards on guard and flying teapots, with the Cheshire Cat as your guide. The key is up high, the little door is further on, and the Queen of Hearts is waiting at the top of the ramps.

- **Minigame**: paint all the roses red: each one also changes its neighbours. You win the croquet mallet.
- **Items you need**: golden key, flamingo croquet mallet.
- **Music**: a slightly crooked music-box waltz.

### 3. Peter and Wendy

![Level 3 in full](docs/quadro-3.jpg)

*after J. M. Barrie.* From the beach you fly up to the cliffs of Neverland, over the mermaid, the seagulls and the cannonballs, and from there you climb to Captain Hook. Fairy dust lets you fly, but only for twelve seconds.

- **Minigame**: catch Tinker Bell three times, as she rests on a bellflower and darts off to another. You win the fairy dust.
- **Items you need**: fairy dust, alarm clock (Captain Hook can't stand it).
- **Music**: a pirate jig.

### 4. The Wonderful Wizard of Oz

![Level 4 in full](docs/quadro-4.jpg)

*after L. Frank Baum.* The yellow brick road climbs among poppies, apples thrown by the trees and flying monkeys. Past the Tin Woodman, the cyclone lifts whoever steps into it up to the Scarecrow's meadow; the Witch is higher still.

- **Minigame**: the two jugs: with one of 5 gallons and one of 3 you have to measure out exactly 4. You win the bucket of water.
- **Items you need**: oil can for the Tin Woodman, bucket of water for the Witch.
- **Music**: a whistled stroll.

### 5. The Adventures of Pinocchio

![Level 5 in full](docs/quadro-5.jpg)

*after Carlo Collodi.* A ladder leads to the walkway of coloured cubes hanging over the water, where the Fox and the Cat run their game. Then come Mangiafuoco's theatre, the puppets on their strings and, at the top, the Terrible Dogfish, here in whale form.

- **Minigame**: the Fox and the Cat's shell game. You win the gold coin.
- **Items you need**: gold coin for Mangiafuoco, pepper to make the whale sneeze.
- **Music**: a tarantella with a mandolin.

### 6. The Jungle Book

![Level 6 in full](docs/quadro-6.jpg)

*after Rudyard Kipling.* You climb the trees looking for bananas, then up to the old temple, and from there a log works as a lift to the highest platforms, among snakes, bats and coconuts. Baloo gives advice, Shere Khan blocks the way.

- **Minigame**: repeat the rhythm of the drums without a mistake. You win the torch.
- **Items you need**: bananas for the Monkey-People, torch.
- **Music**: marimba and drums, at a swaying pace.

### 7. The Wind in the Willows

![Level 7 in full](docs/quadro-7.jpg)

*after Kenneth Grahame.* First the prison, which you leave in disguise; then Toad's red motor car, racing up a long ramp over the river; finally Toad Hall, high above, where the weasels have moved in.

- **Minigame**: the uphill motor car ride, jumping over leaf carts and sheep. You win the cudgel.
- **Items you need**: washerwoman's bonnet, cudgel.
- **Music**: a ragtime with a little trumpet.

### 8. The Tale of Peter Rabbit

![Level 8 in full](docs/quadro-8.jpg)

*after Beatrix Potter.* A terraced vegetable garden, full of carrots, cabbages and falling pots. The white cat guards the way in and, at the top, the scarecrow is waiting for Peter's jacket.

- **Minigame**: red light, green light with Mr. McGregor: pull up four carrots, and freeze when he turns around. You win the jacket.
- **Items you need**: goldfish, blue jacket.
- **Music**: a plucked melody, on tiptoe.

### 9. Jules Verne Adventures

![Level 9 in full](docs/quadro-9.jpg)

*after "Twenty Thousand Leagues Under the Seas" and "From the Earth to the Moon" by Jules Verne.* Two novels in a single level, one on top of the other. You start from the bottom of the sea, among rocks, seaweed and shoals of fish, with the Nautilus and a giant squid; you rise to the surface, where a boat takes you to the island of the great cannon; and you reach the Moon, where you jump much higher and meteors fall.

- **Minigame**: aim the cannon and hit the Moon. You win the moonstone.
- **Items you need**: harpoon, gunpowder, moonstone for the Selenites.
- **Music**: organ and bubbles, a little march, then outer space.

### 10. The Wonderful Adventures of Nils

![Level 10 in full](docs/quadro-10.jpg)

*after Selma Lagerlöf.* Sweden under the snow, among foxes, crows and icicles. The white goose flies you over the lake, higher and higher, up to Lapland; and at the top, near Glimminge castle, there are the black rats to lead away.

- **Minigame**: the flight on the goose's back, among bell towers, eagles and storms. You win the magic pipe.
- **Items you need**: corn for the goose, magic pipe.
- **Music**: a Swedish polska on the fiddle.

### 11. Little Nemo in Slumberland

![Level 11 in full](docs/quadro-11.jpg)

*after Winsor McCay.* The last level: springy mushrooms, giant raspberries and flying starfish. With your umbrella open the wind carries you up over the abyss of clouds, all the way to King Morpheus's palace. Once through the door, Nemo plummets, crashes into his bed and wakes up, as in the last panel of every page.

- **Minigame**: catch six falling stars. You win the star sceptre.
- **Items you need**: umbrella, star sceptre for the dragon.
- **Music**: a lullaby that turns into a parade.

## The three versions

| Folder | In short | Technology |
|---|---|---|
| [`Ramp_Unity6`](Ramp_Unity6) | The original converted to today's Unity | Unity 6.7 (`6000.7.1f1`), 2D graphics |
| [`Ramp_3D`](Ramp_3D) | The same Unity project, with 3D graphics | Unity 6.7 (`6000.7.1f1`), 3D models built by code |
| [`Ramp_Rust`](Ramp_Rust) | The 3D game rewritten, without Unity | Rust, OpenGL, WebAssembly; Windows, Fire TV and Switch |

### 1. Ramp_Unity6: converting the original

This is the 2014 game, written for Unity 4.x, ported to the current Unity. Artwork, sounds, level and rules are the ones from
back then. What changed is what had disappeared from Unity in the meantime:

- the old built-in networking was rewritten on Unity Transport, with automatic discovery of games;
- controls use the Input System, so gamepads and joysticks work too;
- menus and scores were redone with the current UI, and graphics go through URP 2D;
- on top of that there is the web version, to play as Jack from a phone.

### 2. Ramp_3D: the same game with 3D graphics

It starts from the previous project and changes only the looks. It is still a 2D platformer, with the same rules, the same physics and
the same networking, but characters, objects and backdrops are 3D models with lights and shadows. The models are not imported files:
code builds them, in `Assets/Scripts/View3D`. Under the hood the 2014 sprites are still there, invisible, and
decide positions and animations.

### 3. Ramp_Rust: without Unity

This is the 3D version rewritten from scratch in Rust, **without Unity and without its libraries**: physics, animation, graphics,
networking and menus are in the repository, and rely only on a few small open libraries for window, sound, gamepad, fonts and
images. Level and animations were exported from the Unity project, and movements are compared with those measured
there. The result is a single executable of about 21 MB, music included, against the more than 130 MB of a Unity build.
The same code becomes WebAssembly for the phone's browser, an APK for Amazon Fire TV and a homebrew program for Nintendo Switch.

It is also the most polished one. Compared with the other two:

- the cubes start out shuffled, and are solved when every row is a single colour;
- whoever passes drunk behind the wall does not collect the diamonds;
- John, Jack and Mr ROB can be seen drinking much more clearly;
- crates always come down in the foreground;
- the crates' parachute goes limp and folds up in one continuous movement;
- Jack can join from the phone even when the game has already started: the QR code always stays at the bottom right;
- Jack is there only when someone is controlling him: he fades in and, if he dies, he fades out and reappears at the start;
- characters and objects have many more details, move knees, ankles, wings and eyelids, and walk without sliding;
- whoever crosses paths with John or Jack passes behind them, without clipping through them;
- the arcade cabinet plays a new tune, "La banda storta", composed for this game;
- after the 2014 level there are ten more, all of them uphill, with different characters, minigames and music;
- John and Jack read the instructions for the cubes holding the sheet by its edges, as they should;
- Mr ROB always turns back when he reaches the end of his platform.

![The cube puzzle, with its instructions](docs/rust-cubi.jpg)

## Building and running

The repository contains the sources and everything needed to rebuild the executables. Only those of the Rust version are
provided ready to use; the two Unity versions have to be built.

- Windows: [`Ramp! Rust.exe`](Ramp_Rust/Build/Ramp!%20Rust.exe). It is not signed, so on the first run Windows may ask for
  confirmation.
- Fire TV: [`Ramp-FireTV.apk`](Ramp_Rust/Build/Ramp-FireTV.apk).
- Nintendo Switch: [`Ramp.nro`](Ramp_Rust/Build/Ramp.nro).

### Installing the APK on Fire TV

You need a Fire TV with **Fire OS** and OpenGL ES 3. Models with Vega OS do not accept APKs, and the oldest ones, such as the
second-generation Fire TV Stick, stop at OpenGL ES 2.

> Tried on a Fire TV Stick 4K Max with Fire OS 7: about 45 frames per second while playing. Bluetooth controllers have not been tried on the TV yet.

1. On the Fire TV open *Settings > My Fire TV > Developer options*. If the entry is missing, press OK seven times on the device
   name under *About* to make it appear.
2. Install the **Downloader** app from the Amazon store and, in the developer options, allow it to install unknown
   apps.
3. In Downloader type the address
   `https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk` and confirm the installation.

Alternatively, from a PC with `adb` and *ADB debugging* enabled on the TV: `adb connect <Fire TV address>` and then
`adb install -r Ramp-FireTV.apk`.

### Homebrew for Nintendo Switch

You need a console that can already run homebrew. Copy `Ramp.nro` into the `switch` folder of the SD card and open it from the Homebrew
Menu. If something goes wrong the reason is written to `switch/Ramp.log`.

> Not tried on a real console yet: the same program was only tried on a PC, compiled for Linux, with game, sound, networking and phone page.

It is built with `costruisci-switch.ps1`, after `costruisci.ps1`. You need Docker: the game becomes WebAssembly, `wasm2c` translates it to C,
and the free [devkitPro](https://devkitpro.org) tools make the `.nro`.

### Rust

You need Windows and [Rust](https://rustup.rs).

```powershell
cd Ramp_Rust
rustup target add wasm32-unknown-unknown
.\costruisci.ps1
```

`costruisci.ps1` first builds the web version and then the program that contains it: `Build\Ramp! Rust.exe`, a single file that
needs no installation. The automatic tests for rules, physics and networking are run with `cargo test`. More details, including
what to do if the phone does not connect, are in [`LEGGIMI.md`](Ramp_Rust/LEGGIMI.md) (in Italian).

For the APK, after `costruisci.ps1`, run `costruisci-apk.ps1`: the Android tools it needs are listed at the top
of the script. Neither Android Studio nor Gradle is required.

### Unity

You need Unity `6000.7.1f1` with the *Web Build Support* module.

1. Open `Ramp_Unity6` or `Ramp_3D` from Unity Hub. The scene is `Assets/Scenes/Demo.unity`.
2. From the **Ramp!** menu choose *Crea versione web* (create web version): it is the one the game serves to phones.
3. Again from the **Ramp!** menu choose *Crea build Windows* (create Windows build), which embeds the web version just created.

The order matters: the two versions must be aligned. The automatic tests are in `Assets/Tests`.

## Notes

- This is an educational, non-profit project, published out of nostalgia and for fun.
- Fonts, sound effects, music and some images date back to 2014 and may belong to their respective authors; the names and
  characters mentioned belong to their rightful owners. The models and the music of the levels from the second one onwards are original. If you recognise something of yours, feel free to open an *issue*.
