# MetricCraft in WebOS

Open **Management → Records & Reporting → MetricCraft**. To inspect a CSV, choose **Home → Get Data** and select the file in Files. A report page can remain blank after a successful import. Choose **Table** beside **Report** to see the rows. On a wider screen, look on the left.

## Keep your report

- Choose **File → Save**, pick a folder and enter a name such as “Harbor”. The `.mcraft` report **includes the imported data**. Check the contents before sharing.
- Choose **File → Open** to reopen a report. **File → Save as** keeps a separate copy.
- Choose **Help** in the footer for more guidance. Press **Escape** to close it. Guests use temporary Files. Save changes before transferring files to an account.

If the close prompt appears, **Keep editing** returns to the report. **Discard changes** abandons unsaved work. If a save is unconfirmed, keep the report open and check Files before retrying **File → Save**. Avoid slashes and colons in names. If someone changed the file, choose **File → Save as** and another name. Save again if you edited the report while saving.

If the report fails to open from Files, close that window and reopen the file from Files.

## Browser checks

| Chromium renderer | Viewport widths | Sample task |
| --- | --- | --- |
| Intel UHD 620 | 390 and 1366 px | Import a CSV, view the table, save and reopen the report |
| SwiftShader software rendering | 390, 820 and 1366 px | Same workflow |

These isolated checks used the real editor with simulated storage and prompts. They covered an invalid name, a failed write, retry and reopening. The editor rejected a file handoff during unsaved work. The saved report contained the exact two-row source CSV, a table definition, a query and a Parquet cache.

Small-screen tests used touch emulation. Real phone keyboards, account storage, actual file transfer, chart editing, other data sources and large reports still need testing. The editor has no registered desktop command for this workflow.

## Integration sources

This branch updates calamine from 0.38.0 to 0.39.0 and serde_json from 1.0.154 to 1.0.157. The updated calamine dependency also brings in cfb and fnv. The WebOS package uses JavaScript and WebAssembly rebuilt from this app’s Rust sources and locked dependencies. It includes the updated dependency notices.

[Desktop](https://github.com/CC-David-CC/desktop/tree/webos/editor-save-recovery-20261213/active-system/webos-app-bridges/metriccraft) supplies the file controls, help and save feedback. [WebOS](https://github.com/CC-David-CC/WebOS/tree/webos/editor-save-recovery-20261213) pins the app and Desktop revisions. The app component and the `browserStudioSources` entry in the release manifest identify the same app revision for this build.

## Rebuild the browser editor

Use Linux x86-64, Rust 1.98.1 with the `wasm32-unknown-unknown` target and wasm-bindgen CLI 0.2.129. MetricCraft also uses Clang and LLVM 21.1.8 to compile Zstandard. Install the dependencies in the lockfile with `cargo fetch --locked`. Start each build with a fresh target directory. The two independent release builds used path remapping to keep local directory names out of the package.

The build uses one recorded value for the compile-time constants in ahash. Use this value for both clean rebuilds.

~~~sh
export CONST_RANDOM_SEED=36e9717a61885c1887b0051c2168f30f0dddae34abab97c2045600e7b239ca22
~~~

From the repository root, with `CARGO_TARGET_DIR` set to the new build directory, run the following commands.

~~~sh
cargo build --locked --offline --release --target wasm32-unknown-unknown -p metriccraft-web
wasm-bindgen --target web --no-typescript --out-name metriccraft --out-dir native "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/metriccraft-web.wasm"
~~~

Compare the two runs with `sha256sum native/metriccraft.js native/metriccraft_bg.wasm`. The JavaScript and WebAssembly each matched across the two clean builds. WebOS packages the pair with the Desktop bridge and the license notices.
