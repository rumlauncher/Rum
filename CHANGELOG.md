# Changelog

What each release changes, with what was measured and what was not. "Real" frames are those the game draws itself, without generated ones.
Whose work it is: [CREDITS.md](CREDITS.md).

## RUM v0.1.2 - January 2, 2027

The game itself is that of v0.1.1: same picture, same speed. New is the launcher.

* **Tell us how RUM ran, with one click.** After an hour of play the button on the Play page lights up, once for each version, and leads to RUM's page on RecompLauncher. Good or bad, both help. Nothing is sent by itself.
* **The launcher's window is a glass of rum.** With every page more is poured in, and what is under the surface turns to ice. With Windows' animations off nothing moves.
* **Three cards on the Play page**: your last session with its length and frame rate, your newest save backup with a button to make one, and what is new in this version. Who has not played yet finds the setup video and our Discord there.
* **Check for updates** is beside the version at the bottom left. It looks for a newer RUM and for newer mods.
* **GitHub** has a button beside Play, with our other pages.
* **4K presets for strong PCs**, on Presets under "For strong PCs", never chosen by themselves: 4K with DLSS Quality, no generated frames and a limit of 60, with the Series X's detail or with the PS5 Pro's ray-traced shadows.
  They say so when the card is not enough, and the next preset gives back your resolution and frame rate. We have no such card: not tried by us in the game.

## RUM v0.1.1 - January 2, 2027

The game itself is that of v0.1.0: same picture, same speed. New are the launcher, the F10 menu's layout, and NVIDIA's frame generation for RTX 20 and 30 cards to try.

* **The launcher is laid out anew.** Play is always the first tab. The long Graphics page is now Graphics, Frames, Textures and Lighting, beside Display; HUD and Controller have pages of their own; and System holds this PC, the
  shaders, updates, logs and About.
* **The big button always says Play.** With nothing set up yet it asks for your game file, then downloads the rest, then plays.
* **A new player gets the best preset for the PC's graphics card at the first start**, without opening Settings: from 6 GB cards to the PS5 Pro's picture on RTX cards with 20 GB and more. Until now the game began with the Series X's picture, which takes 16 GB. Settings you have already are not touched.
* **The presets, the one-click setup and the graphics memory meter are on the Play page**, the first thing you see. The preset made for your card is lit there when it is in use.
* **Series S, Series X or PS5 Pro** is one switch beside Play. It says so if a choice takes more memory than the card has, and going back from the PS5 Pro brings the card's own preset back.
* **Prepare shaders** is the new name of "Compile everything now", and it is on the Play page too.
* **Easier to find:** people and traffic are under Game, taking over what you have in Fidelity is under Saves, the add-ons you own are higher up under Game, and the whole HUD on an ultrawide screen says so in its name.
* **The F10 menu has the same pages in the same order**, with larger names. Restart, save and close game are on its last page, Game.
* **Our pages are a row of small marks** beside Play, and are listed with what each is for under System, About.
* **NVIDIA frame generation for older cards (RTX 20 and 30)**, by MFG Unlocker (dashdogy, MIT): these cards can have it in place of Intel's 2x. With such a card it is the first thing on Settings, Frames. The launcher fetches it from its
  maker's page when you ask, compares it with the sum GitHub has for it, and can switch it off again. **We have no such card and have not tried it in the game**: tell us how it does. RUM itself needs Resizable BAR, which NVIDIA does not officially offer on RTX 20, so there the game may not start at all.
* **PS5 Pro says when a card is not enough for it**, and what to expect then: low fps, stutter, soft textures or a crash.

## RUM v0.1.0 - January 2, 2027

**Streamed for 84 minutes** before this release, with OBS running on the same RTX 5060 8 GB: 30 real fps at the median (1080p, DLSS Quality, Ray Reconstruction, frame
generation 2x), no crash, and 99 of 100 frames within 37 ms. When the card's memory was nearly full, frames came less evenly: that is the next thing we work on.

Known: light can leave a short trail beside moving cars (ghosting), and far textures may change their sharpness back and forth on a full 8 GB card.

The numbers follow the usual rule from here on: the middle number counts releases with something new, the last one those that only fix. So v0.1.0 follows v0.0.9.


* **The launcher's preset "8 GB card" has Ray Reconstruction on.** Without it, moving vehicles at night have ragged, smeared windows and grainy paint. It takes some 300 MB more
  graphics memory and 2.4 ms more of the card's time for each frame (one night drive at 1080p, DLSS Quality, RTX 5060). Cards that cannot run it keep the usual picture. If you chose this preset before, choose it again.
