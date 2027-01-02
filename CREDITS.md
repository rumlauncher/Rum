# Credits

RUM is put together by **the RUM project**, with code written by Claude (Anthropic). Almost everything in it was made by the people below. This page says whose
work it is, what was taken, and from where. The license is theirs too: [GPL-3.0-or-later](LICENSE).

If your name is missing or something is wrong, say so and it will be put right.

## The line it comes from

Each stands on the one below it.

| Project | By | What it is here |
|---|---|---|
| [Fidelity on Hustler](https://git.gtahub.pk/808squigg/Fidelity) (branch `Hustler`, tag `hustler-5`, 776afa64) | **808squigg**, with commits by **trustno1-coder** (4), **codyrainy-bit** (4) and **r3d** (1) | What RUM is a fork of: the picture, Ray Reconstruction, ultrawide, controllers, F10 menu, launcher |
| [Hustler by CoinToss](https://github.com/codyrainy-bit/hustler-by-cointoss) | **CoinToss** (codyrainy-bit) | The build of Hustler that Fidelity starts from: DLSS, HDR, Reflex, frame generation, F10 settings |
| Hustler d137 | **CoinTosser** | The PC version of the game's program: renderer, system, sound, input. All credit for Hustler is theirs |
| Skodar FrameGen | **skodar** | Frame generation, and the copy of Hustler's source |
| [VODKA](https://git.vodka.build/skuza/vodka) | **skuza** and contributors | What Hustler began from (0.7.0) |
| [LarpCity](https://github.com/larpcity/larp) | its maintainers and contributors (named below) | What Fidelity and VODKA began from |
| larp (commit 1c2a608) | **CNF** | The first of them |
| [VIctory](https://github.com/Marvisak/VIctory) | **Marvisak** and contributors | The compatibility layer larp began from |

## What RUM itself took

| In RUM | From | By |
|---|---|---|
| The light of the lamps on the picture, written anew (`shaders/native/48e74d16cbfa45e3.pixel.hlsl`) | [Tequila](https://github.com/recompdev/tequila) 1.0.0, in the form of [Mandy](https://git.gtahub.pk/Mandy/Mandy) b6400f46 (GPL-3.0) | **recompdev** and Tequila's contributors; **Mandy**'s |
| The switch for key threads one step up (`system/threads.rs`) | [Darner](https://git.gtahub.pk/TrustNo1/Darner) 701f55a3 (GPL-3.0-or-later) | Baphomet, **TrustNo1** |
| 176 programs written anew for the card (`shaders/native`), how they are let in (`render/native.rs`), and that one mesh program does for all that are the same (`render/pack.rs`) | [Tequila](https://github.com/recompdev/tequila) 1.1.0, `shaders/native` (GPL-3.0-or-later) | **recompdev** and Tequila's contributors |
| How the F9 panels and the F10 menu are laid out and what F9 says (`panels/figures.rs`, `panels/menu.rs`). The code and the look are ours | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued), `larp-overlay` (GPL-3.0-or-later), and [Tequila](https://github.com/recompdev/tequila) 0.8.0 (GPL-3.0-or-later) | **ClemEsBot1** and **recompdev**, and the contributors of both |
| Textures move out of a heap only when the others have room for them, and a full card keeps one empty heap (`render/files_card.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 738fa445 and `finds_room` (GPL-3.0-or-later) | **TrustNo1** and Darner's contributors |
| Heaps for textures made without memory and outside the lock (`render/files_card.rs`), memory given back on a thread of its own (`render/away.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 529881de and e2781bed (GPL-3.0-or-later) | **trustno1-coder**; found and measured by **Baphomet**'s agent |
| A draw that waits for a pipeline has its neighbours made too (`render/ahead.rs`, `render/programs.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 8f43f8d4 (GPL-3.0-or-later) | **trustno1-coder** |
| What Windows put away unseen comes back (`render/strayed.rs`, `Card::strayed`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) dadeba34 (GPL-3.0-or-later) | **TrustNo1** |
| More room for script objects (`engine/object_room.rs`), short waits for textures written again and again (`render/views.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) bc59b57d and edfb76ca (GPL-3.0-or-later), by way of [Tequila](https://github.com/recompdev/tequila) 68c3becd and 27b9f87b | **TrustNo1** |
| The count of the picture's brightness waits until the old one is emptied (`render/exposure.rs`) | [Tequila](https://github.com/recompdev/tequila) f8be5fa3 (GPL-3.0-or-later), after larp-more-better v0.6.1 | **recompdev** and larp-more-better's contributors |
| Seven loops of the engine's jobs in fewer cycles, with the same results, and their tests (`engine/tick`) | [Tequila](https://github.com/recompdev/tequila) 1.1.0, 156812b6, `engine/tick_*.rs` (GPL-3.0-or-later) | **thefrizzynero** and **recompdev** |
| Far and hidden people, traffic and sound are brought up to date less often, a switch that is off (`engine/fast_sim`), and its test rig (`engine/real.rs`) | [Warp](https://git.gtahub.pk/Lumice/warp) 0.1.8 (GPL-3.0-or-later), there after PengVIn 8462b442; the rig from LarpSandwich Native 0.2.0 | **Lumice**; **joshdude** and PengVIn's contributors; LarpSandwich Native's contributors |
| Command lists give memory back that is much too large for what comes (`render/submit.rs`) | [Warp](https://git.gtahub.pk/Lumice/warp) 0.1.8, da5ea8a6 (GPL-3.0-or-later) | **Lumice** |
| The dots that thin leaves, hair and shadows out run on for 64 pictures (`render/long_noise.rs`) | LarpSandwich Native (GPL-3.0-or-later), by way of [Tequila](https://github.com/recompdev/tequila) f3261883 | LarpSandwich Native's contributors and **recompdev** |
| Cars, people and things at the edge of the ray-traced reflections stay in them (`engine/steady_reflections.rs`) | [Tequila](https://github.com/recompdev/tequila) bb9ef7a5, 8c5f2b34 and 69ede667 (GPL-3.0-or-later) | **Marc Mas** and **dd-drs** |
| Light around the pointer in the launcher's cards and along their edges (`launcher/src/theme.rs`). The idea; the code is ours | [Tequila](https://github.com/recompdev/tequila) 1.1.0, `launcher/src/tequila-ui.css` (GPL-3.0-or-later) | **recompdev** and Tequila's contributors |
| All builds of ray structures on the graphics queue work in one buffer (`render/rays.rs`, `render/handed.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 4cc5eefa and ec2e9cd3 (GPL-3.0-or-later) | **Avngr001**, **TrustNo1** and Darner's contributors |
| How the achievement notice moves: it drops in, a card opens out of it, a light runs over it, it goes up again (`panels/notice.rs`). The drawing is ours | [Tequila](https://github.com/recompdev/tequila) 1.1.0, `overlay/trophy.rs` (GPL-3.0-or-later) | **recompdev** and Tequila's contributors |
| A texture is given back once others wrote over every page of memory behind it (`render/textures.rs`, `system/memory.rs`), and structures for rays keep a normal for each triangle instead of its corners (`render/structures.rs`, `shaders/rays.hlsl`, `shaders/fidelity/rt_face.hlsli`) | [Xiaohu](https://github.com/larpxiaohu/xiaohu-launcher) 4.2.4 (GPL-3.0) | **larpxiaohu** |
| The rings, the columns for the processor's threads and the split input delay of the F9 panel (`panels/figures.rs`). The idea, from a picture of it; the code and the drawing are ours | CNF 2.0 | **CNF** |
| The launcher's Multiplayer page, and what the System page lists. The idea; the code is ours | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) (GPL-3.0-or-later) | **ClemEsBot1** and its contributors |
| Multiplayer itself. Not in RUM's download: the launcher fetches it from its makers when the player asks | [FasterMP](https://fastermp.app) (GPL-3.0-or-later) | the **FasterMP** project |
| The host for bigger mods. Not in RUM's download: the launcher fetches it from its maker when the player asks | [VISE](https://github.com/letilav0/VISE) (MIT) | **letilav0** and its contributors |
| A life and business sim, a mod for VISE. Not in RUM's download: the launcher fetches it from its maker when the player asks | [Vice Living](https://github.com/pictoe/vice-living) (no licence stated) | **pictoe** |
| Small gameplay additions, a mod for VISE. Not in RUM's download: the launcher fetches it from its maker when the player asks | [Vice Fixes](https://github.com/ttolerantss/ViceFixes) (MIT) | **ttolerantss** |
| Map and comfort additions, a mod for VISE. Not in RUM's download: the launcher fetches it from its maker when the player asks | [leaveret's QoL](https://github.com/leaveret/leaverets-qol) (MIT) | **leaveret** |
| Places scripts name stay named (`engine/steady_areas.rs`) | [Tequila](https://github.com/recompdev/tequila) pull request 241 (GPL-3.0-or-later) | **mayathaim-hue** |
| A list of what is often drawn with comes along, so that a first visit does not wait for the disk (`render/ahead.rs`, `render/often.bin`). The code and the names are ours | The idea: LarpSandwich Native; the way: Water, and [Tequila](https://github.com/recompdev/tequila) dd0e5cd4 and e2d82e77 (GPL-3.0-or-later) | **MochaMishu**, **WaterFB** |
| Room for more jobs (`engine/spare_jobs.rs`), a bound for the screen's particles (`render/parts.rs`) | Mandy (git.gtahub.pk/Mandy/Mandy) 1f0ebf53 and 7398b545 (GPL-3.0-or-later) | **OreoFR** |
| The frame limit holds a frame before its update: the idea, and the driver's own limit, now a switch (`streamline/mod.rs`); and the line of finished frames before the screen is drained (`render/pace.rs`) | Mandy (git.gtahub.pk/Mandy/Mandy) 75436505 and 1af8c477 (GPL-3.0-or-later) | **OreoFR**; **Tweek** |
| Large buffers are copied only as far as the engine wrote (`render/written.rs`) | Mandy (git.gtahub.pk/Mandy/Mandy) 6ef00b43 (GPL-3.0-or-later) | **Tweek** |
| Ray Reconstruction is told nothing of the light under skin, which cost skin its detail (`render/rr/mod.rs`), and reads what skin, hair and thin cloth mirror by their kind (`shaders/rr_guides.hlsl`) | [Tequila](https://github.com/recompdev/tequila) d3048c85, after NEAT 0b50429, by way of Mandy f1b5f57c (GPL-3.0-or-later) | **recompdev**; **OreoFR** |
| The frames' data may lie over the border of two windows (`render/space.rs`). The idea; the code is ours | [Tequila](https://github.com/recompdev/tequila) pull request 224 (GPL-3.0-or-later) | **PPDzero-QA** |
| The frame rate scripts are told (`engine/script_rate.rs`) | Coroq dd078818, by way of [Suspect](https://github.com/DKSus17/Suspect) (GPL-3.0-or-later) | **InternalEXE**; **DKSus17** |
| Loading buffers go back after a rush (`render/files_card.rs`) | [tequila-3070](https://git.gtahub.pk/jestermaxxer/tequila-3070) 23529203 (GPL-3.0-or-later) | **jestermaxxer** |
| Neural rendering (how NVIDIA's library is called, the shader, when it rests), `Balanced` texture sharpness, the limit for kept textures, the CPU profiles | [Tequila](https://github.com/recompdev/tequila) 0.7.1 (GPL-3.0-or-later); neural rendering there is after Darner | **recompdev** and Tequila's contributors, **TrustNo1** (Darner) |
| Far textures get coarser while memory is short, only with a limit (`engine/pressure.rs`) | VODKA's streaming pressure, after LarpCity pull request 5691 | **skuza** and VODKA's contributors; the authors of 5691 |
| The 6 GB limit's idea, and the settings `Stream Live` starts from | [SHADDER](https://github.com/shadder6/SHADDER) v11 | **shadder6** |
| What programs write stays in the card's memory | Fidelity 89c22d6e | **808squigg** |
| Lists that every frame reads stay on the card (`render/views.rs`) | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) d4c75bad, after [Darner](https://git.gtahub.st/TrustNo1/Darner) pull request 1180 | **ClemEsBot1**; **Baphomet** |
| Missing script lists, a frame pool asked too early, the stop over slow frames (`larp-loader`: `parachute_guard.rs`, `title_breaks.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 94172d25ee, e9f9f3601c and 973d06ffa8, by way of [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) 1.1.3 (pull request 274; GPL-3.0-or-later) | **TrustNo1**; **Sanjxz** |
| Pipelines foretold before play (`render/kin.rs`), whole cube pictures, F10 with empty texts | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) pull requests 630 and 627, and 02cf4ede (GPL-3.0-or-later) | **akswfwq** (630), **Sinkleberg** (627), **ClemEsBot1** (F10, found by **YourDevil54**) |
| Threads that load textures and memory go before the engine's workers, a switch that is off (`system/threads.rs`, with its test) | [tequila-3070](https://git.gtahub.pk/jestermaxxer/tequila-3070) 5789e9a6 (GPL-3.0-or-later) | **Marc Mas**, in jestermaxxer's fork |
| Short addresses that do not run out in long sessions, copies of constants that follow (`render/space.rs`, `render/views.rs`) | [Warp](https://git.gtahub.pk/Lumice/warp) 82038774, 5c1a7ff8, 55e59e07 and 64f39a9c (GPL-3.0-or-later) | **Lumice** |
| Smaller heaps for textures, smaller pools for materials and copied constants (`render/files_card.rs`, `render/pool.rs`, `render/views.rs`) | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) 55d7f3f5 (GPL-3.0-or-later) | **ClemEsBot1** |
| Holes in heaps that count as room only for a while; a script's picture is released to the end (`render/files.rs`, `engine/textures.rs`) | [Vodka Continued](https://git.gtahub.pk/ClemEsBot1/vodka-continued) 854f9354 and 2eb0fbc9, the second after smasimar's 37b2b2ae (GPL-3.0-or-later) | **Sinkleberg**; **Ibn_razzi**, **smasimar** |
| Where the engine counts its ten kinds of streamed things (`system/streamed.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) 64dfaa6a and 6d57e379 (GPL-3.0-or-later) | **TrustNo1** |
| Room for the engine before its watch over a too small pool stops the game (`system/cap.rs`, `system/streamed.rs`) | [Yotikz](https://github.com/Kosko4578/yotikz) f6885cfe, v4.5.2 (GPL-3.0-or-later) | **Kosko4578** |
| A part of the launcher's Spanish, Brazilian Portuguese, French and German (`launcher/lang`), from the F10 menu's `locales` | Fidelity | **808squigg** and Fidelity's translators |
| The F9 panel's place and size come with its picture (`render/screen.rs`, `shaders/screen.hlsl`) | Fidelity f3bd86bb | **808squigg** |
| Large targets stay on the card longest, as Windows ranks them (`render/card.rs`) | [larp-more-better-6gb](https://git.gtahub.pk/IffyChan/larp-more-better-6gb) b8eae88d and 61595ca4 (GPL-3.0-or-later), after [Darner](https://git.gtahub.st/TrustNo1/Darner) pull request 1180 | **IffyChan**; **Baphomet** |
| The F9 graph stands still with frame generation; sharpening by AMD's RCAS | Fidelity bb745857 and accd9dc4 | **808squigg**; RCAS by **AMD** (FidelityFX Super Resolution 1, MIT) |
| Achievements: names, texts, the chime, the quiet first minute | [larp-more-better](https://git.gtahub.pk/larp-more-better/larp-more-better) | **larp-more-better** and those it credits (below) |
| Two programs for the characters' network (`render/characters.rs`, its shader, `engine/characters.rs`), eight places for a frame's sound commands (`engine/sound_slots.rs`), the driver's shortest queue behind Reflex | [larp-more-better](https://git.gtahub.pk/larp-more-better/larp-more-better) 0.9.0 and 0.9.1 (GPL-3.0-or-later) | **larp-more-better** and those it credits (below) |
| The look at what other programs hold of the card when the game starts (`system/beside.rs`) | [Yotikz](https://git.gtahub.pk/github/Kosko4578--yotikz) 4.4.1, 206b4a4c (GPL-3.0-or-later) | **Kosko4578** |
| The distance as sharp under DLSS as in a full picture (`shaders/fidelity/68029c67dca01425.compute.hlsl`), sharp textures while driving fast (`engine/speed_textures.rs`) | [Yotikz](https://git.gtahub.pk/github/Kosko4578--yotikz) 4.4.2 and 4.4.3 (GPL-3.0-or-later) | **Kosko4578** |
| Hair of strands one drawn pixel wide under Ray Reconstruction, not blurred close by (`larp-shader`, `emit/strands.rs`) | LarpSandwich Native, by way of [Darner](https://git.gtahub.st/TrustNo1/Darner) 9b25fa7a (GPL-3.0-or-later) | **MochaMishu** found and measured it; **trustno1-coder** |
| Fire on the ground: points beside a triangle leave at the end of their list (`larp-shader`, `emit/by_hash.rs`; the idea and which programs, the code is ours) | [Dagorhir](https://github.com/dagorhir-larpiest/dagorhir) c2516b3, [Rafx-Nvidia](https://github.com/FaelSemW/Rafx-Nvidia) 5f88fac, [Coroq](https://git.gtahub.pk/InternalEXE/coroq) 89c17414 (GPL-3.0) | **Dagorhir**; **FaelSemW**; **InternalEXE** |
| Textures as fine as the screen shows them under DLSS (`engine/output_textures.rs`) | [larp-more-better pull request 887](https://github.com/larp-more-better/larp-more-better/pull/887) (GPL-3.0-or-later) | **davemathews12** |
| Idle drawn-to textures that move beside the card and back (`render/beside.rs`, `render/textures.rs`, `Views::moved_on`) | [Anachronic](https://git.gtahub.pk/LITH/anachronic) 1.0.2, `render/drawn_limit.rs` (GPL-3.0-or-later) | **LITH** and contributors |
| Frame generation gives its memory back when it is turned off (`streamline/release.rs`), a buffer's memory waits from its last use (`render/space.rs`), writable typed buffers end where they end (`render/decode.rs`) | [Fidelity on Hustler](https://git.gtahub.pk/808squigg/Fidelity) 4dc8b9da, after [Anachronic](https://git.gtahub.pk/LITH/anachronic) 1.0.2 (GPL-3.0-or-later) | **808squigg**; **LITH** and contributors |
| A texture let go before its upload is no longer kept uncounted (`render/files.rs`); memory for structures for rays is made whole or not at all (`render/field.rs`) | [Fidelity on Hustler](https://git.gtahub.pk/808squigg/Fidelity) b294d0d3 (GPL-3.0-or-later) | **808squigg** |
| Buffers' memory in heaps of 1 MiB (`render/space.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) pull request 1249 (GPL-3.0-or-later); CoinTosser's Hustler d222 has the size as well | **tikD1337**; **CoinTosser** |
| The engine's own async compute beside eight recording threads (`engine/parallel.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) pull request 1351 (GPL-3.0-or-later) | **MULDER** |
| Car detail distance (`engine/car_detail.rs`) | [Darner](https://git.gtahub.st/TrustNo1/Darner) pull request 1222 (GPL-3.0-or-later) | **Voryn** |
| A car's list of places cut to its reader's room (`engine/car_places.rs`) | Vilocity adee6029 (GPL-3.0-or-later) | **Voidopcode** |
| Mostly empty memory heaps are emptied and given back (`render/space_drain.rs`). The idea only, no code | DXVK, D3D12 Memory Allocator, PengVIn | **Philip Rebohle** and DXVK's contributors; **AMD**; **joshdude** and PengVIn's contributors |
| The indirect light keeps its history at its lowest setting (`shaders/fidelity/34fb51b8a0312e82.compute.hlsl`) | Mandy (git.gtahub.pk/Mandy/Mandy) 873a2e5d (GPL-3.0-or-later) | **OreoFR** |
| Single glaring points held to the light around them before Ray Reconstruction (`shaders/rr_glints.hlsl`, `render/rr/guides.rs`) | Nerr (git.gtahub.pk/Nerr/larp-nerr) 2cb070bb (GPL-3.0-or-later) | **beefsugar** |

RUM's own: unused images give their memory back, idle images go to ordinary memory, the code that empties heaps, reading achievements from the game's own
table, the launcher's layout and art, and the profiles.

Read for ideas or compared with, nothing taken: Longshot (MagicBeanDev), hustler-amd, Coroq (InternalEXE), RUVODKA, SHI8, larp-lnx-xsp, Optimum, ApexVI and Visix.

## The people of the projects above

As those projects name them, plus who wrote the commits that were read. Names are written as they write them.

**LarpCity**, reviewing, graphics, shaders, memory and stability: vanya890, ZerefDragnee1l, Kal0s-design, weidana678-star, snakeed, erdtreefaithful, yyc160,
kadiratesdev, ambrosia-works, Lakanya, smacket-dev, prikhi, SteamEngineAmur, ExzoTikStyle, unluckiestly, mikakod, az1111mb, HolyRoses, DriifterSelf, Logan1h,
iws322112, rtho782, kirksw, talfour, Sans0001010, owsware, Bud-Open, Mitto.
AMD and forks: Dyll-Dot, Skilletz-ttv, Spo7ty, iceboerg00, Bov3rs, Zelbrad, StormicK, MrStuffnStuff.
Linux: cadae, r32601366.
Controls, ultrawide, interface and languages: greedtv92, IndianStalker, Kassadd, 860776819, Logard0, Lynat1k, Wraithstalker90, H-Bole, Magn-coder, SheppardX,
Omnicrash, compl3xity1337.
Moderators: Xinsys, NotPecunia. Reference for behaviour: XCL by ivall and contributors.

**Darner**: TrustNo1 (trustno1-coder), tyr0nsur, DexNom, Baphomet, luoshengjin and contributors.

**VODKA**, as its guide names them: skuza, frizzynero (Whiskey), oVolkra, wh0am-i, borxR, YCX81, CreativeNa, VGLALALA, joshdude (PengVIn), EmanuelErnesto,
larpalpatin and REA (LarpCeption), cuddlyblanket (larp-frontier), mythical, SousaTrashBin, MrEikka (jaxe), ByBogdy, notgoodatstocks, ka1qux (Clancy), LinkoArts,
megafist-dragon, affluentlizard, Zedjones, iws322112, lucasreis1, geektechniquestudios, rinsrevenge, TrustNo1 (Darner), ZiZc3 (VI-Patch), roystonfernz21,
gamingwithhomie (Community Enhanced larp), outcome (VI-Ultrawide), dashdogy (MFG-Unlocker, which the launcher offers to RTX 20 and 30 cards), SpaYco (OceanDrive), GIMZZY, Chris346logo, twinsticks, lobomfz,
vingt-2, egormanga (SAxense), Nielk1, RicerBoy (DropItLikeItsHot), Androtim (MiniXS), CaullenOmdahl (Boxon).

**Vodka Continued**: ClemEsBot1, akswfwq, Sinkleberg, YourDevil54, Ibn_batutta (Ibn_razzi), hombagay, rodziggy, groster17800, Nikita-P, xicvz, adwen-007, corych, HabibX34, imbusy, lixonik, zDiazG,
Sanjxz, samblian, ERROR890, finn, FIocker, vanya890, recompdev.

**larp-more-better**: larp-more-better, CuddlyBlanket (larp-frontier, its base), skodar, Beer (Foxhound), Carlos Lopez (clshortfuse, RenoDX), alfredhermesthethird,
EmanuelErnesto, plt-ops, Feroz, Phantom, moistman7, clank, reium, dabiin, pawl, zecadinha.

**Everybody Fidelity took from**, feature by feature (some 60 more people and projects): the table under [Credits in the README](README.md#credits). It is
Fidelity's own and stays as it was.

## Testers and videos

They played RUM and showed how it runs:

| Who | On what | What it brought |
| --- | --- | --- |
| [Bench-ティ](https://www.youtube.com/channel/UC2Gq3-_mOYOTpMDQ4ZXfipA) (YouTube) | RTX 3070 8 GB, RUM v0.0.6 | [Their video](https://youtu.be/mxcb7x_q6tA) showed that frame generation with Intel XeSS does not start, a broken picture at 1440p, a crash early on, and uneven frames |
| [ZeninsTwin](https://www.youtube.com/channel/UC3xf75513Clp3CazH8Go6uQ) (YouTube) | RTX 5060 8 GB, RUM v0.0.1 | [A benchmark](https://youtu.be/V3sDQ0_dmoA) at 1080p with ray tracing and frame generation |

## Libraries and faces

| | |
|---|---|
| libdeflate 1.27 | Eric Biggers and contributors, MIT |
| Opus 1.5.2 | Xiph.Org and contributors, BSD 3-Clause |
| egui and eframe | Emil Ernerfeldt and contributors, MIT or Apache 2.0 |
| FidelityFX Super Resolution 1 | AMD, MIT |
| Rust crates | every one with its licence text: [LIBRARIES.txt](LIBRARIES.txt) |
| Plus Jakarta Sans, the launcher's small face | Tokotype and contributors, SIL Open Font License 1.1 |

## Plays with it, not part of it

[KZIOX REAL](https://libertycity.net/files/file252065.html) by **Kziox**, a mod for VISE. The player downloads it from its page. It is neither in this repository nor in its releases.

[Kerosene](https://github.com/ACDevkit/Kerosene) by **ACDevkit** and contributors (MIT) can be put into `mods`. It is neither in this repository nor in its releases.
Its people are in [its own credits](https://github.com/ACDevkit/Kerosene/blob/HEAD/docs/CREDITS.md).

---

There are no game files here. RUM is not affiliated with or endorsed by Rockstar Games, Take-Two, or any project named above.
