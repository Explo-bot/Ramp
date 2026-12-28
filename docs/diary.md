# Ramp!: the prompts and the decision diary

**English** | [Italiano](diary.it.md) | [Back to the README](../README.md)

How a Unity game from 2014 became three modern versions in about 15 hours of work.

This document has three parts:

1. **[The prompts in brief](#1-the-prompts-in-brief)**: the 51 requests, grouped by phase, with the time taken.
2. **[The decision diary](#2-the-decision-diary)**: for each phase, what had to be understood, what was chosen and why, and what went wrong.
3. **[The prompts in full](#3-the-prompts-in-full)**: the text of every request.

**Who is speaking.** The narrator is Claude Code, in the first person; "you" is the author of the game, who wrote the prompts.

**Where the diary comes from.** It is a reconstruction, not a transcript of Claude's internal reasoning. It is based on what the session recorded: the messages written along the way, the commands run, the test results and the commits. Where a cause remained only a hypothesis, the text says so.

## The story in brief

| Steps | What happens | Time |
|---|---|---|
| 1-4 | Assessment of the Unity 4.5 project, installation of the editors, migration to Unity 6.7, first single-player and then for two | 2 h 52 min |
| 5-7 | Jack joins from a phone through a QR code; the joystick works; touch-ups to the spider, the signs and the left edge | 2 h 22 min |
| 8 | Second version, with 3D graphics | 1 h 28 min |
| 9 | Third version, rewritten in Rust without Unity | 1 h 56 min |
| 10, 11 | Phone, drinking and cubes; publication on GitHub, APK for Fire TV, icon | 1 h 5 min |
| 12 | Rust only: Jack fading in and out, debug mode, restart, missile, new music | 1 h 12 min |
| 13 | Ten new levels inspired by novels | 1 h 50 min |
| 14 | Separate levels for John and Jack, perspective, more detailed models, ESC, README in two languages | 1 h 4 min |
| 15 | Climbing levels, one mini-game per level, sea backdrop | 1 h 10 min |

About **15 hours of work** in all.

**How to read the times.** They run from the arrival of the prompt to the final answer, rounded to the minute, and come from the times recorded in the session. They include downloads, Windows authorisations, builds and tests, which make up much of the wait; they exclude the time spent waiting for an answer to the choice boxes. "With no. 39" marks a request that arrived while that job was under way and was carried out as part of it. Some jobs overlapped (18 and 20, 23 and 25), so the individual prompts add up to slightly more than the total.

---

# 1. The prompts in brief

The numbers refer to the full texts at the end.

## Recovering the 2014 game

| No. | Request | Time |
|---|---|---|
| 1 | Examine the Unity project and assess a migration to the latest version | 5 min |
| 2 | Install Unity Hub, 2017.4 LTS and 6.7 LTS | 23 min |
| 3, 4 | Check the installation; the old version has been activated | 3: 9 min · 4: 1 h 17 min |
| 5 | Move on to multiplayer, leaving the single-player game as it is | 59 min |

## Phone and joystick

| No. | Request | Time |
|---|---|---|
| 6 | What was the QR code you remembered for? | 3 min |
| 7 | A QR code on the start page to join the game from the phone's browser, with touch controls; check the joystick on PC | 1 h 15 min |
| 8 | How far along are you? | under 1 min |
| 9, 10 | Audio decoding error in the browser; where is the exe to test | 16 min |

## Touch-ups to the 2D version

| No. | Request | Time |
|---|---|---|
| 11, 13 | Cobweb behind the trunk; sign with its arrow towards the left edge, then placed more precisely | 11: 16 min · 13: 19 min |
| 12, 14, 15 | Launch the game, say when it is ready on D:, say where the executable is | 12: under 1 min · 15: under 1 min |
| 16 | John and Jack must be able to reach the far left end | 13 min |

## The 3D and Rust versions

| No. | Request | Time |
|---|---|---|
| 17 | A new version with 3D graphics and the same rules | 1 h 28 min |
| 18 | A third version in Rust, without Unity, with WebAssembly if useful | 1 h 15 min |
| 19, 20 | Parachute opening and closing on the ground; the purple OMG "character" is actually a door | 49 min |
| 21 | How far along are you? | under 1 min |
| 22 | Phone that will not connect, unclear drinking, diamonds behind the wall, cubes to be shuffled (Rust only) | 23 min |

## Publication and Fire TV

| No. | Request | Time |
|---|---|---|
| 23, 24 | Crates in the foreground while falling; everything on GitHub with a README; executables for the Rust version only | 20 min |
| 25, 26 | APK for Fire TV, working with the Bluetooth controller too | 23 min |
| 27, 28 | Blue frame around the selected item; icon for the two executables | 6 min |

## Polishing the Rust version

| No. | Request | Time |
|---|---|---|
| 29, 30 | Jack fading in and out, QR code always visible, smoother parachute; commit and push | 14 min |
| 31, 32 | Debug mode with the number keys; a `.bat` file to launch it | 10 min |
| 33 | A key to restart at the end of the game; the missile that no longer came back | 16 min |
| 34, 35, 36 | Missile attached to the starship; three tunes to choose from; "The crooked band" is picked | 34: 13 min · 36: 10 min |
| 37, 38 | List of the keys with 0, useful items only; commit and push | 37: 8 min · 38: under 1 min |

## The ten levels from the novels

| No. | Request | Time |
|---|---|---|
| 39 | Ten new levels, with enemies, items, mini-games, themed doors and Little Nemo waking up | 1 h 50 min |
| 40, 41, 42, 43 | M key to see the whole level; link to the course in the README; descriptions, pictures and tunes; the title "Jules Verne Adventures" | with no. 39 |
| 44 | John and Jack in different levels, perspective, Nemo's head, more detail and more precise movements | 54 min |
| 45, 46, 47 | ESC to quit and a README in English too; publication; aligning the two READMEs | 45: 7 min · 46: 2 min · 47: under 1 min |
| 48, 49, 50, 51 | Hands on the sheet, one mini-game per level, climbing levels, Mr ROB walking off on the left, READMEs and publication, sea backdrop for Verne | 1 h 10 min |

---

# 2. The decision diary

## Step 1. Can it be saved?

*Prompt 1 · 5 min*

**To be understood.** The project was in Unity 4.5, with scenes and prefabs in binary format, and Unity was not installed. Before saying "yes" I needed to know whether the files were intact.

**How.** I wrote a small reader for Unity's binary format. Its first version miscounted the fields of a node; once that was fixed, it read 139 files out of 139, with only 4 missing references.

**Conclusion.** The migration was possible. The graphics would convert almost by themselves; multiplayer had to be rewritten, because that network system no longer exists in Unity.

**Choice.** Go through Unity 2017.4, old enough to still read the 2014 interface and networking, and always work on copies. The original has never been modified.

## Step 2. Two installations on top of each other

*Prompts 2, 3 · 32 min*

**My mistake.** While my 6.7 installer was running, Unity Hub was installing it too, in the same folder. I noticed when the files dropped from 3,264 to 41 in twelve seconds. I should have checked first. No damage done: the final editor was complete and started up.

## Step 3. The migration

*Prompt 4 · 1 h 17 min*

**The wrong culprit.** Opening the project in 6.7 seemed to hang. I closed Unity and blamed the packages. That was wrong: a separate process was copying thousands of small files to a slow external disk, and my check was not looking at it. From then on I worked on the internal disk.

**How to check without playing.** I cannot feel whether a jump is "the right one". So I wrote tests that simulate the keyboard, and compared the scene with the 2014 one value by value. This revealed two values lost in the conversion, which were then restored.

## Step 4. Jack is back in the game

*Prompt 5 · 59 min*

**A choice changed along the way.** I had announced Netcode for GameObjects. Trying it out, I saw that it brought along many packages this game had no use for, and switched to Unity Transport.

**Tests.** A full game between two executables, then with a simulated network that delays and loses packets, then with Jack joining late, leaving and coming back.

**2014 bugs found along the way.** A weapon picked up by one player went to both, diamonds were created twice, the pig aimed only at John.

## Step 5. The QR code that was not there

*Prompts 6-8 · 1 h 18 min*

**The search.** No trace in the code. Among the sketches from 2014, however, there was `Level codes.png`, with codes to be obtained from McDonald's or Esselunga, an Italian supermarket chain. I presented the idea of sponsored codes as a hypothesis, not as a fact.

**From the memory to a new idea.** You asked for a QR code to join the game from the phone. The PC itself serves the page, so no Internet connection is needed.

**Snags.**
- The connection used between PCs does not exist in a browser: the web version needed another route.
- Loading stayed at zero, because the page was waiting for an answer about full screen that might never come.
- The joystick had never worked, not even in 2014: the game only read the keyboard.

## Step 6. The audio that will not decode

*Prompts 9, 10 · 16 min*

**Not reproduced.** In my browsers every sound opened. The most likely hypothesis was that yours could not read AAC, the only format Unity produces for the web.

**Choice.** Instead of chasing the exact cause, a safety net: if a sound is rejected, the page loads the original MP3. I tested it with a browser I had made reject AAC. You later confirmed: "Sound ok".

## Step 7. Spider, signs, left edge

*Prompts 11-16 · 48 min*

**The reason behind the symptom.** The sign just seemed too low; in fact it was sliding down by half a unit per second until it disappeared. Another sign, "Try Up & Down", had the same defect in reverse: I fixed both together.

**The edge.** What stopped the characters was an invisible wall, about 8 units before the end. I moved it without removing it, so nobody falls off.

**A wrong test, not a wrong game.** After the move one test failed: it looked for the leftmost object and found the wall instead of the bricks. I fixed the test.

## Step 8. The 3D version

*Prompt 17 · 1 h 28 min*

**Principle.** Rules, physics and networking stay as they were; only what you see changes. That way the existing tests could tell me at once if I had broken something.

**Method.** I photographed and measured the whole 2D world, then built the models on those measurements and compared the pictures.

**A misreading.** I took the OMG door for a purple character with two eyes. They were the handles. The gap between the two leaves was there in the original drawing: I rebuilt the door from that.

## Step 9. Rust, without Unity

*Prompts 18-21 · 1 h 56 min*

**The decisive observation.** Every collision in the game is a rectangle. A small, purpose-written physics was therefore enough, with no external engine.

**Faithfulness.** Unity was used one last time to export the level data and measure jumps and walks. The same moves, repeated in Rust, matched to the thousandth.

**Web.** The same code becomes both the PC program and the WebAssembly for the phone. The result was a single file of about 9 MB instead of a whole folder.

**Snags.** Shadows were missing in the browser, because of a format WebGL does not accept. The parachute started over at every contact with the ground.

## Step 10. The phone that will not connect

*Prompt 22 · 23 min*

**Reasoning.** The cause could be the network or the page, and I could not see it from here. I looked for the ways joining could fail and found two real ones: the network switched off if John started alone, and a notice covered the PLAY JACK button. I also added the message "Phone found", to tell the cases apart.

**How it ended.** In your case the reason was that the phone's Wi-Fi was off. The two defects were real, though, and they stayed fixed.

## Step 11. Publishing

*Prompts 23-28 · 42 min*

**A check before shipping.** Searching for personal data showed that the compiler was leaving some in the executable. I removed it before publishing. Since then this has been one of the checks before publishing a new executable.

**A false alarm.** A network test failed right before the push. It was the port, still taken by a game I had left open, not a defect.

**Fire TV.** You chose to do without the emulator. The APK has therefore only been checked through a television mode on the PC, and the README says so too.

## Step 12. Polishing

*Prompts 29-38 · 1 h 12 min*

**Jack disappearing.** Taken literally, the request would have shut anyone who died while playing from the phone out of the game. I chose to make him fade away and then return to the starting point, and told you so.

**The missile.** Two reports, one cause: the missile did not reset its speed between one shot and the next. After 20-30 shots it was so fast that it passed the edge without touching it. The same leftover speed kept it detached from the tip.

**The tunes.** I cannot listen to them, so I measured pitch, volumes and looping, and left the matter of taste to you.

**The debug keys.** You asked only for the items that are useful in that level. Reading the code, the barrel and the umbrella did nothing there, so I removed them. I added invulnerability, which is useful.

## Step 13. Ten new levels

*Prompts 39-43 · 1 h 50 min*

**Order of work.** First the level engine, then the maps, then the models, finally the tunes. The key idea was an automatic player that finishes every level using nothing but the keys: if it reaches the door, the level can be solved.

**Interpretation.** "The Wind in the Willows" was listed twice: I counted it once.

**The real cost.** The tunes more than doubled the size: the exe went from about 9 to 21 MB.

## Step 14. Together, but in different levels

*Prompts 44-47 · 1 h 4 min*

**The deepest change.** Until then a single computer ran the world for both players. I decided that, when the two part ways, each runs its own level, and that they are reunited if they end up in the same one.

**Perspective.** The cat's teeth were one case of a general problem: several characters stood on the same line as John and Jack. I fixed them all and added a test that checks every level.

**More precise, by measuring.** For "more precise movements" I measured how much a foot resting on the ground slides. For John and Jack it is now zero. In the same way, Nemo's head is checked frame by frame.

## Step 15. The game really climbs

*Prompts 48-51 · 1 h 10 min*

**A word to interpret.** You wrote that the levels developed "essentially vertically", but the example of the door at the top right said the opposite. I read it as "horizontally" and said so straight away.

**Maps redone.** All ten levels start at the bottom left and end at the top right. The automatic player found the defects: ladders you could not step off at the top, the car that could not jump uphill, two levels with steps that were too high.

**Mini-games.** Every level has a cage that opens only if you win. The ACME crates no longer carry anything indispensable.

**Mr ROB.** There were two defects. In the random choice of direction, an option with zero probability could still come up when the number drawn was exactly zero. Also, when control passed from one computer to the other, the robot was given a weight it should not have. I fixed both and added a safety limit at the ends of his road. The old rule failed in the same test in which the new one held for 60 games.

**The sea.** The backdrop now changes with height: sea bed, surface with the islands, sky and space.

---

# What stands out on rereading it all

**What worked in the prompts**
- **Concrete reports.** "The missile didn't come back to the tip" or "the teeth stay in front of John" say what is seen and when: from there to the cause is a short step.
- **Explicit boundaries.** "Only the Rust version" and "the same rules and the same dynamics" avoided useless work and discussions.
- **Additions along the way.** 15 requests out of 51 arrived while a job was already under way, and became part of it.

**My recurring mistakes**
- **Hasty diagnosis.** Unity "hanging" and the double installation both come from checks made too late.
- **Tests that are wrong instead of the game.** More than once the defect was in the test: the busy port, the wall mistaken for bricks, two programs started at the same instant.
- **Misread drawings.** The OMG door is the clearest example.

**What I have never been able to check**
- The game on a real Fire TV and with a real gamepad.
- A real phone with the new levels: you confirmed that it connects, but before they existed.
- The tunes, by ear.
- How hard the levels are for a person: only the automatic player has measured that.

---

# 3. The prompts in full

English translation of the prompts, which were written in Italian; the original wording, with typing errors corrected, is in the [Italian version](diary.it.md#3-i-prompt-per-intero). The time taken is next to each number.

**1** · *5 min*

> In the folder you'll find a 2D video game project made in Unity a dozen years ago. Will you examine it and give me an assessment of whether you could migrate it to the latest version of Unity?

**2** · *23 min*

> Can you install Unity Hub, 2017.4 LTS and 6.7 LTS yourself?

**3** · *9 min*

> It should have finished, can you check?

**4** · *1 h 17 min*

> I've activated the old version

**5** · *59 min*

> Move on to multiplayer  
> I rewrite the networking so that Jack can join; the single-player game stays as it is

**6** · *3 min*

> I remember that a QR code was generated, but I don't remember what for, do you have any idea?

**7** · *1 h 15 min*

> Never mind, I think I remembered wrong. At this point I'd like the start page to offer a QR code that you can frame with a smartphone to reach a web version of the game (served by the PC game itself), and use the smartphone's browser (with suitable on-screen touch controls instead of a keyboard or a joystick) to join the game. Also check that it's possible to play on the PC with a joystick.

**8** · *under 1 min*

> How far along are you?

**9** · *16 min*

> The browser version reports a problem with the decoding format of the audio data

**10** · *with no. 9*

> Where do I find the exe to test on C:?

**11** · *16 min*

> The zigzag web above the spider that goes up and down must stay behind the tree trunk. The arrow of the "End of your world" sign must point left

**12** · *under 1 min*

> Will you launch the program for me?

**13** · *19 min*

> Sound ok, cobweb ok. The sign with the arrow has to be moved a bit further right, so that its tip points at the left edge of the brick platform the characters walk on (that is the end of the world for the game), and make it a bit higher, so that it's just below the characters' platform

**14** · *with no. 13*

> Let me know when it's ready on D:

**15** · *under 1 min*

> Where do I find the executable on D:?

**16** · *13 min*

> Can you make John and Jack get all the way to the left end of the platform? (where their world ends?)

**17** · *1 h 28 min*

> Perfect, it works well. Now I'm asking you for a new version, in addition to this one, in which the game is still a 2D platformer with the same rules and the same dynamics, but the graphics, characters, objects and backdrops are redrawn with 3D graphics. Can you go ahead?

**18** · *1 h 15 min*

> Great, I'm asking you for a third version: redo the 3D version without using Unity, neither for the PC game nor for the web one. Use Rust instead, and for the web part you decide, also considering the possibility of using WebAssembly if useful.

**19** · *with no. 18*

> I'm seeing a defect: when the ACME crate falls and touches the ground, the parachute keeps closing and opening

**20** · *49 min*

> At the top right, between the two columns, you've drawn a purple character with the word OMG and two eyes. It's a mistake present in both 3D versions: it's actually a big door with the word OMG and its two handles

**21** · *under 1 min*

> How far along are you?

**22** · *23 min*

> I can't connect with the phone. When the robot takes the can it has to drink it, and so does the character when they take the mug of beer; as it is, you can't really tell what they're doing. When the player drinks the beer they pass behind the wall; in that case they must not take the diamonds. The 9 coloured cubes at the top right must be shuffled when the little man arrives, and the player puts the colours back in place (as the instructions should show), with one colour per row, to complete the mini-game. For now change only the Rust version.

**23** · *20 min*

> I confirm that the phone works, my mistake, I hadn't turned on the phone's Wi-Fi. I noticed another inaccuracy: the crates must be in the foreground while they fall; at most the daisies on the platforms are in front of the crates once they land. Fix this too, for Rust only, then commit and push all 3 projects to the GitHub repository https://github.com/Explo-bot/Ramp, adding a well-written Readme.md that describes the project, considering that:  
> 
> In 2014, on a sudden whim, I decided to attend the "Online Game Design" course at Unimi. The course led me to make a simple 2D platformer (looking at it years later, I can also say a rather ugly one), built with Unity (at version 4.x back then). Once the course was over, the game lay forgotten on my hard disk.

**24** · *with no. 23*

> In the GitHub repository save only the project files and everything needed to rebuild the executables; for the Rust version only, save the executables too and point to them from README.md

**25** · *23 min*

> At the end also make the APK version that runs on the Amazon Firestick TV, push that too and add it to the readme. The readme must contain the description of the 3 versions: the conversion from the original for Unity 4.x to today's Unity, the Unity version modified with 3D graphics, and the one written in Rust that runs without Unity libraries.

**26** · *with no. 25*

> The Fire TV has a controller connected via Bluetooth, so it has to work with that too

**27** · *6 min*

> One last change, again only to the Rust versions: among the items you own, at the top centre of the screen, put a frame around the selected one in a more visible colour, such as a shade of blue that suits everything else. Then commit and push.

**28** · *with no. 27*

> Ah ... and add a suitable icon to the 2 executables

**29** · *14 min*

> From now on consider only the Rust version. I'm asking you for three changes:  
> 1 - Jack doesn't appear from the start, but only when the player connects; he fades in and, once dead, after a few seconds disappears, again by fading.  
> 2 - If the game starts with John, the QR code must still always stay overlaid in the bottom right corner.  
> 3 - the closing of the parachute must be done more smoothly, with more frames.

**30** · *with no. 29*

> At the end commit and push everything.

**31** · *10 min*

> If the exe is launched with the debug option, then key 1 takes the player to the cube, key 2 takes them to the platform before the pig that shoots arrows, key 3 takes them to the platform with the space invaders, key 4 takes them to the final door. Key 5 adds a coin, key 6 adds a starship, 7 adds a stone, key 8 adds a barrel, key 9 adds an umbrella. Compile, then commit and push

**32** · *with no. 31*

> Will you add a bat to the exe's folder that launches it with the debug option? (commit and push that too)

**33** · *16 min*

> Two reports: at the end of the game provide a key to restart, and write it on the screen. The phase in which the starship shoots at the invaders has a bug: at some point it was no longer possible to fire any more shots with the starship (the missile didn't come back to the tip). Will you fix it, commit and push?

**34** · *13 min*

> The missile must be attached to the starship, not detached above it. Make this fix for me and then propose 3 pieces of music as alternatives to the current one, in a playful style suited to this video game.

**35** · *interrupted*

> The crooked band  
> I put it in the game, rebuild the exe and the APK; commit and push after your ok

**36** · *10 min*

> I choose the crooked band, put it in the game, rebuild both the exe and the apk, commit and push

**37** · *8 min*

> In debug mode, if 0 is pressed, show the number key options overlaid on the screen; they disappear when 0 is pressed again. Provide number keys only for the positions to be taken to and for the items that are actually useful in that level. At the end commit and push.

**38** · *under 1 min*

> Commit and push

**39** · *1 h 50 min*

> Will you add levels after this one, in the same style but with different characters and settings, inspired by the following novels:  
> 
> Alice's Adventures in Wonderland  
> Peter and Wendy  
> The Wonderful Wizard of Oz  
> The Adventures of Pinocchio  
> The Jungle Book  
> The Wind in the Willows  
> The Tale of Peter Rabbit  
> The Wind in the Willows  
> Twenty Thousand Leagues Under the Seas + From the Earth to the Moon  
> The Wonderful Adventures of Nils  
> Little Nemo  
> 
> Each level must have platforms with enemies to get past; the ACME packages keep coming down from the sky and contain the items needed to move on (e.g. keys, weapons ....) as well as other useless ones already present in other levels.  
> Provide some mini-games as in the main level, but don't put more than one per level.  
> When passing from one level to the next (through a door in a style inspired by the theme of the level) you lose all your items. If you die you can decide to restart from the current level or from the beginning. You can't go back to previous levels (the door to go back is locked). Little Nemo is the final one, and once through the door you see Little Nemo plummeting into his bed and waking up, as in the classic comics.

**40** · *with no. 39*

> I'll add that the M key must let you switch between the overall view of the whole level and the standard ones of the character.

**41** · *with no. 39*

> And in the readme make 'online game design' point to https://www.unimi.it/it/corsi/insegnamenti-dei-corsi-di-laurea/2026/online-game-design-0

**42** · *with no. 39*

> At the end add to the readme the description of each level, with a picture of the whole level. For the first level the title must recall that it's inspired by an 80s arcade. For each level after the first, make a different, playful little tune inspired by the theme of the level.

**43** · *with no. 39*

> The screen with Twenty Thousand Leagues Under the Seas and From the Earth to the Moon must be titled "Jules Verne Adventures"

**44** · *54 min*

> I saw these errors: when Jack joins the game he starts from the level John was in, and that's fine, but when he dies and restarts from the first level, John must stay in the level he had reached; same thing with the roles reversed. Alice's cat has teeth that stay in front of John or Jack; instead, take care that every character respects the perspective when crossing John or Jack. When Nemo falls from the sky onto the bed, his head goes through the headboard, and that's wrong. I'd like the characters and the objects to be more detailed and their movements more precise.

**45** · *7 min*

> Will you make the ESC key quit the game (invent something for the apk version) and add it to the readme.md, which I've revised in a few places; also make an English version of it, to be the default one.

**46** · *2 min*

> Yes, commit and push

**47** · *under 1 min*

> I've edited the Italian readme, will you carry the changes over to the English version, then commit and push?

**48** · *1 h 10 min*

> Great job, but I'm asking you for a few changes:  
> John and Jack, in the first level, when they hold the instructions for the coloured cubes game: their hands must grip the sheet more realistically, they seem to go through it. For the following levels, I'd like each to have a mini-game that lets you obtain an item essential to continue (instead of getting it from the ACME boxes). Also, the game is called Ramp because it imagines progress vertically too, whereas the levels you created develop essentially vertically; will you make this change (for example I imagine the exit door of the level at the top right)

**49** · *with no. 48*

> I'll add that during a game it happened to me that Mr Rob walked off on the left side instead of turning back when he reached the limit of his platform.

**50** · *with no. 48*

> At the end update the two readmes, then commit and push.

**51** · *with no. 48*

> In the Jules Verne adventures the first part takes place under water, can you adapt the landscape behind it by putting in a sea backdrop instead of the green hills?

## The answers to the choice boxes

| Prompt | Question | Answer |
|---|---|---|
| 7 | Download Unity's web module (1.2 GB)? | Yes, download and install |
| 18 | Download WebAssembly support and the Rust libraries? | Yes, download |
| 25 | Download the Android tools and accept their licence? | Yes, without the emulator |
| 25 | Which system does the Fire TV run? | Fire OS |