* **The picture is not to get brighter and brighter any more.** Seen once in a long stream, until the game was started again. The game empties its count of
  the picture's brightness and counts again; nothing made the second step wait for the first. It does now, after Tequila (and larp-more-better before it).
  Not proven: the fault did not come up in our short tests, with or without the wait.
* **Room is made when Windows puts the game's memory away.** In that stream 70 to 420 MB of it lay in slow ordinary memory for 24 minutes, while Windows said
  there was room on the card. What is streamed now gets up to a fifth less for as long as that lasts. Only with a graphics memory limit.
* **Command lists give their memory back**, after Warp 0.1.8 by Lumice. Each of some 260 lists kept room for the longest it ever held, and NVIDIA's driver takes
  that from the card without counting it. Warp measured 57 MB a minute on a long flight without this (RTX 5070, Linux). In our short test the lists
  held room for 103,000 calls instead of 298,000 after two and a half minutes, at the same speed (61 fps with and without). Not measured in a long play here.
* **Seven of the game's busiest loops run a faster way**, after Tequila 1.1.0 by thefrizzynero. They give exactly the game's own results, checked against the real
  program. The gain is small: 14.1 ms instead of 14.3 for the game's own work in a busy street (720p, Ryzen 7 9700X, RTX 5060, two runs each), which is within what two runs differ by.
* **New switch "Faster simulation", off**, after Warp 0.1.8 by Lumice. In the same street the game's own work took 13.6 ms instead of 14.1, and a frame
  14.9 ms instead of 15.4: some 3 percent, and only where the processor is the limit. Not played for long yet.
* **The large F9 panel is laid out anew**, at the same width: a curve of the frame rate, rings for the card, its memory and the processor, a column for each of the processor's
  threads, and the input delay split into update, drawing, card and screen. The idea of the rings and columns is CNF's; the code and the look are ours.
* **Neural rendering has a skin strength**, in F10 and the launcher: less of it on faces, the full strength on the surroundings. Auto, as before, leaves it to NVIDIA's model.
* **Less graphics memory**, after Xiaohu 4.2.4 by larpxiaohu. Textures whose memory the game has long given to others are let go sooner, and ray tracing keeps
  4 bytes for a triangle where it kept 36. On a tour of six places (720p, small memory limits, RTX 5060) it was 300 to 550 MB less.
  `LARP_PC_RENDER_POOL_PAGES=0` and `LARP_PC_RENDER_RAY_NORMALS=0` turn the two off.
* **The launcher tells of a newer RUM**, with a button to its download page. It asks GitHub for the newest release's number and sends nothing else.
* **The message without Resizable BAR says what is missing.** It read as if the card had too little memory. RUM needs Resizable BAR switched on in the PC's BIOS.
* A correction to v0.0.9's note on memory after a rest in the apartment: it was not the rest. Most of what the game took more came in its first minutes
  (frame generation alone takes 320 MB), and then it stayed level.
* A correction to v0.0.9's "30 real fps held": late in the first of the three sessions, with the card's memory nearly full, it was 26 to 28.

## RUM v0.0.9 hotfix - January 1, 2027

Only the launcher changed. The game side is the same file as in v0.0.9.

