<p align="center"><img src="docs/rum.png" width="900" alt="RUM"></p>

<h3 align="center">Your own copy of the console game, running on Windows. Made for graphics cards of 8 GB, and for playing and streaming on one PC.</h3>

<p align="center">
<a href="https://github.com/rumlauncher/Rum/releases/latest"><b>Download</b></a> ·
<a href="#setup"><b>Setup</b></a> ·
<a href="https://youtu.be/ZrpTBwtLeG4"><b>Setup video</b></a> ·
<a href="https://youtu.be/IkR_4h0JN7U"><b>Every page explained</b></a> ·
<a href="https://rumlauncher.github.io"><b>Website</b></a> ·
<a href="https://discord.gg/k7pGVJbyj7"><b>Discord</b></a> ·
<a href="https://fluxer.gg/8gVyE6ZW"><b>Fluxer</b></a> ·
<a href="https://ko-fi.com/rumlauncher"><b>Ko-fi</b></a>
</p>

> [!IMPORTANT]
> Official downloads are only on [github.com/rumlauncher](https://github.com/rumlauncher) and RecompLauncher. Other projects named RUM are not connected to us.

<p align="center"><img src="docs/launcher.png" width="760" alt="The RUM launcher on its Settings page"></p>

### AT A GLANCE

| | |
|---|---|
| **What it is** | An unofficial compatibility layer with a launcher of its own. Free, open source (GPL-3.0), AI-assisted, no game files. |
| **Made for** | Cards of 8 GB. There are presets for playing, for streaming with OBS, and for 6 GB. Stronger PCs have the Series X's and the PS5 Pro's picture; on a card that is not enough for those, expect low fps, stutter or a crash. |
| **How fast** | About 29 real frames a second on average in a stream with OBS on the same PC, down to 21 in the heaviest streets with draw distance at 100 % (v0.0.7). With draw distance at 80 % and a limit of 30, v0.0.6 held 30.0 on average for more than two hours, 27.2 in its worst five seconds. Without a limit: 38 to 39 on average, up to 53. With frame generation the screen shows about twice that. (RTX 5060 8 GB, Ryzen 7 9700X, 1080p, DLSS Balanced, Ray Reconstruction. Measured on this one PC only.) |
| **This version** | v0.1.2: a new look for the launcher, and a button to tell us how RUM ran for you. The game itself is that of v0.1.1. If something is wrong, [v0.1.1](https://github.com/rumlauncher/Rum/releases/tag/v0.1.1) is still there. |
| **RTX 30, or 20** | NVIDIA frame generation can be tried on these older cards: the first row on Settings, Frames. Not tried by us. RUM itself needs Resizable BAR, which NVIDIA does not officially offer on RTX 20, so there the game may not start at all. |
| **The goal** | 60 real frames a second with ray tracing, also with OBS running. It is about half way. |
| **Setup** | Unpack it and press `Play`. It asks for your copy of the game, downloads the rest, and plays. The first start makes the shaders, about 10 minutes. |
| **Your graphics card** | **Made and tested on NVIDIA** (RTX 30 or newer). **AMD is experimental**: we have no AMD card to test on. One player reports it running on an RX 6600M, for another it crashed on an RX 9060 XT as the world came up. Intel is not tried. |
| **Your PC** | Windows 11 24H2 or newer, a ray tracing card with Resizable BAR on, a processor with AVX2. [The whole list](#what-you-need) |

So far it is tested on one PC. **Does it run on yours? [Tell us](https://github.com/rumlauncher/Rum/issues), good or bad.** A star helps others find it.

### WHAT IS DIFFERENT

* **Memory.** Images nobody uses give theirs back when it is short, and what is not in use goes before the textures on the screen.
* **A limit for it**, if you want one: `LARP_CARD_BUDGET_MB` ([docs/SWITCHES.md](docs/SWITCHES.md)). Far textures get coarser then; without it they never do.
* **Profiles**: `Best 8GB`, `Stream Live` and `Stream 6GB`.
* **Achievements**: a pop-up with a chime when one is unlocked, and all 55 on the F10 page Achievements (names by larp-more-better, not the game's).
* **The launcher**: a bottle of glass, what lies behind it showing through, and rum running into the name as it starts.

### WHOSE WORK IT STANDS ON

RUM is Fidelity on Hustler 5 (776afa64), by 808squigg, changed since December 25, 2026. It stands on Hustler (CoinTosser, CoinToss, skodar), VODKA (skuza),
LarpCity, larp (CNF) and VIctory (Marvisak), and takes from Vodka Continued (ClemEsBot1), Darner (TrustNo1, Baphomet), SHADDER (shadder6), larp-more-better,
Yotikz (Kosko4578), Tequila (recompdev), Anachronic (LITH), larp-more-better-6gb (IffyChan) and Vilocity (Voidopcode).
**Everybody by name: [CREDITS.md](CREDITS.md).** What each release changes: [CHANGELOG.md](CHANGELOG.md).

Everything not named above is the work of the projects below. The license
stays GPL-3.0.

---

# Fidelity on Hustler

**This branch is Fidelity, moved from Larp 1.3.0 to Hustler d137.** December 24, 2026

Hustler (by CoinTosser) runs the game's own program on Windows and draws it with a renderer made for the PC, instead of translating the console's work while you
play as Larp does. Players report much higher frame rates with it. This branch starts from
[CoinToss's build](https://github.com/codyrainy-bit/hustler-by-cointoss) of it and adds what Fidelity does for the picture, for wide screens, for controllers and
for settings.

> **It is a test build.** Players are the first to try what is new in it, so far on NVIDIA cards (RTX 4080, 4090 and 5080).
> [docs/FIDELITY.md](docs/FIDELITY.md) says what came over, what did not and why, and what to look at first.

Fidelity on Larp stays on the branches `main` and `Perftest`. Both can be installed side by side.

#### What you need

| | Series X (the full picture) | Series S (lighter) |
|---|---|---|
| Graphics memory (VRAM) | 16 GB | 8 GB |
| Memory (RAM) | 32 GB | 16 GB |
| Memory and page file together | 48 GB or more | 48 GB or more |

* Your own copy of the game, Xbox Series build 1.0.2.1, and all of it: some copies lack `data\ttdb\graphics\ttdb_graphics.ttpf`, and the game ends a few seconds
  after its title without that. This repository contains no game files.
* **Windows 11 24H2 or newer.** An older Windows cannot let the processor write a card's memory in place. The game does not start there, and says so.
* A graphics card with ray tracing whose memory the processor can write in place: an NVIDIA RTX 30 or newer, with **Resizable BAR** switched on in the PC's firmware (BIOS). An AMD RX 6000 or newer may work and may crash: it is experimental.
  Without it the game does not start, and says so.
* A processor with AVX2, and Windows' page file switched on.
* The Visual C++ 2015-2022 runtime (x64).
* An internet connection for the setup: RUM downloads the rest itself, 644 MB, and needs 2 GB free on its drive for that.
* For XeSS frame generation: `libxess_fg.dll` and `libxell.dll` of Intel's in `bin\xess`. The launcher's Download gets them from [Intel's page](https://github.com/intel/xess) when XeSS is chosen, or when your card is an RTX 20 or 30.
* For Ray Reconstruction: `nvngx_dlssd.dll`. If you play Fidelity with it, it is in Fidelity's `bin\dlss`.

---

## Setup

All you bring is your own copy of the game. The launcher says at every step what to do next. [The setup as a video](https://youtu.be/ZrpTBwtLeG4).

1. **Unpack RUM.** Download `Rum-v0.1.2.zip` from the releases and unpack it into a new folder of its own, for example `C:\Games\Rum`. Do not start it from inside the zip.
2. **Start `Rum.exe`.** The page Play shows step 1 of 3, and its button always does the next one.
3. **Choose your game.** Press `Play`, open the folder of your copy and pick `game_scarlett_master.exe`. It is only read, and stays where it is.
4. **Download the other files.** Press `Play` again. It gets [CoinToss's release v1.0.0](https://github.com/codyrainy1/hustler-by-cointoss/releases/tag/v1.0.0) (644 MB), compares its
   checksum and puts what is needed into `bin`: `render.pack`, `render.pipelines`, `D3D12`, `streamline` and `dlss`. If the connection breaks off, press `Play` again: it goes on where it was.
5. **Press `Play` once more.** RUM makes `bin\hustler.exe` from your copy and starts the game.

`SETUP.cmd` does the same without a window, and `START.cmd` starts the game from then on. If you have CoinToss's release already, you can copy those five from its `bin` yourself instead of step 4.

**With RecompLauncher**: it asks for your copy of the game and for your leave to download the other files, and does the rest. Saves, settings and caches then lie in
`recompdata` in RUM's folder.

To play what you built yourself, see [Building](#building).

**The first start compiles about 100,000 shaders and takes about 10 minutes** (8.5 on a Ryzen 7800X3D, longer on a slower processor; a window shows how far it is), and so does the first one after a new graphics
driver. Judge the picture from the second start on: the first one still shows some of Hustler's shaders where Fidelity's belong.

### Coming from Fidelity

The first start looks for Fidelity beside this folder and takes over saves, settings, keys and switches. It copies: nothing of Fidelity's is changed, and from then on
each has its own. If you have played Hustler before, it asks, once, whether to go on with Fidelity's; what was there is kept in the folder `before-fidelity`. If
Fidelity is somewhere else, name its folder in `env.ini` beside `START.cmd`:

```ini
LARP_FIDELITY_DIR = D:\Games\Fidelity
```

Saves are never written over. The details are in [docs/SWITCHES.md](docs/SWITCHES.md#from-fidelity).

Mods are not taken along. Copy the `.dll` and `.asi` files you want from Fidelity's folder `mods` into one of that name beside `START.cmd`; a mod that changes Fidelity's own
renderer does nothing here.

---

## What Fidelity adds to Hustler

Nearly all of it is in the F10 menu. The whole list, with what Hustler already had, is in [docs/FIDELITY.md](docs/FIDELITY.md).

### Shadows

- **Leaves and fences cast their real shapes** in ray-traced sun shadows, with four rays for each pixel, and tree shadows keep up with their trees.
- **Hair no longer glows** with the sun behind or beside it while the ray-traced shadows of lamps are on Low, which they are unless you choose Full.
- **Lamps at night**: soft shadows are as dark as they should be, without grainy columns. Lamps far away and in mist have the right shape of light, and lamps with a ray
  structure of their own cast shadows.

### GI Ultra, reflections and water

- **Reflections at GI Ultra come as they were traced**, without dark lines or dots, and water reflections at full size.
- **Higher**, a level between High and Ultra.
- **All of the picture gets its light**: passes larger than Direct3D allows run in parts.

### Ray Reconstruction

Hustler had none. This is Fidelity's, whole: raw reflections and sun shadows, distances and motion of what reflections show, water, glass, wet roads and skin, and
Super Resolution for every frame it cannot have. Off until you turn it on (F10, page Graphics, or `LARP_RR=on`).

### Ultrawide

3440x1440, 2560x1080, 3840x1600, 5120x1440 and 5120x2160, with the interface in the middle, the radar at the screen's edge if you like, and menus, map and films that
follow the mouse.

### Upscaling, frame generation and pace

- DLSS modes and presets, frame generation and Reflex change while the game runs. Sharpening, exposure, and two more rows for HDR.
- Generated pictures keep the interface still, and start anew after cuts, loads and pauses. Up to 6x where the card makes them: an RTX 50, or an RTX 40 with "MFG
  Unlocker" in F10.
- The game no longer runs fast above the frame-rate cap.

### Trees, textures and the game's own faults

- **On NVIDIA cards textures, leaves, windows and lamps do not flicker** because the driver answers with old numbers. Fidelity's shaders never asked it that way; now
  Hustler's do not either.
- **Ultra+** ray-tracing structures, with the memory they need, and trees that keep their detail further out. The levels below have Ultra's room, so that shadows of small
  things do not come late in a full street.
- Flowers beside the player do not blink, ripples and foam do not flicker, glass is not black with the camera under water, and full scenes do not end the game.
- Textures get more memory on large cards, and 16 samples at a slant everywhere.
- **The city at night** after crsN's Nightlight Fix: the same windows are lit near by and far away, and globe street lamps light the street up to 850 m away. Off until
  you turn it on (F10, page Lighting, "Nightlight Fix"); it counts from the next start.

### Settings

F10 by pages, in eleven languages, without rows that do nothing, and with five the game hides. Settings can be exported and imported. F9 says how fast the game runs,
how long input takes and who makes the pictures.

### Launcher

- **Mods with a switch each**, off by default: VISE (letilav0), KZIOX REAL (Kziox), Vice Living (pictoe), Vice Fixes (ttolerantss) and leaveret's QoL (leaveret). The launcher fetches them from their makers when you ask and says when there is a newer one. None of them is in RUM's download.
- **Search** over every setting (Ctrl+F), and a layout after VODKA's launcher: Play, Settings with the presets on top, Saves, Achievements, Mods, Multiplayer (FasterMP) and System. In English, Spanish, Brazilian Portuguese, French and German. One click sets up for your card, for playing or for playing and streaming.
- **Presets** as tiles: Max FPS, Performance, Balanced, Quality and Stream; Series S, Series X or PS5 Pro beside them; and more on Settings, Launcher (Ray tracing High
  and Ultra, Ultra with Ray Reconstruction, and one each for 12, 8 and 6 GB cards). They leave the resolution, HDR, controls and folders alone. You can save your own,
  and use the ones you saved in Fidelity.
- **The card's memory** beside the settings: an estimate of what they take, part by part, and what your last run had. "Make it fit" lowers settings until there is room.
- **One place for each setting**: a row there and a row in F10 are the same line of `settings.ini`. A switch in `env.ini` that has a row moves into that row.
- It copies your saves before each start, compiles all shaders at once if you ask it, moves the folders, and says in words why the game ended.
  [launcher/README.md](launcher/README.md) has the rest.

### Controller, mouse and keys

DualSense haptics and the pad's speaker by cable and by Bluetooth as on the PS5, triggers, light bar and touchpad, each with a row in F10. Fidelity's keys, a mouse camera
without steps, walking and radio keys, and options for the map.

---

## When something goes wrong

**Please tell us how it ran, also when it ran well**, on [RUM's page on RecompLauncher](https://recomplauncher.com/game/rum), with your card and your settings, and send the log if you can.
We have one PC to test on, so every other card is known only from you, and others with your card look there first.

1. In the launcher: **Logs**, **Logs for a bug report**, **Zip**. It takes your Windows user name out and sends nothing by itself.
2. Attach the zip to your report on RecompLauncher, in #test-reports on [our Discord server](https://discord.gg/k7pGVJbyj7) or [our Fluxer server](https://fluxer.gg/8gVyE6ZW), or to an [issue here](https://github.com/rumlauncher/Rum/issues), with a line on what you did and what you saw.

The log is `logs\play.log`. Its first lines name the build, and a warning that ends in ": left out" says what did not fit the game.

| What | What it means |
|---|---|
| Code 0 | It ended, or it was running already: then its window comes to the front. |
| Code 1 | It cannot start. The log has the reason. |
| Code 3 | The game gave up. The last lines of the log say where. |
| Code -2005270523 (`0x887A0005`) | The graphics card stopped answering. Up to version 3 ray-traced lamp shadows on Full did this to some players; version 4 ended it for the one who still had it. Should it happen to you with them on Full, put them on Default. The next start asks whether to write more into the log. "Yes": the game may run much slower that time and a little slower the next four; if the card stops again, send `logs\play.log` before you start the game again (each start writes it anew). "No", or no answer in 30 seconds: the game starts normally. A new driver, or frame generation or Ray Reconstruction switched off, may help, too. |
| Code -1073741819 (`0xC0000005`) | It crashed. `crashes.log` in `%LOCALAPPDATA%\Hustler\data\7952987A` says where. |
| Code -1073741515 or -1073741701 (`0xC0000135`, `0xC000007B`) | A file is missing: the Visual C++ runtime, or `bin\hustler_game.dll`. |
| "no low addresses are to be had" | The game takes them before anybody else does, so this should not come up any more. If it does, "bottom-up ASLR" is switched off for `hustler.exe` in Windows. In a PowerShell started as administrator, `Set-ProcessMitigation -Name hustler.exe -Enable BottomUp,HighEntropy` switches it on (CoinToss's answer to it). |
| It stutters | The first two or three starts still make shaders. After that: did the graphics driver change? `COMPILE-ALL.cmd` makes them all at once. |
| Something looks wrong | `LARP_PC_RENDER_FIDELITY=0` in `env.ini` gives all shaders back to Hustler. If it is gone then, please say so with a picture; docs/FIDELITY.md has more switches of this kind. |
| Dark curved lines on clothes, grilles or fences | F10, page Textures, "Texture sharpness": `nyquist`, then `softest`. |
| The card's memory is full | After long play that is as it should be: textures are kept while there is room, and go when it is wanted. If the game stutters with it, take Texture detail in F10 down, or `LARP_STREAM_BUDGET_MB=6236` in `env.ini` (less for smaller cards: textures and shapes get coarser). |

Do not delete `%LOCALAPPDATA%\Hustler\cache` or `%LOCALAPPDATA%\D3DSCache`, and do not rename or move `bin\hustler.exe`: all shaders would be compiled again.

## Switches

What is not in F10 is a switch in `env.ini` beside `START.cmd`: [docs/SWITCHES.md](docs/SWITCHES.md).

## Building

1. Get this repository into a folder of its own.
2. From the `bin` of [CoinToss's release](https://github.com/codyrainy1/hustler-by-cointoss/releases/tag/v1.0.0) copy `render.pack`, `render.pipelines`, `D3D12`,
   `streamline` and `dlss` into this folder's `bin` (and `winmm.dll` for frame generation on an RTX 30 card).
3. Start `BUILD.cmd`. It needs [Rust](https://rustup.rs) and Visual Studio's C++ build tools. Then go on with the launcher, as above.

`BUILD.cmd` builds for your PC's processor. `BUILD.cmd znver5`, `znver4` or `x86-64-v3` build for Ryzen 9000, Ryzen 7000, or anything with AVX2; do not start one of these on an
older processor. It is the same as

```bat
set RUSTFLAGS=-C target-cpu=znver4
cargo build --release --locked -p hustler-game
```

and copies `target\release\hustler_game.dll` to `bin`, and `target\release\hustler.exe` to `bin\hustler_builder.exe`. The launcher is built after that and copied to
`Rum.exe` beside `START.cmd`.

| | |
|---|---|
| `apps/game` | `hustler_game.dll`, in which the game's PC program begins, and the tool that makes that program |
| `crates/hustler-*` | renderer, system, input and sound |
| `crates/larp-*` | what lies below: executables, the game's containers and settings, texture and sound formats, and Fidelity's shader translator |
| `launcher` | [the launcher](launcher/README.md), a workspace of its own |
| `docs` | [FIDELITY.md](docs/FIDELITY.md), [SWITCHES.md](docs/SWITCHES.md), and how it works: [PC_RENDER.md](docs/PC_RENDER.md), [PC_SYSTEM.md](docs/PC_SYSTEM.md) |
| `locales` | the menu's languages |

---

## Credits

### What this branch stands on

| | |
|---|---|
| **CoinTosser** | Hustler, the PC version of the game's program: renderer, system, sound and input. Version d137. All credit for Hustler goes to them. |
| **CoinToss** (codyrainy-bit) | The build of Hustler this branch starts from, with DLSS, HDR, Reflex, frame generation, F10 settings and builds for each kind of processor. |
| **skodar** | Skodar FrameGen, and the copy of Hustler's source. |
| **VODKA** (skuza-oss/vodka, by skuza and its contributors) | What Hustler began from (0.7.0), itself a fork of larp. |
| **LarpCity** and its contributors, **CNF** (`larp`), **VIctory** (Marvisak), **Darner** (tyr0nsur) | What Fidelity began from. The people are named in [LarpCity's credits](https://git.gtahub.st/808squigg/Fidelity/src/branch/Perftest/LARPCITY-README.md#credits-contributors--license). |

### What Fidelity takes from others

| Project | What Fidelity takes from it |
|---|---|
| LarpCity (larpcity/larp) | Pull requests 2811 (cafeoh, PoPoGH), 4123 (volkra; found and bisected by garlique), 4426 (aptenstudio), 2998 (geektechniquestudios), 4059, 4133, 5464, 6887, 5484, 2096, 6294 and 5604 for the fixes; 3863, 4910, 4434, 2697, 6124, 6276 (yahiake), 3825, 4178 (ExzoTikStyle), 4726 (Altroo), 995 (Logan1h), 2335 (SteamEngineAmur) and 3600 (subbon) for the speed-ups. The shorter float forms with the check of the card’s 16-bit conversion, and pull request 772 (fewer barriers in 64-lane programs, as ported by LarpRTX). Pacing frames by the title’s cap, and the vignette option. The order of the water’s ripples (pull request 106, Dr.Jumbled). The larger pool of draw records (371, ExzoTikStyle and vanya890, after sanleesam's in VODKA 3802). The interface apart from generated pictures (1971), a film’s bars (2061, SophieTheDoe and kowalskies), the map under the mouse (3562, 2756, 4276, 6492, 6508), owned add-ons (523, wh1trope). |
| VODKA's launcher (skuza-oss/vodka) | The layout of RUM's launcher from v0.0.8 on, and the numbers its memory estimate is made with. |
| Tequila (recompdev/tequila) | What the PS5 Pro preset sets; and, by way of it, from LarpSandwich Native (MochaMishu), the soft coming of what loads in sight. |
| Vodka (skuza-oss/vodka) | Constants that NVIDIA's driver cannot answer with old values (pull requests 3213 by shiroaki193 and 3894 by subbon, who do it as a shader is translated; here it is done to Hustler's finished ones). Which way of handing values over between halves of 32 gives dots and trails in reflections (2835 by HombaGay420 and 3213). Which two programs put dark squares on sunlit ground, and in which form they do not (0.7.3; PandaChanMan, 60un in 2565 and ripsnortntear in 2571). That the draws of lit windows far away have to wait for what picks them, and which barrier does it (issue 3340 by Obuk0, 4360 by BUZZARDGTA). The streaming pressure (`engine/pressure.rs`): far textures get coarser while the card’s memory is short, also after LarpCity’s pull request 5691. Descriptor reuse, command-list scheduling and object lifetimes, early submission, BCPack decoding (Sergey Aksenov’s fast-bcpack), grouped buffer reads (adapted from Arkenoz), not catching up after a late frame (from recompdev/tequila), skipped repeat geometry decodes, and water reflections at GI Ultra (from Nerr’s larp-nerr via aqu1nex, with PoolBoyVI’s and TibixDev’s fixes). |
| GIMZZY | Early submission (sendprep), as Vodka ships it. |
| larp-rt-ultra (sov87, aqu1nex, Nerr) | The GI Ultra dot-grid fix and shutdown guard, the reflection range values (with Frontier), the level between High and Ultra, and finding the Ultra+ level. |
| Frontier (cuddlyblanket/larp-frontier) | The reflection range values (with larp-rt-ultra), Affluentlizard’s two lines for local-light tiles, and the DualSense haptics (after LarpCity 3116 by a-elkaim and 3351 by Fama Roman, and Chris346logo’s dualsense-ps5-parity). The haptics hook is lobomfz’s. |
| DualSense PS5 (StuartVoid/dualsense-ps5-compatibility 1.2.3) | The pad's speaker over Bluetooth, haptics there without gaps and with a buffer that can be chosen (found by hiddengecko0451, with vingt-2's measurements), leaving the phone in headphones, also behind SteelSeries Sonar (r1vage), and the check of a slow link (after swad231's in VODKA 518). The reports are after awalol's DS5Dongle and Sdore's SAxense. |
| Hyperport (mr-zetra, crediting sov87) | Combining the two halves of local-light shadow tiles. |
| larp-more-better | Achievements: their names and texts, the chime, the quiet first minute. The characters' network in two programs, eight places for a frame's sound commands, and the driver's shortest queue. The release build settings (whole-program optimization, AVX2) and 2 MB memory pages, with the script that allows them. The idea of a plain multiply where the numbers allow it, and constant buffers read at shifted rows (also in Vodka). Ray structures built to be traced fast, the mouse camera that loses nothing, and the shadow of hair in the sun (by way of Beer, which checks more of the code it changes). |
| LarpCeption (larpalpatin) | The second texture detail bias. |
| Legend (fixafail) | GI Ultra's probes that read their own block, and one-tap textures that stay sharp. |
| dariusnv, after LarpCeption, hako and VI-M (moritz-eckhard-nickel); luoshengjin (Darner 1161) | The probes' light over time without trails behind what moves. |
| bandaid (dasidk) | libdeflate for DirectStorage. |
| Fidelity-Enhance and bandaid-enhance | The launcher, in the look of Kelvaroq's. Its faces are Plus Jakarta Sans and JetBrains Mono (SIL Open Font License 1.1). |
| egui and eframe (Emil Ernerfeldt; MIT or Apache 2.0) | The launcher's window. |
| Coroq (InternalEXE/coroq) | Glass seen from under water. |
| r3d | Shadows of more than 16 lamps in one block of the screen (pull request 10 to Fidelity). |
| Tempo (sethwololo/tempo), AlchemistVI (Lebrontosaur/AlchemistVI), Vodka (skuza-oss/vodka) and jaxe (MrEikka/jaxe) | How Intel's XeSS frame generation is spoken to: Tempo's port, which is from Vodka and that from jaxe, and AlchemistVI's. |
| Intel (XeSS SDK; Intel Simplified Software License) | XeSS frame generation and XeLL, as its own files in `bin\xess`, unchanged. |
| Tempo (sethwololo/tempo), after funk-larp (funkyraptorzz), larp-frontier and larp-rt-ultra (sov87) | Finding that ray-traced lamp shadows turned on in a game that began without them end it, and why. Finding and fixing the light squares over reflections after GI is lowered from Ultra. |
| Darner (trustno1-coder) | Fewer stutters: a log that no frame waits for, shaders of what fades in made before play, and no wait for texture rows that can come later. The notice while shaders are built. More room for render targets. |
| crsN (crsn-nightlight-fix) | The Nightlight Fix: lit windows and street lamps at night. |
| PengVIn | The phone’s light, and flowers that blinked. |
| VIctory-Hydra (ToLIManl) | The frame reset at a change of settings, and draw distance that stays. |
| VI-Ultrawide (outcome), Darner (DexNom, TrustNo1), 808squigg | The wide picture: the camera’s shape and the sizes, the pictures and menus, the map. Big passes in parts (Darner 983; the probes’ rays by 808squigg). |
| beer (Foxhound) | Water and glass for Ray Reconstruction, and a ray for every point at every quality. |
| SASKOMANDO | Finding the turning speed limit. |
| C-GDev | Skipping films (after XCL). |
| VIctory-NVIDIA | Telling the game’s watchdog that shaders are still being made (1428). |
| Z-ROX and Zettrox | The page the trainer and a pad share. |
| Victory-Suspect, skodar | New beginnings for frame generation, and its camera. |
| The author of “Fidelity, a third faster” | Finding, and measuring on an RTX 4090, that constant buffers showed old values behind the game’s barriers (cars flickering green), and the fix; the right copy of a buffer view read as constants. The idea of `LARP_FAST_MULTIPLY`. |
| OverkillLabs3’s PS5 research (VI-Patch issue 42) and VIctory-Hydra (ToLIManl) | The names of the terrain and hair quality settings, and where the game reads the hair one. |
| AMD FidelityFX Super Resolution 1 (MIT) | Sharpening: its RCAS. |
| NVIDIA Image Scaling (MIT) | Sharpening, until version 5. |
| Checked against | Ray Reconstruction reads the game’s surface data the same way as LarpCity pull request 5866, Rick’s dlssrr.rs and Frontier’s guide decode (as sov87’s patch shows it). |

Not everything in that table is still in use here: some of it sped up the translation of the console's work, which Hustler does without. The names stay. Source files
name where their parts come from.

**There are no game files in this repository, and there never will be.** `bin\hustler.exe` is made on your PC from your own copy of the game, and so are the shaders Fidelity
translates.

Licence: GPL-3.0-or-later ([LICENSE](LICENSE)). It is not affiliated with or endorsed by the game's developer or publisher.
