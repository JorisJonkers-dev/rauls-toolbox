# Upscalers and neural textures: what they give this engine

Date: 2026-12-26. Status: research note for Task #682. The owner asked for a look at Intel's Texture Set
Neural Compression, at AMD's FSR 4 and at NVIDIA's DLSS, to make the engine faster and the picture better.
Everything here comes from public pages and one paper, read on this day. No code of any of the three was read.

## In short

- **An upscaler is the larger gain.** At 1.5x the game draws 44 of 100 pixels, at 2x it draws 25.
- **All three upscalers want the same things from the engine**: the depth, the movement of every pixel, a
  camera that shifts by a part of a pixel from picture to picture, and a smaller picture. None of it is wasted
  if we never load a closed one. So it is built first, for a way that runs on every card (#607, #610).
- **FSR 3.1 is the first upscaler to take.** Its source is under the MIT licence, and a port to Rust for the
  graphics library that Bevy uses exists.
- **FSR 4 and DLSS look better and are closed programs.** DLSS forbids a use that would put it under an open
  licence, and this program is under the GPL. Whether a player may add such a file is for the lawyer (#51, P50).
- **Neural textures save memory, not time.** They cost time in every picture, and Intel's kit runs only with
  DirectX 12. A trial of our own is worth it once a real pack of 4K textures fills a card.

## The upscalers

| | FSR 3.1 | FSR 4.1.2 | DLSS 4.5 |
| --- | --- | --- | --- |
| Cards | Every one | Radeon RX 6000 and newer, and some Ryzen chips | GeForce RTX |
| How it works | Rules written by people | A trained network | A trained network |
| Vulkan | Yes | Yes, since kit 2.4 of October 2026 | Yes |
| Linux | As source, everywhere | AMD's page does not say | Yes |
| What a game gets | Source | Signed libraries only | Libraries only |
| Licence | MIT | The licence file of the kit lists the signed libraries beside source under MIT words. No source comes with them | NVIDIA's own |
| Joining it with Bevy | [wgpu-ffx](https://github.com/cwfitzgerald/wgpu-ffx), MIT, "early", for wgpu 29 (we have 30) | Nothing found | A feature of Bevy, through `dlss_wgpu` |

What FSR 4.1.2 costs at 2x, by [AMD's page](https://gpuopen.com/manuals/fidelityfx_sdk2/techniques/super-resolution-ml/):

| Card | Size of the finished picture | ms |
| --- | --- | --- |
| RX 9070 XT | 3840x2160 | 1.3 |
| RX 7900 XTX, the card of our measurements | 3840x2160 | 3.1 |
| RX 7800 XT | 2560x1440 | 2.1 |
| RX 7600 | 1920x1080 | 2.0 |
| RX 6600 | 1920x1080 | 2.2 |

It needs 318 MB of the card's memory at 3840x2160 and 81 MB at 1920x1080. So on an older card it pays only when
the picture itself takes long: a frame of 6 ms at 1920x1080 gains nothing from it, a frame of 16 ms does.

By extracts of a test of [TechSpot](https://www.techspot.com/article/3084-nvidia-dlss-45-vs-amd-fsr-4/), DLSS 4.5 is sharper
and calmer than FSR 4 in most scenes. No test with numbers for FSR 3.1 beside both was read.

AMD's kit also has frames in between for Vulkan. Its cleaner for traced light and its store of light need
DirectX 12, so they are nothing for us today.

### What the licence of DLSS asks

From [its text](https://raw.githubusercontent.com/NVIDIA/DLSS/main/LICENSE.txt):

- Section 4(e): the kit may not be used in a way "that would cause it to become subject to an open source software
  license".
- Section 7.1(b) of the supplement: the marks of NVIDIA on splash screens, in the about box and in the credits.
- Section 4 of the supplement: a notice to NVIDIA before a commercial release.

The GPL asks that a program is given on with the source of all of its parts. The two pull in opposite
directions. This is a reading by a layman, and three ways are left for the lawyer:

1. Never. The way that runs on every card has to be good enough.
2. A door in the engine for an upscaler that the player adds as a file, which we neither give on nor link to.
3. An added permission in our licence. Every holder of a copyright in the program has to agree, also those of
   ported pieces under the GPL.

## Neural textures

A material has several pictures: colour, bumps, gloss, glow. Such a kit trains a small network for one material
and keeps a few small pictures with it. The shader reads those and works out the rest.

| | Intel's TSNC 1.0 | NVIDIA's NTC 0.10 beta |
| --- | --- | --- |
| Licence | MIT | NVIDIA's own |
| Systems | DirectX 12 on Windows; no word about Vulkan or Linux | DirectX 12 and Vulkan 1.3, Windows and Linux |
| One material, their own test | Three textures of 4096: 40 MB in the usual formats, 20 MB at High, 10.6 MB at Low | One material of 2048: 12 MB in the usual formats, 2.5 MB |
| Cards | Any with DirectX 12, fast with units for matrices | Any with shader model 6, "functional but very slow"; from RTX 4000 as advised |
| What goes in | 2 to 12 pictures with 6 to 12 channels | A set of pictures |

Both tests say what the maker measured, and not at the same quality as the usual formats.

The time is the catch. The [paper behind Intel's kit](https://arxiv.org/pdf/2506.06040) needs 0.55 ms for a scene
at 1920x1080 on an Intel B580 with the units for matrices, and 13 ms without them. Its table 2 shows a way out:
the time without the units grows with the width of the network. One material over the whole picture takes:

| Width | Without the units: B580, RTX 4090 | With them | Quality on average |
| --- | --- | --- | --- |
| 16 | 0.09 ms, 0.18 ms | 0.09 ms, 0.08 ms | 36 to 37 dB |
| 32 | 0.6 to 0.8 ms, 0.39 ms | 0.06 to 0.07 ms, 0.08 ms | 40 to 41 dB |
| 64 | 2.7 to 2.8 ms, 2.3 ms | 0.06 ms, 0.11 ms | 40 to 42 dB |

What this means for us:

- **The textures of the games are small, and they are packed already.** A second loss comes on top of the first.
  What fills a card is a pack of 4K textures.
- **We cannot give packed files on.** A pack belongs to its maker, so the work would be done on the machine of the
  player, for hundreds of materials. How long one takes is in none of the pages.
- **The parts of it that are free are simple.** The small pictures of Intel's way are in a usual format (BC1), which
  every card reads by itself, and the network is a few multiplications. A shader of ours could do it with Vulkan
  and Metal too, and a network of 16 needs no special units. Our graphics library has the units for matrices only as an experiment.

## What we do

| Step | What | Why in this order |
| --- | --- | --- |
| 1 | Movement of every pixel and smoothing over time (#607, #610) | Every upscaler stands on it. Grass, water and people have to say how they move |
| 2 | FSR 3.1 as the third step of `graphics.upscaling`, from the MIT source, with a ledger entry and a door behind which another upscaler fits | It runs on every card and every system |
| 3 | Effects in a smaller picture: light in fog (#685), then shade in corners | They cost by the pixel, and nobody sees it |
| 4 | Only the sizes of a texture that are in the picture lie on the card | It helps every pack, costs no quality, and needs no network |
| 5 | A trial with one 4K material that code makes: our own network of 16 against BC7, by error, memory and time | Go on if it needs half the memory at the same error and at most 0.5 ms at 2560x1440 on the card of our measurements |
| 6 | FSR 4 and DLSS behind the door of step 2 | After the lawyer |

## Sources

All read on 2026-12-26.

| Source | For |
| --- | --- |
| [AMD FSR Upscaling 4.1.2](https://gpuopen.com/manuals/fidelityfx_sdk2/techniques/super-resolution-ml/) | What it needs, times, memory, cards, "signed binary distribution" |
| [AMD FSR 3.1.6](https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-upscaler/) | What it needs |
| [The kit of AMD](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK) and [its licence file](https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/main/docs/license.md) | Which parts have Vulkan, and under which words |
| [GamingOnLinux on kit 2.4](https://www.gamingonlinux.com/2026/10/amd-fsr-sdk-2-4-is-out-with-fsr-upscaling-4-1-2-for-older-hardware-and-vulkan-support/) | Vulkan, older cards |
| [DLSS licence](https://raw.githubusercontent.com/NVIDIA/DLSS/main/LICENSE.txt), [dlss_wgpu](https://docs.rs/dlss_wgpu) | Duties, systems |
| [Intel TSNC](https://github.com/intel/tsnc) and [its questions and answers](https://raw.githubusercontent.com/intel/tsnc/main/docs/programming_guide/faq.md) | Licence, sizes, systems |
| [Belcour and others, "Hardware Accelerated Neural Block Texture Compression with Cooperative Vectors", 2025](https://arxiv.org/pdf/2506.06040) | Times with and without units for matrices |
| [NVIDIA NTC](https://raw.githubusercontent.com/NVIDIA-RTX/RTXNTC/main/README.md) | Sizes, systems, cards |
