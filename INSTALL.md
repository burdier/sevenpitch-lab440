# Sevenpitch Lab 440 · Windows and macOS

Unzip the archive first. Close your DAW and copy one or both formats below. Keep each bundle intact. Reopen your DAW, rescan instruments and load **Sevenpitch → Lab 440** on a MIDI track.

## Windows x64

- Copy the entire **Lab 440.vst3** folder to `C:\Program Files\Common Files\VST3\`.
- Copy **Lab 440.clap** and **Lab440Editor.exe** together to `C:\Program Files\Common Files\CLAP\`.

Keep the editor next to the CLAP file. The VST3 folder already has its own copy. The Windows binaries are unsigned. Choose another host scan folder if your account cannot install to Program Files.

## macOS 11+ · Apple Silicon and Intel

In Finder, use **Go → Go to Folder** to reach your user plug-in folders. Create the destination folders if needed.

- Copy **Lab 440.vst3** to `~/Library/Audio/Plug-Ins/VST3/`.
- Copy **Lab 440.clap** to `~/Library/Audio/Plug-Ins/CLAP/`.

These universal bundles use ad hoc signatures. They have no Apple Developer ID or notarization. macOS security policy may prevent loading downloaded plugins. Check the source and build locally if needed. Audio Units are not included.

## First sound

Open the instrument editor. On Windows it appears in the plug-in frame. On Mac it opens its own resizable window. Click **Open Lab 440** in the plug-in frame to bring it back.

Use the arrows for the 50 factory sounds or choose **Bank** for 2,197 adapted patches grouped by category. Select a sound, open **Circuit** to adjust components or **Cables** to route them, then save the project. Your DAW stores the resulting parameter values. The editor works without Vital or external samples.

If the DAW shows only generic controls, check the helper location and the host's security messages. You can still use the factory programs and automate parameters in the generic view.

[Source, circuit diagrams and build instructions](https://github.com/burdier/sevenpitch-lab440)