* **Discord, YouTube, TikTok and X** have a button beside Play, with Fluxer, RecompLauncher and Ko-fi. In a narrow window only those that fit are shown.
  [Our Discord server](https://discord.gg/k7pGVJbyj7) is new: help, test reports and new versions.
* **"Playing and streaming" takes less graphics memory than Balanced and Quality, by the launcher's estimate**, and GRAPHICS says so now. It had Ray Reconstruction on and DLSS at
  Quality, and the estimate left out what it lowers: ray-tracing detail and draw distance. DLSS is at Balanced there now.
* **It also sets what the long streams were played with**: 30 real frames a second on cards under 16 GB, and a graphics memory limit that
  makes far textures coarser before OBS runs out of room (7000 MB on an 8 GB card; a limit of your own stays). "Only playing" takes both away again.
  Not played in a stream yet. In a short test in two heavy places (720p, both held to the same memory limit, no OBS recording) the old and the
  new one ran alike: 29.9 fps of the limit's 30, 26 to 27 in the worst moment, and about the same memory. What the limit does at 1080p
  beside a running stream is what we would like to hear from you.

## RUM v0.0.9 - January 1, 2027

**Played and streamed for 5 hours and 25 minutes** before this release, in three sessions, with OBS running on the same RTX 5060 8 GB: 30 real fps
held (the limit was 30; 1080p, DLSS Balanced, frame generation 2x), no crash, and four frames in all that took longer than a tenth of a second.

If something is wrong, v0.0.8 is still there.

The picture:

* **No more black flicker on bikes** and other vehicles on NVIDIA cards. (Seen gone in tests.)
* **Reflections stay steady at their edge**, after Tequila (Marc Mas, dd-drs).

* **Lights and shadows of lamps no longer flicker from one of the shaders written anew.** v0.0.8 had it too. Tequila's players
  found which one it was, and it is out.

* **To try, off by default**: "No trails where something just was" for Ray Reconstruction (`LARP_RR_UNCOVERED`), another of NVIDIA's models for it
  (`LARP_RR_MODEL`), and finer dots in leaves, hair and shadows, from LarpSandwich Native by way of Tequila (`LARP_LONG_NOISE`). The
  first and the last made no difference we could see; the other model has not been compared yet.
* **At speed**: filmed at 30, 90 and 120 mph, car, shadow and road markings stay clean. A road that smears then is one whose textures come too late,
  on a card with too little memory left: Texture detail one level down should help.

Frame generation:

* **It works on RTX 20 and 30 cards.** NVIDIA's own wants an RTX 40 or newer, and RUM went on without it and said so in the log
  alone. It now takes Intel's XeSS there by itself.
* **Intel's XeSS works when you choose it.** It needs two files of Intel's that RUM never had, although the launcher said so. The
  launcher now fetches them from Intel's page, and says so when they are missing. Both found by [Bench-ティ](https://www.youtube.com/channel/UC2Gq3-_mOYOTpMDQ4ZXfipA) on an RTX 3070.

When the graphics card stops answering:

* **RUM says what to try first**: a card that is overclocked or undervolted back to normal. Then the Logs page's zip. (Bench-ティ's RTX
  3070 stopped once with v0.0.6; the cause is not known, and it did not happen here.)

The card's memory and even frames:

* **177 shaders written anew for NVIDIA cards, where there were 71**: fog, plants, water, car paint, clothes, skin, hair, roads
  and shadows. They are Tequila's (recompdev and its contributors), up to its version 1.1.0. Only those are in that read
  exactly what this game's own shaders read here. 45 of them draw what 357 of the game's did. The first start after the
  update compiles again, which takes a few minutes. In a short test in one street, by day and by night, nothing looked wrong and the
  card was neither faster nor slower by more than its own ups and downs. `LARP_PC_NATIVE = 0` switches all of them off.
* **The light of lamps takes less of the card's time on NVIDIA**, for nights in the city, after Tequila (recompdev) and Mandy.
  Mandy measured 41 to 45 % less for this one step, off the game. In RUM it has not been measured yet.
* **Ray tracing's work buffer is one of 64 MiB for all recording threads**, not 32 MiB or more for each, after Darner
  (Avngr001, TrustNo1). What that saves in RUM has not been measured in play yet.
* **The log says more of a long frame**: how long the engine's update and its drawing took, what the processors did for
  the game and for other programs, and how often memory was not at hand.

The launcher:

* **It opens on your settings**, laid out after the launcher of VODKA (skuza), in glass after Tequila's (recompdev).
* **Multiplayer**, a page of its own: free roam with others by FasterMP. The launcher fetches it from its makers when you
  ask, checks it, and keeps it off until you switch it on. Your saves are copied before each start with it. Experimental.
* **VISE**, the free host that bigger mods are made for, by letilav0, on the Mods page: download, on or off, and updates
  (never, tell me, or by itself). Drop a VISE mod's .zip on the window and it gets a switch of its own, there and in F10.
* **Vice Living** (a life and business sim, by pictoe), **Vice Fixes** (lying prone, first person and more, by ttolerantss) and
  **leaveret's QoL** (map markers, zoom, a clock, by leaveret) have a row each: Download, on or off, updates. All off by default.
* **KZIOX REAL**, an overhaul of light, nights, rain, water and roads by Kziox, has a row there, too. Its page gives the file to
  people only, so you download it in your browser; the launcher says when there is a newer one. It cost 5 to 12 % of the fps in
  our tests, by place, and so did all four mods together (RTX 5060; short tests, which vary by a few percent).
* All of these are off until you switch them on, and none of them is part of RUM's download.
* **Saves** lists your copies, and one click goes back to one. What you had is copied first.
* **Achievements**: what you have, how far you are with the rest. The story's stay hidden until you have them.
* **It speaks Spanish, Brazilian Portuguese, French and German** besides English, by the same setting as the F10 menu.
  A part of the texts is from Fidelity's own languages (808squigg). The rest is machine translated: corrections are
  welcome. The expert switches and the notes in the settings files stay in English.
