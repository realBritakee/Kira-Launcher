// Kira Launcher demo: sample answers of the launcher, captured from a test copy on 8 Dec 2026
// (paths and PC made neutral; PortWatch VI and BuildWatch texts shortened). Read by demo.js.
'use strict';
window.KIRA_DEMO_SAMPLES = {
 "info": {
  "version": "1.4.7",
  "game": "C:\\Games\\Grand Theft Auto VI\\game\\game_scarlett_master.exe",
  "game_found": true,
  "suggested_runtime": "cnf-amd",
  "language": "en",
  "presets": [
   {
    "id": "amd-quality",
    "name": "AMD quality",
    "hint": "FSR 4 Quality at 1440p, frame generation off, loss guard off",
    "args": [
     "--picture-from-start",
     "--res",
     "1440",
     "--dlss",
     "quality",
     "--set",
     "DARNER_AMD_LOSS_GUARD=off"
    ]
   },
   {
    "id": "amd-quality-fg2",
    "name": "AMD quality + frame generation 2x",
    "hint": "FSR 4 Quality at 1440p, FSR frame generation 2x, loss guard off",
    "args": [
     "--picture-from-start",
     "--res",
     "1440",
     "--dlss",
     "quality",
     "--framegen",
     "2",
     "--set",
     "DARNER_AMD_LOSS_GUARD=off"
    ]
   },
   {
    "id": "amd-native",
    "name": "AMD native",
    "hint": "Full 2560x1440 scene, FSR 4 only smooths edges, frame generation off, loss guard off",
    "args": [
     "--picture-from-start",
     "--res",
     "1440",
     "--dlss",
     "dlaa",
     "--set",
     "DARNER_AMD_LOSS_GUARD=off"
    ]
   },
   {
    "id": "portwatch",
    "name": "PortWatch test",
    "hint": "1440p scene upscaled to the 4K output by FSR 4, frame generation off, loss guard off (for comparing with the PortWatch table)",
    "args": [
     "--picture-from-start",
     "--res",
     "4k",
     "--dlss",
     "quality",
     "--set",
     "DARNER_AMD_LOSS_GUARD=off"
    ]
   },
   {
    "id": "f1-saved",
    "name": "As saved in F1",
    "hint": "Resolution, upscaler and frame generation as saved in the F1 menu, loss guard off",
    "args": [
     "--set",
     "DARNER_AMD_LOSS_GUARD=off"
    ]
   }
  ],
  "preset": "amd-quality",
  "runtime": "cnf-amd",
  "console": "series-x",
  "gpu": "amd",
  "presets_file": null,
  "presets_problem": null,
  "saves": null,
  "logs": "C:\\Users\\Player\\AppData\\Local\\kira\\logs"
 },
 "pc": {
  "checks": [
   {
    "id": "rebar",
    "verdict": "ok",
    "title": "Resizable BAR is on",
    "detail": "CPU window into video memory 16304 MB (full; Vulkan)"
   },
   {
    "id": "driver",
    "verdict": "ok",
    "title": "AMD Software 26.11.2",
    "detail": "AMD Radeon RX 9070 XT, driver 32.0.32029.2010, from 2026-11-18"
   },
   {
    "id": "ram",
    "verdict": "ok",
    "title": "RAM runs at 6000 MT/s",
    "detail": "DDR5, 2 sticks, made for 6000 MT/s."
   },
   {
    "id": "space",
    "verdict": "ok",
    "title": "C: 63 GB free of 782 GB",
    "detail": "Holds the game and Kira's folder."
   },
   {
    "id": "ssd",
    "verdict": "ok",
    "title": "The game is on an NVMe SSD (C:)",
    "detail": "Fast reads: textures arrive in time."
   }
  ],
  "details": [
   {
    "id": "cpu.name",
    "verdict": "info",
    "title": "Processor",
    "detail": "AMD Ryzen 9 9950X3D 16-Core Processor"
   },
   {
    "id": "cpu.cores",
    "verdict": "info",
    "title": "Cores",
    "detail": "16 cores, 32 threads"
   },
   {
    "id": "cpu.cache",
    "verdict": "info",
    "title": "L3 cache",
    "detail": "128 MB (96 + 32 MB, with 3D V-Cache)"
   },
   {
    "id": "cpu.base",
    "verdict": "info",
    "title": "Base clock",
    "detail": "4.30 GHz"
   },
   {
    "id": "cpu.temp",
    "verdict": "info",
    "title": "CPU temperature",
    "detail": "Not available: Windows needs an extra driver to read it, which Kira does not install"
   },
   {
    "id": "gpu.name",
    "verdict": "info",
    "title": "Graphics card",
    "detail": "AMD Radeon RX 9070 XT"
   },
   {
    "id": "gpu.vram",
    "verdict": "info",
    "title": "Video memory",
    "detail": "16 GB"
   },
   {
    "id": "gpu.driver",
    "verdict": "info",
    "title": "Driver",
    "detail": "AMD Software 26.11.2, driver 32.0.32029.2010, 2026-11-18"
   },
   {
    "id": "gpu.rebar",
    "verdict": "ok",
    "title": "Resizable BAR",
    "detail": "On, CPU window into video memory 16304 MB (full; Vulkan)"
   },
   {
    "id": "gpu.pcie",
    "verdict": "info",
    "title": "PCIe link",
    "detail": "Not readable: the card's own switch hides the slot's link from Windows (inside the card: PCIe 5.0 x16)"
   },
   {
    "id": "gpu.hags",
    "verdict": "info",
    "title": "Hardware-accelerated GPU scheduling",
    "detail": "On"
   },
   {
    "id": "live.cpuclock",
    "verdict": "info",
    "title": "CPU clock",
    "detail": "4,890 MHz"
   },
   {
    "id": "live.gputemp",
    "verdict": "info",
    "title": "GPU temperature",
    "detail": "45 °C"
   },
   {
    "id": "live.gpuclock",
    "verdict": "info",
    "title": "GPU clock",
    "detail": "1,638 MHz"
   },
   {
    "id": "live.memclock",
    "verdict": "info",
    "title": "Video memory clock",
    "detail": "2,505 MHz"
   },
   {
    "id": "live.fan",
    "verdict": "info",
    "title": "Fan",
    "detail": "Stopped (the fans stand still while the card is cool)"
   },
   {
    "id": "live.power",
    "verdict": "info",
    "title": "Power",
    "detail": "Not available: the driver does not report it"
   },
   {
    "id": "ram.total",
    "verdict": "info",
    "title": "Installed",
    "detail": "32 GB (31.7 GB usable)"
   },
   {
    "id": "ram.speed",
    "verdict": "ok",
    "title": "Speed",
    "detail": "RAM runs at 6000 MT/s"
   },
   {
    "id": "ram.channels",
    "verdict": "info",
    "title": "Channels",
    "detail": "2 (dual channel)"
   },
   {
    "id": "ram.stick1",
    "verdict": "info",
    "title": "Stick 1 (channel A)",
    "detail": "16 GB DDR5, 6000 MT/s"
   },
   {
    "id": "ram.stick2",
    "verdict": "info",
    "title": "Stick 2 (channel B)",
    "detail": "16 GB DDR5, 6000 MT/s"
   },
   {
    "id": "board.board",
    "verdict": "info",
    "title": "Motherboard",
    "detail": "B650 motherboard"
   },
   {
    "id": "board.bios",
    "verdict": "info",
    "title": "BIOS",
    "detail": "Version 3287, 2025-09-20"
   },
   {
    "id": "win.version",
    "verdict": "info",
    "title": "Windows",
    "detail": "Windows 11 Pro, 26H2, build 26300.10075"
   },
   {
    "id": "win.gamemode",
    "verdict": "info",
    "title": "Game Mode",
    "detail": "On"
   },
   {
    "id": "win.hvci",
    "verdict": "info",
    "title": "Memory integrity",
    "detail": "On. It can cost some frame rate in games; it is turned off in Windows Security > Device security > Core isolation (less protection)"
   },
   {
    "id": "win.power",
    "verdict": "info",
    "title": "Power plan",
    "detail": "Balanced"
   },
   {
    "id": "page.size",
    "verdict": "ok",
    "title": "Pagefile",
    "detail": "40 GB on D: (hard disk), size managed by Windows"
   },
   {
    "id": "display.1",
    "verdict": "info",
    "title": "Display 1",
    "detail": "27-inch display, 2560 x 1440, 144 Hz, HDR off (main display)"
   },
   {
    "id": "drive.c",
    "verdict": "info",
    "title": "Drive C",
    "detail": "NVMe SSD, 782 GB, 63 GB free. Holds the game and Kira's folder."
   },
   {
    "id": "drive.d",
    "verdict": "info",
    "title": "Drive D",
    "detail": "Hard disk, 931 GB, 320 GB free."
   }
  ]
 },
 "lives": [
  [
   {
    "id": "live.cpuclock",
    "verdict": "info",
    "title": "CPU clock",
    "detail": "4,526 MHz"
   },
   {
    "id": "live.gputemp",
    "verdict": "info",
    "title": "GPU temperature",
    "detail": "45 °C"
   },
   {
    "id": "live.gpuclock",
    "verdict": "info",
    "title": "GPU clock",
    "detail": "1,638 MHz"
   },
   {
    "id": "live.memclock",
    "verdict": "info",
    "title": "Video memory clock",
    "detail": "2,505 MHz"
   },
   {
    "id": "live.fan",
    "verdict": "info",
    "title": "Fan",
    "detail": "Stopped (the fans stand still while the card is cool)"
   },
   {
    "id": "live.power",
    "verdict": "info",
    "title": "Power",
    "detail": "Not available: the driver does not report it"
   }
  ],
  [
   {
    "id": "live.cpuclock",
    "verdict": "info",
    "title": "CPU clock",
    "detail": "4,589 MHz"
   },
   {
    "id": "live.gputemp",
    "verdict": "info",
    "title": "GPU temperature",
    "detail": "45 °C"
   },
   {
    "id": "live.gpuclock",
    "verdict": "info",
    "title": "GPU clock",
    "detail": "1,638 MHz"
   },
   {
    "id": "live.memclock",
    "verdict": "info",
    "title": "Video memory clock",
    "detail": "2,505 MHz"
   },
   {
    "id": "live.fan",
    "verdict": "info",
    "title": "Fan",
    "detail": "Stopped (the fans stand still while the card is cool)"
   },
   {
    "id": "live.power",
    "verdict": "info",
    "title": "Power",
    "detail": "Not available: the driver does not report it"
   }
  ]
 ],
 "board": {
  "updated": "2026-12-08T19:16:40.373Z",
  "fetched": 1796761610,
  "note": null,
  "leader": {
   "name": "Belobug",
   "score": 91.3
  },
  "top3": 89.3,
  "furthest": "Playable",
  "ports": [
   {
    "id": "belobug",
    "name": "Belobug",
    "repo": null,
    "url": null,
    "byline": "Removed by GitHub · was public, based on VIctory",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "Belobug's VIctory fork for AMD Radeon is very playable: about 22 fps on average with no crashes, and story progress rated 80%. Its code and GitHub account were removed by GitHub on 27 Nov for a Terms of Service violation, which PortWatch has confirmed.",
    "highlights": [
     "Platform: AMD Radeon RX 9070 XT 16 GB, Ryzen 7 9800X3D, 64 GB RAM, Windows 11",
     "Very playable: about 22 fps on average and no crashes, using about 30 GB of RAM and 12 GB of video memory",
     "Lit open world with textures, people, vehicles, vegetation, water and sky; its picture is rated just below DexNom's"
    ],
    "blockers": [
     "Code and GitHub account removed by GitHub on 27 Nov for a Terms of Service violation; nobody outside can test it",
     "Its last public README reported 5-7 fps and called the build \"not playable yet\"",
     "Tested on one AMD PC only; nothing on NVIDIA or Intel yet"
    ],
    "stars": null,
    "score": 91.3,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.8,
     0.7333333333333333,
     1
    ],
    "fps": 22,
    "private": true,
    "gone": "2026-11-27: Repository and GitHub account removed by GitHub on Nov 27 for a Terms of Service violation, confirmed by PortWatch. Its progress still counts in our overall number.",
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "victory-nvidia",
    "name": "VIctory-NVIDIA",
    "repo": "trustno1-coder/VIctory-NVIDIA",
    "url": "https://github.com/trustno1-coder/VIctory-NVIDIA",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "An NVIDIA fork of VIctory on readmet3xt-lab's foxhound, with DLSS, frame generation and an in-game settings menu. PortWatch has verified it: about as playable as the leaders, at 20 fps without frame generation and without crashes.",
    "highlights": [
     "Platform in its README: GeForce RTX 5070 12 GB, Ryzen 7 9800X3D, 64 GB RAM, Windows 11",
     "20 fps without frame generation, no crashes, verified by PortWatch. README: 26-30 fps in the opening",
     "DLSS upscaling and frame generation, 2x to 6x on RTX 50 cards, switched from an in-game F1 menu"
    ],
    "blockers": [
     "No ray tracing by default; switching it on gives about 3 fps and a broken picture",
     "Stutters, worst on a first run while shaders compile; frame generation needs an RTX 40 or later",
     "Mostly foxhound's code; its release exe is unsigned and can't be checked against the source, so build it yourself"
    ],
    "stars": 11369,
    "score": 90,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.75,
     0.6666666666666666,
     1
    ],
    "fps": 20,
    "private": false,
    "gone": "2026-12-01: Disabled on Dec 1 by Take-Two's DMCA notice against trustno1-coder/VIctory-NVIDIA and its fork network (HTTP 451). Retired from PortWatch Lab.",
    "counts": false,
    "watchlist": false,
    "kira": "Darner, on Runtimes"
   },
   {
    "id": "cgbj",
    "name": "CGBJ",
    "repo": null,
    "url": null,
    "byline": "Private code · based on VIctory and XCL",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "Private VIctory/XCL build, PortWatch-verified. Owner rates story progress at 80%, rendering 0.7 and stability 0.85. It averages 25 fps with 8 GB system RAM and 16 GB VRAM. Its code was public briefly and is offline now.",
    "highlights": [
     "Owner ratings: 80% story, rendering 0.7, stability 0.85",
     "25 fps gameplay average"
    ],
    "blockers": [
     "Minor visual glitches remain",
     "Gameplay does not sustain 30 fps; 25 fps is the reported average",
     "Code is private, so nobody outside the group can test or reproduce it"
    ],
    "stars": null,
    "score": 89.6,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.7,
     0.8333333333333334,
     0.85
    ],
    "fps": 25,
    "private": true,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "notnozy",
    "name": "NotNozy",
    "repo": null,
    "url": null,
    "byline": "Streamed on Rumble · code not public",
    "gpu": [
     "AMD"
    ],
    "approach": "",
    "summary": "A private build shown on NotNozy's \"GTA6 Modding Stream\" on Rumble. It looks about the same as AvatarManz's build; the owner rates its story progress at 80%. It runs on an AMD card. Code not public, and what it builds on isn't known.",
    "highlights": [
     "Looks about the same as AvatarManz's build, the leader on our board",
     "Owner rates story progress at 80%",
     "Runs on an AMD card"
    ],
    "blockers": [
     "No measured frame rate, crash record or test PC given: the values follow AvatarManz's build, which it looks about the same as",
     "Code is private, so nobody outside can test or reproduce it"
    ],
    "stars": null,
    "score": 87.1,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.7,
     0.5333333333333333,
     0.9
    ],
    "fps": 16,
    "private": true,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "darkworldhm",
    "name": "darkworldhm",
    "repo": null,
    "url": null,
    "byline": "Streamed on Rumble · built on a VIctory fork (which one isn't known)",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "",
    "summary": "A build shown on darkworldhm's Rumble stream on 25 Nov, running GTA VI's free roam at about 12-15 fps, swinging between 5 and 24: the highest frame rate on our board. The owner rates its story progress at 80%, and it hasn't crashed so far. The picture looks alright, with some texture or ray-tracing glitches. Reportedly on an NVIDIA RTX 50-series card. It's built on VIctory, but which fork isn't known. Code not public.",
    "highlights": [
     "About 12-15 fps in free roam, up to 24: the highest frame rate on our board",
     "Owner rates story progress at 80%",
     "No crashes seen so far"
    ],
    "blockers": [
     "Frame rate swings between about 5 and 24 fps",
     "Some texture or ray-tracing glitches",
     "Code is private, so nobody outside can test or reproduce it"
    ],
    "stars": null,
    "score": 84.8,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.7,
     0.5,
     0.7
    ],
    "fps": 15,
    "private": true,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "doomsday",
    "name": "Doomsday",
    "repo": null,
    "url": null,
    "byline": "Working in private · built on JoshuuDev's victory-amd",
    "gpu": [
     "AMD",
     "NVIDIA"
    ],
    "approach": "",
    "summary": "A private group's build on JoshuuDev's victory-amd fork of VIctory, verified by PortWatch. It runs GTA VI with ray-traced lighting at about 3-5 fps, almost never crashes, and the owner rates its story progress at 80%. The in-game phone renders really well, and the map menu runs at a higher frame rate. It's built mostly for AMD and also works on NVIDIA, at a lower frame rate. Code not public.",
    "highlights": [
     "Ray-traced lighting at about 3-5 fps, verified by PortWatch",
     "Almost never crashes; owner rates story progress at 80%",
     "The in-game phone renders really well; the map menu runs at a higher frame rate"
    ],
    "blockers": [
     "Ray-traced lighting works, but textures look worse than DexNom's",
     "About 3-5 fps",
     "Code is private, so nobody outside can test or reproduce it"
    ],
    "stars": null,
    "score": 82.1,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.7,
     0.13333333333333333,
     0.8
    ],
    "fps": 4,
    "private": true,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "avatarmanz",
    "name": "AvatarManz",
    "repo": null,
    "url": null,
    "byline": "Removed by GitHub · was public, based on VIctory",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "AvatarManz's VIctory fork for the AMD Radeon RX 7900 XTX, verified by PortWatch at about 16 fps on average, with sound. Its code and GitHub account were removed by GitHub on 27 Nov for a Terms of Service violation, as Belobug's were, which PortWatch has confirmed.",
    "highlights": [
     "Platform: AMD Radeon RX 7900 XTX, Intel Core i9-12900K, 64 GB RAM, Windows 11",
     "About 16 fps on average in game, verified by PortWatch. Its README: 13-20 fps indoors in the prologue, 19-22 on the first boat mission, 30 in menus",
     "41 minutes in one session without a crash (its README); sound works"
    ],
    "blockers": [
     "Code and GitHub account removed by GitHub on 27 Nov for a Terms of Service violation; nobody outside can test it",
     "Busy street chases drop to 6-10 fps, with single frames far longer; outdoors on foot runs at about 11-17 fps (its README)",
     "Used 40-46 GB of memory (64 GB of RAM recommended); tested on one PC only, not reproduced by others"
    ],
    "stars": null,
    "score": 81.8,
    "reached": "Playable",
    "tracks": [
     0.5,
     0.7,
     0.5333333333333333,
     0.9
    ],
    "fps": 16,
    "private": true,
    "gone": "2026-11-27: Repository and GitHub account removed by GitHub on Nov 27 for a Terms of Service violation, as with Belobug, confirmed by PortWatch. Its progress still counts in our overall number.",
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "dexnom",
    "name": "DexNom",
    "repo": "DexNom/VIctory",
    "url": "https://github.com/DexNom/VIctory",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "DexNom Runtime, a fork of VIctory for AMD Radeon, tested on a Radeon RX 7900 XTX. It builds on ZSlayerHQ's victory-world-runtime with its own fixes for shaders, texture streaming and GPU memory. PortWatch has seen it running with ray-traced lighting working, the first AMD build on our board to get it. Its picture is the best-rated on our board, though lighting and materials still have problems, and it plays through missions at about 3-4 fps (about 1 fps with ray tracing on), rarely crashing.",
    "highlights": [
     "Platform: AMD Radeon RX 7900 XTX, Windows x64",
     "Ray-traced lighting working, seen by PortWatch: the first AMD build on our board to get it",
     "Best-rated picture on our board; plays through missions"
    ],
    "blockers": [
     "About 1 fps with ray-traced lighting on; 3.5-4 fps indoors in Chapter 1's city without it (its test report)",
     "Its README still calls ray-traced lighting experimental, and its test report finds interior lighting wrong (overexposed doorways, dark objects)",
     "Tested on one AMD card only; not yet reproduced by others"
    ],
    "stars": 1738,
    "score": 77.4,
    "reached": "Playable",
    "tracks": [
     0.5,
     0.85,
     0.1,
     0.7
    ],
    "fps": 3,
    "private": false,
    "gone": "2026-12-01: Disabled on Dec 1 inside VIctory's fork network by Take-Two's DMCA notice against Marvisak/VIctory (HTTP 451). Retired from PortWatch Lab.",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "suri",
    "name": "suri",
    "repo": null,
    "url": null,
    "byline": "Working in private · built on hyphennn's victory-fork",
    "gpu": [],
    "approach": "",
    "summary": "A private build on hyphennn's victory-fork of VIctory. PortWatch confirmed a player moving around Lucia's prologue at about 3 fps; the owner now rates its story progress at 80%. Code is not public.",
    "highlights": [
     "PortWatch confirmed a player moving around, at about 3 fps",
     "Owner rates story progress at 80%"
    ],
    "blockers": [
     "Runs at about 3 fps",
     "PortWatch only confirmed the prologue; 80% story progress is the owner's rating",
     "Code is private, so nobody outside can test or reproduce it"
    ],
    "stars": null,
    "score": 73.8,
    "reached": "Playable",
    "tracks": [
     0.8,
     0.7,
     0.1,
     0
    ],
    "fps": 3,
    "private": true,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "kelvaroq",
    "name": "Kelvaroq",
    "repo": "stellarr-studio/kelvaroq",
    "url": "https://github.com/stellarr-studio/kelvaroq",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Kelvaroq is a public Rust runtime built on VIctory and victory-fork. It adds rendering patches and measured submission improvements, and runs GTA VI through the prologue and first mission.",
    "highlights": [
     "Public source under GPL-3.0, with pinned upstream revisions and a documented patch series",
     "The prologue is playable at about 10 fps, with 7-8 fps in heavier views",
     "An external 36-minute RTX 4090 playtest reached the first mission without a crash"
    ],
    "blockers": [
     "CPU submission and synchronization remain the main bottleneck",
     "Missing shader pipelines, 7% dropped draws and VRAM pressure remain",
     "One-session stability evidence and two-platform performance measurements are limited"
    ],
    "stars": 703,
    "score": 68.8,
    "reached": "Playable",
    "tracks": [
     0.25,
     0.25,
     0.3333333333333333,
     0.8
    ],
    "fps": 10,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "zettrox",
    "name": "ZETTROX",
    "repo": "Zettrox/ztrx",
    "url": "https://github.com/Zettrox/ztrx",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "ZETTROX's build of VIctory and hyphennn's victory-fork for NVIDIA cards. It plays from Lucia's prologue into Jason's first mission, \"Gone Fishing\", where PortWatch verified the first kill with a gun in GTA VI on PC. Rendering is still poor and it runs at about 2 fps, but it's playable and almost never crashes.",
    "highlights": [
     "Plays from Lucia's prologue into Jason's first mission, \"Gone Fishing\"",
     "The first kill with a gun in GTA VI on PC, verified by PortWatch",
     "Almost never crashes: its README reports 1 h 30 min+ without a crash"
    ],
    "blockers": [
     "Rendering is still poor: anything in shadow is black and bright scenes overexpose",
     "Runs at about 2 fps (1-3 in its README)",
     "Code published on 25 Nov; not yet reproduced by others"
    ],
    "stars": 1499,
    "score": 64.2,
    "reached": "Playable",
    "tracks": [
     0.1,
     0.3,
     0.06666666666666667,
     0.8
    ],
    "fps": 2,
    "private": false,
    "gone": "2026-11-25: GitHub repo and the Zettrox account gone on Nov 25 (HTTP 404 by 17:26 UTC). No DMCA notice is published yet.",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "victory-gta6",
    "name": "hyphennn",
    "repo": "fxceless/victory-fork",
    "url": "https://github.com/fxceless/victory-fork",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "hyphennn's fork of VIctory (formerly victory-gta6), with his own rendering and speed fixes. On his Rumble streams the prologue plays with ray-traced lighting, detailed textures and hair at about 3 fps; the README still lists shadows as black. Self-reported.",
    "highlights": [
     "Streams show the prologue with ray-traced lighting, detailed textures and hair",
     "README: the first gameplay scene renders, with HUD, pause menu and pad input working",
     "Its own fixes to meshlet culling, descriptor tables and untranslated shaders, on top of VIctory"
    ],
    "blockers": [
     "About 3 fps on the streams; its README now measures 8-10 fps in the first rooms, with optional switches",
     "The README hasn't caught up with the streams: it says shadows are black and ray tracing lights nothing yet",
     "Tested on one PC (RTX 4070); not reproduced by others yet"
    ],
    "stars": 3396,
    "score": 59.8,
    "reached": "Playable",
    "tracks": [
     0,
     0.7,
     0.1,
     0
    ],
    "fps": 3,
    "private": false,
    "gone": "2026-12-01: Disabled on Dec 1 by Take-Two's DMCA notice against fxceless/victory-fork and its fork network (HTTP 451).",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "vitoriabr",
    "name": "Uilian",
    "repo": "uiliannn/VItoriaBr",
    "url": "https://github.com/uiliannn/VItoriaBr",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Uilian's VItoriaBr, built on hyphennn's victory-fork with his own NVIDIA work and streamed live on YouTube. On stream it reaches Jason's first mission, \"Gone Fishing\", with poor rendering, up to 4 fps and few crashes.",
    "highlights": [
     "Reaches Jason's first mission, \"Gone Fishing\", on his live streams",
     "Few crashes on stream",
     "Menus, intro and saves at 30 fps on an NVIDIA RTX 5060 Ti (README)"
    ],
    "blockers": [
     "Rendering is poor; shadowed areas are dark",
     "Up to 4 fps",
     "Its code now matches victory-fork's except for two small changes"
    ],
    "stars": 253,
    "score": 59.6,
    "reached": "Playable",
    "tracks": [
     0.1,
     0.2,
     0.13333333333333333,
     0.4
    ],
    "fps": 4,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "omonkey",
    "name": "omonkey",
    "repo": null,
    "url": null,
    "byline": "Streamed on Rumble by Swaggely · built on hyphennn's victory-fork (formerly victory-gta6)",
    "gpu": [],
    "approach": "",
    "summary": "A developer who streams all his work live on Rumble, through Swaggely's channel. GTA VI's shaders have started loading properly, and a player moves slowly around the opening prison scene at about 5 fps. No public code.",
    "highlights": [
     "GTA VI's shaders have started to load properly",
     "A player moves around slowly in the opening scene, Lucia's prison",
     "All of the development is streamed live on Rumble"
    ],
    "blockers": [
     "Stuck in the opening prison scene",
     "Runs at about 5 fps",
     "No public code or build, so nobody can test it outside the streams"
    ],
    "stars": null,
    "score": 57.9,
    "reached": "Playable",
    "tracks": [
     0,
     0.5,
     0.16666666666666666,
     0
    ],
    "fps": 5,
    "private": true,
    "gone": "2026-11-25: Taken down on Nov 25 (the owner's report). Its code was never public; Swaggely's Rumble channel, where it was streamed, still loaded at 18:18 UTC.",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "marvis",
    "name": "VIctory",
    "repo": "Marvisak/VIctory",
    "url": "https://github.com/Marvisak/VIctory",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "Marvis's Rust layer runs GTA VI natively. The owner reports controlled gameplay is now reachable, though the build remains unstable; the README still says it is not playable and reports about 1 fps in the world.",
    "highlights": [
     "README reports first-boot screens, intro video, start screen and saves working at 30 fps",
     "Intro cutscene drawn textured and lit, with hair, sky and depth of field",
     "Owner reports player-controlled gameplay is now reachable, but remains unstable"
    ],
    "blockers": [
     "About 1 fps; ray-traced shadows and indirect light are missing",
     "Tested on one machine (AMD RX 6700 XT); not reproduced by others yet",
     "README still says not playable; the new gameplay report has not yet been reproduced"
    ],
    "stars": 14667,
    "score": 50.3,
    "reached": "Playable",
    "tracks": [
     0,
     0,
     0.03333333333333333,
     0
    ],
    "fps": 1,
    "private": false,
    "gone": "2026-12-01: Disabled on Dec 1 by Take-Two's DMCA notice against Marvisak/VIctory and its fork network (HTTP 451).",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "xcl",
    "name": "XCL",
    "repo": "xcl-dev/xcl",
    "url": "https://github.com/xcl-dev/xcl",
    "byline": "",
    "gpu": [
     "AMD",
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Wine-style layer running game code natively. On its main branch GTA VI gets past its menus into the world for several testers, but the screen stays on a loading spinner and a GPU watchdog ends the run. Unverified.",
    "highlights": [
     "Several testers' runs reach GTA VI's world: the game's own state reads \"Game Running\", peds and vehicles spawned",
     "Menus at 30 fps; past them the intro video plays and the world streams in",
     "All 26,698 RDNA2 programs in GTA VI's shader pack become HLSL; samples compile to DXIL"
    ],
    "blockers": [
     "README: an unmerged NVIDIA branch reaches the world at about 5 fps, with parts of the picture missing",
     "The game's GPU watchdog ends each run 3 to 14 minutes in, on AMD and NVIDIA",
     "Pipeline builds fall behind at world load, and BCPack-compressed textures aren't decoded yet"
    ],
    "stars": 9080,
    "score": 35,
    "reached": "Main menu",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "five-star-recomp",
    "name": "Five Star Recomp",
    "repo": "ThatRecompDev/five-star-recomp",
    "url": "https://github.com/ThatRecompDev/five-star-recomp",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "C# layer and toolkit for GTA VI. It reports the game loading story mode and playing the opening cutscene's title cards, dialogue and sound at 30 fps, but the cutscene's 3D world doesn't draw yet. Self-reported; no capture.",
    "highlights": [
     "Reports story mode loading and the opening cutscene's cards, dialogue and sound at 30 fps",
     "First-run screens answered by scripted gamepad input; later boots skip them using saved settings",
     "Translator marks unsupported instructions as failures instead of faking them"
    ],
    "blockers": [
     "The opening cutscene's 3D world doesn't draw yet: no world or player",
     "The GPU hang after the story load is capped, not fixed",
     "No screenshot or recording in the repo"
    ],
    "stars": 240,
    "score": 30,
    "reached": "Main menu",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "keylime",
    "name": "keylime",
    "repo": "ethan00013/keylime",
    "url": "https://github.com/ethan00013/keylime",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "A C++20 runtime written from scratch, with Vulkan graphics and its own RDNA2-to-SPIR-V translator. It reports GTA VI's intro and main menu at 30 fps and the world loading into the opening cutscene, which doesn't draw yet. Self-reported.",
    "highlights": [
     "README: GTA VI boots natively, with intro and main menu at a locked 30 fps",
     "World loads after the menu into the opening cutscene, with its audio",
     "Its own code throughout, not a VIctory or XCL fork"
    ],
    "blockers": [
     "The opening cutscene's picture doesn't draw yet; no gameplay",
     "Its translator turns instructions it doesn't know into no-ops, so shader counts earn no credit",
     "Some compute shaders write wrong data; the game's GPU watchdog is parked to keep it running"
    ],
    "stars": 4,
    "score": 30,
    "reached": "Main menu",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "xbox2windows",
    "name": "Xbox2Windows",
    "repo": "R0Y00/Xbox2Windows",
    "url": "https://github.com/R0Y00/Xbox2Windows",
    "byline": "",
    "gpu": [
     "NVIDIA",
     "AMD",
     "Intel"
    ],
    "approach": "Static recompilation",
    "summary": "Static recompilation research turning Xbox Series code and shaders into Windows C++ and DXIL, with over 50 contributors. Footage the project shared shows GTA VI's menus, unstable. Its README now reports a modified diagnostic exe playing the intro and setup text; the original exe and the menus remain unverified.",
    "highlights": [
     "Footage the project shared shows GTA VI's menus on PC, though runs are unstable",
     "The main exe reaches D3D12 pipeline creation in the maintainer's diagnostic runs",
     "851 of 12,101 GTA VI pixel shaders (7%) match controlled test output on RTX and WARP"
    ],
    "blockers": [
     "Intro and setup text come from a modified diagnostic exe; the original exe is unverified",
     "Only 865 of 26,503 shaders have output verified by its own tests so far",
     "Its tests cover about a quarter of shader instruction forms"
    ],
    "stars": 2095,
    "score": 25,
    "reached": "First frame",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "port-of-the-americas",
    "name": "Port of the Americas",
    "repo": "Steinkoloss/port-of-the-americas",
    "url": "https://github.com/Steinkoloss/port-of-the-americas",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "Linux layer that runs GTA VI's own exe under Proton with replacement console DLLs on a patched vkd3d-proton. Its repo shows the player-selection prompt and loading screens; the world draws black. Shader translation leans on Leonida's. Self-reported.",
    "highlights": [
     "Captures in the repo show GTA VI's player-selection prompt and loading screens on Linux",
     "Own replacement DLLs for memory, runtime, DirectStorage, input and audio",
     "Detailed run log for each test, with commit and settings"
    ],
    "blockers": [
     "The world load runs but draws black",
     "Needs Leonida's shader translations, which aren't in the repo",
     "Tested on one AMD machine only"
    ],
    "stars": 16,
    "score": 25,
    "reached": "First frame",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "tuxbox",
    "name": "TuxBox",
    "repo": "brcly/TuxBox",
    "url": "https://github.com/brcly/TuxBox",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Native-first layer for unpacked Xbox Series games, tested mostly on Linux through Proton. GTA VI reported its own state as \"Game Running\" in the story intro before crashing after about ten minutes, but no picture past the player-selection prompt is shown. Self-reported.",
    "highlights": [
     "A recorded GTA VI run reached the story intro script (\"Game Running\", frame 10,146) before crashing",
     "The Matrix Awakens reached the highway chase and open city in Linux tests at reduced settings",
     "Ships a small test game (Lanes) that uses its Xbox graphics, memory and input libraries"
    ],
    "blockers": [
     "Images, input and frame times of the story-intro run aren't verified; the crash cause is unknown",
     "12,087 of 16,868 captured GTA VI shader requests compile; large compute shaders take minutes",
     "Windows support still in development; results not yet reproduced"
    ],
    "stars": 423,
    "score": 20,
    "reached": "First frame",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "leonida",
    "name": "Leonida",
    "repo": "ItsNotRexed/Leonida",
    "url": "https://github.com/ItsNotRexed/Leonida",
    "byline": "",
    "gpu": [],
    "approach": "Static recompilation",
    "summary": "Made just for GTA VI, by Hookshot's author. Taken offline on Nov 23: its Discord vanished, the GitHub repo was deleted and the creator said he quit. Last result: the exe ran, frames stayed black.",
    "highlights": [
     "Retail exe ran up to 10 minutes without a crash on Windows and Wine, AMD and NVIDIA",
     "The game issued draw calls (408,781 in one run) and presented frames to its own window",
     "All 26,503 GTA VI shaders translated to SPIR-V and passed validation"
    ],
    "blockers": [
     "Taken offline: GitHub repo deleted, Discord gone, creator stepped away",
     "Take-Two DMCA (Nov 24) disabled all 3,007 GitHub forks; copies and a frozen mirror remain",
     "Last state: every presented frame was black"
    ],
    "stars": 32312,
    "score": 10,
    "reached": "Exe runs",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": "2026-11-23: Discord gone, GitHub repo deleted and creator quit on Nov 23. On Nov 24 a Take-Two DMCA notice disabled its network of 3,007 GitHub forks; separately uploaded copies and a frozen mirror remain.",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "percyscarlett",
    "name": "PercyScarlett",
    "repo": "rpatty-dev/PercyScarlett",
    "url": "https://github.com/rpatty-dev/PercyScarlett",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Rust layer with stand-in system DLLs and an early shader recompiler. GTA VI now runs to a frame loop of black frames, then the GPU hangs. Its shader path still uses stand-ins, and its stage counts don't match other projects'.",
    "highlights": [
     "GTA VI's own code runs to a frame loop and its first presents (black frames)",
     "README reports Minecraft's Scarlett build reaching in-game"
    ],
    "blockers": [
     "GTA VI hangs the GPU (887a0006) a few seconds in; nothing visible yet",
     "Its shader stage counts don't match GTA VI's known breakdown",
     "Strict count is decoder-based, so it doesn't yet show the shaders work"
    ],
    "stars": 58,
    "score": 10,
    "reached": "Exe runs",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "gta6-boottest",
    "name": "GTA6-BootTest",
    "repo": "OnlyMoisties/GTA6-BootTest",
    "url": "https://github.com/OnlyMoisties/GTA6-BootTest",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "C stand-in DLLs and a debugger harness that run GTA VI's exe on Windows through its frame loop. It says the first UI screen now draws on a PC GPU, but shows no capture yet. Self-reported.",
    "highlights": [
     "GTA VI's exe streams its archives and runs its frame loop with stand-in DLLs",
     "Detailed public report of the console DLLs and calls the exe needs"
    ],
    "blockers": [
     "First-UI-screen claim has no screenshot or run record yet",
     "Shader translator covers only shaders a run logged; output unverified",
     "Very new, single developer; tested on one AMD PC"
    ],
    "stars": 48,
    "score": 10,
    "reached": "Exe runs",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "palmetto",
    "name": "Palmetto",
    "repo": "luizwidmer/palmetto",
    "url": "https://github.com/luizwidmer/palmetto",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Static recompilation",
    "summary": "Open continuation of Leonida after its repo went private. It reports GTA VI's exe running past 300 s, executing its draws and presenting to its own window, but every frame reads back black. Self-reported, one RTX 4090.",
    "highlights": [
     "Carries Leonida's code forward with history and credit kept",
     "Each boot stop of GTA VI's exe is written up with what cleared it"
    ],
    "blockers": [
     "No picture yet: presented frames are black; the game's geometry produces no fragments",
     "Shader count rests on spirv-val, which doesn't show the shaders work",
     "Tested on one RTX 4090 only"
    ],
    "stars": 20,
    "score": 10,
    "reached": "Exe runs",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "gta6-compat-layer",
    "name": "GTA6-COMPAT-LAYER (ScarlettCompat)",
    "repo": "SSTGxf/ScarlettCompat",
    "url": "https://github.com/SSTGxf/ScarlettCompat",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Compatibility layer",
    "summary": "C++ layer with its own PE loader and Xbox function registry. Its README now reports GTA VI's exe loading with all 587 imports and running its startup into pipeline creation over 113 boots; no frame yet. Self-reported.",
    "highlights": [
     "Reports GTA VI's exe loading with all 587 imports resolved and its init succeeding",
     "Labels each Xbox function it covers as implemented, stub or missing"
    ],
    "blockers": [
     "No frame or menu yet; runs stop where D3D12 command-list functions are missing",
     "Its shader translator is new and not yet part of the run",
     "Groundwork not re-checked against its code since the GTA VI run"
    ],
    "stars": 11,
    "score": 10,
    "reached": "Exe runs",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "xbox-emulator",
    "name": "xbox-emulator",
    "repo": "omonkeyz/xbox-emulator",
    "url": "https://github.com/omonkeyz/xbox-emulator",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility runtime",
    "summary": "Rust runtime that runs dumped Xbox Series builds as normal Windows processes, continuing the TomBox project. It reports Trackmania races driving at about 60 fps and Terraria reaching its world, plus Fortnite's lobby. Self-reported.",
    "highlights": [
     "Reports Trackmania races driving at ~60 fps with keyboard and controller",
     "Reports Terraria reaching its world at 60 fps; Fortnite boots to the Battle Royale lobby",
     "Already examined GTA VI's 26,503 shaders: a 4,000-shader sample disassembles cleanly"
    ],
    "blockers": [
     "A third of GTA VI vertex shaders translate; its mesh shaders need the executable's binding data",
     "3D scenes still wrong: black video and streamed textures, dark lighting passes",
     "GTA VI not run: the executable is missing"
    ],
    "stars": 1827,
    "score": 6.5,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "scarlettx",
    "name": "ScarlettX",
    "repo": "Freminet/ScarlettX",
    "url": "https://github.com/Freminet/ScarlettX",
    "byline": "",
    "gpu": [],
    "approach": "HLE emulator",
    "summary": "Clean-room high-level emulator of the Scarlett OS and GDK runtime. It reports two retail Xbox Series games, Concept Destruction and Unicorn Overlord, playable on Windows.",
    "highlights": [
     "Concept Destruction and Unicorn Overlord reported playable on a hardware GPU",
     "281 of 422 tracked functions done; 42 of 46 Concept Destruction bring-up milestones",
     "Controller input, audio output and saves work in Concept Destruction"
    ],
    "blockers": [
     "No RDNA2 shader lifting yet (0%). GTA VI ships precompiled console shaders",
     "Xbox unified memory and full kernelx not started",
     "Game results are self-reported and not yet reproduced"
    ],
    "stars": 273,
    "score": 5.2,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "openscarlett-ce",
    "name": "OpenScarlett (Community Edition)",
    "repo": "OpenCommunityEdition/OpenScarlett",
    "url": "https://github.com/OpenCommunityEdition/OpenScarlett",
    "byline": "",
    "gpu": [
     "NVIDIA",
     "Intel"
    ],
    "approach": "Compatibility layer",
    "summary": "AGPL C++ layer, separate from the other OpenScarlett, that swaps console DLLs for PC Direct3D 12 ones and translates console GPU code. It reports Minecraft Preview playable at about 60 fps, and an unnamed newer retail game reaching its start screen. Self-reported; no GTA VI credit until it names the game's files.",
    "highlights": [
     "Reports Minecraft Preview playable at ~60 fps on Windows and Linux, with video",
     "Reports The Matrix Awakens running menus and the opening chase at ~20 fps",
     "Its shader translator stops on instructions it doesn't know instead of faking them"
    ],
    "blockers": [
     "GTA VI's shaders haven't been tried; no audio yet",
     "Ray-traced passes unverified: some Matrix Awakens scenes render black",
     "Its newer-retail-game run doesn't name GTA VI's files, so it isn't counted"
    ],
    "stars": 105,
    "score": 4.9,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "americas-recomp",
    "name": "americas-recomp",
    "repo": "realdody/americas-recomp",
    "url": "https://github.com/realdody/americas-recomp",
    "byline": "",
    "gpu": [],
    "approach": "Relinker + shader recompiler",
    "summary": "Fork of AnyPS5 that tested whether the PS5 port tool's RDNA2 shader recompiler can handle the Xbox game. Taken offline on Nov 23: the repo answers 404, its owner's account is still active, and no DMCA notice is published.",
    "highlights": [
     "Valid SPIR-V for 100% of vertex, 99.97% of pixel, 99.99% of mesh and 99.6% of compute shaders",
     "Recompiled shaders checked bit-for-bit against an independent CPU interpreter on a GPU",
     "xgameruntime stand-in implements 388 of 398 methods; all 611 DLL imports resolve"
    ],
    "blockers": [
     "Repository gone from GitHub since Nov 23 (HTTP 404); its owner's account is still active",
     "No frame rendered yet",
     "Vertex layout, blend and descriptor state come from the executable"
    ],
    "stars": 586,
    "score": 4.8,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": "2026-11-23: GitHub repo gone since about 22:00 UTC on Nov 23 (HTTP 404). Its owner's account is still active and no DMCA notice is published, so it was likely deleted or made private.",
    "counts": false,
    "watchlist": false,
    "kira": null
   },
   {
    "id": "openscarlett",
    "name": "OpenScarlett",
    "repo": "californiaAlmonds/OpenScarlett",
    "url": "https://github.com/californiaAlmonds/OpenScarlett",
    "byline": "",
    "gpu": [
     "NVIDIA",
     "Intel"
    ],
    "approach": "Compatibility layer",
    "summary": "MIT-licensed C++20 translation layer targeting D3D12 and Vulkan. It now claims 17 boot stops cleared on a retail title it doesn't name, with no run record or frame shown, so no GTA VI milestone yet.",
    "highlights": [
     "Six unmodified Microsoft Scarlett samples run live at 4K",
     "Reports 775 of 779 RDNA2 opcodes checked on a real GPU",
     "Runs a homebrew Freedoom port at 60 FPS; 79 automated tests pass"
    ],
    "blockers": [
     "No retail game run end to end; Minecraft and Matrix Awakens bring-up is still on branches",
     "Its shader corpus is its own, not GTA VI's",
     "Status percentages measure its own checklist, not GTA VI"
    ],
    "stars": 109,
    "score": 4.5,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "scarlett-layer",
    "name": "scarlett-layer",
    "repo": "jadeowaowa/scarlett-layer",
    "url": "https://github.com/jadeowaowa/scarlett-layer",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Loader plus injected hook DLL that redirects console-only calls to Windows shims, with its own d3d12_xs wrapper and shader lifter. It reports Terraria's GDK build rendering its menus with audio; no gameplay yet.",
    "highlights": [
     "Reports Terraria (unpacked GDK build) booting to clean menus with audio",
     "loader.exe starts a title suspended, rewrites its imports and injects a hook DLL",
     "Microsoft's desktop GDK SimpleTriangle sample boots, renders and exits through it"
    ],
    "blockers": [
     "No title played yet: Terraria's input and gameplay are next",
     "Shader lifter tested on its own 255-program sweep, not GTA VI's shaders"
    ],
    "stars": 46,
    "score": 3.4,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "xvalkyrie",
    "name": "XValkyrie",
    "repo": "sammwyy/xvalkyrie",
    "url": "https://github.com/sammwyy/xvalkyrie",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "Wine-style C++ layer for Xbox One and Series titles with native code and RDNA2-to-HLSL shaders. It now calls Minecraft Preview and Unicorn Overlord playable, though its Minecraft note describes only the main menu. Unverified.",
    "highlights": [
     "All 40 public GDK samples that build for Series draw their picture",
     "Its shader translator stops on instructions it doesn't know instead of faking them",
     "Xbox One titles reach their menus and scenes with gamepad input"
    ],
    "blockers": [
     "No GTA VI run reported yet, and its shader pack hasn't been tried",
     "No mesh or geometry shaders yet; shaders it can't translate draw nothing",
     "Other retail Series titles stop early or lose the D3D12 device; results not reproduced by others"
    ],
    "stars": 254,
    "score": 2.9,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "anyxboxx",
    "name": "AnyXboxX",
    "repo": "LooperSalty/AnyXboxX",
    "url": "https://github.com/LooperSalty/AnyXboxX",
    "byline": "",
    "gpu": [
     "NVIDIA",
     "AMD"
    ],
    "approach": "HLE emulator",
    "summary": "French-language prototype: GDK runtime emulation on Unicorn, plus a Wine-style native mode that runs small GDK test games. Its GTA VI results (world at about 5 fps, cutscenes, a contributor's report of the first two missions) come from victory-fork's code, now copied into the repo, so they earn it no milestone.",
    "highlights": [
     "All 16 DLLs of the Scarlett package initialise with zero unemulated calls",
     "Runs the free SimpleTriangle and SDL3 testgdk games natively",
     "With Leonida's translator, 51 of the package's 52 ray-tracing builder shaders translate"
    ],
    "blockers": [
     "Most GPU shader translation still to do",
     "No retail game has run"
    ],
    "stars": 600,
    "score": 2.5,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": "2026-12-01: Disabled on Dec 1 by Take-Two's DMCA notice against LooperSalty/AnyXboxX and its fork network (HTTP 451).",
    "counts": false,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "gtavi-recomp",
    "name": "GTAVI-Recomp",
    "repo": "JamesCicada/GTAVI-Recomp",
    "url": "https://github.com/JamesCicada/GTAVI-Recomp",
    "byline": "",
    "gpu": [],
    "approach": "Relinker (PS5 route)",
    "summary": "Targets the PS5 build through AnyPS5 and will not work from leaked files, so game research is blocked. Work continues on AnyPS5 itself.",
    "highlights": [
     "75 of 138 roadmap tasks done, mostly inherited from AnyPS5"
    ],
    "blockers": [
     "15 tasks blocked until GTA VI files can be researched lawfully"
    ],
    "stars": 98,
    "score": 2.1,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "xlaunchvi",
    "name": "XlaunchVI",
    "repo": "JPTuba9/xlaunch-vi",
    "url": "https://github.com/JPTuba9/xlaunch-vi",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "Multi-contributor C++ layer with a PE loader, a D3D12 backend and an RDNA2 shader translator that matches AMD-compiled test shaders bit for bit. Most code sits in open pull requests, and no Xbox title has run.",
    "highlights": [
     "Reports 12 of 12 AMD-compiled compute shaders matching CPU results bit for bit",
     "Its translator refuses instructions it doesn't support instead of faking them",
     "Decoder tables checked against AMD's official RDNA2 instruction spec"
    ],
    "blockers": [
     "No Xbox title has run; its Matrix Awakens bring-up is still at diagnostics",
     "Most features sit in open pull requests; the main branch holds only docs",
     "Tested on its own shaders, not GTA VI's; no console texture tiling yet"
    ],
    "stars": 10,
    "score": 1.4,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "dedsec",
    "name": "DedSec",
    "repo": "Hylanderry/DedSec",
    "url": "https://github.com/Hylanderry/DedSec",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Static recompilation (DX12)",
    "summary": "Portuguese-language GTA VI port targeting DirectX 12 with an RDNA2-to-HLSL translator. Most of its files sit at the same paths as Leonida's, 86 of them identical, and its README doesn't credit Leonida. It does not boot.",
    "highlights": [
     "Extracts and disassembles all 26,503 GTA VI shaders",
     "RDNA2 to HLSL translator claims all 1,630 instruction forms"
    ],
    "blockers": [
     "Coverage is counted in instruction forms, not translated game shaders",
     "README calls FSR3 'active and tested' though nothing runs yet",
     "Largely shares Leonida's file layout; its own share of the work is unclear"
    ],
    "stars": 17,
    "score": 1.2,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "xbgtasix",
    "name": "Xbgtasix",
    "repo": "ljm-233/Xbgtasix",
    "url": "https://github.com/ljm-233/Xbgtasix",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "Chinese-language layer that places stand-in xgameruntime, xmem and d3d12_xs DLLs next to an executable, plus sourced research notes on the archive, shader and texture formats.",
    "highlights": [
     "15-step test ladder from import binding to DXR ray tracing and a real asset render",
     "17 research notes on RPF9 archives, the shader corpus and texture pools",
     "Reports all 16 of GTA VI's side DLLs loading against its stand-ins (unchecked here)"
    ],
    "blockers": [
     "Tests use its own programs; no Xbox title has run",
     "No RDNA2 shader translation yet"
    ],
    "stars": 12,
    "score": 1.2,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "scarab",
    "name": "SCARAB",
    "repo": "p-portela/SCARAB",
    "url": "https://github.com/p-portela/SCARAB",
    "byline": "",
    "gpu": [],
    "approach": "API bridge",
    "summary": "Found that the console d3d12_xs uses the same 28 interface IDs as PC D3D12, so standard calls can be forwarded and only the console extensions need building.",
    "highlights": [
     "28 of 28 shared D3D12 interface IDs are byte-identical"
    ],
    "blockers": [
     "Nothing runs a title yet; memory and present adapters are interfaces only",
     "Shader recompilation still in progress after extraction"
    ],
    "stars": 6,
    "score": 1,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "anyxboxseries",
    "name": "AnyXboxSeries",
    "repo": "edupode/anyxboxseries",
    "url": "https://github.com/edupode/anyxboxseries",
    "byline": "",
    "gpu": [
     "NVIDIA"
    ],
    "approach": "Compatibility layer",
    "summary": "GTA VI-only translation layer with a PE mapper borrowed from Xbox2Windows, an early scalar shader lifter and a sample game that tests presentation and input.",
    "highlights": [
     "Sample game presents frames on an RTX 5070 Ti Laptop and WARP",
     "PE mapper runs a synthetic test executable",
     "Lifts some RDNA2 scalar instructions to HLSL"
    ],
    "blockers": [
     "GTA VI blocked before start: no executable and missing APIs"
    ],
    "stars": 5,
    "score": 1,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "g6recomp",
    "name": "G6Recomp",
    "repo": "Kajcsi/G6Recomp",
    "url": "https://github.com/Kajcsi/G6Recomp",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "Carefully tested C++ loader and console-runtime rewrite for GTA VI, with its own code throughout. The game's side DLLs initialise under it; shaders are only decoded so far and there is no graphics layer yet.",
    "highlights": [
     "Reports GTA VI's side DLLs initialising under its loader",
     "Every loader change is tested on original fixture DLLs, with Windows behaviour measured",
     "Unimplemented calls fail with documented errors instead of pretending to succeed"
    ],
    "blockers": [
     "No shader translation yet: the tool decodes RDNA2 code only",
     "No graphics layer yet; first frame is a later milestone",
     "GTA VI not run: the executable is missing"
    ],
    "stars": 17,
    "score": 0.7,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "anybox",
    "name": "AnyBox",
    "repo": "Dark3581/AnyBox",
    "url": "https://github.com/Dark3581/AnyBox",
    "byline": "",
    "gpu": [],
    "approach": "Relinker",
    "summary": "Relinks GDK executables against reimplemented system libraries, AnyPS5-style. The pipeline works end to end on a test title.",
    "highlights": [
     "Relinker, library build and run reports work on a test title"
    ],
    "blockers": [
     "Most system functions are stubs; d3d12_x implements 4 of its 7 known exports",
     "Its Vulkan graphics path and shader store have no title rendering yet"
    ],
    "stars": 6,
    "score": 0.7,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "grandtheftxbox",
    "name": "GrandTheftXbox",
    "repo": "zohaiblazuli/GrandTheftXbox",
    "url": "https://github.com/zohaiblazuli/GrandTheftXbox",
    "byline": "",
    "gpu": [],
    "approach": "Compatibility layer",
    "summary": "Wine-style layer planned for Series and One titles. Sits between milestones 0 and 1, and has been quiet since Nov 20.",
    "highlights": [
     "Replacement xgameruntime.dll runs a GDK sample program"
    ],
    "blockers": [
     "No console game runs yet; no activity since Nov 20"
    ],
    "stars": 5,
    "score": 0.3,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "seriesx-emulator",
    "name": "SeriesX Emulator",
    "repo": "anrq0/SeriesX-Emulator",
    "url": "https://github.com/anrq0/SeriesX-Emulator",
    "byline": "",
    "gpu": [
     "AMD"
    ],
    "approach": "Emulator",
    "summary": "C++ emulator that interprets x86-64 code instead of running it natively, with a launcher and seven XGameRuntime functions. Only programs it builds itself run; it says no commercial game works.",
    "highlights": [
     "Decodes 627 of the 1,153 RDNA2 instructions and runs 43 on a test interpreter",
     "Its status page counts every API and instruction as stub, partial or validated"
    ],
    "blockers": [
     "No Xbox title has run; no GPU, kernel or shader translation yet",
     "An interpreter is likely far too slow for a modern console game"
    ],
    "stars": 4,
    "score": 0.3,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   },
   {
    "id": "scarlett-windows-compat",
    "name": "Scarlett Windows Compat",
    "repo": "ProhorovIlja/NativeX-Runtime",
    "url": "https://github.com/ProhorovIlja/NativeX-Runtime",
    "byline": "",
    "gpu": [],
    "approach": "Research probes",
    "summary": "Clean-room test programs for how Game Core software meets Windows, covering loading, memory, presentation and input, plus a radar that watches other projects.",
    "highlights": [
     "Executable inspection, memory, D3D12 and input tests pass in CI",
     "Built another project's loader from source and ran its own test programs through it"
    ],
    "blockers": [
     "Research only; no Xbox title or console shader has run"
    ],
    "stars": 5,
    "score": 0.1,
    "reached": "Groundwork",
    "tracks": null,
    "fps": null,
    "private": false,
    "gone": null,
    "counts": true,
    "watchlist": true,
    "kira": null
   }
  ],
  "news": [
   {
    "id": "2026-12-08-mods-catalogue",
    "date": "2026-12-08T12:12:00Z",
    "category": "Mods",
    "title": "New on PortWatch: a catalogue of GTA VI mods, tested on the ports",
    "dek": "Launchers, mod menus, multiplayer and more in one place, with testers saying which builds each mod actually works on.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "Mods catalogue",
      "outlet": "PortWatch",
      "url": "https://portwatch-vi.xyz/mods/",
      "date": ""
     },
     {
      "title": "Nominate a mod",
      "outlet": "PortWatch Lab",
      "url": "https://portwatch-vi.xyz/lab/#nominate/mod",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-12-06-fps-estimator-stats-redesign",
    "date": "2026-12-06T21:21:22Z",
    "category": "Lab",
    "title": "New on PortWatch: an fps estimator, redrawn stats and a main page for players",
    "dek": "Find out how each GTA VI build should run on your own PC, open any build's stats right in its card, and read the race at a glance.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "FPS estimator",
      "outlet": "PortWatch",
      "url": "https://portwatch-vi.xyz/fps/",
      "date": ""
     },
     {
      "title": "Test a build",
      "outlet": "PortWatch Lab",
      "url": "https://portwatch-vi.xyz/lab/",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-12-01-take-two-dmca-victory",
    "date": "2026-12-01T19:25:30Z",
    "category": "Takedown",
    "title": "Take-Two takes down VIctory and its forks in 11 new DMCA notices",
    "dek": "GitHub disabled VIctory, VIctory-NVIDIA, hyphennn's victory-fork and their fork networks on Tuesday evening, about 7,900 repositories in all.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "Take-Two notice naming Marvisak/VIctory, 2026-12-01",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-6.md",
      "date": ""
     },
     {
      "title": "Take-Two notice naming trustno1-coder/VIctory-NVIDIA, 2026-12-01",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-2.md",
      "date": ""
     },
     {
      "title": "Take-Two notice naming fxceless/victory-fork, 2026-12-01",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-8.md",
      "date": ""
     },
     {
      "title": "Take-Two notice naming halfwave50/VIctory-macOS-halfwave50, 2026-12-01",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-10.md",
      "date": ""
     },
     {
      "title": "All notices from December 2026",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/tree/master/2026/12",
      "date": ""
     },
     {
      "title": "Marvisak/VIctory, now unavailable for legal reasons",
      "outlet": "GitHub",
      "url": "https://github.com/Marvisak/VIctory",
      "date": ""
     },
     {
      "title": "Take-Two notice naming ItsNotRexed/Leonida, 2026-11-24",
      "outlet": "GitHub DMCA log",
      "url": "https://github.com/github/dmca/blob/master/2026/11/2026-11-24-take-two.md",
      "date": ""
     },
     {
      "title": "DMCA Takedown Policy (counter-notices)",
      "outlet": "GitHub Docs",
      "url": "https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy",
      "date": ""
     },
     {
      "title": "GitHub removes Belobug's GTA VI build over its Terms of Service",
      "outlet": "PortWatch",
      "url": "https://portwatch-vi.xyz/news/2026-11-27-belobug-dmca",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-29-portwatch-lab",
    "date": "2026-11-29T22:14:22Z",
    "category": "Lab",
    "title": "PortWatch Lab is here: test GTA VI's PC builds yourself",
    "dek": "Run a build on your own PC, report how it went, and help us build a community score, starting with VIctory-NVIDIA and DexNom.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "Test a build",
      "outlet": "PortWatch Lab",
      "url": "https://portwatch-vi.xyz/lab/",
      "date": ""
     },
     {
      "title": "Join the PortWatch Lab server",
      "outlet": "Fluxer",
      "url": "https://fluxer.gg/OnlxqoHf",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-27-belobug-dmca",
    "date": "2026-11-27T18:33:11Z",
    "category": "Takedown",
    "title": "Exclusive: GitHub removes Belobug's GTA VI build over its Terms of Service",
    "dek": "The repository and GitHub account behind the best-rated build on our board are gone. PortWatch has confirmed that GitHub removed them for violating its Terms of Service.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "GitHub Terms of Service",
      "outlet": "GitHub",
      "url": "https://docs.github.com/en/site-policy/github-terms/github-terms-of-service",
      "date": ""
     },
     {
      "title": "We've seen Belobug's AMD build, and it's way ahead",
      "outlet": "PortWatch",
      "url": "https://portwatch-vi.xyz/news/2026-11-25-belobug-way-ahead.html",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-26-multiplayer-running",
    "date": "2026-11-26T22:42:00Z",
    "category": "Port",
    "title": "Exclusive: GTA VI multiplayer is running on PC",
    "dek": "TeK's group has players, cars and proximity voice chat working at a stable 25 to 30 fps, on a private fork of CGBJ's build. PortWatch has verified the video is real.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "TeK's video: GTA VI working multiplayer, characters, vehicles and proximity voice chat",
      "outlet": "X",
      "url": "https://x.com/TeKGameR950/status/2126015173274312796",
      "date": ""
     },
     {
      "title": "\"GTA 6 multiplayer before GTA 6 multiplayer\", the video on r/FitGirlRepack",
      "outlet": "Reddit",
      "url": "https://www.reddit.com/r/FitGirlRepack/comments/1y6drp0/gta_6_multiplayer_before_gta_6_multiplayer/",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-25-belobug-way-ahead",
    "date": "2026-11-25T11:02:05Z",
    "category": "Port",
    "title": "We've seen Belobug's AMD build, and it's way ahead",
    "dek": "GTA VI's open world looks close to the retail game on an all-AMD PC, and it plays through missions. It runs at about 3 fps, but nothing else on our board looks like it.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "VIctory-Belobug-AMD, Belobug's build and its README",
      "outlet": "GitHub",
      "url": "https://github.com/Belobug/VIctory-Belobug-AMD",
      "date": ""
     },
     {
      "title": "VIctory, the layer it builds on",
      "outlet": "GitHub",
      "url": "https://github.com/Marvisak/VIctory",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-25-zettrox-no-crashes",
    "date": "2026-11-25T03:00:13Z",
    "category": "Port",
    "title": "ZETTROX's GTA VI build looks uncrashable so far",
    "dek": "It hasn't crashed once from Lucia's prologue to Jason's first mission, and it's slowly heading for free roam. Something in it is different.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "ztrx, ZETTROX's build and its stability notes",
      "outlet": "GitHub",
      "url": "https://github.com/Zettrox/ztrx",
      "date": ""
     },
     {
      "title": "\"first kill\", the recording from Gone Fishing",
      "outlet": "Reddit",
      "url": "https://www.reddit.com/r/FitGirlRepack/comments/1y4u9v2/first_kill/",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-25-prologue-gone-fishing",
    "date": "2026-11-25T00:38:35Z",
    "category": "Port",
    "title": "GTA VI builds clear Lucia's prologue and reach Jason's first mission",
    "dek": "Private builds now play through the opening and into \"Gone Fishing\", though most still render badly and vehicles rarely work.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "victory-fork, hyphennn's public fork of VIctory",
      "outlet": "GitHub",
      "url": "https://github.com/fxceless/victory-fork",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-24-take-two-dmca-leonida-forks",
    "date": "2026-11-24T22:09:11Z",
    "category": "Takedown",
    "title": "Take-Two's first GTA VI port takedown disables Leonida and 3,007 forks",
    "dek": "A DMCA notice published by GitHub on Tuesday targets the Leonida repository, and GitHub applied it to the project's entire fork network.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "DMCA notice from Take-Two Interactive, 2026-11-24",
      "outlet": "GitHub",
      "url": "https://github.com/github/dmca/blob/master/2026/11/2026-11-24-take-two.md",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-24-new-progress-scale",
    "date": "2026-11-24T20:38:08Z",
    "category": "Port",
    "title": "PortWatch's new scale: Playable is halfway, finishing the game is 100%",
    "dek": "Getting into GTA VI is now half the bar. The other half is how far you can play, how right it looks, how fast it runs and how long it keeps running.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "How the progress bar works: the full scale, with the written steps",
      "outlet": "PortWatch",
      "url": "https://portwatch-vi.xyz/#method",
      "date": ""
     }
    ]
   },
   {
    "id": "2026-11-24-omonkey-shaders-prison",
    "date": "2026-11-24T19:27:03Z",
    "category": "Port",
    "title": "GTA VI's shaders start loading on omonkey's build, streamed live on Rumble",
    "dek": "A player can walk slowly around the opening prison scene, at about 5 frames per second. All of the work goes out live, on a Rumble channel run by someone else.",
    "body": [
     "The demo keeps the summary only: the real launcher shows PortWatch VI's full article here."
    ],
    "sources": [
     {
      "title": "Swaggely, the channel that streams omonkey's development work",
      "outlet": "Rumble",
      "url": "https://rumble.com/user/Swaggely",
      "date": ""
     }
    ]
   }
  ],
  "headlines": [
   {
    "title": "GTA 6 on PC Rumors: What to Expect and What's Just Hype",
    "outlet": "PCMag",
    "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE1FT1BzQlEyNGpZbWNNblVkWmtHd19rcEkzU21KaHNKem9oNGJwX01QdkhxWFZpbHFwMDJEZkpqTlB4bnF4b1VMdDZ0MFJuR01zdU9wTk9UY21MaEt5ZlQ2QjgtVmMxRmRxTTNEcXd5QXZkMlItUlNiZDNib2U1Zw?oc=5",
    "date": "2026-12-08T18:28:48.000Z"
   },
   {
    "title": "GTA 6 PC Version Hinted by Take-Two DMCA Takedowns",
    "outlet": "PaidFreeDroid",
    "url": "https://news.google.com/rss/articles/CBMinwFBVV95cUxOSlNHOFFub0xndVRkeW0wekNXMVdiakp5Q2JYM3podUhiNjFoZE5QLWxZNWN1VXVrRHVzeTZkZHZzTlE2QkhtZHpCUUkyaVVkUWNmTjJ6ZGZrX1NodFk5bGVGY3VoMml4N0l6TzNKTmhjX05ZeUd6WnRPMDBfZUs5a1hBRVNHX1R5Nk9Gem16X0IyT3RfdHNVaTF0OG9mQVE?oc=5",
    "date": "2026-12-08T18:09:28.000Z"
   },
   {
    "title": "GTA VI DLSS 5 Port Test: 10 FPS Cost, 25-36 FPS",
    "outlet": "shattered.io",
    "url": "https://news.google.com/rss/articles/CBMifkFVX3lxTE9hTjZ0YVp2QnFDZUs3VV9lNnJROXJFY1FoT1dPb1o3N2xjZHd3YWxPWUllN041U3pMcWJyRXRjaGozMW5KOWJONWFUQmNOaEFYbnhYRTlRYUNJaEozZkhLV3VqZUpVNkZjSGdfZFNzX0puYUVYc0I5QmlFem9Jdw?oc=5",
    "date": "2026-12-08T15:54:56.000Z"
   },
   {
    "title": "Official GTA 6 PC port: Leaker thinks Rockstar might release game earlier but wanted to wait for next-gen CPUs",
    "outlet": "Notebookcheck",
    "url": "https://news.google.com/rss/articles/CBMi6gFBVV95cUxOSWVyWm1aNmpfaWhlZXFNSnB4Ty1BTGRGMlROb09WVmwzUmp3WkJURWp6aEdOTWNRaTVvYlZXTDQ1ekg1SEdGazQ2dXpJZjJtZkhHdllURUY3dTNUcEoyZWlPU1RCRjFkZVJ5Wjc3a2RXQ3M5WUxuNVc4NWMtY29BVWxIdzJ5dHdJTFd3aENRT0Vtd0h2Q2FHSGFMMTlIT3VHQWhRbnhodTFHdzR3MU8wNGRGMFBWR3NSYi1fY0dkcURqaUM3WmFzMWdSVFVwZ1MxUnk5WkdKc0NnNkJ0R0xBWjNwckM5YlRRSWc?oc=5",
    "date": "2026-12-08T12:46:00.000Z"
   },
   {
    "title": "No Man’s Sky joins GTA 6 as the latest game getting FSR 4 support on Xbox consoles",
    "outlet": "PC Guide",
    "url": "https://news.google.com/rss/articles/CBMisAFBVV95cUxPY1F4MmxCSGVtZkxqUW1IMi1qa054ZmhaQ1d5VTRlMkRHTFBmQjVwM3pYeXJxc0V5a09JaVBOd2N4Tnl4bUhUQnF1elR4bklZS1lNOHlVNFNfR0tEOVlrRDAwOGp1OTBia1lKOUstbURPS3hvUFBzTVA0aElrRmhWM1B4RkJDLVM3aXpGMS00cGVwY3lrQ0VRT1BuRHIzblNsc0tnS2FuaURpRkVESEFDZg?oc=5",
    "date": "2026-12-08T11:41:16.000Z"
   },
   {
    "title": "'GTA 6' illegal PC port now reportedly runs on handheld systems",
    "outlet": "Mashable",
    "url": "https://news.google.com/rss/articles/CBMimwFBVV95cUxPMjVwS3ZVcEVIRTUzcFVFYXdUQlNFcGJHVVFkdUYxUlV1emxPendIVjZ4WWNLR1JDQVVVcDJQYmM0YnlLWml5VTJXTGgxdksyRXF4MjhTLXVtVHFJRWxONTFKcmdXQVA4VnBIVGxSNmhJTWh1SUJxc05DYmFoSlpQNjhjekE0YWVVWURic1luTGl6TlgycGc1ZlFhTQ?oc=5",
    "date": "2026-12-08T11:09:50.000Z"
   },
   {
    "title": "GTA 6 PC port shuts down as its founder claims a $600,000 bill",
    "outlet": "Clownfish TV on MSN",
    "url": "https://www.msn.com/en-us/gaming/gaming-platforms/gta-6-pc-port-shuts-down-as-its-founder-claims-a-600-000-bill/ar-AA2j8a48",
    "date": "2026-12-08T10:07:29.000Z"
   },
   {
    "title": "Someone already got an unofficial GTA 6 PC port running on their Lenovo Legion Go S handheld",
    "outlet": "PC Guide",
    "url": "https://news.google.com/rss/articles/CBMivwFBVV95cUxPd2gxUnRXN2F3a3luMmo3N3g4TjU0SlBzd25sR1VVZDFES25nR05lOXVseHVwdEs1dWl0dTN6cEI3S2NmcG5Pa04tWXVSODlucVNmQTNwNGpjQnZkWElZYkdZb0JUOGc5Y3pKZENiM213U2ZtYVNmOWE5RVhnNjZTcnJmdUl2RmdNT3Nfd1VUUEZ1QjMtMzBUTm1uM1daM2Q2QlBob1BhMGF2UHU3N25EdVgwekJuRHYtdHNPQy1iWQ?oc=5",
    "date": "2026-12-08T10:03:32.000Z"
   },
   {
    "title": "Leaks point to a USD 40 standalone GTA 6 Online launching May 1, 2027",
    "outlet": "eGamers.io",
    "url": "https://news.google.com/rss/articles/CBMikgFBVV95cUxOWE85UmRDcUh3dVhuVUg1YVJ0REYyZkNvamZQUmtHczFkUWdrdlVTRGhGQjdBVVhPdWk0T0pwd0kwdnh0VHMwWEk3WElpTlJ3eHVKRFRiVGJQNVhaYnctdXRqYVR3Q18tR3FrUnIyWjJLRWVsMGpnT3pNVG8tQTFYOEpsa0JIdUxBQi1rblhueVFvdw?oc=5",
    "date": "2026-12-08T07:30:30.000Z"
   },
   {
    "title": "'GTA 6' on PC update: What we know about when it releases",
    "outlet": "Mashable",
    "url": "https://news.google.com/rss/articles/CBMid0FVX3lxTE9TdXBVeWdzSDFQU1VJdDRtWk81ck9yOVV6U0dEMEMycDFjQ084V244QmNBcDRMcDBCcWRRMGd0UlBqUTc4TjNackQwS0EzVC0xVDNlN1hISlRRMldhcEZYZ0ZZT2c2X1pxVFA0bVZKY0l1TXZqWFVJ?oc=5",
    "date": "2026-12-08T06:01:15.000Z"
   },
   {
    "title": "Player transfers GTA 6 PS5 save to PC port for improved performance, sparking debate",
    "outlet": "Notebookcheck",
    "url": "https://news.google.com/rss/articles/CBMixwFBVV95cUxQWGhXQ1NQaUdIdWhqcXAwZXZJMjd1Y0dwendOUllEQXlGcVJhUm5MMHdoRTV0NXdzMXlabTBxS2tRdnFUbGlsZmVCMXgtc1lGek12ZjBweEs0cGs2S2NqckxMMHl4ZDJCc1JaWUQ5a2F4MkdjNXdqRkhFRkZJWFNzRU1OSkVuQ2N6ZE1CbGpzSndwNmpvaGJpdFA2X1ExREQ0bjc5QVZyNGRVb3ZEMFZTclJ3ckdwMk1EbUprdnNmZjNqZVRiQ3Nj?oc=5",
    "date": "2026-12-08T04:23:00.000Z"
   },
   {
    "title": "Unofficial GTA 6 PC build reaches 50 FPS on an RTX 5080 in new footage",
    "outlet": "eGamers.io",
    "url": "https://news.google.com/rss/articles/CBMilAFBVV95cUxNNGRRdVp2X0tidFJFUU5qczJldGNjRjZESnp4S053TTdlNllTZU5XMFF2TnNRVWc5cEdlLUdBOEpSRzhlcXhTQkhPZHhqZ3BXQ29ZR3NudC1YS0hxc1R6NEl6YzlQY3o3eU12ZDZTUVItbnNtLW4tWWVvc3AzY3VmZ3pxZ0VybWtZdzVVaWs0SDN0dWZ4?oc=5",
    "date": "2026-12-07T23:30:27.000Z"
   }
  ],
  "takedowns": [
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "Kelvaroq"
    ]
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-2.md",
    "repos": 2,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-3.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "XCL"
    ]
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-4.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-5.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "Xbox2Windows"
    ]
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-7.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "TuxBox"
    ]
   },
   {
    "date": "2026-12-03",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-03-take-two-8.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "OpenScarlett"
    ]
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-2.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "VIctory-NVIDIA"
    ]
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-3.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "AnyXboxX"
    ]
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-4.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-5.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-6.md",
    "repos": 38,
    "gta6": true,
    "ports": [
     "VIctory"
    ]
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-7.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-8.md",
    "repos": 13,
    "gta6": true,
    "ports": [
     "hyphennn"
    ]
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-9.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-10.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-12-01",
    "url": "https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-11.md",
    "repos": 1,
    "gta6": true,
    "ports": []
   },
   {
    "date": "2026-11-24",
    "url": "https://github.com/github/dmca/blob/master/2026/11/2026-11-24-take-two.md",
    "repos": 1,
    "gta6": true,
    "ports": [
     "Leonida"
    ]
   },
   {
    "date": "2026-11-18",
    "url": "https://github.com/github/dmca/blob/master/2026/11/2026-11-18-take-two-4.md",
    "repos": 0,
    "gta6": false,
    "ports": []
   }
  ],
  "lab": {
   "updated": "2026-12-08T19:02:01.695Z",
   "testers": 4061,
   "reports": 7311,
   "builds": [
    {
     "id": "cnf",
     "name": "LarpCity",
     "repo": "larpcity/larp",
     "url": "https://github.com/larpcity/larp",
     "kira": "LarpCity, a fork of CNF, on Runtimes",
     "runtime": "larp",
     "site": null,
     "best": "off",
     "off": {
      "score": 89.3,
      "reached": "Playable",
      "playable": true,
      "testers": 479,
      "reports": 479,
      "with_evidence": 38,
      "works": 0.88,
      "crashes": 0.7,
      "fps": 27.2,
      "fps_range": [
       26.5,
       28
      ],
      "picture": 0.77,
      "memory": 0.88,
      "vram": 10,
      "ram": 12,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 387,
        "fps": 27.1
       },
       {
        "name": "AMD",
        "reports": 55,
        "fps": 28.1
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 86.7,
      "reached": "Playable",
      "playable": true,
      "testers": 602,
      "reports": 602,
      "with_evidence": 142,
      "works": 0.97,
      "crashes": 0.37,
      "fps": 23.6,
      "fps_range": [
       23.1,
       24.2
      ],
      "picture": 0.86,
      "memory": 0.7555000000000001,
      "vram": 12.1,
      "ram": 11,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 485,
        "fps": 22.8
       },
       {
        "name": "AMD",
        "reports": 110,
        "fps": 25.9
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    },
    {
     "id": "larp-amd",
     "name": "larp-amd",
     "repo": "iceboerg00/larp-amd",
     "url": "https://github.com/iceboerg00/larp-amd",
     "kira": "LarpCity AMD optimized, on Runtimes",
     "runtime": "cnf-amd",
     "site": null,
     "best": "off",
     "off": {
      "score": 88.6,
      "reached": "Playable",
      "playable": true,
      "testers": 268,
      "reports": 268,
      "with_evidence": 18,
      "works": 0.85,
      "crashes": 0.98,
      "fps": 28.6,
      "fps_range": [
       27.7,
       29.5
      ],
      "picture": 0.76,
      "memory": 0.76,
      "vram": 12,
      "ram": 13,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 155,
        "fps": 28.3
       },
       {
        "name": "NVIDIA",
        "reports": 85,
        "fps": 28.2
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 86.6,
      "reached": "Playable",
      "playable": true,
      "testers": 298,
      "reports": 298,
      "with_evidence": 71,
      "works": 0.94,
      "crashes": 0.37,
      "fps": 24.7,
      "fps_range": [
       23.8,
       25.6
      ],
      "picture": 0.84,
      "memory": 0.7150000000000001,
      "vram": 13,
      "ram": 10,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 212,
        "fps": 24.1
       },
       {
        "name": "NVIDIA",
        "reports": 80,
        "fps": 23.8
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    },
    {
     "id": "minixs",
     "name": "MiniXS",
     "repo": "Androtim/MiniXS",
     "url": "https://github.com/Androtim/MiniXS",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 83.5,
      "reached": "Playable",
      "playable": true,
      "testers": 23,
      "reports": 23,
      "with_evidence": 15,
      "works": 0.83,
      "crashes": 0.86,
      "fps": 20.7,
      "fps_range": [
       18.5,
       23.1
      ],
      "picture": 0.8,
      "memory": 0.8440000000000001,
      "vram": 10.6,
      "ram": 10,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 16,
        "fps": 19.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 86.1,
      "reached": "Playable",
      "playable": true,
      "testers": 32,
      "reports": 32,
      "with_evidence": 24,
      "works": 0.87,
      "crashes": 0.1,
      "fps": 23.1,
      "fps_range": [
       20.9,
       25.5
      ],
      "picture": 0.88,
      "memory": 0.706,
      "vram": 13.2,
      "ram": 10,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 18,
        "fps": 21.6
       },
       {
        "name": "AMD",
        "reports": 10,
        "fps": 25.5
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "gimmzy",
     "name": "Gimmzy",
     "repo": null,
     "url": null,
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 80.5,
      "reached": "Playable",
      "playable": true,
      "testers": 26,
      "reports": 26,
      "with_evidence": 8,
      "works": 0.93,
      "crashes": 0.1,
      "fps": 21.9,
      "fps_range": [
       19.8,
       24.3
      ],
      "picture": 0.74,
      "memory": 0.6699999999999999,
      "vram": 14,
      "ram": 13,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 22,
        "fps": 22.3
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 84.5,
      "reached": "Playable",
      "playable": true,
      "testers": 47,
      "reports": 47,
      "with_evidence": 14,
      "works": 0.96,
      "crashes": 0.39,
      "fps": 22.8,
      "fps_range": [
       21,
       24.7
      ],
      "picture": 0.83,
      "memory": 0.7150000000000001,
      "vram": 13,
      "ram": 11,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 42,
        "fps": 22.6
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-bogdy",
     "name": "victory-bogdy",
     "repo": "ByBogdy/victory-bogdy",
     "url": "https://github.com/ByBogdy/victory-bogdy",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 81.7,
      "reached": "Playable",
      "playable": true,
      "testers": 41,
      "reports": 41,
      "with_evidence": 14,
      "works": 0.81,
      "crashes": 0.03,
      "fps": 24.2,
      "fps_range": [
       22.2,
       26.4
      ],
      "picture": 0.69,
      "memory": 0.7,
      "vram": 12,
      "ram": 20,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 30,
        "fps": 24.5
       },
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 10.6
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 39.9,
      "reached": "Playable",
      "playable": true,
      "testers": 26,
      "reports": 26,
      "with_evidence": 11,
      "works": 0.85,
      "crashes": 0.34,
      "fps": null,
      "fps_range": null,
      "picture": 0.98,
      "memory": 0.706,
      "vram": 13.2,
      "ram": 12,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 17,
        "fps": 24.9
       },
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 6.2
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-xmem",
     "name": "VIctory-xmem",
     "repo": "lobomfz/VIctory-xmem",
     "url": "https://github.com/lobomfz/VIctory-xmem",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 78.9,
      "reached": "Playable",
      "playable": true,
      "testers": 118,
      "reports": 118,
      "with_evidence": 28,
      "works": 0.91,
      "crashes": 0.24,
      "fps": 20.5,
      "fps_range": [
       19.2,
       21.9
      ],
      "picture": 0.71,
      "memory": 0.7075,
      "vram": 12.5,
      "ram": 18,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 98,
        "fps": 20.9
       },
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 16.9
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 77.1,
      "reached": "Playable",
      "playable": true,
      "testers": 109,
      "reports": 109,
      "with_evidence": 39,
      "works": 0.93,
      "crashes": 0.24,
      "fps": 18.2,
      "fps_range": [
       17.2,
       19.3
      ],
      "picture": 0.79,
      "memory": 0.7150000000000001,
      "vram": 13,
      "ram": 14,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 99,
        "fps": 17.8
       },
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 13.6
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    },
    {
     "id": "revictory-rdna3",
     "name": "ReVictory-RDNA3",
     "repo": "VGLALALA/ReVictory-RDNA3",
     "url": "https://github.com/VGLALALA/ReVictory-RDNA3",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 78.3,
      "reached": "Playable",
      "playable": true,
      "testers": 111,
      "reports": 111,
      "with_evidence": 23,
      "works": 0.75,
      "crashes": 0.27,
      "fps": 20.5,
      "fps_range": [
       19.2,
       21.8
      ],
      "picture": 0.71,
      "memory": 0.661,
      "vram": 11.4,
      "ram": 25,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 67,
        "fps": 21.6
       },
       {
        "name": "NVIDIA",
        "reports": 17,
        "fps": 14.2
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 72.3,
      "reached": "Playable",
      "playable": true,
      "testers": 39,
      "reports": 39,
      "with_evidence": 14,
      "works": 0.8,
      "crashes": 0.07,
      "fps": 17.2,
      "fps_range": [
       15.5,
       19.2
      ],
      "picture": 0.75,
      "memory": 0.5860000000000001,
      "vram": 12.2,
      "ram": 27,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 24,
        "fps": 19.7
       },
       {
        "name": "NVIDIA",
        "reports": 8,
        "fps": 9
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "darner",
     "name": "Darner",
     "repo": null,
     "url": null,
     "kira": "Darner, on Runtimes",
     "runtime": "darner",
     "site": {
      "label": "Website",
      "url": "https://darner.app"
     },
     "best": "off",
     "off": {
      "score": 75.9,
      "reached": "Playable",
      "playable": true,
      "testers": 675,
      "reports": 675,
      "with_evidence": 95,
      "works": 0.87,
      "crashes": 0.48,
      "fps": 19.7,
      "fps_range": [
       19.3,
       20.2
      ],
      "picture": 0.69,
      "memory": 0.6054999999999999,
      "vram": 12.1,
      "ram": 26,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 547,
        "fps": 20.2
       },
       {
        "name": "AMD",
        "reports": 86,
        "fps": 17.7
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 74.1,
      "reached": "Playable",
      "playable": true,
      "testers": 165,
      "reports": 165,
      "with_evidence": 46,
      "works": 0.87,
      "crashes": 0.72,
      "fps": 18.1,
      "fps_range": [
       17.2,
       19
      ],
      "picture": 0.78,
      "memory": 0.5349999999999999,
      "vram": 14,
      "ram": 25,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 142,
        "fps": 17.6
       },
       {
        "name": "AMD",
        "reports": 16,
        "fps": 10.7
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "revictory",
     "name": "ReVIctory",
     "repo": "ReTerryDavis/ReVIctory",
     "url": "https://github.com/ReTerryDavis/ReVIctory",
     "kira": "On Runtimes",
     "runtime": "revictory",
     "site": null,
     "best": "off",
     "off": {
      "score": 75.7,
      "reached": "Playable",
      "playable": true,
      "testers": 217,
      "reports": 217,
      "with_evidence": 58,
      "works": 0.77,
      "crashes": 0.33,
      "fps": 18.9,
      "fps_range": [
       17.7,
       20.1
      ],
      "picture": 0.69,
      "memory": 0.7,
      "vram": 12,
      "ram": 20,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 152,
        "fps": 19.5
       },
       {
        "name": "NVIDIA",
        "reports": 31,
        "fps": 18.2
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 68.9,
      "reached": "Playable",
      "playable": true,
      "testers": 81,
      "reports": 81,
      "with_evidence": 26,
      "works": 0.76,
      "crashes": 0.63,
      "fps": 15.2,
      "fps_range": [
       14,
       16.5
      ],
      "picture": 0.74,
      "memory": 0.6399999999999999,
      "vram": 12,
      "ram": 24,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 54,
        "fps": 15.3
       },
       {
        "name": "NVIDIA",
        "reports": 17,
        "fps": 13.6
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "longroad",
     "name": "longroad",
     "repo": "Lesloo/longroad",
     "url": "https://github.com/Lesloo/longroad",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 74.7,
      "reached": "Playable",
      "playable": true,
      "testers": 38,
      "reports": 38,
      "with_evidence": 19,
      "works": 0.72,
      "crashes": 2.92,
      "fps": 18.1,
      "fps_range": [
       15.9,
       20.5
      ],
      "picture": 0.77,
      "memory": 0.5935,
      "vram": 13.7,
      "ram": 22,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 27,
        "fps": 17.5
       },
       {
        "name": "AMD",
        "reports": 3,
        "fps": 17.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 66.8,
      "reached": "Playable",
      "playable": true,
      "testers": 28,
      "reports": 28,
      "with_evidence": 14,
      "works": 0.65,
      "crashes": 0.41,
      "fps": 14.5,
      "fps_range": [
       13,
       16.1
      ],
      "picture": 0.8,
      "memory": 0.5035000000000001,
      "vram": 14.7,
      "ram": 25,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 19,
        "fps": 14.4
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "justcity",
     "name": "JustCity",
     "repo": "JustNowaa/JustCity",
     "url": "https://github.com/JustNowaa/JustCity",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 72.5,
      "reached": "Playable",
      "playable": true,
      "testers": 13,
      "reports": 13,
      "with_evidence": 8,
      "works": 0.78,
      "crashes": 0.51,
      "fps": 23,
      "fps_range": [
       19.9,
       26.7
      ],
      "picture": 0.75,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 10,
        "fps": 23.2
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 11,
      "reports": 11,
      "with_evidence": 9,
      "works": 0.6,
      "crashes": 0.51,
      "fps": null,
      "fps_range": null,
      "picture": 0.84,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 9,
        "fps": 14.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-rx580",
     "name": "victory-rx580",
     "repo": "bymsec/victory-rx580",
     "url": "https://github.com/bymsec/victory-rx580",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 68.2,
      "reached": "Playable",
      "playable": true,
      "testers": 19,
      "reports": 19,
      "with_evidence": 2,
      "works": 0.63,
      "crashes": 0.22,
      "fps": 27.1,
      "fps_range": [
       23.3,
       31.5
      ],
      "picture": 0.46,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "AMD",
        "reports": 10,
        "fps": 28.7
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "eikkapine-s-amd-victory-build",
     "name": "Eikkapine's AMD Victory Build",
     "repo": "eikkapine/victory-amd",
     "url": "https://github.com/eikkapine/victory-amd",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 67.9,
      "reached": "Playable",
      "playable": true,
      "testers": 263,
      "reports": 263,
      "with_evidence": 65,
      "works": 0.87,
      "crashes": 0.25,
      "fps": 16.6,
      "fps_range": [
       16,
       17.3
      ],
      "picture": 0.63,
      "memory": 0.556,
      "vram": 13.2,
      "ram": 26,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "AMD",
        "reports": 237,
        "fps": 16.3
       },
       {
        "name": "NVIDIA",
        "reports": 8,
        "fps": 7.7
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 50.4,
      "reached": "Playable",
      "playable": true,
      "testers": 67,
      "reports": 67,
      "with_evidence": 24,
      "works": 0.82,
      "crashes": 0.17,
      "fps": 7.6,
      "fps_range": [
       7,
       8.2
      ],
      "picture": 0.59,
      "memory": 0.505,
      "vram": 14,
      "ram": 27,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 53,
        "fps": 7.8
       },
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 14.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "mandy",
     "name": "mandy",
     "repo": "ProjectLeonida/mandy",
     "url": "https://github.com/ProjectLeonida/mandy",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 67.6,
      "reached": "Playable",
      "playable": true,
      "testers": 255,
      "reports": 255,
      "with_evidence": 54,
      "works": 0.74,
      "crashes": 1.72,
      "fps": 16,
      "fps_range": [
       15.3,
       16.7
      ],
      "picture": 0.63,
      "memory": 0.61,
      "vram": 12,
      "ram": 26,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 194,
        "fps": 15.9
       },
       {
        "name": "AMD",
        "reports": 14,
        "fps": 13.3
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 67.4,
      "reached": "Playable",
      "playable": true,
      "testers": 60,
      "reports": 60,
      "with_evidence": 22,
      "works": 0.81,
      "crashes": 0.63,
      "fps": 14.4,
      "fps_range": [
       12.3,
       16.8
      ],
      "picture": 1,
      "memory": 0.26949999999999996,
      "vram": 17.6,
      "ram": 35,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 44,
        "fps": 15.1
       },
       {
        "name": "AMD",
        "reports": 3,
        "fps": 11.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "leila",
     "name": "Leila",
     "repo": "tshadofr/Leila",
     "url": "https://github.com/tshadofr/Leila",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 66.5,
      "reached": "Playable",
      "playable": true,
      "testers": 141,
      "reports": 141,
      "with_evidence": 44,
      "works": 0.82,
      "crashes": 0.37,
      "fps": 15,
      "fps_range": [
       14.1,
       15.9
      ],
      "picture": 0.7,
      "memory": 0.556,
      "vram": 13.2,
      "ram": 26,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 130,
        "fps": 14.5
       },
       {
        "name": "AMD",
        "reports": 4,
        "fps": 17.6
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 57.1,
      "reached": "Playable",
      "playable": true,
      "testers": 44,
      "reports": 44,
      "with_evidence": 23,
      "works": 0.83,
      "crashes": 0.34,
      "fps": 9.5,
      "fps_range": [
       8.6,
       10.6
      ],
      "picture": 0.76,
      "memory": 0.5785,
      "vram": 13.7,
      "ram": 23,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 38,
        "fps": 8.7
       },
       {
        "name": "AMD",
        "reports": 4,
        "fps": 13.7
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "kuma",
     "name": "kuma",
     "repo": "klong4/kuma",
     "url": "https://github.com/klong4/kuma",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 66.4,
      "reached": "Playable",
      "playable": true,
      "testers": 29,
      "reports": 29,
      "with_evidence": 15,
      "works": 0.87,
      "crashes": 1.65,
      "fps": 13.8,
      "fps_range": [
       12.3,
       15.6
      ],
      "picture": 0.65,
      "memory": 0.784,
      "vram": 10.6,
      "ram": 20,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 23,
        "fps": 13.6
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 20,
      "reports": 20,
      "with_evidence": 11,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": [
       8.4,
       11.2
      ],
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 13,
        "fps": 10.1
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "foxhound",
     "name": "foxhound",
     "repo": "readmet3xt-lab/foxhound",
     "url": "https://github.com/readmet3xt-lab/foxhound",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 65.6,
      "reached": "Playable",
      "playable": true,
      "testers": 595,
      "reports": 595,
      "with_evidence": 106,
      "works": 0.84,
      "crashes": 0.49,
      "fps": 15.7,
      "fps_range": [
       15.3,
       16.1
      ],
      "picture": 0.6,
      "memory": 0.556,
      "vram": 13.2,
      "ram": 26,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 465,
        "fps": 15.3
       },
       {
        "name": "AMD",
        "reports": 59,
        "fps": 16.6
       },
       {
        "name": "Intel",
        "reports": 3,
        "fps": 1.6
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 61.3,
      "reached": "Playable",
      "playable": true,
      "testers": 149,
      "reports": 149,
      "with_evidence": 29,
      "works": 0.79,
      "crashes": 0.4,
      "fps": 15.6,
      "fps_range": [
       14.6,
       16.6
      ],
      "picture": 0.75,
      "memory": 0.027500000000000004,
      "vram": 26.4,
      "ram": 53,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 101,
        "fps": 14.4
       },
       {
        "name": "AMD",
        "reports": 32,
        "fps": 16.9
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-hydra",
     "name": "VIctory-Hydra",
     "repo": "ToLIManl/VIctory-Hydra",
     "url": "https://github.com/ToLIManl/VIctory-Hydra",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 65.2,
      "reached": "Playable",
      "playable": true,
      "testers": 38,
      "reports": 38,
      "with_evidence": 20,
      "works": 0.7,
      "crashes": 0.38,
      "fps": 14.2,
      "fps_range": [
       12.5,
       16
      ],
      "picture": 0.64,
      "memory": 0.658,
      "vram": 13.6,
      "ram": 18,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 24,
        "fps": 15
       },
       {
        "name": "AMD",
        "reports": 3,
        "fps": 8.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 15,
      "reached": "First frame",
      "playable": false,
      "testers": 16,
      "reports": 16,
      "with_evidence": 6,
      "works": 0.82,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 9,
        "fps": 11.5
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "whiplash-nvidia",
     "name": "Whiplash-NVIDIA",
     "repo": null,
     "url": null,
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 58.8,
      "reached": "Playable",
      "playable": true,
      "testers": 68,
      "reports": 68,
      "with_evidence": 18,
      "works": 0.81,
      "crashes": 0.7,
      "fps": 14.5,
      "fps_range": [
       12.6,
       16.7
      ],
      "picture": 0.75,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 57,
        "fps": 15
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 64.7,
      "reached": "Playable",
      "playable": true,
      "testers": 88,
      "reports": 88,
      "with_evidence": 25,
      "works": 0.89,
      "crashes": 0.88,
      "fps": 13.8,
      "fps_range": [
       12.9,
       14.9
      ],
      "picture": 0.76,
      "memory": 0.511,
      "vram": 14.2,
      "ram": 26,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 80,
        "fps": 14.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "sixmoon",
     "name": "sixmoon",
     "repo": "srmooon/sixmoon",
     "url": "https://github.com/srmooon/sixmoon",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 64.4,
      "reached": "Playable",
      "playable": true,
      "testers": 60,
      "reports": 60,
      "with_evidence": 30,
      "works": 0.71,
      "crashes": 1.07,
      "fps": 14,
      "fps_range": [
       12.8,
       15.2
      ],
      "picture": 0.72,
      "memory": 0.5155000000000001,
      "vram": 11.7,
      "ram": 35,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 45,
        "fps": 13.8
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 21,
      "reports": 21,
      "with_evidence": 12,
      "works": 0.9,
      "crashes": 1.25,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 15,
        "fps": 4.4
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "hitman-v7",
     "name": "HITMAN-V7",
     "repo": "composerdemon-design/HITMAN-V7",
     "url": "https://github.com/composerdemon-design/HITMAN-V7",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 58.3,
      "reached": "Playable",
      "playable": true,
      "testers": 43,
      "reports": 43,
      "with_evidence": 23,
      "works": 0.61,
      "crashes": 1.28,
      "fps": 9.6,
      "fps_range": [
       8.7,
       10.7
      ],
      "picture": 0.74,
      "memory": 0.6715,
      "vram": 13.3,
      "ram": 18,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 32,
        "fps": 9.7
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 14,
      "reports": 14,
      "with_evidence": 4,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 8,
        "fps": 5.3
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-lite",
     "name": "VIctory-LITE",
     "repo": "vix0e0e/VIctory-LITE",
     "url": "https://github.com/vix0e0e/VIctory-LITE",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 57.7,
      "reached": "Playable",
      "playable": true,
      "testers": 39,
      "reports": 39,
      "with_evidence": 16,
      "works": 0.66,
      "crashes": 0.06,
      "fps": 8.9,
      "fps_range": [
       7.7,
       10.3
      ],
      "picture": 0.54,
      "memory": 0.907,
      "vram": 8.8,
      "ram": 19,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 25,
        "fps": 7.5
       },
       {
        "name": "AMD",
        "reports": 6,
        "fps": 10.6
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 9,
      "reached": "Exe runs",
      "playable": false,
      "testers": 8,
      "reports": 8,
      "with_evidence": 5,
      "works": 0.98,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 5,
        "fps": 7.7
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "fatality",
     "name": "fatality",
     "repo": "MiguelSilva34/fatality",
     "url": "https://github.com/MiguelSilva34/fatality",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 6,
      "reports": 6,
      "with_evidence": 4,
      "works": 0.82,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 12.6
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 5,
      "reports": 5,
      "with_evidence": 4,
      "works": 0.86,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 20
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "kilo-nvidia",
     "name": "kilo-nvidia",
     "repo": "Kiloutre/kilo-nvidia",
     "url": "https://github.com/Kiloutre/kilo-nvidia",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 14,
      "reports": 14,
      "with_evidence": 8,
      "works": 0.52,
      "crashes": 1.17,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 9,
        "fps": 13.8
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 5,
      "reports": 5,
      "with_evidence": 4,
      "works": 0.73,
      "crashes": 2.58,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 5,
        "fps": 10.4
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "linkoarts-build",
     "name": "LinkoArts-build",
     "repo": "linkoovosh/LinkoArts-build",
     "url": "https://github.com/linkoovosh/LinkoArts-build",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 6,
      "reports": 6,
      "with_evidence": 5,
      "works": 0.85,
      "crashes": 0,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 5,
        "fps": 23.5
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 3,
      "works": 1,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "slaktarnvi",
     "name": "SlaktarnVI",
     "repo": "Slaktarn700/SlaktarnVI",
     "url": "https://github.com/Slaktarn700/SlaktarnVI",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 44,
      "reports": 44,
      "with_evidence": 17,
      "works": 0.75,
      "crashes": 0.02,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 17,
        "fps": 3.6
       },
       {
        "name": "AMD",
        "reports": 13,
        "fps": 15.9
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 29,
      "reports": 29,
      "with_evidence": 17,
      "works": 0.92,
      "crashes": 0.29,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 18,
        "fps": 29.1
       },
       {
        "name": "NVIDIA",
        "reports": 6,
        "fps": 20
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    },
    {
     "id": "vesper",
     "name": "vesper",
     "repo": "monte-alt/vesper",
     "url": "https://github.com/monte-alt/vesper",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 52,
      "reports": 52,
      "with_evidence": 15,
      "works": 0.78,
      "crashes": 0.14,
      "fps": null,
      "fps_range": [
       11.5,
       14
      ],
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 20,
        "fps": 11.7
       },
       {
        "name": "NVIDIA",
        "reports": 14,
        "fps": 3.8
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 40,
      "reports": 40,
      "with_evidence": 12,
      "works": 0.74,
      "crashes": 0,
      "fps": null,
      "fps_range": null,
      "picture": 0.63,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 17,
        "fps": 20.2
       },
       {
        "name": "NVIDIA",
        "reports": 8,
        "fps": 14.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-nvidia-fire",
     "name": "VIctory-Nvidia-Fire",
     "repo": "HmzMoha/VIctory-Nvidia-Fire",
     "url": "https://github.com/HmzMoha/VIctory-Nvidia-Fire",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 30,
      "reached": "Playable",
      "playable": true,
      "testers": 14,
      "reports": 14,
      "with_evidence": 7,
      "works": 0.6,
      "crashes": 0.67,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 10,
        "fps": 16.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 3,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 5,
        "fps": 3.5
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "nvictory",
     "name": "NVIctory",
     "repo": "n-romanovich/NVIctory",
     "url": "https://github.com/n-romanovich/NVIctory",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 39,
      "reports": 39,
      "with_evidence": 11,
      "works": 0.8,
      "crashes": 0.16,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": true,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 30,
        "fps": 15.3
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 34,
      "reports": 34,
      "with_evidence": 16,
      "works": 0.88,
      "crashes": 0.13,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 25,
        "fps": 10.8
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-sandbar",
     "name": "VIctory-SandBar",
     "repo": "SandBar-developer/VIctory-SandBar",
     "url": "https://github.com/SandBar-developer/VIctory-SandBar",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 27,
      "reached": "In the world",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 1,
      "works": 1,
      "crashes": 0.33,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 24.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": null
    },
    {
     "id": "whiplash-amd",
     "name": "Whiplash-AMD",
     "repo": null,
     "url": null,
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 15,
      "reached": "First frame",
      "playable": false,
      "testers": 45,
      "reports": 45,
      "with_evidence": 5,
      "works": 0.84,
      "crashes": null,
      "fps": null,
      "fps_range": [
       8.2,
       10.7
      ],
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "AMD",
        "reports": 22,
        "fps": 9.5
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 9,
      "reached": "Exe runs",
      "playable": false,
      "testers": 54,
      "reports": 54,
      "with_evidence": 8,
      "works": 0.89,
      "crashes": null,
      "fps": null,
      "fps_range": [
       5.8,
       7.3
      ],
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": true,
      "makers": [
       {
        "name": "AMD",
        "reports": 29,
        "fps": 6.6
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "valhalla-xmem",
     "name": "Valhalla-xmem",
     "repo": "Skrills68/Valhalla-xmem",
     "url": "https://github.com/Skrills68/Valhalla-xmem",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 9,
      "reached": "Exe runs",
      "playable": false,
      "testers": 19,
      "reports": 19,
      "with_evidence": 6,
      "works": 0.83,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 8,
        "fps": 20.1
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 11,
      "reports": 11,
      "with_evidence": 3,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 4,
        "fps": 17.8
       },
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 16.7
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "blackbebec",
     "name": "blackbebec",
     "repo": "fxceless/blackbebec",
     "url": "https://github.com/fxceless/blackbebec",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 3,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "darlinglucia",
     "name": "DarlingLucia",
     "repo": "Praisser/DarlingLucia",
     "url": "https://github.com/Praisser/DarlingLucia",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 6.8
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "ivlime-1-0",
     "name": "IVlime-1.0",
     "repo": "spwebfamily-crypto/IVlime-1.0",
     "url": "https://github.com/spwebfamily-crypto/IVlime-1.0",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 10,
      "reports": 10,
      "with_evidence": 7,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 7,
        "fps": 9.7
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 5,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 9.1
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "larp",
     "name": "Smoothlarp",
     "repo": "a76374915-coder/smoothlarp",
     "url": "https://github.com/a76374915-coder/smoothlarp",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 5,
      "reports": 5,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 33.3
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 2,
      "reports": 2,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "launcher-anizz",
     "name": "Launcher-AnizZ",
     "repo": "anizz123/Launcher-AnizZ",
     "url": "https://github.com/anizz123/Launcher-AnizZ",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 3.5
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 0.3
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "northstar",
     "name": "Northstar",
     "repo": "Zetsukae/Northstar",
     "url": "https://github.com/Zetsukae/Northstar",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 17,
      "reports": 17,
      "with_evidence": 8,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 4,
        "fps": 11.6
       },
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 2.9
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 10,
      "reports": 10,
      "with_evidence": 7,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 5,
        "fps": 2.4
       },
       {
        "name": "AMD",
        "reports": 3,
        "fps": 9.2
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "revictory-rt",
     "name": "ReVictory-RT",
     "repo": "Nesyth/ReVictory-RT",
     "url": "https://github.com/Nesyth/ReVictory-RT",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "victory-sauque1",
     "name": "victory-sauque1",
     "repo": "xavisauque1/victory-sauque1",
     "url": "https://github.com/xavisauque1/victory-sauque1",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 5,
      "reports": 5,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": null
    },
    {
     "id": "victorynvidialinux",
     "name": "LINUX-NVIDIA-VI",
     "repo": "kc01-8/LINUX-NVIDIA-VI",
     "url": "https://github.com/kc01-8/LINUX-NVIDIA-VI",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 4,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 8.9
       }
      ],
      "systems": [
       "Linux"
      ]
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 10.2
       }
      ],
      "systems": []
     }
    },
    {
     "id": "victoryx",
     "name": "VictoryX",
     "repo": "VictoryX-dev/VictoryX",
     "url": "https://github.com/VictoryX-dev/VictoryX",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 3,
        "fps": 35
       }
      ],
      "systems": [
       "Windows"
      ]
     }
    },
    {
     "id": "vktory",
     "name": "VKtory",
     "repo": "vktory6/VKtory",
     "url": "https://github.com/vktory6/VKtory",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 3,
      "reached": "Groundwork",
      "playable": false,
      "testers": 10,
      "reports": 10,
      "with_evidence": 4,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 4,
        "fps": 6.7
       },
       {
        "name": "NVIDIA",
        "reports": 4,
        "fps": 12.5
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    },
    {
     "id": "flint-vi",
     "name": "Flint-VI",
     "repo": "VexFlint/Flint-VI",
     "url": "https://github.com/VexFlint/Flint-VI",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 2,
      "reports": 2,
      "with_evidence": 0,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": null
    },
    {
     "id": "gta-vi-port-lator",
     "name": "GTA-VI-PORT-LATOR",
     "repo": "liam281648-web/GTA-VI-PORT-LATOR",
     "url": "https://github.com/liam281648-web/GTA-VI-PORT-LATOR",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 1,
      "reports": 1,
      "with_evidence": 0,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "k0rruptt",
     "name": "K0rruptt",
     "repo": "Korruptt-cd/K0rruptt",
     "url": "https://github.com/Korruptt-cd/K0rruptt",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "off",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 2,
      "reports": 2,
      "with_evidence": 0,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": null
    },
    {
     "id": "orla",
     "name": "Orla",
     "repo": "patife99/Orla",
     "url": "https://github.com/patife99/Orla",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "victory-amd-xen",
     "name": "victory-amd-xen",
     "repo": "GeoKuz/victory-amd-xen",
     "url": "https://github.com/GeoKuz/victory-amd-xen",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 4,
      "reports": 4,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 3,
      "reports": 3,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "victory-intel",
     "name": "VIctory-INTEL",
     "repo": "djesseazy/VIctory-INTEL",
     "url": "https://github.com/djesseazy/VIctory-INTEL",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 7,
      "reports": 7,
      "with_evidence": 3,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": true,
      "ram_more": false,
      "makers": [
       {
        "name": "NVIDIA",
        "reports": 3,
        "fps": 9.2
       }
      ],
      "systems": [
       "Windows"
      ]
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 2,
      "reports": 2,
      "with_evidence": 2,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [],
      "systems": []
     }
    },
    {
     "id": "victory-xmem-cadyx",
     "name": "VIctory-xmem-cadyx",
     "repo": "Xayia/VIctory-xmem-cadyx",
     "url": "https://github.com/Xayia/VIctory-xmem-cadyx",
     "kira": null,
     "runtime": null,
     "site": null,
     "best": "on",
     "off": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 9,
      "reports": 9,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 4,
        "fps": 22.7
       }
      ],
      "systems": []
     },
     "on": {
      "score": 0,
      "reached": "Groundwork",
      "playable": false,
      "testers": 6,
      "reports": 6,
      "with_evidence": 1,
      "works": 0,
      "crashes": null,
      "fps": null,
      "fps_range": null,
      "picture": null,
      "memory": 0,
      "vram": null,
      "ram": null,
      "vram_more": false,
      "ram_more": false,
      "makers": [
       {
        "name": "AMD",
        "reports": 5,
        "fps": 17.3
       }
      ],
      "systems": [
       "Linux",
       "Windows"
      ]
     }
    }
   ]
  },
  "lab_note": null
 },
 "watch": {
  "updated": "2026-12-07T21:38:00Z",
  "fetched": 1796761610,
  "note": null,
  "builds": [
   {
    "name": "larpcity",
    "author": "gamingwithhomie",
    "score": 93,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T18:53:00Z",
    "desc": "#1 overall at 93% (CNF fork): v1.2.6 fixed a lot of shader issues and bugs, and improved performance, though there is some stuttering.",
    "details": "larpcity (v1.2.6 by gamingwithhomie) is a CNF fork and the #1 verified NVIDIA/Windows build at 93% overall (85% stability, 90% graphics). The 1.2.6 update fixed a lot of shader issues and bugs and noticeably improved KB+M support (1:1 Raw Input mouse camera, keyboard vehicle driving, and map mouse controls).",
    "story": null,
    "stability": "85%",
    "graphics": "90%",
    "fps": "28",
    "pros": [
     "v1.2.6 fixed a lot of shader issues and bugs (86 usable shader replacements, 0 refused, 0 frames dropped without a host pipeline).",
     "KB+M support is now better (direct 1:1 mouse camera, Raw Input, keyboard driving, and full map mouse navigation).",
     "Hits 28.0 Avg FPS (26.9 Median, 53.6 Max) with 34.8 ms median frame time across 13,499 gameplay frames."
    ],
    "cons": [
     "Occasional presentation spikes (longest 2,425.2 ms) during heavy pipeline compilation."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/gamingwithhomie/larp"
     }
    ],
    "kira": "LarpCity, a fork of CNF, on Runtimes",
    "runtime": "larp",
    "repo": "gamingwithhomie/larp",
    "bench": {
     "title": "larpcity 1.2.6 – GTA VI Full Benchmark Report",
     "verdict": "#1 Overall · CNF Fork · 1.2.6",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti 16GB"
      },
      {
       "label": "CPU",
       "value": "AMD Ryzen 5 7600X"
      },
      {
       "label": "RAM",
       "value": "32 GB"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "NVIDIA DLSS (Preset M · Quality 0)"
      },
      {
       "label": "Frame generation",
       "value": "Off"
      },
      {
       "label": "Ray tracing",
       "value": "On"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 28
      },
      {
       "label": "Median",
       "value": 26.9
      },
      {
       "label": "Max FPS",
       "value": 53.6
      },
      {
       "label": "Min FPS",
       "value": 11.9
      }
     ],
     "target_fps": 60,
     "footer": "94 gameplay windows (13,499 frames) · excl. 60 FPS menu · ~8m 06s · DLSS Preset M · RT On",
     "frames": [
      {
       "label": "Median frame",
       "value": "34.8 ms"
      },
      {
       "label": "90th percentile",
       "value": "40.5 ms"
      },
      {
       "label": "99th percentile",
       "value": "62.9 ms"
      },
      {
       "label": "Longest frame",
       "value": "2425.2 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "640"
      },
      {
       "label": "Frames over 100 ms",
       "value": "38"
      },
      {
       "label": "Frames logged",
       "value": "13499"
      }
     ],
     "memory": [],
     "note": "larpcity v1.2.6 fixed a lot of shader issues and bugs and improved KB+M support. 28.0 Avg FPS (26.9 Median) across 94 gameplay windows (13,499 frames) on RTX 5060 Ti 16GB, Ryzen 5 7600X, 2560 × 1440 DLSS Preset M, RT On, Frame Gen Off. All 60 FPS menu/map windows were excluded."
    }
   },
   {
    "name": "CNF",
    "author": "CNF",
    "score": 92,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "#2 Visual Parity build: very, very, very stable at 19 FPS in 4K output with barely a single dropped frame, best graphics and anti-aliasing, and incredible ray tracing.",
    "details": "Top-ranked #2 Visual Parity build, combining 16 GB of dedicated VRAM headroom with crisp 4K (3840 × 2160) NVIDIA DLSS Quality output (2560 × 1440 max render resolution), best-in-class anti-aliasing, and ray tracing, tested with DLSS Frame Generation turned off. Tested on an NVIDIA RTX 5060 Ti 16 GB, AMD Ryzen 5 7600X, and 32 GB of RAM with a 60 FPS cap.",
    "story": null,
    "stability": "90%",
    "graphics": "92%",
    "fps": "19",
    "pros": [
     "Very, very, very stable at 19 Avg FPS in 4K (3840 × 2160) output with DLSS Frame Generation off and barely a single dropped frame across 6,340 logged frames.",
     "Best graphics and anti-aliasing of any build (92% Graphics score), with incredible ray tracing and 4K NVIDIA DLSS Quality output.",
     "90% stability score — Visual Parity pick with 16 GB VRAM headroom, Ryzen 5 7600X, and 32 GB RAM."
    ],
    "cons": [
     "Join the Fluxer Discord server for the download link."
    ],
    "links": [
     {
      "label": "Fluxer invite",
      "url": "https://fluxer.gg/4DO7J7CJ"
     }
    ],
    "kira": "CNF Original, built by Kira",
    "runtime": "cnf",
    "repo": null,
    "bench": {
     "title": "CNF – GTA VI Visual Parity Benchmark",
     "verdict": "#2 Visual Parity – Top Pick",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti 16GB"
      },
      {
       "label": "CPU",
       "value": "AMD Ryzen 5 7600X"
      },
      {
       "label": "RAM",
       "value": "32 GB"
      },
      {
       "label": "Resolution",
       "value": "3840 × 2160 (4K) output · 2560 × 1440 render"
      },
      {
       "label": "Upscaling",
       "value": "NVIDIA DLSS Quality"
      },
      {
       "label": "Frame generation",
       "value": "Off"
      },
      {
       "label": "Ray tracing",
       "value": "On"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 19
      },
      {
       "label": "Median",
       "value": 16.1
      },
      {
       "label": "Highest Sample",
       "value": 34.6
      },
      {
       "label": "Lowest Sample",
       "value": 9.1
      }
     ],
     "target_fps": 60,
     "footer": "6,340 logged frames · 75 samples · ~9 minutes · 60 FPS cap",
     "frames": [
      {
       "label": "Median frame",
       "value": "63.8 ms"
      },
      {
       "label": "90th percentile",
       "value": "76 ms"
      },
      {
       "label": "99th percentile",
       "value": "108 ms"
      },
      {
       "label": "Longest frame",
       "value": "182.8 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "1150"
      },
      {
       "label": "Frames over 100 ms",
       "value": "32"
      },
      {
       "label": "Frames logged",
       "value": "6340"
      }
     ],
     "memory": [],
     "note": "this shit doesnt need to be benchmarked, try it out yourself. — Test system: NVIDIA RTX 5060 Ti 16GB, AMD Ryzen 5 7600X, 32GB RAM, 4K (3840×2160) output via DLSS Quality (2560×1440 render), DLSS Frame Generation Off. 19 Avg FPS across 75 logged gameplay samples (6,340 frames)."
    }
   },
   {
    "name": "OceanDrive",
    "author": "SpaYco",
    "score": 91,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "#3 overall at 91%: really stable 27.3 Avg FPS (even in Vice City) with solid graphics, though black shaders flicker frequently.",
    "details": "OceanDrive (v0.9.14.0 by SpaYco) is a verified NVIDIA/Windows build ranked #3 at 91% overall (92% stability, 85% graphics). Graphics are solid—not quite at CNF's level, but clean—and FPS is really stable even when heading into Vice City.",
    "story": null,
    "stability": "92%",
    "graphics": "85%",
    "fps": "27.3",
    "pros": [
     "Really stable FPS at 27.3 Avg FPS (26.4 Median, 20.1 Min) with tight 37.3 ms median / 43.3 ms p95 frame times across 13,990 gameplay frames.",
     "Minimal FPS drop even when entering dense Vice City areas.",
     "Solid graphics (85% Graphics score) at 2560 × 1440 output with NVIDIA DLSS Balanced (Preset M) and RT On."
    ],
    "cons": [
     "Black shaders flicker frequently during gameplay.",
     "Visuals are solid, though not on CNF's level."
    ],
    "links": [
     {
      "label": "Website",
      "url": "https://oceanport.site/SpaYco/OceanDrive"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": null,
    "bench": {
     "title": "OceanDrive 0.9.14 – GTA VI Gameplay Benchmark (ocean-drive.log)",
     "verdict": "#3 Overall (91%) · Very Stable FPS (Black Shader Flicker)",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti 16GB"
      },
      {
       "label": "CPU",
       "value": "AMD Ryzen 5 7600X"
      },
      {
       "label": "RAM",
       "value": "32 GB"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output · 1488 × 832 render"
      },
      {
       "label": "Upscaling",
       "value": "NVIDIA DLSS Balanced (Preset M · HDR)"
      },
      {
       "label": "Frame generation",
       "value": "Off"
      },
      {
       "label": "Ray tracing",
       "value": "On"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 27.3
      },
      {
       "label": "Median",
       "value": 26.4
      },
      {
       "label": "Max FPS",
       "value": 48.5
      },
      {
       "label": "Min FPS",
       "value": 20.1
      }
     ],
     "target_fps": 60,
     "footer": "98 gameplay windows (13,990 frames) · excl. menu/map · ~8m 49s · DLSS Balanced · RT On",
     "frames": [
      {
       "label": "Median frame",
       "value": "37.3 ms"
      },
      {
       "label": "90th percentile",
       "value": "41.5 ms"
      },
      {
       "label": "99th percentile",
       "value": "52 ms"
      },
      {
       "label": "Longest frame",
       "value": "1064.9 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "420"
      },
      {
       "label": "Frames over 100 ms",
       "value": "14"
      },
      {
       "label": "Frames logged",
       "value": "13990"
      }
     ],
     "memory": [],
     "note": "Solid graphics (not CNF level), really stable FPS (27.3 Avg / 26.4 Median) with minimal drop in Vice City, but black shaders flicker frequently. Parsed from ocean-drive-20261207-184237.log on RTX 5060 Ti 16GB, Ryzen 5 7600X, 2560 × 1440 DLSS Balanced, RT On, Frame Gen Off."
    }
   },
   {
    "name": "GIMZZY (3.0 update)",
    "author": "GIMZZY",
    "score": 90,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "ITS ALMOST HERE — #4 build at 90% overall: 3.0 improved visuals a lot, looking way sharper with better RT at the cost of performance (21 Avg FPS).",
    "details": "ITS ALMOST HERE. GIMZZY (3.0 update) is a fork of CNF at 90% overall (80% stability, 92% graphics) tested with RT On and Frame Generation Off (No FG) on an NVIDIA RTX 5060 Ti 16GB, AMD Ryzen 5 7600X, and 32GB RAM at 2560 × 1440.",
    "story": null,
    "stability": "80%",
    "graphics": "92%",
    "fps": "21",
    "pros": [
     "The 3.0 update improved visuals a lot — game looks way sharper and better overall (92% Graphics score).",
     "Ray tracing (RT On) looks noticeably better than before at 2560 × 1440.",
     "80% stability score with clean VRAM scaling (7.7 → 12.0 GB within 16 GB budget)."
    ],
    "cons": [
     "Lower FPS (21 Avg FPS) — visual and RT improvements in 3.0 come at the cost of performance.",
     "Shaders often flicker."
    ],
    "links": [
     {
      "label": "Discord invite",
      "url": "https://discord.gg/CCP2ej65yg"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": null,
    "bench": {
     "title": "GIMZZY (3.0 update) – Screenshot Telemetry Benchmark (RT On · No FG)",
     "verdict": "ITS ALMOST HERE · 3.0 update · 90% Overall",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti 16GB (91–100% load)"
      },
      {
       "label": "CPU",
       "value": "AMD Ryzen 5 7600X"
      },
      {
       "label": "RAM",
       "value": "32 GB (8.3–9.7 GB used)"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "NVIDIA DLSS (Preset M)"
      },
      {
       "label": "Frame generation",
       "value": "Off (No FG)"
      },
      {
       "label": "Ray tracing",
       "value": "On"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 21
      },
      {
       "label": "Median",
       "value": 20
      },
      {
       "label": "Peak",
       "value": 28
      },
      {
       "label": "Low",
       "value": 17
      }
     ],
     "target_fps": 60,
     "footer": "8 timestamped captures · 3.0 sharper visuals & RT · 2560 × 1440 · RT On · No FG",
     "frames": [
      {
       "label": "Median frame",
       "value": "41.6 ms"
      },
      {
       "label": "90th percentile",
       "value": "46.1 ms"
      },
      {
       "label": "99th percentile",
       "value": "101 ms"
      },
      {
       "label": "Longest frame",
       "value": "212 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "4"
      },
      {
       "label": "Frames over 100 ms",
       "value": "2"
      },
      {
       "label": "Frames logged",
       "value": "8"
      }
     ],
     "memory": [],
     "note": "ITS ALMOST HERE — GIMZZY (3.0 update) improved visuals a lot: the game looks way sharper and better and RT looks better, at the cost of performance (21 Avg FPS on RTX 5060 Ti 16GB, Ryzen 5 7600X, 2560 × 1440, RT On, No FG)."
    }
   },
   {
    "name": "larp-dilih",
    "author": "RicerBoy",
    "score": 90,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T20:53:00Z",
    "desc": "larp-dilih v1.2.3 hits 19.93 Avg FPS at full 4K (3840 × 2160) with RT On and no Frame Gen, with tight frame-time spikes.",
    "details": "larp-dilih (v1.2.3 by RicerBoy) is a CNF + DILIH fork with ported KB+M support and community fixes. Tested on an NVIDIA RTX 5060 Ti 16GB, AMD Ryzen 5 7600X, and 32GB RAM at 3840 × 2160 (4K) output (1920 × 1088 max DLSS render, Preset M, Frame Gen Off, RT On).",
    "story": null,
    "stability": "90%",
    "graphics": "90%",
    "fps": "19.9",
    "pros": [
     "19.93 Avg FPS (19.7 Median) at full 4K (3840 × 2160) output with RT On and Frame Gen Off, edging out CNF's 19 FPS at 4K.",
     "Tight worst-case frame-time spike (654.8 ms max vs 2,425.2 ms on larpcity 1.2.6) and 90% stability.",
     "85 usable shader replacements active with 0 refused; ported 1:1 KB+M and map/menu hooks."
    ],
    "cons": [
     "Runs with lowered quality overrides (bvh_quality low, rt_directional_shadows medium, shadow_soft_shadows low) and skipped shadow shader 191ecaed66eea3b1 on driver 617.14.",
     "27 frames dropped without a host pipeline during play (700 pipelines compiled without cached blobs, 8,000+ draws skipped)."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/RicerBoy/DropItLikeItsHot/releases"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "ricerboy/dropitlikeitshot",
    "bench": {
     "title": "larp-dilih (v1.2.3) – GTA VI Full Benchmark Report",
     "verdict": "90% Overall · 4K Output · RT On · No FG",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti 16GB"
      },
      {
       "label": "CPU",
       "value": "AMD Ryzen 5 7600X"
      },
      {
       "label": "RAM",
       "value": "32 GB"
      },
      {
       "label": "Resolution",
       "value": "3840 × 2160 (4K) output · 1920 × 1088 max DLSS"
      },
      {
       "label": "Upscaling",
       "value": "NVIDIA DLSS (Preset M)"
      },
      {
       "label": "Frame generation",
       "value": "Off"
      },
      {
       "label": "Ray tracing",
       "value": "On"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 19.9
      },
      {
       "label": "Median",
       "value": 19.7
      },
      {
       "label": "Max FPS",
       "value": 25.8
      },
      {
       "label": "Min FPS",
       "value": 7.8
      }
     ],
     "target_fps": 30,
     "footer": "79 active gameplay windows (8,402 frames) · ~10m 19s · 4K DLSS Preset M · RT On",
     "frames": [
      {
       "label": "Median frame",
       "value": "51 ms"
      },
      {
       "label": "99th percentile",
       "value": "61.9 ms"
      },
      {
       "label": "Longest frame",
       "value": "654.8 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "2309"
      },
      {
       "label": "Frames over 100 ms",
       "value": "23"
      },
      {
       "label": "Frames logged",
       "value": "8402"
      }
     ],
     "memory": [],
     "note": "larp-dilih v1.2.3 tested on RTX 5060 Ti 16GB at 3840 × 2160 (4K) output with DLSS Preset M, RT On, and Frame Gen Off. Averaged 19.93 FPS (19.7 Median) across 79 gameplay windows (8,402 frames) with a 654.8 ms max spike, 27 frames dropped without a host pipeline, and lowered quality overrides (bvh_quality low, shadow_soft_shadows low)."
    }
   },
   {
    "name": "VIctory-xmem",
    "author": "lobomfz",
    "score": 84,
    "status": "Playable",
    "makers": [
     "AMD"
    ],
    "system": "Linux",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "VIctory for Linux on AMD cards, with a patched RADV driver that maps game memory straight to the GPU like the console does. Not tested by us yet.",
    "details": "Linux build of VIctory (Wine, vkd3d-proton and a patched Mesa/RADV) built on the community AMD and NVIDIA forks. The patched driver shares the game's memory with the GPU directly instead of copying it every frame.",
    "story": null,
    "stability": "87%",
    "graphics": "85%",
    "fps": "22",
    "pros": [
     "About 23 fps expected on lower-end AMD PCs (developer reports about 44 fps at 1080p on an RX 9070 XT). Estimate from the developer's own numbers.",
     "Runs on Linux: one setup script builds Mesa, vkd3d-proton, Wine parts and VIctory.",
     "Settings for Series S profile, render size, full screen, ray tracing and FSR 4 to 4K."
    ],
    "cons": [
     "Not tested by us yet: the score is an estimate from the developer's own numbers.",
     "Linux and AMD only, tested by the developer on a single PC.",
     "First start prepares every pipeline: several minutes and about 6 GiB of cache."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/lobomfz/VIctory-xmem"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "lobomfz/victory-xmem",
    "bench": {
     "title": "VIctory-xmem – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – Playable (AMD)",
     "rig": [
      {
       "label": "Graphics card",
       "value": "AMD Radeon RX 7800 XT"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "FSR Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 21.8
      },
      {
       "label": "1% Low",
       "value": 10.4
      },
      {
       "label": "0.1% Low",
       "value": 6.8
      },
      {
       "label": "Min Equiv",
       "value": 3.5
      }
     ],
     "target_fps": 30,
     "footer": "13,080 total frames · Max 31 FPS · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "44.2 ms"
      },
      {
       "label": "90th percentile",
       "value": "72.4 ms"
      },
      {
       "label": "99th percentile",
       "value": "124.5 ms"
      },
      {
       "label": "Longest frame",
       "value": "318.4 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "4186"
      },
      {
       "label": "Frames over 100 ms",
       "value": "392"
      },
      {
       "label": "Frames logged",
       "value": "13080"
      }
     ],
     "memory": [],
     "note": "Test system: Ryzen 5 7600X, 32 GB DDR5, AMD RX 7800 XT (16 GB), Series X profile, FSR Quality. Anchored to BuildWatch Lab VIctory-xmem telemetry (169 testers, 20.8 FPS overall RT-off median, 12.5 GB VRAM, 15 GB RAM)."
    }
   },
   {
    "name": "Darner",
    "author": "tyr0nsur",
    "score": 83,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "NVIDIA build with very good visual parity, fewer frame drops, no crashes, and keyboard and mouse support.",
    "details": "Tested on the Xbox Series X profile. Visual parity is very good.",
    "story": null,
    "stability": "80%",
    "graphics": "85%",
    "fps": "17",
    "pros": [
     "Successfully executes active gameplay (~7 min stable run).",
     "Peak performance reaches 26.2 FPS (close to 30 FPS target).",
     "DLSS Quality upscaling operational at 2560 × 1440."
    ],
    "cons": [
     "Average FPS sits below 30 FPS (17.1 avg / 18.1 median).",
     "Occasional frame-time spikes during heavy scenes.",
     "High VRAM and system RAM usage (778 MB min free RAM)."
    ],
    "links": [
     {
      "label": "GTAHub",
      "url": "https://git.gtahub.st/TrustNo1/Darner"
     },
     {
      "label": "Website",
      "url": "https://darner.app"
     }
    ],
    "kira": "Darner, on Runtimes",
    "runtime": "darner",
    "repo": null,
    "bench": {
     "title": "DARNER – GTA VI Benchmark",
     "verdict": "Experimental – almost Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "DLSS Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 17.1
      },
      {
       "label": "Median",
       "value": 18.1
      },
      {
       "label": "Max",
       "value": 26.2
      },
      {
       "label": "Min",
       "value": 0.4
      }
     ],
     "target_fps": 30,
     "footer": "76 readings · Approximately 7 minutes",
     "frames": [
      {
       "label": "Median frame",
       "value": "53.3 ms"
      },
      {
       "label": "Longest frame",
       "value": "8380.5 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "3833"
      },
      {
       "label": "Frames over 100 ms",
       "value": "129"
      },
      {
       "label": "Frames logged",
       "value": "7164"
      }
     ],
     "memory": [
      {
       "label": "Peak video memory",
       "value": "13004 MB of 14816 MB"
      },
      {
       "label": "Lowest free RAM",
       "value": "778 MB"
      }
     ],
     "note": "Results are calculated from the latest Darner gameplay log. Prologue and open-world results cannot be separated because the log contains no explicit section markers. Conventional frame-level 1% lows were unavailable."
    }
   },
   {
    "name": "ReVIctory",
    "author": "ReTerryDavis",
    "score": 82,
    "status": "Playable",
    "makers": [
     "AMD"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "VIctory fork that runs fast with a clean picture on AMD cards. No crashes in testing.",
    "details": "Ran the BuildWatch test at about 37 fps (40 in the prologue, 35.5 in the open world) on an RX 9070 XT with a Ryzen 7 9800X3D, with the game's own upscaling and no frame generation. The 25 fps card metric is the lower-end AMD estimate, not the measured RX 9070 XT result.",
    "story": null,
    "stability": "73%",
    "graphics": "86%",
    "fps": "16",
    "pros": [
     "About 25 fps expected on lower-end AMD PCs (37 fps measured on an RX 9070 XT), with no drops, freezes or crashes in testing.",
     "Clean picture at full size in both saves: correct faces and clothing in cutscenes; the prologue plays through into the prison corridors.",
     "Fits in video memory, with only about 2% of draws skipped."
    ],
    "cons": [
     "Not tested on NVIDIA cards yet.",
     "Story progress not reported by the developer yet."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/ReTerryDavis/ReVIctory"
     }
    ],
    "kira": "On Runtimes",
    "runtime": "revictory",
    "repo": "reterrydavis/revictory",
    "bench": {
     "title": "ReVIctory – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – AMD Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "AMD Radeon RX 7800 XT"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "FSR Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 15.8
      },
      {
       "label": "1% Low",
       "value": 6.4
      },
      {
       "label": "0.1% Low",
       "value": 4.1
      },
      {
       "label": "Min Equiv",
       "value": 2.3
      }
     ],
     "target_fps": 30,
     "footer": "9,480 total frames · Max 24 FPS · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "58.4 ms"
      },
      {
       "label": "90th percentile",
       "value": "96.8 ms"
      },
      {
       "label": "99th percentile",
       "value": "164.2 ms"
      },
      {
       "label": "Longest frame",
       "value": "482.6 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "5498"
      },
      {
       "label": "Frames over 100 ms",
       "value": "948"
      },
      {
       "label": "Frames logged",
       "value": "9480"
      }
     ],
     "memory": [],
     "note": "Test system: Ryzen 5 7600X, 32 GB DDR5, AMD RX 7800 XT (16 GB), Series X profile, FSR Quality. Anchored to BuildWatch Lab ReVIctory telemetry (224 testers, 15.8 FPS RT-off median, 12.0 GB VRAM, 24 GB RAM)."
    }
   },
   {
    "name": "mandy",
    "author": "ProjectLeonida",
    "score": 79,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Leonida Continued: its own Direct3D 12 runtime grown from VIctory, with DLSS and frame generation. The fastest NVIDIA build tested, with a clean picture and no crashes.",
    "details": "Continuation of NotRexed's Leonida project. Plays through its own d3d12 runtime (leonida.exe), which builds itself and translates every shader before the game starts.",
    "story": null,
    "stability": "69%",
    "graphics": "83%",
    "fps": "15",
    "pros": [
     "Fastest NVIDIA build tested: about 18 fps on average, 20 in the prologue (up to 34) and 16 in the open world (up to 22).",
     "Clean picture: correct faces and clothing in cutscenes, a well-lit prison and a sharp open world.",
     "No crashes in testing; the prologue plays on into the prison corridors."
    ],
    "cons": [
     "One freeze of 5 s or more in the prologue.",
     "First start builds pipelines for several minutes; the first few seconds after it still compile shaders.",
     "Video memory nearly full on 8 GB cards; about 3% of draws skipped."
    ],
    "links": [
     {
      "label": "Code (git.leonida.now)",
      "url": "https://git.leonida.now/leonida/mandy/releases"
     },
     {
      "label": "Releases (git.leonida.now)",
      "url": "https://git.leonida.now/leonida/mandy/releases"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": null,
    "bench": {
     "title": "mandy – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – NVIDIA Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5060 Ti"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "DLSS Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 15
      },
      {
       "label": "1% Low",
       "value": 5.6
      },
      {
       "label": "0.1% Low",
       "value": 3.4
      },
      {
       "label": "Min Equiv",
       "value": 1.9
      }
     ],
     "target_fps": 30,
     "footer": "9,000 total frames · Max 23 FPS · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "62.4 ms"
      },
      {
       "label": "90th percentile",
       "value": "104.5 ms"
      },
      {
       "label": "99th percentile",
       "value": "176.4 ms"
      },
      {
       "label": "Longest frame",
       "value": "512.8 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "5850"
      },
      {
       "label": "Frames over 100 ms",
       "value": "1080"
      },
      {
       "label": "Frames logged",
       "value": "9000"
      }
     ],
     "memory": [],
     "note": "Test system: Ryzen 5 7600X, 32 GB DDR5, NVIDIA RTX 5060 Ti (16 GB), Series X profile, DLSS Quality. Anchored to BuildWatch Lab mandy telemetry (289 testers, 14.0 FPS overall RT-off median, 11.0 GB VRAM, 24 GB RAM)."
    }
   },
   {
    "name": "foxhound",
    "author": "readmet3xt-lab",
    "score": 77,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "NVIDIA-tuned VIctory fork with DLSS and frame generation. Faces and heads are not drawn.",
    "details": "Release v0.8.2, built from source. Tuned for NVIDIA RTX: DLSS replaces the game's own upscaling, with optional DLSS frame generation, a launcher and an F1 settings menu.",
    "story": null,
    "stability": "77%",
    "graphics": "75%",
    "fps": "16",
    "pros": [
     "Full ten-minute capture completed.",
     "Over 9,000 frames recorded (9,353 total frames).",
     "Detailed PresentMon telemetry."
    ],
    "cons": [
     "Very low average FPS (15.6 FPS).",
     "Extremely poor 1% lows (4.7 FPS).",
     "Significant frame-time instability."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/readmet3xt-lab/foxhound"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "readmet3xt-lab/foxhound",
    "bench": {
     "title": "FOXHOUND – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – barely Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 4090"
      },
      {
       "label": "CPU and RAM",
       "value": "i9-13900KF · 64GB DDR5"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      },
      {
       "label": "Presenting",
       "value": "DXGI · Composed: Flip (victory.exe)"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 15.6
      },
      {
       "label": "1% Low",
       "value": 4.7
      },
      {
       "label": "0.1% Low",
       "value": 3
      },
      {
       "label": "Min Equiv",
       "value": 1.7
      }
     ],
     "target_fps": 30,
     "footer": "9,353 total frames · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "49.82 ms"
      },
      {
       "label": "90th percentile",
       "value": "109.05 ms"
      },
      {
       "label": "99th percentile",
       "value": "179.82 ms"
      },
      {
       "label": "Longest frame",
       "value": "585.24 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "3833"
      },
      {
       "label": "Frames over 100 ms",
       "value": "1277"
      },
      {
       "label": "Frames logged",
       "value": "9353"
      }
     ],
     "memory": [
      {
       "label": "Working set",
       "value": "average 31.84 GB · peak 37.15 GB · lowest 23.62 GB"
      },
      {
       "label": "Private bytes",
       "value": "average 47.93 GB · peak 53.75 GB · lowest 31.15 GB"
      },
      {
       "label": "Dedicated GPU memory",
       "value": "average 20.96 GB · peak 22.55 GB · lowest 10.30 GB"
      },
      {
       "label": "Shared GPU memory",
       "value": "average 10.97 GB · peak 14.01 GB · lowest 8.49 GB"
      }
     ],
     "note": "Benchmark duration: 600 seconds (victory.exe). GPU memory values are reported telemetry and have not been verified against physical GPU capacity."
    }
   },
   {
    "name": "VIctory-MA",
    "author": "MahanYTT",
    "score": 76,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "VIctory-NVIDIA fork that brings in Darner's stability, speed and memory updates, with DLSS, frame generation and an in-game settings menu. No crashes in testing and a clean picture, a little slower than Darner.",
    "details": "Fork of VIctory-NVIDIA (built on foxhound and VIctory) that ports Darner's stability, performance and memory updates plus fixes from Mandy and Neo. It adds DLSS, DLSS and FSR frame generation, an F1 settings menu and an F3 telemetry panel.",
    "story": null,
    "stability": "80%",
    "graphics": "82%",
    "fps": "15",
    "pros": [
     "No crashes or freezes in testing; both saves load and run the full five minutes.",
     "About 17 fps on average: 20.3 in the prologue (up to 32) and 14.5 in the open world.",
     "Clean picture in the prologue and the open world, faces and foliage drawn."
    ],
    "cons": [
     "Slower than Darner, whose updates it carries: on the same test Darner ran the open world at 16.7 fps.",
     "A white frame at the start of the prologue and very dark scenes in the canteen and cell block.",
     "Drops to 1-2 fps in busy prologue scenes."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/MahanYTT/VIctory-MA"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "mahanytt/victory-ma",
    "bench": {
     "title": "VIctory-MA – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – CPU-Bound",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5070 Ti"
      },
      {
       "label": "CPU and RAM",
       "value": "i7-11700K · 47.8 GB RAM"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      },
      {
       "label": "Presenting",
       "value": "DXGI · Independent Flip (victory.exe)"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 14.9
      },
      {
       "label": "1% Low",
       "value": 6.2
      },
      {
       "label": "0.1% Low",
       "value": 3.8
      },
      {
       "label": "Min Equiv",
       "value": 3.1
      }
     ],
     "target_fps": 30,
     "footer": "8,923 total frames · Max 24 FPS · 10 minutes (599.8s)",
     "frames": [
      {
       "label": "Median frame",
       "value": "64.41 ms"
      },
      {
       "label": "90th percentile",
       "value": "85.15 ms"
      },
      {
       "label": "99th percentile",
       "value": "133.77 ms"
      },
      {
       "label": "Longest frame",
       "value": "318.19 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "8198"
      },
      {
       "label": "Frames over 100 ms",
       "value": "370"
      },
      {
       "label": "Frames logged",
       "value": "8923"
      }
     ],
     "memory": [
      {
       "label": "Working set",
       "value": "average 16.22 GB · peak 33.76 GB · lowest —"
      },
      {
       "label": "Private bytes",
       "value": "average 43.45 GB · peak 50.32 GB · lowest 0.13 GB free"
      },
      {
       "label": "Dedicated GPU memory",
       "value": "average 12.95 GB · peak 13.11 GB · lowest 12.80 GB"
      },
      {
       "label": "GPU load & power",
       "value": "average 66.0% · 128.0 W · peak 100% · 149.1 W (58 °C) · lowest Driver 621.40"
      }
     ],
     "note": "Recorded 2026-12-04 20:34 on Windows 11 Pro (26300), i7-11700K @ 3.60GHz, 47.8 GB RAM, RTX 5070 Ti (621.40), Series X profile, RT off, shaders precompiled, FG off (victory.exe PID 46004). PresentMon telemetry (8,923 frames, 599.8s, Hardware: Independent Flip): CPU busy averaged 66.60 ms vs 45.78 ms GPU busy (88.6% avg / 99.8% peak CPU usage), with 9.89 ms avg render-present latency and 0% of frames at or above 30 FPS (<= 33.4 ms)."
    }
   },
   {
    "name": "Leila",
    "author": "tshadofr",
    "score": 74,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "One-click launcher on VIctory-NVIDIA with its own engine patches, DLSS and a mod menu. Clean picture, no crashes in testing.",
    "details": "Tested at v1.0.0: its engine built from source as its build script does (VIctory-NVIDIA plus 32 patches), started with its launcher's default settings (Series S, DLSS Quality, no frame generation) and its preload. 16.8 fps in the prologue and 12.7 in the open world (highest 25 and 18).",
    "story": null,
    "stability": "68%",
    "graphics": "75%",
    "fps": "14",
    "pros": [
     "16.8 fps in the prologue and 12.7 in the open world.",
     "Clean picture in both saves.",
     "No crashes or freezes in testing."
    ],
    "cons": [
     "Video memory nearly full on 8 GB cards.",
     "Its launcher updates itself from the developer's releases."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/tshadofr/Leila"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "tshadofr/leila",
    "bench": {
     "title": "Leila – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – Early Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5070"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "DLSS Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 14
      },
      {
       "label": "1% Low",
       "value": 5.4
      },
      {
       "label": "0.1% Low",
       "value": 3.3
      },
      {
       "label": "Min Equiv",
       "value": 1.8
      }
     ],
     "target_fps": 30,
     "footer": "8,400 total frames · Max 22 FPS · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "66.8 ms"
      },
      {
       "label": "90th percentile",
       "value": "108.4 ms"
      },
      {
       "label": "99th percentile",
       "value": "182.9 ms"
      },
      {
       "label": "Longest frame",
       "value": "534.2 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "5880"
      },
      {
       "label": "Frames over 100 ms",
       "value": "1008"
      },
      {
       "label": "Frames logged",
       "value": "8400"
      }
     ],
     "memory": [],
     "note": "Test system: Ryzen 5 7600X, 32 GB DDR5, NVIDIA RTX 5070 (12 GB), Series X profile, DLSS Quality. Anchored to BuildWatch Lab Leila telemetry (159 testers, 12.6 FPS overall RT-off median, 9.0 GB VRAM, 23 GB RAM)."
    }
   },
   {
    "name": "JAXE",
    "author": "MrEikka",
    "score": 72,
    "status": "Playable",
    "makers": [
     "NVIDIA",
     "AMD"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Playable multi-vendor build; additional testing remains.",
    "details": "Further tests to be made.",
    "story": null,
    "stability": "60%",
    "graphics": "80%",
    "fps": "13",
    "pros": [
     "Successfully loads and reaches the open world.",
     "No crashes or recorded freezes in either benchmark.",
     "Prologue maintains about 27–30 FPS for much of the benchmark."
    ],
    "cons": [
     "Severe frame-time consistency issues, including a 1.7 FPS open-world 1% low.",
     "High VRAM and RAM requirements.",
     "Not consistently playable; further hardware and longer-session testing is needed."
    ],
    "links": [
     {
      "label": "GTAHub",
      "url": "https://git.gtahub.st/MrEikka/jaxe"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": null,
    "bench": {
     "title": "JAXE – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – CPU-Bound",
     "rig": [
      {
       "label": "Graphics card",
       "value": "NVIDIA RTX 5070 Ti"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "DLSS Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 13.2
      },
      {
       "label": "1% Low",
       "value": 4.3
      },
      {
       "label": "0.1% Low",
       "value": 2.8
      },
      {
       "label": "Min Equiv",
       "value": 1.5
      }
     ],
     "target_fps": 30,
     "footer": "7,889 total frames · Max 25 FPS · 10 minutes (599.8s)",
     "frames": [
      {
       "label": "Median frame",
       "value": "70.72 ms"
      },
      {
       "label": "90th percentile",
       "value": "97.27 ms"
      },
      {
       "label": "99th percentile",
       "value": "181.16 ms"
      },
      {
       "label": "Longest frame",
       "value": "655.05 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "7653"
      },
      {
       "label": "Frames over 100 ms",
       "value": "708"
      },
      {
       "label": "Frames logged",
       "value": "7889"
      }
     ],
     "memory": [],
     "note": "Test system: i7-11700K, 47.8 GB RAM, Windows 11 Pro (26300), jaxe.exe. CPU busy averaged 75.49 ms vs 33.13 ms GPU busy (42.8% avg GPU util), indicating a strong CPU translation bottleneck."
    }
   },
   {
    "name": "Vesper",
    "author": "monte-alt",
    "score": 70,
    "status": "Playable",
    "makers": [
     "AMD"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "AMD-focused VIctory fork for RDNA 4. Fast with a clean, well-lit picture on AMD cards; very slow on NVIDIA.",
    "details": "Built on VIctory and its AMD RDNA 4 community fork, with GDKX memory semantics, enhanced barriers, ReBAR staging, optional FSR 4 and hardware ray tracing. Ran the BuildWatch test at about 38 fps on an RX 9070 XT with a Ryzen 7 9800X3D; the fps shown is scaled down for lower-end AMD PCs.",
    "story": null,
    "stability": "57%",
    "graphics": "90%",
    "fps": "11",
    "pros": [
     "About 20 fps expected on lower-end AMD PCs (38 fps measured on an RX 9070 XT), no crashes or freezes in testing.",
     "Clean, well-lit picture, especially indoors; the prologue plays through into the prison corridors."
    ],
    "cons": [
     "About 3 fps on NVIDIA cards; NVIDIA support is still an open roadmap task.",
     "About 11% of draws skipped (missing pipelines and indirect draws); grass renders purple in one open-world area.",
     "No DLSS; upscaling is the game's own FSR."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/monte-alt/vesper"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "monte-alt/vesper",
    "bench": {
     "title": "Vesper – GTA VI 10-Minute Benchmark",
     "verdict": "Experimental – Early Playable",
     "rig": [
      {
       "label": "Graphics card",
       "value": "AMD Radeon RX 9060 XT"
      },
      {
       "label": "Resolution",
       "value": "2560 × 1440 output"
      },
      {
       "label": "Upscaling",
       "value": "FSR Quality"
      },
      {
       "label": "Frame generation",
       "value": "Disabled"
      },
      {
       "label": "Ray tracing",
       "value": "Off"
      },
      {
       "label": "Console profile",
       "value": "Xbox Series X"
      }
     ],
     "fps": [
      {
       "label": "Average",
       "value": 11
      },
      {
       "label": "1% Low",
       "value": 4.2
      },
      {
       "label": "0.1% Low",
       "value": 2.6
      },
      {
       "label": "Min Equiv",
       "value": 1.4
      }
     ],
     "target_fps": 30,
     "footer": "6,600 total frames · Max 19 FPS · 10 minutes (600 seconds)",
     "frames": [
      {
       "label": "Median frame",
       "value": "78.5 ms"
      },
      {
       "label": "90th percentile",
       "value": "128.4 ms"
      },
      {
       "label": "99th percentile",
       "value": "212.6 ms"
      },
      {
       "label": "Longest frame",
       "value": "642.1 ms"
      },
      {
       "label": "Frames over 50 ms",
       "value": "5610"
      },
      {
       "label": "Frames over 100 ms",
       "value": "1320"
      },
      {
       "label": "Frames logged",
       "value": "6600"
      }
     ],
     "memory": [],
     "note": "Test system: Ryzen 5 7600X, 32 GB DDR5, AMD RX 9060 XT (16 GB), Series X profile, FSR Quality. Anchored to BuildWatch Lab vesper telemetry (76 testers, 8.5 FPS overall RT-off median, 12.1 GB VRAM, 23.1 GB RAM)."
    }
   },
   {
    "name": "VIvidia",
    "author": "RedLightDOWN",
    "score": 69,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "NVIDIA-focused VIctory runtime with its own Wave32 shader translation, on the foxhound launcher with DLSS. Clean picture, no crashes in testing.",
    "details": "Tested at 17303ca, built from source, through its own play-foxhound.ps1 with the Series S profile, DLSS Quality, no frame generation and its preload. 18 fps in the prologue and 11.5 in the open world (highest 27 and 29).",
    "story": null,
    "stability": "80%",
    "graphics": "85%",
    "fps": "14",
    "pros": [
     "18 fps in the prologue and 11.5 in the open world, with almost no drops.",
     "Clean picture in both saves; faces and the open world drawn correctly.",
     "No crashes or freezes in testing."
    ],
    "cons": [
     "Video memory nearly full on 8 GB cards.",
     "Slower in the open world than in the prologue."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/RedLightDOWN/VIvidia"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "redlightdown/vividia",
    "bench": null
   },
   {
    "name": "victory-lowmem",
    "author": "lmaoroflexe",
    "score": 68,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Made for low-end PCs: a VIctory fork built and tested by its author on a 6 GB card with 16 GB of RAM. The steadiest low-end build so far: no crashes, few drops and a clean picture, with faces drawn.",
    "details": "Fork of VIctory-NVIDIA for PCs with a 6 GB card and 16 GB of RAM. The author built and tested it on an RTX 3050 6 GB with 16 GB of RAM (Series S profile, DLSS Ultra Performance) and reports about 9 fps there, with a large page file and background programs closed; the fork's README says 16 GB is what it was made and tested on.",
    "story": null,
    "stability": "85%",
    "graphics": "84%",
    "fps": "16",
    "pros": [
     "No crashes or freezes in testing; both saves load and run the full five minutes.",
     "About 16 fps on average: 19.1 in the prologue (up to 27) and 12.4 in the open world.",
     "Steadiest frame rate of the low-end builds: the open world never dropped below 9 fps."
    ],
    "cons": [
     "The 6 GB card / 16 GB of RAM results are the author's own; we tested on an 8 GB card with 32 GB of RAM.",
     "On 16 GB the author recommends a large page file and closing other programs: stutter follows free RAM.",
     "A few drops to about 5 fps in busy prologue scenes."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/lmaoroflexe/victory-lowmem"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "lmaoroflexe/victory-lowmem",
    "bench": null
   },
   {
    "name": "Miranda",
    "author": "OBERON-gg",
    "score": 65,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Fork of VIctory-NVIDIA with crash fixes and offline shader checks. Fast, with a clean picture.",
    "details": "Based on trustno1-coder's VIctory-NVIDIA with its history kept. Adds fixes for presenter lock-ups, an offline shader comparison tool and a frame recorder for diagnostics, with DLSS and frame generation from upstream.",
    "story": null,
    "stability": "71%",
    "graphics": "70%",
    "fps": "17",
    "pros": [
     "Clean picture in the prologue and the open world, no broken textures seen.",
     "About 15 fps in the prologue and 11 fps in the open world under load."
    ],
    "cons": [
     "Ran out of memory and crashed once during testing.",
     "Frequent frame drops in busy scenes; video memory nearly full on 8 GB cards."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/OBERON-gg/miranda"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "oberon-gg/miranda",
    "bench": null
   },
   {
    "name": "Project Echidna",
    "author": "fauxn9",
    "score": 63,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Made for low-end PCs: a Leonida fork tuned for a 6 GB RTX 2060 with 16 GB of RAM, aiming at a steady 30 fps on the Series S profile. The lightest on video memory of the low-end builds tested, no crashes, but shaders compiling during play cause white frames and stalls.",
    "details": "Performance fork of the Leonida Direct3D 12 runtime (VIctory lineage), developed for one fixed PC: Core i7-10700K, RTX 2060 6 GB, 16 GB of RAM, PCIe 3.0. The author reports 24-26 fps in calm scenes and 14-19 fps in busy ones on that PC, with dips to 4-10 fps at loading transitions when Windows pages memory to the SSD; the stated goal, a steady 30 fps, is not reached yet.",
    "story": null,
    "stability": "70%",
    "graphics": "72%",
    "fps": "15",
    "pros": [
     "No crashes in testing; both saves load and run the full five minutes.",
     "About 15 fps on average: 15.7 in the prologue (up to 31) and 13.9 in the open world (up to 21).",
     "Lowest video memory of the low-end builds: peak 6.8 GB on the Series S profile at 720p."
    ],
    "cons": [
     "Shaders compiling during play: white frames and stalls to 0 fps in the prologue.",
     "High RAM use: about 20 GB on average here; on a 16 GB PC the author reports dips while Windows pages to the SSD.",
     "720p with the game's own upscaler: softer picture than the DLSS builds."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/fauxn9/Project-Echidna"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "fauxn9/project-echidna",
    "bench": null
   },
   {
    "name": "VIctory Bogdy",
    "author": "ByBogdy",
    "score": 60,
    "status": "In-Game",
    "makers": [
     "AMD"
    ],
    "system": "Windows",
    "verified": false,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "AMD-focused VIctory fork. The current average FPS is unavailable; historical Beta.15 results are retained in the benchmark details.",
    "details": "The current BuildWatch average FPS metric is N/A. The following are historical developer-reported short sessions on a Ryzen 5 3600X (6 cores), RX 9060 XT 16 GB, 64 GB RAM and Windows 11, using the Series S profile, AMD FSR Quality and FSR 3 Frame Generation x2.",
    "story": null,
    "stability": "50%",
    "graphics": "70%",
    "fps": null,
    "pros": [
     "Historical Beta.15 testing reported 22.8 real FPS, a 6.3 FPS (about 38%) gain over beta.13; the current average FPS metric remains N/A.",
     "No crashes or GPU errors were reported in the tested runs.",
     "FSR Quality and x2 Frame Generation are available; generated frames are not counted in the real-FPS results."
    ],
    "cons": [
     "Historical Beta.15 results remained below 30 real FPS; no comparable current average is available.",
     "Frame pacing remains uneven: 70.7 ms p95 and 26 frames over 100 ms in a roughly 4-5 minute session.",
     "Results are developer-reported from one PC and short sessions; the CPU is currently the reported performance limit."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/ByBogdy/victory-bogdy"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "bybogdy/victory-bogdy",
    "bench": null
   },
   {
    "name": "hyphen",
    "author": "fxceless",
    "score": 60,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "VIctory fork rebased on VIctory-NVIDIA with water fixes. Fastest NVIDIA build tested and no crashes, but the prologue has visible rendering faults.",
    "details": "fxceless's fork now builds on trustno1-coder's VIctory-NVIDIA (959dcaf) plus five shader fixes that let the water's own lighting run on 32-lane cards. Its own launcher turns the game's ray tracing on by default; it was tested with ray tracing off, like the other builds.",
    "story": null,
    "stability": "80%",
    "graphics": "63%",
    "fps": "19",
    "pros": [
     "Fastest NVIDIA build tested: about 16 fps on average, 17 in the prologue and 12 in the open world under load.",
     "No crashes or freezes in testing; the prologue plays on past the cell into the prison corridors.",
     "Open world renders cleanly apart from one odd shadow."
    ],
    "cons": [
     "Prologue rendering faults: glowing white-purple eyes in cutscenes, a near-black hoodie and face, and white speckle noise in the bar scene.",
     "About 13% of draws skipped in the prologue (missing pipelines).",
     "Video memory nearly full on 8 GB cards; some textures don't fit."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/fxceless/victory-fork"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "fxceless/victory-fork",
    "bench": null
   },
   {
    "name": "Whiplash",
    "author": "DexNom Team",
    "score": 55,
    "status": "In-Game",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "High-end private build targeting 1:1 console parity.",
    "details": "Project Whiplash is a restricted access effort focusing on reaching visual and performance parity with the Xbox Series X version. It targets 1440p native rendering with advanced ray tracing optimizations for both NVIDIA and AMD hardware.",
    "story": null,
    "stability": "80%",
    "graphics": "90%",
    "fps": "12",
    "pros": [
     "Targeting 1:1 visual match with Xbox Series X version.",
     "Unified optimizations for both NVIDIA and AMD architectures.",
     "Experimental 1440p native rendering support."
    ],
    "cons": [
     "shit fps",
     "not ready yet at all."
    ],
    "links": [],
    "kira": null,
    "runtime": null,
    "repo": null,
    "bench": null
   },
   {
    "name": "VIctory-RTX3050-4gb",
    "author": "ImTaneax",
    "score": 54,
    "status": "Playable",
    "makers": [
     "NVIDIA"
    ],
    "system": "Windows",
    "verified": true,
    "updated": "2026-12-07T17:39:00Z",
    "desc": "Made for low-end PCs: a VIctory fork tuned for 4 GB NVIDIA laptops with 16 GB of RAM. Runs without crashing, but slowly, and people are missing their faces: only their hair is drawn, and the player has no head.",
    "details": "Built on snre-fluar's RTX 3050 laptop fork with parts from VIctory-NVIDIA, Whiplash-NVIDIA, foxhound and other forks. Tested with the author's own DLSS start (no frame generation) on the Series S profile, DLSS Quality instead of the author's Balanced.",
    "story": null,
    "stability": "80%",
    "graphics": "70%",
    "fps": "5",
    "pros": [
     "No crashes or freezes in testing; both saves load in about 70 to 80 seconds.",
     "About 5 fps on average: 6.2 in the prologue (up to 13) and 4.3 in the open world.",
     "DLSS works on the Series S profile."
    ],
    "cons": [
     "Heads and faces are not drawn: only hair shows, and the player has no head in the open world.",
     "The picture stays black for the first minute and a half in the world; people look see-through in later prologue scenes and some branches are solid black.",
     "Slow: about 5 fps on an 8 GB card, with frequent drops."
    ],
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/ImTaneax/VIctory-RTX3050-4gb"
     }
    ],
    "kira": null,
    "runtime": null,
    "repo": "imtaneax/victory-rtx3050-4gb",
    "bench": null
   }
  ],
  "low_end": [
   {
    "name": "victory-lowmem",
    "score": 74,
    "link": {
     "label": "GitHub",
     "url": "https://github.com/lmaoroflexe/victory-lowmem"
    }
   },
   {
    "name": "Miranda",
    "score": 70,
    "link": {
     "label": "GitHub",
     "url": "https://github.com/OBERON-gg/miranda"
    }
   },
   {
    "name": "Project Echidna",
    "score": 66,
    "link": {
     "label": "GitHub",
     "url": "https://github.com/fauxn9/Project-Echidna"
    }
   },
   {
    "name": "VIctory-RTX3050-4gb",
    "score": 54,
    "link": {
     "label": "GitHub",
     "url": "https://github.com/ImTaneax/VIctory-RTX3050-4gb"
    }
   }
  ]
 },
 "poll": {
  "lines": [],
  "next": 0,
  "running": false,
  "pid": null,
  "exit": null,
  "log": null,
  "run_name": "",
  "update": {
   "phase": "checked",
   "release": {
    "tag": "v0.7.1",
    "version": "0.7.1",
    "published": "2026-12-08T19:27:48Z",
    "notes": "Updates now come from this GitHub repository; each download's SHA-256 is checked. GTAHub keeps a backup copy.\n\nInstall: unzip `kira-0.7.1.zip` and start `kira-launcher.exe`. A 0.7.0 copy asks GTAHub for updates: download this release by hand once.",
    "asset": "kira-0.7.1.zip",
    "size": 18010291,
    "digest": "sha256:9fb2d839cc47230d595572bd2898f5ebb801e39ef9df5a9ab9e413268f499093",
    "url": "https://github.com/realBritakee/Kira-Launcher/releases/download/v0.7.1/kira-0.7.1.zip"
   },
   "offer": "current",
   "installed": "0.7.1",
   "running_installed": true,
   "app_dir": "C:\\Users\\Player\\AppData\\Local\\kira\\app",
   "done": 0,
   "total": 0,
   "note": null,
   "limited_until": null
  },
  "runtimes": [
   {
    "id": "darner",
    "name": "Darner (official)",
    "page": "git.gtahub.st/TrustNo1/Darner/releases",
    "folder": "C:\\Users\\Player\\AppData\\Local\\kira\\runtimes\\darner",
    "phase": "checked",
    "installed": "v2026.12.04.01",
    "release": {
     "tag": "v2026.12.04.01",
     "published": "2026-12-05T04:12:36Z",
     "url": "https://git.gtahub.st/TrustNo1/Darner/releases/download/v2026.12.04.01/darner.exe",
     "size": 21650432,
     "digest": null,
     "name": "darner.exe"
    },
    "update": false,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [],
    "feed": true,
    "builds": false,
    "build": "auto",
    "auto": null,
    "picked": null,
    "test_releases": false,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   },
   {
    "id": "revictory",
    "name": "ReVIctory",
    "page": "github.com/ReTerryDavis/ReVIctory/releases",
    "folder": "C:\\Users\\Player\\AppData\\Local\\kira\\runtimes\\revictory",
    "phase": "checked",
    "installed": "v0.9.0",
    "release": {
     "tag": "v0.9.0",
     "published": "2026-12-07T23:47:27Z",
     "url": "https://github.com/ReTerryDavis/ReVIctory/releases/download/v0.9.0/victory.exe",
     "size": 116799488,
     "digest": "sha256:c02fc50ac836b144218b325d884b6ee6c774a489523c91ae9a434e77d115503d",
     "name": "victory.exe"
    },
    "update": false,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [],
    "feed": true,
    "builds": false,
    "build": "auto",
    "auto": null,
    "picked": null,
    "test_releases": false,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   },
   {
    "id": "larp",
    "name": "LarpCity",
    "page": "github.com/larpcity/larp/releases",
    "folder": null,
    "phase": "checked",
    "installed": null,
    "release": {
     "tag": "v1.2.4-amd",
     "published": "2026-12-07T17:31:23Z",
     "url": "https://github.com/larpcity/larp/releases/download/v1.2.4-amd/larp-v1.2.4-amd-windows-amd-UPDATE.zip",
     "size": 18710866,
     "digest": "sha256:e1285f726a3c2331885b462b072669dd49d971f5b260894dba52071428abaf07",
     "name": "larp-v1.2.4-amd-windows-amd-UPDATE.zip"
    },
    "update": false,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/larpcity/larp"
     },
     {
      "label": "GTAHub mirror",
      "url": "https://git.gtahub.st/gamingwithhomie69/larp"
     },
     {
      "label": "Radicle mirror",
      "url": "https://radicle.network/nodes/iris.radicle.network/rad%3Az2nvNqdyYH5xcH1zYiBKDdUS7C2cn"
     }
    ],
    "feed": true,
    "builds": true,
    "build": "auto",
    "auto": "amd",
    "picked": "amd",
    "test_releases": true,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   },
   {
    "id": "cnf-amd",
    "name": "LarpCity AMD optimized",
    "page": "github.com/iceboerg00/larp-amd/releases",
    "folder": "C:\\Users\\Player\\AppData\\Local\\kira\\runtimes\\cnf-amd",
    "phase": "checked",
    "installed": "amd-4.6",
    "release": {
     "tag": "amd-4.6.1",
     "published": "2026-12-08T09:23:17Z",
     "url": "https://github.com/iceboerg00/larp-amd/releases/download/amd-4.6.1/larp-amd-4.6.1.zip",
     "size": 127027971,
     "digest": "sha256:6038e5e303c7c490bf4d4977410b5cc571e04837583ec04da2988203399d797d",
     "name": "larp-amd-4.6.1.zip"
    },
    "update": true,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [
     {
      "label": "GitHub",
      "url": "https://github.com/iceboerg00/larp-amd"
     }
    ],
    "feed": true,
    "builds": false,
    "build": "auto",
    "auto": null,
    "picked": null,
    "test_releases": false,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   },
   {
    "id": "larp-neo",
    "name": "LarpCity Neo",
    "page": "git.larpcity.xyz/larpcity/larpcity-neo/releases",
    "folder": null,
    "phase": "checked",
    "installed": null,
    "release": {
     "tag": "neo-t5",
     "published": "2026-12-09T21:09:43Z",
     "url": "https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t5/larpcity-neo-t5-windows-amd-FULL.zip",
     "size": 135609027,
     "digest": "sha256:5fd86bc89bfa03c4151efff859132ab16c86389a36959fbbb793615f363cf90c",
     "name": "larpcity-neo-t5-windows-amd-FULL.zip"
    },
    "update": false,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [
     {
      "label": "LarpCity",
      "url": "https://larpcity.xyz"
     },
     {
      "label": "Releases",
      "url": "https://git.larpcity.xyz/larpcity/larpcity-neo/releases"
     },
     {
      "label": "Wiki",
      "url": "https://larpcity.xyz/wiki/"
     }
    ],
    "feed": true,
    "builds": true,
    "build": "auto",
    "auto": "amd",
    "picked": "amd",
    "test_releases": false,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   },
   {
    "id": "cnf",
    "name": "CNF Original",
    "page": "",
    "folder": "C:\\Users\\Player\\AppData\\Local\\kira\\runtimes\\cnf",
    "phase": "idle",
    "installed": "cnf-2026-12-07",
    "release": null,
    "update": false,
    "done": 0,
    "total": 0,
    "note": null,
    "links": [],
    "feed": false,
    "builds": false,
    "build": "auto",
    "auto": null,
    "picked": null,
    "test_releases": false,
    "only_test": false,
    "added": false,
    "repo": null,
    "start": null,
    "guess": null,
    "limited_until": null
   }
  ]
 },
 "pages": {
  "cnf-amd": {
   "build": "cnf-amd",
   "installed": true,
   "game_file": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf\\Default\\settings\\cnf-amd\\data\\7952987A\\settings.ini",
   "options_file": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf\\Default\\settings\\cnf-amd\\options.ini",
   "rows": [
    {
     "file": "options",
     "key": "frame_rate",
     "label": "Frame rate",
     "help": "Frames a second the game aims for: default (the F10 menu), 30, 40, 60.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "30",
      "40",
      "60"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "stream_budget",
     "label": "Stream budget (MB)",
     "help": "Video memory the game may stream into, in MB: default or a number.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a whole number from 1 to 9999999",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "wave_lanes",
     "label": "Shader wave width",
     "help": "Shader wave width: default, 32, 64. A change rebuilds the shaders once.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default",
      "32",
      "64"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": true,
     "set_by": null
    },
    {
     "file": "options",
     "key": "darner_mouse",
     "label": "Mouse and keyboard (Darner)",
     "help": "Mouse and keyboard through Darner's input layer: default (F10), off, on.",
     "group": "controls",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "fsr_fg_version",
     "label": "FSR frame generation version",
     "help": "FSR frame generation version: default, 3.1, 4.0.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "3.1",
      "4.0"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "fg_hudless",
     "label": "Frame generation without HUD",
     "help": "FSR frame generation without the HUD in the generated frames: off, on.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "on",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "fg_proxy",
     "label": "FSR frame generation through AMD's swap chain",
     "help": "FSR frame generation through AMD's own swap chain: off, on.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "on",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "antilag2",
     "label": "AMD Anti-Lag 2",
     "help": "AMD Anti-Lag 2: menu (the F10 menu decides), on, off.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "menu",
      "on",
      "off"
     ],
     "free": null,
     "value": "menu",
     "default": "menu",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "xess_fg",
     "label": "Intel XeSS frame generation",
     "help": "Intel XeSS frame generation: off, 2, 3, 4.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "off",
      "2",
      "3",
      "4"
     ],
     "free": null,
     "value": "2",
     "default": "2",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "game_taa",
     "label": "Game's anti-aliasing",
     "help": "The game's own anti-aliasing: keep, auto.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "keep",
      "auto"
     ],
     "free": null,
     "value": "keep",
     "default": "keep",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "compile_threads",
     "label": "Shader compile threads",
     "help": "Threads that build shaders: default, max, or a number from 1 to 32.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default",
      "max"
     ],
     "free": "a whole number from 1 to 32",
     "value": "max",
     "default": "max",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "cpu_cores",
     "label": "CPU cores",
     "help": "CPU cores the game runs on: fast, free, title.",
     "group": "performance",
     "untested": false,
     "choices": [
      "fast",
      "free",
      "title"
     ],
     "free": null,
     "value": "free",
     "default": "fast",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "pipeline_hold",
     "label": "First screen waits for",
     "help": "What the first screen waits for: all, drawn.",
     "group": "performance",
     "untested": false,
     "choices": [
      "all",
      "drawn"
     ],
     "free": null,
     "value": "all",
     "default": "all",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "prompts",
     "label": "Button prompts",
     "help": "Button prompts: auto, keys, playstation, xbox.",
     "group": "controls",
     "untested": false,
     "choices": [
      "auto",
      "keys",
      "playstation",
      "xbox"
     ],
     "free": null,
     "value": "auto",
     "default": "auto",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "bindings_only",
     "label": "Only the keys of bindings.ini",
     "help": "Only the keys of bindings.ini: off, on.",
     "group": "controls",
     "untested": false,
     "choices": [
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "off",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "heap_first_lane",
     "label": "AMD crash fix (heap first lane)",
     "help": "AMD crash fix (heap first lane): default, on, off. A change rebuilds the shaders once.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "default",
      "on",
      "off"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": true,
     "set_by": null
    },
    {
     "file": "options",
     "key": "heap_nonuniform",
     "label": "RX 6000 compute fix",
     "help": "RX 6000 compute fix: default, off, on. A change rebuilds the shaders once.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": "shader hashes from logs\\play.log (16 hex digits, separated by commas), optionally after default,",
     "value": "default",
     "default": "default",
     "rebuild": true,
     "set_by": null
    },
    {
     "file": "options",
     "key": "amd_leave_out",
     "label": "RX 9000 shader leave-out",
     "help": "RX 9000 shader leave-out: default, off, on.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": "shader hashes from logs\\play.log (16 hex digits, separated by commas), optionally after default, or on,",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "gpu_debug",
     "label": "GPU crash data",
     "help": "GPU crash data in the log: on, off.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "on",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "shader_replace",
     "label": "Shader replacements",
     "help": "Shader replacements from shader-replace: on, off.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "on",
      "off"
     ],
     "free": null,
     "value": "on",
     "default": "on",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "resolution",
     "label": "Resolution",
     "help": "Output size the title renders at. Takes effect at the next start. LARP_RESOLUTION wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "3840x2160",
      "2560x1440",
      "1920x1080",
      "1664x936",
      "1280x720"
     ],
     "free": null,
     "value": "2560x1440",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_rate",
     "label": "Frame-rate cap",
     "help": "Frames a second. Takes effect at once. LARP_FRAME_RATE wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "30",
      "40",
      "60"
     ],
     "free": null,
     "value": "60",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "borderless",
     "label": "Borderless window",
     "help": "A window without a frame that fills the display. Takes effect at the next start.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "help": "What upscales the picture. Takes effect at once. LARP_UPSCALER wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "fsr",
      "xess"
     ],
     "free": null,
     "value": "fsr",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_mode",
     "label": "Upscaler mode",
     "help": "Render size before upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "native",
      "quality",
      "balanced",
      "performance",
      "ultra performance"
     ],
     "free": null,
     "value": "quality",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_sharpening",
     "label": "Upscaler sharpening",
     "help": "Extra sharpness after upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 1",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_generation",
     "label": "Frame generation",
     "help": "Generated frames between the drawn ones. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "antilag2",
     "label": "AMD Anti-Lag 2",
     "help": "Lower input lag. Takes effect at once. LARP_ANTILAG2 wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "help": "Coarser textures use less video memory. Takes effect at once. LARP_TEXTURE_DETAIL wins over it.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default",
      "full",
      "1 level down",
      "2 levels down"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "motion_blur",
     "label": "Motion blur",
     "help": "Blur of fast movement. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "exposure",
     "label": "Exposure (EV)",
     "help": "Live brightness. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from -2 to 2",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "first_person",
     "label": "First person",
     "help": "Camera inside the character on foot. Takes effect at once.",
     "group": "controls",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "gamma",
     "label": "Gamma",
     "help": "The picture's gamma. Takes effect at once.",
     "group": "advanced",
     "untested": true,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 30",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    }
   ],
   "undo": false,
   "profile": "Default"
  },
  "larp": {
   "build": "larp",
   "installed": true,
   "game_file": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf\\Default\\settings\\larp\\data\\7952987A\\settings.ini",
   "options_file": null,
   "rows": [
    {
     "file": "game",
     "key": "resolution",
     "label": "Resolution",
     "help": "Output size the title renders at. Takes effect at the next start. LARP_RESOLUTION wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "3840x2160",
      "2560x1440",
      "1920x1080",
      "1664x936",
      "1280x720"
     ],
     "free": null,
     "value": "2560x1440",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_rate",
     "label": "Frame-rate cap",
     "help": "Frames a second. Takes effect at once. LARP_FRAME_RATE wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "30",
      "40",
      "60"
     ],
     "free": null,
     "value": "60",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "borderless",
     "label": "Borderless window",
     "help": "A window without a frame that fills the display. Takes effect at the next start.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "help": "What upscales the picture. Takes effect at once. LARP_UPSCALER wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "fsr",
      "xess"
     ],
     "free": null,
     "value": "fsr",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_mode",
     "label": "Upscaler mode",
     "help": "Render size before upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "native",
      "quality",
      "balanced",
      "performance",
      "ultra performance"
     ],
     "free": null,
     "value": "quality",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_sharpening",
     "label": "Upscaler sharpening",
     "help": "Extra sharpness after upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 1",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_generation",
     "label": "Frame generation",
     "help": "Generated frames between the drawn ones. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "antilag2",
     "label": "AMD Anti-Lag 2",
     "help": "Lower input lag. Takes effect at once. LARP_ANTILAG2 wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "help": "Coarser textures use less video memory. Takes effect at once. LARP_TEXTURE_DETAIL wins over it.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default",
      "full",
      "1 level down",
      "2 levels down"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "motion_blur",
     "label": "Motion blur",
     "help": "Blur of fast movement. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "exposure",
     "label": "Exposure (EV)",
     "help": "Live brightness. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from -2 to 2",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "first_person",
     "label": "First person",
     "help": "Camera inside the character on foot. Takes effect at once.",
     "group": "controls",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "gamma",
     "label": "Gamma",
     "help": "The picture's gamma. Takes effect at once.",
     "group": "advanced",
     "untested": true,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 30",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    }
   ],
   "undo": false,
   "profile": "Default"
  },
  "cnf": {
   "build": "cnf",
   "installed": true,
   "game_file": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf\\Default\\settings\\cnf\\data\\7952987A\\settings.ini",
   "options_file": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf\\Default\\settings\\cnf\\options.ini",
   "rows": [
    {
     "file": "options",
     "key": "frame_rate",
     "label": "Frame rate",
     "help": "Frames a second the game aims for: 30, 40, 60.",
     "group": "display",
     "untested": false,
     "choices": [
      "30",
      "40",
      "60"
     ],
     "free": null,
     "value": "60",
     "default": "60",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "resolution",
     "label": "Output size",
     "help": "Output size: default or a size such as 2560x1440.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "3840x2160",
      "2560x1440",
      "1920x1080",
      "1664x936",
      "1280x720"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "stream_budget",
     "label": "Stream budget (MB)",
     "help": "Video memory the game may stream into, in MB: default or a number.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a whole number from 1 to 9999999",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "options",
     "key": "licenses",
     "label": "Add-ons you own",
     "help": "Add-ons you own: none, ultimate, vcp, all.",
     "group": "advanced",
     "untested": false,
     "choices": [
      "none",
      "ultimate",
      "vcp",
      "all"
     ],
     "free": null,
     "value": "none",
     "default": "none",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "resolution",
     "label": "Resolution",
     "help": "Output size the title renders at. Takes effect at the next start. LARP_RESOLUTION wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "3840x2160",
      "2560x1440",
      "1920x1080",
      "1664x936",
      "1280x720"
     ],
     "free": null,
     "value": "2560x1440",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_rate",
     "label": "Frame-rate cap",
     "help": "Frames a second. Takes effect at once. LARP_FRAME_RATE wins over it.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "30",
      "40",
      "60"
     ],
     "free": null,
     "value": "60",
     "default": "default",
     "rebuild": false,
     "set_by": "options.ini (Frame rate: 60)"
    },
    {
     "file": "game",
     "key": "borderless",
     "label": "Borderless window",
     "help": "A window without a frame that fills the display. Takes effect at the next start.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "help": "What upscales the picture. Takes effect at once. LARP_UPSCALER wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "fsr",
      "xess"
     ],
     "free": null,
     "value": "fsr",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_mode",
     "label": "Upscaler mode",
     "help": "Render size before upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "native",
      "quality",
      "balanced",
      "performance",
      "ultra performance"
     ],
     "free": null,
     "value": "quality",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "upscaler_sharpening",
     "label": "Upscaler sharpening",
     "help": "Extra sharpness after upscaling. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 1",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "frame_generation",
     "label": "Frame generation",
     "help": "Generated frames between the drawn ones. Takes effect at once.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "antilag2",
     "label": "AMD Anti-Lag 2",
     "help": "Lower input lag. Takes effect at once. LARP_ANTILAG2 wins over it.",
     "group": "upscaling",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "on",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "help": "Coarser textures use less video memory. Takes effect at once. LARP_TEXTURE_DETAIL wins over it.",
     "group": "performance",
     "untested": false,
     "choices": [
      "default",
      "full",
      "1 level down",
      "2 levels down"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "motion_blur",
     "label": "Motion blur",
     "help": "Blur of fast movement. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "off",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "exposure",
     "label": "Exposure (EV)",
     "help": "Live brightness. Takes effect at once.",
     "group": "display",
     "untested": false,
     "choices": [
      "default"
     ],
     "free": "a number from -2 to 2",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "first_person",
     "label": "First person",
     "help": "Camera inside the character on foot. Takes effect at once.",
     "group": "controls",
     "untested": false,
     "choices": [
      "default",
      "off",
      "on"
     ],
     "free": null,
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    },
    {
     "file": "game",
     "key": "gamma",
     "label": "Gamma",
     "help": "The picture's gamma. Takes effect at once.",
     "group": "advanced",
     "untested": true,
     "choices": [
      "default"
     ],
     "free": "a number from 0 to 30",
     "value": "default",
     "default": "default",
     "rebuild": false,
     "set_by": null
    }
   ],
   "undo": false,
   "profile": "Default"
  }
 },
 "analyses": {
  "cnf-amd": {
   "pc": "AMD Radeon RX 9070 XT · 16 GB video memory · 32 CPU threads · main display 2560 x 1440",
   "rows": [
    {
     "file": "game",
     "key": "resolution",
     "label": "Resolution",
     "now": "2560x1440",
     "suggested": "2560x1440",
     "why": "Your main display is 2560 x 1440.",
     "source": "settings.ini (F10), the comment of resolution",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "now": "fsr",
     "suggested": "fsr",
     "why": "AMD FSR on an AMD card (FSR 4 on the AMD cards that have it, else FSR 3.1), in place of the game's own, which renders at two thirds of the output size.",
     "source": "settings.ini (F10), the comment of upscaler",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "fsr_fg_version",
     "label": "FSR frame generation version",
     "now": "default",
     "suggested": "3.1",
     "why": "Only if the picture with frame generation stays black: try 3.1 on an AMD Radeon RX 9000 card.",
     "source": "options.ini, the comment of fsr_fg_version",
     "kind": "hint",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "stream_budget",
     "label": "Stream budget (MB)",
     "now": "default",
     "suggested": "default",
     "why": "For a card whose memory fills; 16 GB is far above the game's own budget (6236 MB as a Series X), so default keeps full detail.",
     "source": "options.ini, the comment of stream_budget",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "now": "default",
     "suggested": "default",
     "why": "For a card whose memory fills; 16 GB is far above the game's own budget (6236 MB as a Series X), so default keeps full detail.",
     "source": "settings.ini (F10), the comment of texture_detail",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "cpu_cores",
     "label": "CPU cores",
     "now": "free",
     "suggested": "fast",
     "why": "fast runs the game on the cores with the larger cache: your 3D V-Cache.",
     "source": "options.ini, the comment of cpu_cores",
     "kind": "change",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "heap_first_lane",
     "label": "AMD crash fix (heap first lane)",
     "now": "default",
     "suggested": "default",
     "why": "default is off on RX 9000: the fix is for RX 6000 only.",
     "source": "options.ini, the comment of heap_first_lane",
     "kind": "right",
     "rebuild": true
    },
    {
     "file": "options",
     "key": "heap_nonuniform",
     "label": "RX 6000 compute fix",
     "now": "default",
     "suggested": "default",
     "why": "default turns it on for RX 6000 only, as this card needs.",
     "source": "options.ini, the comment of heap_nonuniform",
     "kind": "right",
     "rebuild": true
    },
    {
     "file": "options",
     "key": "amd_leave_out",
     "label": "RX 9000 shader leave-out",
     "now": "default",
     "suggested": "default",
     "why": "default leaves the shader out on RX 9000 only.",
     "source": "options.ini, the comment of amd_leave_out",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "wave_lanes",
     "label": "Shader wave width",
     "now": "default",
     "suggested": "32",
     "why": "Only if the picture stays black: try 32 on an AMD Radeon RX 9000 card.",
     "source": "options.ini, the comment of wave_lanes",
     "kind": "hint",
     "rebuild": true
    }
   ],
   "advice": [
    {
     "id": "win.hvci",
     "title": "Memory integrity",
     "now": "On. It can cost some frame rate in games; it is turned off in Windows Security > Device security > Core isolation (less protection)",
     "steps": "Windows Security > Device security > Core isolation > Memory integrity: off, then start Windows again. Less protection; your choice."
    },
    {
     "id": "win.power",
     "title": "Power plan",
     "now": "Balanced",
     "steps": "Windows Settings > System > Power & battery > Power mode: Best performance (or the High performance plan in Control Panel > Power Options)."
    }
   ],
   "note": null
  },
  "larp": {
   "pc": "AMD Radeon RX 9070 XT · 16 GB video memory · 32 CPU threads · main display 2560 x 1440",
   "rows": [
    {
     "file": "game",
     "key": "resolution",
     "label": "Resolution",
     "now": "2560x1440",
     "suggested": "2560x1440",
     "why": "Your main display is 2560 x 1440.",
     "source": "settings.ini (F10), the comment of resolution",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "now": "fsr",
     "suggested": "fsr",
     "why": "AMD FSR on an AMD card (FSR 4 on the AMD cards that have it, else FSR 3.1), in place of the game's own, which renders at two thirds of the output size.",
     "source": "settings.ini (F10), the comment of upscaler",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "now": "default",
     "suggested": "default",
     "why": "For a card whose memory fills; 16 GB is far above the game's own budget (6236 MB as a Series X), so default keeps full detail.",
     "source": "settings.ini (F10), the comment of texture_detail",
     "kind": "right",
     "rebuild": false
    }
   ],
   "advice": [
    {
     "id": "win.hvci",
     "title": "Memory integrity",
     "now": "On. It can cost some frame rate in games; it is turned off in Windows Security > Device security > Core isolation (less protection)",
     "steps": "Windows Security > Device security > Core isolation > Memory integrity: off, then start Windows again. Less protection; your choice."
    },
    {
     "id": "win.power",
     "title": "Power plan",
     "now": "Balanced",
     "steps": "Windows Settings > System > Power & battery > Power mode: Best performance (or the High performance plan in Control Panel > Power Options)."
    }
   ],
   "note": null
  },
  "cnf": {
   "pc": "AMD Radeon RX 9070 XT · 16 GB video memory · 32 CPU threads · main display 2560 x 1440",
   "rows": [
    {
     "file": "options",
     "key": "resolution",
     "label": "Output size",
     "now": "default",
     "suggested": "2560x1440",
     "why": "Your main display is 2560 x 1440.",
     "source": "options.ini, the comment of resolution",
     "kind": "change",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "upscaler",
     "label": "Upscaler",
     "now": "fsr",
     "suggested": "fsr",
     "why": "AMD FSR on an AMD card (FSR 4 on the AMD cards that have it, else FSR 3.1), in place of the game's own, which renders at two thirds of the output size.",
     "source": "settings.ini (F10), the comment of upscaler",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "options",
     "key": "stream_budget",
     "label": "Stream budget (MB)",
     "now": "default",
     "suggested": "default",
     "why": "For a card whose memory fills; 16 GB is far above the game's own budget (6236 MB as a Series X), so default keeps full detail.",
     "source": "options.ini, the comment of stream_budget",
     "kind": "right",
     "rebuild": false
    },
    {
     "file": "game",
     "key": "texture_detail",
     "label": "Texture detail",
     "now": "default",
     "suggested": "default",
     "why": "For a card whose memory fills; 16 GB is far above the game's own budget (6236 MB as a Series X), so default keeps full detail.",
     "source": "settings.ini (F10), the comment of texture_detail",
     "kind": "right",
     "rebuild": false
    }
   ],
   "advice": [
    {
     "id": "win.hvci",
     "title": "Memory integrity",
     "now": "On. It can cost some frame rate in games; it is turned off in Windows Security > Device security > Core isolation (less protection)",
     "steps": "Windows Security > Device security > Core isolation > Memory integrity: off, then start Windows again. Less protection; your choice."
    },
    {
     "id": "win.power",
     "title": "Power plan",
     "now": "Balanced",
     "steps": "Windows Settings > System > Power & battery > Power mode: Best performance (or the High performance plan in Control Panel > Power Options)."
    }
   ],
   "note": null
  }
 },
 "saves": {
  "profiles": [
   {
    "name": "Default",
    "default": true,
    "analyzer": false,
    "files": 4,
    "bytes": 2867200,
    "changed": 1796740000
   },
   {
    "name": "Story run",
    "default": false,
    "analyzer": false,
    "files": 0,
    "bytes": 0,
    "changed": null
   }
  ],
  "current": "Default",
  "root": "C:\\Users\\Player\\AppData\\Local\\kira\\profiles\\cnf",
  "library": "C:\\Games\\Grand Theft Auto VI\\saves",
  "library_found": true,
  "zips": [
   {
    "file": "%100 Story.zip",
    "name": "%100 Story",
    "bytes": 3670082,
    "changed": 1796511020
   },
   {
    "file": "Chapter 1 - Missions 1-19.zip",
    "name": "Chapter 1 - Missions 1-19",
    "bytes": 4921755,
    "changed": 1796511020
   },
   {
    "file": "Chapter 2 - Missions 1-10.zip",
    "name": "Chapter 2 - Missions 1-10",
    "bytes": 6310554,
    "changed": 1796511020
   },
   {
    "file": "Chapter 3 - Start.zip",
    "name": "Chapter 3 - Start",
    "bytes": 2802074,
    "changed": 1796511020
   }
  ],
  "did": [],
  "running": false
 },
 "previews": {
  "bybogdy/victory-bogdy": {
   "ok": {
    "id": "bybogdy-victory-bogdy",
    "repo": "ByBogdy/victory-bogdy",
    "tag": "launcher-v1.1.0",
    "published": "2026-12-08T19:22:17Z",
    "test": false,
    "files": [
     {
      "name": "VIctory-Bogdy-Launcher.exe",
      "size": 14041088
     }
    ],
    "picked": "VIctory-Bogdy-Launcher.exe"
   }
  },
  "androtim/minixs": {
   "ok": {
    "id": "androtim-minixs",
    "repo": "Androtim/MiniXS",
    "tag": "v2.1.0",
    "published": "2026-12-08T12:07:09Z",
    "test": false,
    "files": [
     {
      "name": "MiniXS.exe",
      "size": 34126848
     }
    ],
    "picked": "MiniXS.exe"
   }
  },
  "lobomfz/victory-xmem": {
   "err": "lobomfz/victory-xmem has no release with a Windows download (zip or exe)."
  },
  "vglalala/revictory-rdna3": {
   "ok": {
    "id": "vglalala-revictory-rdna3",
    "repo": "VGLALALA/ReVictory-RDNA3",
    "tag": "v3.7",
    "published": "2026-12-08T01:47:17Z",
    "test": false,
    "files": [
     {
      "name": "ReVictory-RDNA3.exe",
      "size": 151021568
     }
    ],
    "picked": "ReVictory-RDNA3.exe"
   }
  },
  "lesloo/longroad": {
   "err": "Lesloo/longroad has no release with a Windows download (zip or exe)."
  },
  "justnowaa/justcity": {
   "ok": {
    "id": "justnowaa-justcity",
    "repo": "JustNowaa/JustCity",
    "tag": "v0.1.5",
    "published": "2026-12-07T17:24:37Z",
    "test": false,
    "files": [
     {
      "name": "JustCity-v0.1.5.zip",
      "size": 9956456
     }
    ],
    "picked": "JustCity-v0.1.5.zip"
   }
  },
  "bymsec/victory-rx580": {
   "ok": {
    "id": "bymsec-victory-rx580",
    "repo": "bymsec/victory-rx580",
    "tag": "v0.3.4",
    "published": "2026-12-08T04:19:33Z",
    "test": true,
    "files": [
     {
      "name": "OldWolf-rx580-simo.zip",
      "size": 71763998
     }
    ],
    "picked": "OldWolf-rx580-simo.zip"
   }
  },
  "eikkapine/victory-amd": {
   "err": "github.com/eikkapine/victory-amd did not answer (HTTP 404: Not Found)."
  },
  "projectleonida/mandy": {
   "err": "github.com/ProjectLeonida/mandy did not answer (HTTP 451: Repository access blocked)."
  },
  "tshadofr/leila": {
   "ok": {
    "id": "tshadofr-leila",
    "repo": "tshadofr/leila",
    "tag": "v2.0.0",
    "published": "2026-12-04T22:08:35Z",
    "test": false,
    "files": [
     {
      "name": "leila.exe",
      "size": 117934080
     }
    ],
    "picked": "leila.exe"
   }
  },
  "klong4/kuma": {
   "err": "github.com/klong4/kuma did not answer (HTTP 404: Not Found)."
  },
  "readmet3xt-lab/foxhound": {
   "err": "readmet3xt-lab/foxhound has no release with a Windows download (zip or exe)."
  },
  "tolimanl/victory-hydra": {
   "ok": {
    "id": "tolimanl-victory-hydra",
    "repo": "ToLIManl/VIctory-Hydra",
    "tag": "stage21",
    "published": "2026-12-07T20:27:59Z",
    "test": false,
    "files": [
     {
      "name": "Victory-Hydra-3.0-Stage21.zip",
      "size": 13242908
     }
    ],
    "picked": "Victory-Hydra-3.0-Stage21.zip"
   }
  },
  "srmooon/sixmoon": {
   "ok": {
    "id": "srmooon-sixmoon",
    "repo": "srmooon/sixmoon",
    "tag": "v1.3.11",
    "published": "2026-12-06T23:08:07Z",
    "test": false,
    "files": [
     {
      "name": "sixmoon-1.3.11-windows.zip",
      "size": 10466511
     }
    ],
    "picked": "sixmoon-1.3.11-windows.zip"
   }
  },
  "composerdemon-design/hitman-v7": {
   "ok": {
    "id": "composerdemon-design-hitman-v7",
    "repo": "composerdemon-design/HITMAN-V7",
    "tag": "v7.1.1",
    "published": "2026-12-03T01:51:35Z",
    "test": false,
    "files": [
     {
      "name": "victory.exe",
      "size": 16329216
     }
    ],
    "picked": "victory.exe"
   }
  },
  "vix0e0e/victory-lite": {
   "err": "vix0e0e/VIctory-LITE has no release with a Windows download (zip or exe)."
  },
  "ricerboy/dropitlikeitshot": {
   "ok": {
    "id": "ricerboy-dropitlikeitshot",
    "repo": "ricerboy/dropitlikeitshot",
    "tag": "v1.2.4.2",
    "published": "2026-12-08T09:53:09Z",
    "test": false,
    "files": [
     {
      "name": "Larp-dilih-1.2.4.2.zip",
      "size": 135203970
     }
    ],
    "picked": "Larp-dilih-1.2.4.2.zip"
   }
  },
  "mahanytt/victory-ma": {
   "ok": {
    "id": "mahanytt-victory-ma",
    "repo": "mahanytt/victory-ma",
    "tag": "v2026.12.08-ma.2",
    "published": "2026-12-08T19:58:07Z",
    "test": false,
    "files": [
     {
      "name": "victory.exe",
      "size": 32859136
     }
    ],
    "picked": "victory.exe"
   }
  },
  "monte-alt/vesper": {
   "ok": {
    "id": "monte-alt-vesper",
    "repo": "monte-alt/vesper",
    "tag": "v0.9.3",
    "published": "2026-12-04T20:15:13Z",
    "test": false,
    "files": [
     {
      "name": "Vesper-v0.9.3-win64.zip",
      "size": 14690725
     },
     {
      "name": "vesper.exe",
      "size": 15974912
     },
     {
      "name": "VesperLauncher.exe",
      "size": 20737536
     }
    ],
    "picked": "Vesper-v0.9.3-win64.zip"
   }
  },
  "redlightdown/vividia": {
   "err": "redlightdown/vividia has no release with a Windows download (zip or exe)."
  },
  "lmaoroflexe/victory-lowmem": {
   "err": "lmaoroflexe/victory-lowmem has no release with a Windows download (zip or exe)."
  },
  "oberon-gg/miranda": {
   "ok": {
    "id": "oberon-gg-miranda",
    "repo": "oberon-gg/miranda",
    "tag": "miranda-2026.12.07",
    "published": "2026-12-07T04:22:45Z",
    "test": false,
    "files": [
     {
      "name": "miranda.exe",
      "size": 15793152
     }
    ],
    "picked": "miranda.exe"
   }
  },
  "fauxn9/project-echidna": {
   "err": "fauxn9/project-echidna has no release with a Windows download (zip or exe)."
  },
  "fxceless/victory-fork": {
   "err": "github.com/fxceless/victory-fork did not answer (HTTP 451: Repository access blocked)."
  },
  "imtaneax/victory-rtx3050-4gb": {
   "ok": {
    "id": "imtaneax-victory-rtx3050-4gb",
    "repo": "imtaneax/victory-rtx3050-4gb",
    "tag": "v2026.12.01.4",
    "published": "2026-12-01T02:26:22Z",
    "test": false,
    "files": [
     {
      "name": "victory.exe",
      "size": 13525504
     }
    ],
    "picked": "victory.exe"
   }
  }
 }
};
