<div align="center">

# Sevenpitch Lab 440

**A patchable virtual analog synth for VST3 and CLAP**

[Download](https://github.com/burdier/sevenpitch-lab440/releases/latest)　 · 　[Take a tour](#open-the-panel)　 · 　[First patch](#first-patch)　 · 　[Build](#build-from-source)　 · 　[En español](#en-español)

[![Lab 440 playing surface with the Medianoche patch, twin rows of knobs and a stereo effects section](docs/images/panel.png)](https://github.com/burdier/sevenpitch-lab440/releases/latest)

**4 oscillators**　 / 　**2 filters**　 / 　**32 cables**　 / 　**50 factory programs**　 / 　**2,197 bank entries**

</div>

Load **Medianoche** and play a chord. Open the orange cutoff dial to hear the top end come through. Then open **Cables** and follow the signal from the oscillators to the output.

Lab 440 started inside [Jap Studio](https://github.com/burdier/jap-studio). You can play it in another host or use the Rust engine directly.

## Choose your download

| Platform | Package | Controls |
| --- | --- | --- |
| Windows x64 | [Windows ZIP](https://github.com/burdier/sevenpitch-lab440/releases/download/v0.1.0/sevenpitch-lab440-windows-x86_64.zip) | Embedded Win32 editor |
| macOS 11+ · Intel and Apple Silicon | [Universal ZIP](https://github.com/burdier/sevenpitch-lab440/releases/download/v0.1.0/sevenpitch-lab440-macos-universal.zip) | Separate resizable editor with a Cocoa launcher |
| Linux x86-64 | [Linux archive](https://github.com/burdier/sevenpitch-lab440/releases/download/v0.1.0/sevenpitch-lab440-linux-x86_64.tar.xz) | Custom X11 editor and host parameter view |

See [Windows and Mac installation](INSTALL.md) for paths and signature details. Each package includes VST3, CLAP and 50 factory programs. All three platforms share the GPUI panel, circuit controls, patch cables and Bank browser. Windows builds are unsigned. The Mac bundles have ad hoc signatures and are not notarized.

## Open the panel

### Follow the signal

![Cables with three active oscillators feeding the mixer, transistor ladder, amplifier and stereo output](docs/images/cables.png)

Drag between jacks to make a connection. Click a cable to set its amount. Right-click to unplug it. Try routing the two filters in parallel to keep the low end steady while the upper layer moves.

### Change the circuit

![Circuit view with the timing resistor, capacitor bank, four-stage transistor ladder and patch bay](docs/images/circuit.png)

Change the timing capacitor or the supply voltage and listen to the oscillator respond. **Variation** lets you keep pitch stable while the filter and envelope drift.

<details>
<summary><strong>Shape the modulation · LFO and Matrix</strong></summary>

![LFO voltage preview with resistance, capacitance, switching thresholds and tolerances](docs/images/lfo.png)

Watch the charging curve as you change the capacitor. Use **Patch → Cutoff** to hear it move the filter.

![Modulation matrix with the filter envelope assigned to cutoff and the amplitude envelope assigned to gain](docs/images/matrix.png)

Click a cell to add a route, scroll to set its depth and right-click to reverse its direction.

</details>

<details>
<summary><strong>Browse sounds · 2,197 adaptations in 10 categories</strong></summary>

![Lab 440 Bank showing the first page of Bass patches and category shortcuts](docs/images/bank.png)

The panel arrows step through 50 factory programs. Open **Bank** for the larger collection, choose a category, then click a patch. Save your changes in the host project.

</details>

<sub>Captured from the Linux editor. Windows uses an embedded window and macOS opens the same controls in a separate window.</sub>

<details>
<summary><strong>Instrument specifications</strong></summary>

| Inside | What you can change |
| --- | --- |
| 50 factory patches | Step through the programs with the arrows or use the host's program parameter. |
| Four oscillators and noise | Mix sources, shape the pulses, detune layers and try ring modulation. |
| Two filters | Choose a single path, a cascade or two independently weighted returns. |
| 20 patch nodes, 32 cable slots | Patch audio and modulation. A signed amount sets the strength and polarity of each connection. |
| Circuit and Variation | Separate oscillator tuning from filter movement, envelope timing and level. |
| Stereo processing | Shape width, delay, reverb and compression, then save the result in the host project. |

</details>

## Install on Linux

The prebuilt package targets **x86-64 Linux with glibc 2.39 or newer**. The graphical editor uses X11 embedding, including compatible XWayland hosts. It needs an X display, X11/XCB, xkbcommon-x11 and a working graphics driver. Native Wayland embedding is not available.

1. Download the archive and its checksum from [Releases](https://github.com/burdier/sevenpitch-lab440/releases/latest). Close the host before installing.
2. From the download directory run the commands below. The installer only writes to the current user's plugin folders. It stops if a destination already exists.
3. Rescan instruments in your host and load **Sevenpitch → Lab 440** on a MIDI track. Choose either format.

```sh
sha256sum -c sevenpitch-lab440-linux-x86_64.tar.xz.sha256
tar -xf sevenpitch-lab440-linux-x86_64.tar.xz
cd sevenpitch-lab440
bash install-linux.sh
```

| File | Location |
| --- | --- |
| VST3 bundle | `~/.vst3/Lab 440.vst3/` |
| CLAP instrument | `~/.clap/Lab 440.clap` |
| Shared editor | `~/.local/lib/sevenpitch/lab440/editor` |

The host loads the DSP. The editor is a separate executable launched by the plugin. If you see only generic controls, check that the helper is executable, the host supports X11 embedding and the plugin can see `DISPLAY`. You can also set `LAB440_EDITOR` to an absolute helper path before starting the host.

## First patch

1. Load **808 Brisa**. In **Variation**, choose **Split** and apply **Stable sub**. Keep intentional pitch bends and drop in mind when checking tuning.
2. Open **Cables** and choose **Parallel**. Start with both returns at 50%. Lower the cutoff on A and open B slowly.
3. Connect the LFO to the cutoff of B. Start with a small cable amount. In **LFO**, change the timing capacitor while holding a note. Listen to the sweep slow down.
4. Try **Series** on a fresh patch. B now receives the filtered output from A. Save both versions as host presets.

An unplugged OUT is silent. The routing shortcuts protect custom paths. If a shortcut is unavailable, restore the factory program or edit the cables by hand.

```mermaid
flowchart LR
  subgraph S["Series"]
    direction LR
    M1[Mix] --> A1[Filter A] --> B1[Filter B] --> V1[VCA]
  end
  subgraph P["Parallel"]
    direction LR
    M2[Mix] --> A2[Filter A] -->|0.5| V2[VCA]
    M2 --> B2[Filter B] -->|0.5| V2
    L[LFO] -. cutoff .-> B2
  end
```

## Inside the instrument

These diagrams describe the software model. Component values are model parameters. They are not construction schematics or measurements of a particular hardware unit.

### 1. Oscillator and timing network

```mermaid
flowchart LR
  P[Pitch and FM] -. charging rate .-> R[Timing resistance]
  Q[Comparator output] --> Z[Finite output impedance] --> R
  R --> C[Timing capacitor]
  C -->|voltage| T[Threshold comparator]
  Q --> H[Feedback divider] -->|threshold| T
  T --> D[Switching delay] --> Q
  Q --> W[Wave shaping]
  C --> W
  W --> F[193-tap FIR] --> M[Voice mixer]
```

The capacitor charges toward a different equilibrium on each half-cycle. The engine calculates the time to the next threshold, includes the switching delay and advances the remaining fraction of the step. It runs eight internal steps per audio sample and decimates the result.

For one charging interval, $V(t)=V_\infty+(V_0-V_\infty)e^{-t/\tau}$ with $\tau=C/G$. Here $G$ is the equivalent conductance seen by the capacitor. The circuit also models input bias, threshold offset and different output impedances in the high and low states.

[Oscillator](crates/lab440-engine/src/primitives/lab440/oscillator.rs) · [Decimator](crates/lab440-engine/src/primitives/lab440/oscillator/decimator.rs) · [LFO timing network](crates/lab440-engine/src/devices/lab440/lfo.rs)

### 2. Four-stage transistor ladder

```mermaid
flowchart LR
  X[Input drive] --> S((Σ))
  S --> A[Pair 1] --> B[Pair 2] --> C[Pair 3] --> D[Pair 4] --> Y[Output]
  A --- C1[Cap 1]
  B --- C2[Cap 2]
  C --- C3[Cap 3]
  D --- C4[Cap 4]
  D --> K[Resonance] -->|negative feedback| S
```

Each stage stores its differential capacitor voltage. A transistor pair steers current with a nonlinear response. For stage $i$ the simplified model is

$$
2C\frac{dV_i}{dt}=I\left[\tanh\left(\frac{V_{i-1}}{2V_T}\right)-\tanh\left(\frac{V_i}{2V_T}\right)\right].
$$

$I$ is tail current, $C$ is capacitance and $V_T$ is thermal voltage. The first stage receives the driven input minus the resonance return. The solver updates all four voltages together using trapezoidal integration and bounded Newton corrections. Feedback inside the ladder is solved within the step. The user cable graph separately rejects cycles.

The model assumes matched pairs, equal capacitors and infinite transistor gain. It omits Early effect and parasitic components. The nominal capacitance is 10 nF. Changing temperature or capacitance at fixed bias moves the pole.

[Ladder and tests](crates/lab440-engine/src/primitives/lab440/ladder.rs) · [Filter routing](crates/lab440-engine/src/devices/lab440/graph/filters.rs) · [OTA bandpass](crates/lab440-engine/src/audio/synth/lab440/ota.rs)

### 3. Host, editor and audio

```mermaid
flowchart TB
  H[DAW] -->|events and automation| A[VST3 or CLAP adapter]
  A --> E[Lab 440 engine]
  E -->|stereo audio| H
  A <-->|parameter state| U[Host UI bridge]
  U <-->|private local IPC| G[GPUI editor]
  G --- V[Panel · Circuit · Cables · Matrix · LFO · Variation · FX · Bank]
```

The editor exchanges parameter state over a private socket. Audio stays in the host process. The DSP groups independent voices where supported and retains scalar paths. SIMD availability depends on the architecture, CPU features and math runtime.

The program arrows select the 50 factory sounds. **Bank** offers 2,197 adaptations across ten categories. They contain patch names, categories and normalized Lab 440 controls. There are no Vital files, samples or wavetables in the bank. The sounds are interpretations for this engine and can differ from the source patches.

The updated packages include the bank in the editor. If you already have the earlier Linux build, download [lab440.tsv](https://github.com/burdier/sevenpitch-lab440/releases/download/v0.1.0/lab440.tsv) and set `LAB440_BANK` to its absolute path before starting your DAW, or place a copy at `~/.local/share/sevenpitch/lab440/adapted.tsv`. Keep a backup if you already have a custom bank. A valid local table takes priority over the bundled sounds.

## Build from source

For Windows x64 or macOS, install Git, stable Rust via rustup, Python 3 and the platform SDK. Run `python3 scripts/desktop.py build` on the target platform. On macOS, set `MACOSX_DEPLOYMENT_TARGET=11.0` first. The script builds both formats, creates a ZIP in `dist/` and loads the extracted plugins in the host tests. [GitHub Actions](https://github.com/burdier/sevenpitch-lab440/actions/workflows/desktop.yml) also checks the universal archive on a separate Intel Mac.

### Linux

Use a current stable Rust toolchain with edition 2024 support, a native linker and Bash. The editor additionally needs the development packages for GPUI's Linux graphics and windowing dependencies, including pkg-config, X11, XCB and xkbcommon. The first Cargo build fetches the dependencies pinned in the lockfile.

```sh
git clone https://github.com/burdier/sevenpitch-lab440.git
cd sevenpitch-lab440
LAB440_WITH_EDITOR=1 bash scripts/lab440-linux.sh
bash scripts/install-linux.sh target/release/lab440
```

For just the two instrument modules and their tests, run `bash scripts/lab440-linux.sh`. The script loads the resulting shared objects through their host interfaces, exercises state recall and checks rendered audio against the engine. The default output is `target/release/lab440/`. A custom `CARGO_TARGET_DIR` moves that directory.

| Area | Where to look |
| --- | --- |
| Embeddable Rust API | [Engine, State, parameters](crates/lab440-engine/src/plugin.rs) |
| Instrument | [Patches](crates/lab440-engine/src/devices/lab440.rs) · [Cable validation](crates/lab440-engine/src/devices/lab440/graph.rs) · [Voice routing](crates/lab440-engine/src/audio/synth/lab440/routing.rs) |
| Plugin adapters | [VST3](plugins/lab440-vst3/src) · [CLAP](plugins/lab440-clap/src) |
| Editor | [Window](plugins/lab440-editor/src/window.rs) · [Cable board](src/ui/views/lab440_cables/board.rs) |
| Host tests | [VST3](plugins/lab440-vst3/tests/host.rs) · [CLAP](plugins/lab440-clap/tests/host.rs) |

### Use the Rust engine

Add `lab440-engine` as a path dependency from `crates/lab440-engine`. Create the engine and buffers before entering the audio callback. Split a block at event offsets to place notes accurately.

```rust
use lab440_engine::Engine;

let mut synth = Engine::new(48_000);
let mut left = [0.0_f32; 256];
let mut right = [0.0_f32; 256];
synth.set_tempo(120.0);
synth.midi(0x90, 60, 96);
synth.render(&mut left, &mut right);
synth.midi(0x80, 60, 0);
// Continue rendering blocks to hear the release.
```

## En español

Lab 440 nació en [Jap Studio](https://github.com/burdier/jap-studio). Puedes usarlo como instrumento VST3 o CLAP sin instalar el DAW. Elige tu [descarga](#choose-your-download). En Windows y Linux el panel se abre dentro del DAW. En Mac se abre en su propia ventana y puedes recuperarla con **Open Lab 440**. Usa las flechas para recorrer los 50 sonidos de fábrica. En **Bank** tienes 2.197 adaptaciones organizadas en diez categorías. Los controles de **Circuit** y los cables están disponibles en los tres sistemas.

Para empezar, carga **808 Brisa**, mantén una nota grave y abre **Cables → Parallel**. Deja el filtro A con el cuerpo del bajo y mueve el corte del B. En **Variation → Split**, prueba **Stable sub** para darle movimiento al filtro sin añadir deriva a la afinación. Si te quedas sin sonido, comprueba que llegue un cable a **OUT**.

## License and credits

Sevenpitch Lab 440 is licensed under [GPL-3.0-only](LICENSE). The bundled Inter font carries its [SIL Open Font License](assets/fonts/OFL.txt). The modified GPUI rendering backend retains its [Apache 2.0 license](patches/gpui-pre-wgpu/LICENSE-APACHE). VST is a trademark of Steinberg Media Technologies GmbH.

The ladder implementation references [Robert Moog's ladder filter patent](https://patents.google.com/patent/US3475623A/en) and [D’Angelo and Välimäki, 2013](https://doi.org/10.1109/ICASSP.2013.6637744).

**Sevenpitch · Con amor desde RD 🇩🇴**
