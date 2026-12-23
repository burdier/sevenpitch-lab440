# Sevenpitch Lab 440 · Windows and macOS

Unzip the archive first. Close your DAW and copy one or both formats below. Keep each bundle intact. Reopen your DAW, rescan instruments and load **Sevenpitch → Lab 440** on a MIDI track.

## Windows x64

- Copy the entire **Lab 440.vst3** folder to `C:\Program Files\Common Files\VST3\`.
- Copy **Lab 440.clap** to `C:\Program Files\Common Files\CLAP\`.

The Windows binaries are unsigned. Choose another host scan folder if your account cannot install to Program Files.

## macOS 11+ · Apple Silicon and Intel

In Finder, use **Go → Go to Folder** to reach your user plug-in folders. Create the destination folders if needed.

- Copy **Lab 440.vst3** to `~/Library/Audio/Plug-Ins/VST3/`.
- Copy **Lab 440.clap** to `~/Library/Audio/Plug-Ins/CLAP/`.

These universal bundles use ad hoc signatures. They have no Apple Developer ID or notarization. macOS security policy may prevent loading downloaded plugins. Check the source and build locally if needed. Audio Units are not included.

## First sound

Use the host's generic parameter view. Start with the program selector to explore the 50 factory sounds. Save edits in your host project. The custom panel, visual cables and optional local bank browser currently require the Linux X11 editor. For hosts without generic instrument controls, editing can be limited.

[Source, circuit diagrams and build instructions](https://github.com/burdier/sevenpitch-lab440)
