# Lanternbound

A GBA-inspired 2D pixel-art fantasy monster-taming RPG built in **Rust** (**Bevy 0.15** + custom **WGSL** 2D shaders) for **Android APK** (`arm64-v8a`, Android 8.0–15 / API 26–35).

## Preview Features (`v0.1.0-preview`)
- **Starter Selection**: Choose **Cinderkit** (Ember), **Dewnewt** (Tide), or **Mossling** (Bloom) — dynamically changing Rowan's Soul-Lantern WGSL light color in the overworld.
- **High-Shader 2D Pixel Art**: Custom WGSL 2D normal-mapped dynamic Soul-Lantern & Beacon lighting, animated water ripple & specular reflections, wind-swaying tall reeds, emissive glow windows/runes, hit-stop flash, and golden Wick-binding swirl.
- **Handcrafted Kestrel-48 Assets**: Custom 16×16 Oakhaven Fen tileset, 4-direction animated Rowan spritesheet, NPCs (**Master Tamsin**, **Rival Maren**, **Keeper Bram**, **Oakhaven Beacon**), and 6 animated 48×48 Kindreds with tangent-space `_normal.png` and `_emissive.png` maps.
- **Tactical Combat & Binding**: 8-element Resonance Wheel, Wick Gauge stamina economy (`+2/turn`, `+4` on Focus), Resonant Wick wild catching, XP & Level-Ups, and Rival Maren battle.
- **Mobile Touch Controls**: Translucent GBA D-Pad + `A` (Talk/Interact) + `L` (Soul-Lantern Pulse & Switch Lead Kindred).