* **Fluxer, RecompLauncher and Ko-fi** each have a button beside Play. The Fluxer server is new: help, test reports and new versions.
* **Logs** asks for yours, also when all runs well: we have one PC to test on. The zip it makes leaves your Windows user name out.
* **Logs shows how your last sessions ran**: average fps, the slowest five seconds, and the most memory the card had in use.
* **System** says which of NVIDIA's and Microsoft's libraries are there, and their versions.

Known:

* **Memory can climb after you rest at the apartment.** In that play, pictures no longer used kept about 1 GB more than before and did not give
  it back. Starting the game again clears it. It is first on the list for the next version.
* **A little ghosting and a few picture errors are still there.** How much depends on the settings. We are working on it.
* **AMD cards are experimental.** RUM is made and tested on NVIDIA. A player's RX 9060 XT stopped answering as the world came
  up, with v0.0.8; a player's RX 6600M ran v0.0.6. The new shaders above are for NVIDIA alone and change nothing on AMD.

In the game:

* **F10 has a page for your mods**, each on or off from the next start on, and **Close game**.
* **F10 has Save game**: the game saves into its autosave at once, and the menu says "Saved" when the file is on the disk. It may say no,
  as in a mission. (`LARP_F10_SAVE=0` takes it out.)
* **An achievement drops in as a trophy and opens**, moving after Tequila's (recompdev).

## RUM v0.0.8 - December 30, 2026

A new launcher with search, a PS5 Pro preset and an estimate of the card's memory, and right distances for reflections.

Played for an hour and 40 minutes on an RTX 5060 with 8 GB at 1080p with a limit of 30: 29.5 real frames a second on
average, 22.4 in the worst five seconds, no crash. That is one PC. The build played there is made for one kind of
processor; the download is made from the same source for every one with AVX2.

The launcher:

* **Search** over every setting, by its name, its description, its choices and its key: at the top of every page, or
  Ctrl+F. What is found can be changed right there.
* **A new layout, after the launcher of VODKA** (skuza), so that who comes from there finds everything at once: Play,
  Settings, Mods, This PC and Runs, and under Settings Graphics, Display, Controls, Game, Launcher and Advanced. The
  code is our own.
* **PS5 Pro** beside Series S and Series X: the Series X with finer reflections and shadows of the sun and lamps cast by
  rays, after Tequila's preset of that name. It is meant for 16 GB cards. It has not been played yet.
* **What your settings take of the card's memory**, beside them, part by part, and what your last run really had. For
  Series S on 8 GB cards the numbers are RUM's own, measured; for the rest they are those of VODKA's authors. **Make it
  fit** lowers what you notice least first and keeps Ray Reconstruction; **Undo** puts it back.
* **Quality presets as tiles**: Max FPS, Performance, Balanced, Quality and Stream. They leave the console as you have
  chosen it.

The picture:

* **Reflections with Ray Reconstruction get the right distances.** RUM keeps a copy of how far the reflections' rays went
  before the game writes over it. With NVIDIA's driver most of those copies came too late and held other numbers in our
  test. The test that failed since December 25 passes now.
* **New: houses, walls and props can come softly into sight**, in 15 frames, not at once. Off by default: Settings,
  Advanced, "New things come softly into sight" (`LARP_FADE_IN`). From LarpSandwich Native (MochaMishu) by way of
  Tequila (recompdev). It took no frame rate that we could measure.

Known: not tried on a card with 6 GB, on AMD or Intel, or on a PC with 16 GB of memory. What the right distances change in
the picture is not compared yet.

## RUM v0.0.7 - December 30, 2026

No more waiting for small things to load, finer hair, and a switch for everything.

Streamed with OBS from one PC on an RTX 5060 with 8 GB and a Ryzen 7 9700X at 1080p (VSync, DLSS Balanced, Ray Reconstruction, generated frames 2x, draw distance at 100 %): about 29 real frames a second on average in play, and no crash. It did not hold as evenly as the stream of v0.0.6 (which had draw distance at 80 % and a limit of 30): with OBS on the same card, heavy streets went down to 21 to 25 for up to two minutes at a time. If you stream from one PC with 8 GB, set Draw scale to 80 % and Frame rate to 30, as the preset "Stream Live" does now. That build also left only half as much of the card's memory free as v0.0.6; the download leaves as much as v0.0.6 again. Whether that makes a stream even again is not measured yet.
Without a frame limit, with OBS recording: 38 to 39 real frames a second on average, up to 53.
That is one PC. The build tested there is made for one kind of processor; the download is made from the same source for every one with AVX2.

