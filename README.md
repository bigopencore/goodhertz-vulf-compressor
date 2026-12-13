<h1 align="center">Goodhertz Vulf Compressor - Analog-Style Dynamics Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ff8c00?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Goodhertz Vulf Compressor - Vulf-style compression, wet/dry blend, mid/side processing, Windows VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Vulf Compressor on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Install Wizard for Windows</h2>

<p align="center">
  <a href="https://bigopencore.github.io/goodhertz-vulf-compressor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Goodhertz Vulf Compressor

Goodhertz Vulf Compressor is a dynamics plugin from Goodhertz that recreates the character of classic Vulf hardware compression. It runs as a VST/VST3/AAX plugin inside Windows DAWs and adds wet/dry blending and mid/side processing alongside its compressed tone.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU / Network | Any DirectX 9 GPU | Dedicated GPU, network for license activation |
| Storage | 300 MB free space | 1 GB free space |
| Plugin format | VST3 or AAX host | 64-bit VST3 in a modern DAW |

## Recipes

### Recipe 1: Insert Vulf Compressor on a drum bus
​
Add glue and punch to a grouped drum track.

1. Create a drum bus and route all drum channels into it.
2. Insert Vulf Compressor on the bus in the VST3 slot.
3. Lower the threshold until gain reduction peaks around 3 to 6 dB on the meter.
4. Set the mix knob to about 70 percent wet so transients survive.

**Gotcha:** Too much wet mix on a full drum kit smears the kick; back off to 50 percent if the low end loosens.

### Recipe 2: Blend parallel compression with the mix control

Keep dynamics while adding density from a compressed copy.

1. Duplicate the source track and insert Vulf Compressor on the duplicate.
2. Compress hard, aiming for 8 to 12 dB of gain reduction on the copy.
3. Route both tracks to the same output and balance with faders.
4. Use the plugin mix knob near 100 percent wet since blending happens outside.

**Gotcha:** Check phase between the two tracks; a small sample offset can thin the low end instead of thickening it.

### Recipe 3: Process only the sides with mid/side mode

Compress stereo width without touching the center vocal or kick.

1. Enable mid/side processing in the plugin.
2. Choose the side channel only.
3. Set attack fast and release medium, then dial threshold for 4 to 6 dB reduction.
4. Solo the side signal to confirm cymbals and reverb tails are controlled.

**Gotcha:** Heavy side compression can collapse wide stereo pads; compare bypass often while adjusting.

### Recipe 4: Tame a harsh vocal with gentle Vulf compression

Smooth peaks on a lead vocal while keeping the performance natural.

1. Insert Vulf Compressor on the vocal track.
2. Set ratio low and threshold so only loud peaks trigger gain reduction.
3. Lengthen attack to let consonants pass, then shorten release for smoothness.
4. A/B against bypass and adjust the mix to around 60 percent.

**Gotcha:** Fast attack settings dull sibilance and consonants; keep attack slow on vocals.

### Recipe 5: Save a preset for a mix bus chain
​
Store your go-to bus settings for reuse across projects.

1. Dial in your preferred threshold, ratio, attack, release, and mix on the mix bus.
2. Open the preset menu in the plugin header.
3. Choose Save As and name it, for example, MixBus Glue.
4. Confirm the preset appears in the user preset folder inside your DAW.

**Gotcha:** Presets store the mix and mid/side state too, so reload it before touching controls on a fresh mix.

### Recipe 6: Automate the wet/dry blend over a section

Sweep compression in for a chorus and out for a verse.

1. Right-click the mix knob and select the automation option your DAW exposes.
2. Draw a lane that starts near 30 percent in the verse.
3. Ramp to about 80 percent at the chorus downbeat.
4. Return to 30 percent at the verse transition.

**Gotcha:** Some hosts quantize automation on the mix parameter; check the curve at high zoom for stepped ramps.

## FAQ

### Does Vulf Compressor run as VST3 in Reaper and Ableton on Windows?

Yes. Install the 64-bit VST3 build and rescan your plugin folder; both hosts load it from the standard VST3 directory.

### Can I use the mix knob for parallel compression instead of a duplicate track?

Yes. Set mix below 100 percent to blend the dry signal in-plugin, which saves a track but limits separate processing of the compressed copy.

### What does the mid/side switch change in the compression?

It splits the stereo signal and lets compression act on the mid, the side, or both, so you can control width independently of the center image.

### How do I reset a preset to default settings in Vulf Compressor?
​
Open the preset menu and choose the init or default entry, which restores factory values including mix and mid/side state.

## Notes

Goodhertz Vulf Compressor is a commercial plugin developed by Goodhertz, Inc. Vulf and related marks belong to their respective owners. Windows, VST, VST3, and AAX are trademarks of their respective companies. Plugin behavior and licensing follow Goodhertz documentation for the installed version.

<!-- m:1bb1a0a912 -->

