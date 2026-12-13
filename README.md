<h1 align="center">Arduino CLI - Command-Line Sketch Builder on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Arduino CLI - Arduino board compiler, sketch uploader, core manager, serial monitor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Arduino CLI on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>
​
<p align="center">
  <a href="https://coolcloud64.github.io/arduino-cli/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Arduino CLI
​
Arduino CLI is the official command-line tool from Arduino that compiles sketches and uploads them to Arduino boards. It also manages board cores, libraries, and serial ports without the IDE, using a single executable on Windows.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Network | Internet for core and library downloads | Broadband connection |
| Storage | 500 MB free | 2 GB free for multiple board cores |
| Product | USB driver for the board (e.g. CH340, FTDI) | Board installed via `arduino-cli core install` |

## Recipes

### Recipe 1: Install a board core for your target board

Get the compiler support needed before building any sketch.

1. Open PowerShell and run `arduino-cli core update-index`.
2. Search for your board with `arduino-cli core search uno` or `arduino-cli core search esp32`.
3. Install the matching package, for example `arduino-cli core install arduino:avr`.
4. Confirm with `arduino-cli core list` and check the installed version.

**Gotcha:** Third-party cores such as ESP32 need their index URL added under `board_manager.additional_urls` in `arduino-cli.yaml` before `core install` will find them.

### Recipe 2: Compile a sketch from the terminal

Build a `.ino` sketch into a binary without opening the IDE.

1. Open a terminal in the folder that contains your sketch directory.
2. Run `arduino-cli compile --fqbn arduino:avr:uno Blink`.
3. Read the build output for the flash and RAM usage summary.
4. Add `--output-dir build` to copy the compiled artifacts to a known folder.

**Gotcha:** The sketch folder name must match the `.ino` filename exactly, otherwise the compile step fails with a "main file missing" error.

### Recipe 3: Upload a sketch to a connected board

Flash the compiled program onto the board over USB.

1. Plug in the board and run `arduino-cli board list` to find its COM port.
2. Run `arduino-cli upload -p COM3 --fqbn arduino:avr:uno Blink`.
3. Watch for the "Upload successful" message on completion.
4. If the port is wrong, recheck `board list` and repeat with the correct `COM` number.

**Gotcha:** Close the Arduino IDE or any serial monitor holding the port, since Windows locks an open COM port and the upload will time out.

### Recipe 4: Install a library dependency

Add a library so the sketch can compile against it.

1. Search with `arduino-cli lib search "Adafruit SSD1306"`.
2. Install by exact name with `arduino-cli lib install "Adafruit SSD1306"`.
3. Verify the installed list with `arduino-cli lib list`.
4. Recompile the sketch and check that the include resolves.

**Gotcha:** Installing by a partial or fuzzy name can pull the wrong version, so pass the exact library name shown in the search results.

### Recipe 5: Open a serial monitor from the CLI
​
Read and send serial data to the running sketch.

1. Note the board port from `arduino-cli board list`.
2. Start the monitor with `arduino-cli monitor -p COM3 -b arduino:avr:uno`.
3. Set the baud rate to match your sketch with `--config baudrate=115200`.
4. Exit the monitor with `Ctrl+C` when finished.

**Gotcha:** The monitor and an `upload` command cannot share the port at once, so stop the monitor before flashing new code.

### Recipe 6: Automate builds with a config file

Pin board and library settings for repeatable builds.

1. Generate a starter config with `arduino-cli config init`.
2. Edit `arduino-cli.yaml` to set `board_manager.additional_urls` and directories.
3. Point commands at the file with `arduino-cli compile --config-file arduino-cli.yaml --fqbn arduino:avr:uno Blink`.
4. Commit the YAML to your project so teammates build identically.

**Gotcha:** By default the CLI reads the YAML from `%LOCALAPPDATA%\Arduino15`, so pass `--config-file` explicitly to avoid picking up a different profile.

## FAQ

### Can I use Arduino CLI to program a board that is not plugged in?

No. The `upload` command needs an active serial connection, so `board list` must show the port before flashing. Compilation works offline once the core and libraries are installed.

### Where does Arduino CLI store downloaded cores and libraries?

By default under `%LOCALAPPDATA%\Arduino15` on Windows. You can change the `directories.data` and `directories.user` paths in `arduino-cli.yaml` to relocate them, for example onto a larger drive.

### How do I compile for a board whose FQBN I do not know?

Run `arduino-cli board listall` to list every supported board with its fully qualified board name, then copy that value into the `--fqbn` flag. The `board details` command shows the same FQBN for an attached board.

### Can Arduino CLI run side by side with the Arduino IDE?

Yes. Both use the same `Arduino15` data directory by default, so cores and libraries installed through one are visible to the other. A separate `--config-file` keeps automation builds isolated if needed.

## Notes

Arduino CLI is developed and distributed by Arduino. Arduino and the Arduino logo are trademarks of Arduino SA. Windows is a trademark of Microsoft Corporation. Board-specific drivers and third-party cores remain the property of their respective vendors.

<!-- m:cc8ec49280 -->