* **What you do no longer waits for textures.** On a full card, movements, hair and the first levels of textures stood in one line with large textures: in our test a thousand of them in ten seconds waited, for up to 1.7 seconds. Now they go first, and none waited in our last tests or in that stream. Large textures can still take up to two seconds on a card that is full. Way back: "Small things load first".
* **RUM holds the frame limit itself.** Told of a limit, NVIDIA's driver let our card run at 1690 MHz instead of 2910. Way back: `LARP_REFLEX_LIMIT=driver`.
* **A first drive through new streets is smoother.** RUM comes with a list of what is often drawn with and makes it ahead. Without a list of its own, as on a new PC with its shaders compiled, the slowest 1 % of frames went from 26 to 35 a second in three flights each. Who has played for long gains next to nothing. It needs about 6 GB of free memory, or it does nothing. Off: `LARP_PC_RENDER_OFTEN=0`. (Idea: MochaMishu, LarpSandwich Native; way: Water by WaterFB, and Tequila.)
* **Fewer waits inside the renderer**: room for textures is made outside the lock, and what nobody uses goes back to the card on a thread of its own. (Darner, trustno1-coder; found by Baphomet's agent.) What is drawn beside a waiting object is made with it, which helps on slow disks. (Darner, trustno1-coder.)
* **Less copied to the card**: only what the game wrote, 17 % less in our test. (Mandy.)
* **For 8 GB cards that do not stream**: "Card memory left free" at 512 MB keeps textures longer, 21 % less read from disk in our flights. With OBS leave it at the default of 1024.
* **Finer hair with Ray Reconstruction**: single strands are one pixel wide, and hair close by is not blurred. Way back: `LARP_PC_RENDER_HAIR=game`. (Darner, after MochaMishu.)
* **A fire on the ground can no longer make the card count without end.** (Idea: Dagorhir, Rafx-Nvidia, Coroq.)
* **Every switch for playing has a row and a name now**, on the launcher's Advanced page. Nobody needs to write a file for it.
* **A preset you saved leaves newer settings alone.** Before, one from an older version switched them off.
* **VSync is a switch now**, in F10 while you play and on the launcher's Display page. Before, it was a line in a file. Off by default, as before.
* **For those who like to try things: async compute**, off by default. On our card 8 to 10 % less time for each frame. On: "Parallel compute" in F10 or the launcher, from the next start. (Darner request 1351, MULDER.)

Known: not tried on a card with 6 GB, on AMD or Intel, or on a PC with 16 GB of memory.

## RUM v0.0.6 - December 29, 2026

A new F9 counter and a new F10 menu, and the first long stream that held its frame rate.

Played and streamed with OBS from one PC for more than two hours, on an RTX 5060 with 8 GB and a Ryzen 7 9700X at 1080p (30 frames set, DLSS Balanced, Ray Reconstruction, generated frames 2x): 30.0 real frames a second on average, 27.2 in the worst five seconds, no single frame longer than 66 ms, no crash, and the card's memory stayed under what Windows allows.
That is one PC and one stream. The build of that stream is made for one kind of processor; the download is made from the same source for every one with AVX2.

* **A new F9 counter**, laid out like Vodka Continued's so that nobody has to learn it anew, in RUM's own look. F9 once: a small counter with the frame rate and how full the graphics card is. F9 again: the full panel, with real and shown frames, a graph, the slowest frames, what holds the game back and what helps, how busy the graphics card, the processor and its busiest thread are, what is copied for each frame, what the card's memory is used for, Windows' budget, shared memory, input delay and pipelines. F9 once more: off. It is at the upper left and lets a fifth of the game through; F10, page HUD and stats, changes both.
* **A new F10 menu**: switches and sliders instead of words, what an option does beside the list, and the card's memory and the frame rate always in sight. All options are where they were.

## RUM v0.0.5 - December 28, 2026

Fewer textures that come in late, and a page for mods in the launcher.

Played on an RTX 5060 with 8 GB at 1080p, without OBS (30 frames set, DLSS Balanced, Ray Reconstruction, generated frames 2x): 29.8 real frames a second on average in about ten minutes of play, 25.8 in the worst ten seconds, no crash, and the card's memory stayed under what Windows allows.
The build of that play is made for one kind of processor; the download is made from the same source for every one with AVX2. What a stream with OBS does with this version is not known yet.

* **A full graphics card shuffles textures less**: textures moved out of half-empty stretches of memory although the others had no room for them, so new memory was made and soon given back, some 230 times a minute in a play of 100 minutes on an RTX 5060 with 8 GB. Now they only move when there is room, and one empty stretch stays ready. Measured only by how the memory behaves: whether it gives more frames is not known. Off: `LARP_PC_RENDER_HEAPS_KEPT=0`. (Darner.)
* **Textures that came in late**: after a moment with a full graphics card, the pool that textures and models are streamed into stayed small for up to ten minutes, although the card had room again, and most requests were refused. It now keeps at least 3 GB while Windows gives the game more than it uses, and grows back at once. Found in the log of a real session of 33 minutes.
* **Switches for the Ultimate Edition and the Vice City Pack** on the Game page, for those who bought them. Until now their Store IDs had to be typed. They are off by default and download nothing.
* **Typing works again in the launcher's own boxes**: a new preset's name, a preset renamed, another switch, add-ons by Store ID. The keyboard did not reach them.
* **A page for mods in the launcher**: drop a `.zip`, `.asi` or `.dll` anywhere on its window, several at once, or choose one, turn each on and off, take it out. Nothing is deleted: what is replaced or taken out is kept in `launcher-data\removed-mods`, and a mod's own settings survive an update. Mods that replace the game's files, script mods without a script loader, and VISE cannot be added there.
* **The name is RUM in capitals everywhere.** Files, folders and addresses stay as they were. Official downloads are only on github.com/rumlauncher and RecompLauncher; other projects named RUM are not connected to us.

## RUM v0.0.4 - December 28, 2026

Seven repairs from other forks, against crashes, standstills and a missing world. There is no new look and there are no new settings.

Played for 14 minutes on an RTX 5060 with 8 GB at 1080p, without OBS (30 frames set, DLSS Balanced, Ray Reconstruction, generated frames 2x): 29.9 real frames a second on average, 26.9 in the worst ten seconds, no crash, and the card's memory never went over what Windows allows.
The cases these repairs are for did not come up in that play, so for them there are only tests. What a stream with OBS does with this version is not known yet.

* **More room for the game's objects**: two of the engine's pools hold more. When one was full, the game stopped itself. The log says how full they are. (Darner, by way of Tequila.)
* **Missions no longer wait too long without a frame limit**: scripts were told the game runs at 1,000 frames a second; now they hear 60. Off: `LARP_SCRIPT_RATE=0`. (Coroq, by way of Suspect.)
* **Cars far away are not loaded and given up over and over**: Tequila measured 45 to 60 MiB every 0.4 seconds. Off: `LARP_STEADY_AREAS=0`. (mayathaim-hue, Tequila pull request 241.)
* **Shorter waits for pictures that are written again and again**, such as films: at most 8 ms, not 50. (Darner, by way of Tequila.)
* **No missing world and no broken sky after an unlucky start**: where the memory for the frames' data lies changes from start to start. Over the border of a 2 GiB stretch it was refused, and the card saw none of it. (After PPDzero-QA, Tequila pull request 224.)
* **No standstill when the engine runs out of jobs**: with its pool empty, all workers could wait for each other until the game ended. Now there are 16,384 more. The log says when they were needed. Off: `LARP_SPARE_JOBS=0`. (Mandy.)
* **Explosions ask for no more particles than a graphics card may be given.** (Mandy.)

Left out: Mandy's texture budgets that grow only once the world is there. RUM's never grow while the game loads.

Left out: Fidelity's repair of light trails behind cars. It mends the long memory of "Steady Indirect Light", which RUM does not have.

## RUM v0.0.3 - December 28, 2026

**The same program as v0.0.1 under a higher number.** An earlier test build was called v0.0.2, so launchers that go by the number did not offer v0.0.1 to whoever had it. There is no v0.0.2 to download any more.

If you have v0.0.1 of December 28 you miss nothing. Coming from v0.0.2, everything below under v0.0.1 is new in the setup.

## RUM v0.0.1 - December 28, 2026

**The first release.**

New since the last test build: fewer long frames while driving fast. Tested for 31 minutes with OBS recording: 29.9 real frames a second on average. The one stream so far, with the build before, had long stretches under 30; whether this one is better there is not known yet.

### Setting it up

**All you bring is your own copy of the game.** The launcher gets the rest and says at every step what to do next.

* **Three steps on the page Play**: choose your game, download the other files, press Play. The card and the large button always are the next step, and each says in plain words what it needs.
* **`Download`** gets [CoinToss's Hustler v1.0.0](https://github.com/codyrainy1/hustler-by-cointoss/releases/tag/v1.0.0) (644 MB) from its page on GitHub, compares its SHA-256 with the one in the launcher, puts
  `render.pack`, `render.pipelines`, `D3D12`, `streamline` and `dlss` into `bin` and deletes the rest. What broke off goes on where it was. A file that is there already stays as it is.
* **In RecompLauncher** you choose your copy of the game and tick the download.
* **`SETUP.cmd`** downloads them, too. `Rum.exe --get` does only that, `Rum.exe --prepare --game=<folder> --download` everything.
* **Visual C++ runtime missing?** The launcher opens Microsoft's download.
* **Installed by RecompLauncher, saves, settings and caches lie in `recompdata` in RUM's folder**, so RecompLauncher's backups hold them. It begins with new saves: those of a RUM you already have stay in
  `%LOCALAPPDATA%\Hustler`. Without RecompLauncher everything stays where it was.
* **One download** for every processor with AVX2.

### The new look

* **A look of its own**: bottle green, cream and gold, with a bottle and a name that is half full of rum. Drawn for this (`launcher/art/draw.py`).
* **Glass**: what lies behind the launcher shows through it, blurred. It is opaque before Windows 11 22H2.
* **A start**: rum runs into the name, then the logo goes to its corner. About two seconds; a click or a key skips it, and it does not run where Windows' animation effects are off.
* **Support**, beside Play: a page for tips, for whoever likes to. Nothing is locked behind it.
* **The F9 and F10 panels** have the same colours and let a little more of the game through.
* **Play works again after the PC froze or lost power.** The game's marker stayed behind then, and the launcher took the game for running.
* The launcher is `Rum.exe`. Settings, presets and saves stay where they are.


### Programs written anew for the card

* **71 of the engine's programs run in a form written by hand for the graphics card** (NVIDIA only), for the same picture with less work: Tequila 0.8.0's. Each is let in only where the player's `render.pack` has the program it was written against. `LARP_PC_NATIVE=0` leaves them out. The first start after the update compiles their pipelines.

### The small F9 panel

* **It is a thin strip now, and says more**: frames a second, those with generated ones, the frame time, the 1% low, how busy and how warm the graphics card is, the processor, the card's memory and the game's. (After Tequila 0.8.0.) `panel_small_detail` off leaves out the frame time, the 1% low and the memory. The large panel says how warm the card is, too.

### Card memory

* **Scenery is fast again sooner after the card was full.** Windows then puts textures into the PC's ordinary memory and leaves them there. RUM brings them back, but one block at a time, and only while nothing else was being tidied up: on a full card that was seldom.
  In the log of a stream drawing the scenery cost up to three times as much afterwards, for two and a half minutes. Now three blocks go at a time, and they go first. It also starts when only Task Manager's counter shows that memory lies outside (after Darner). Not yet measured in the game.
* **RUM keeps to what really fits on the card while OBS streams.** Windows' figure is too high then. In the log of a stream of 58 minutes it offered 6.4 GB, but from about 5.8 GB on it put 200 to 600 MB of the game's into ordinary memory without saying so, and
  the card took about 1.3 ms longer for each 100 MB of that. RUM now learns the true figure from Windows' own counter and stays 64 MB below: far textures get coarser first, then the pool of what is streamed gets smaller, but not below 2.5 GB for this. When the stream is over it tries more again, slowly.
  Only with a graphics memory limit set, as in `Stream Live`. `LARP_CARD_FITS=0` turns it off. In a play of 31 minutes with OBS recording (not streaming) it held 29.9 real frames on average, never under 25, and Windows put 16 MB away at the most; the stream before had 28.2, 17.8 and 605. OBS had less to do in that one, so a stream has yet to show it.
* **Memory the card still had open could not go back to Windows**, and the log had an error for each time (601 in that stream, a few blocks of 2 MB in all). Whoever got it next found old contents in it where new memory is empty. It is made empty now.
* **A limit for the card's memory no longer makes textures come and go.** The pool of what is streamed followed the player's limit, and lost up to 1.9 GB with room still left on the card. It follows what Windows gives now; the limit still makes far textures coarser.
* **Buffers for loading go back after a rush** (after tequila-3070). They only went when nothing was loaded at all, and up to 224 MB of ordinary memory stayed taken.
* **Indirect light keeps its history at the lowest setting**, and glaring points can be held back before Ray Reconstruction (`LARP_RR_GLINTS=1`, off by default).
* **More memory is kept ready for a while after it ran out once.** The shapes the game streams in get their memory from a store of 32 MB that a thread fills ahead. In the log of a stream of two and a half hours that store ran dry in clusters while driving, by 8 to 70 pieces within ten
  seconds, and whoever needed one made it on the spot: one frame of 72 ms had 35 ms of that in it. Now, once it has run dry, 96 MB are kept ready for 30 seconds, and then 32 again. The first of such a cluster still waits. The far longer frames (up to 1.5 s) while the upscaler is
  changed in the middle of a game stay: everything is made anew there.

### Fewer crashes, and programs made before they are needed

* **A crash about 12 seconds after the start.** The game sometimes asks for memory before it has set that memory up, and stopped itself. It waits for it now. (Vodka Continued counted it on 28 of 1013 PCs that sent a report. Never seen on ours.)
* **A crash in mission scripts** when a list is missing: it reads as empty now.
* **The game no longer ends itself after a few very slow frames.** That stop is meant for its makers' debugger. `LARP_TITLE_BREAKS=0` brings it and the first one back.
* **F10 survives empty texts**, which its page for keys has when mouse and keyboard are off.
* **Some pipelines the game makes only during play are made before it** (`LARP_PC_PIPELINES_KIN=0` leaves them out). Each can hold a frame up for 0.05 to 0.7 s, by the notes of whoever found it. Of the 35 that our PC had met during play so far, 17 would have been ready. The first
  start has 4676 more to compile, about 5 %.
* **Cube pictures with no number of mip levels in their file** are streamed with all six sides.

### Long sessions

* **RUM no longer runs out of short addresses.** The game's programs name data by an address below 2 GiB, and there is room for 1 GiB of them. The data of each frame took new ones all the time and gave none back. In our logs of three plays of over an
  hour they were gone after 9, 53 and 66 minutes. From then on data was copied again and again, and a copy could stay old, which can show as wrong light or colours. That data has one address for all of it now, free ones are joined, and copies are kept up to date.
  In 11 minutes in the city the count stayed the same from beginning to end, where it rose all the time before. Whether this is what made the end of long streams slow is not known. `LARP_SHORT_FRAMES=0`, `LARP_SHORT_JOIN=0` and `LARP_COPIES_FOLLOW=0` bring the old ways back.

### To try: loading threads first

* **`LARP_LOADERS_FIRST=1` in `env.ini` lets the threads that load textures and memory go first.** It is off. The game's own threads spin while they wait, and one that loads can stand aside for up to 90 ms while a frame waits for it. A test with more busy threads than
  processors has the slowest waits down from 72 to 5 ms. On a Ryzen 7 9700X (16 threads) no frame in the city was faster, and in two runs of three the card held some 200 MB more. It may help on processors with few threads.

### Measured and not built

* **Pictures that share memory.** Coroq saves card memory where the game draws pictures in turn in the same place. Measured in the city here: 975 MB of pictures lie in 952 MB of the game's memory, so there are about 23 MB to win, at the risk of coloured stains. What lies over another and
  is unused goes back to the card already (324 MB in that stream).

### Whose work

* The loading threads that go first are by Marc Mas, from tequila-3070, jestermaxxer's fork (5789e9a6; GPL-3.0-or-later).
* The short addresses for long sessions are by Lumice, from Warp (82038774, 5c1a7ff8, 55e59e07; GPL-3.0-or-later).
* The crash guards are by trustno1-coder (Darner 94172d25ee, e9f9f3601c, 973d06ffa8), the first two by way of Vodka Continued 1.1.3 and Sanjxz. F10, the pipelines and the cube pictures are from Vodka Continued: ClemEsBot1 (02cf4ede, found by YourDevil54), akswfwq (pull request 630) and Sinkleberg (627). All GPL-3.0-or-later.
* The idea of looking at both is from Coroq 1.5.1 by InternalEXE (GPL-3.0-or-later; its changelog read, none of its code taken).

### What it has beyond Fidelity on Hustler 5

* A limit for graphics memory: far textures get coarser near it, and the pool of streamed things gets smaller while the card is over-full. Room is made before the game would stop itself.
* Unused and idle pictures give their memory back, and mostly empty memory heaps are emptied and given back.
* Neural rendering, sharp textures under DLSS and while driving fast, raw reflections.
* Achievements with a pop-up and a chime.
* Presets for cards of 6 and 8 GB, with and without OBS.

Whose work each of these is: [CREDITS.md](CREDITS.md).
