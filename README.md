# elements

<img src="img/elements.svg" align="right" width="150">

**The periodic table in your terminal, with the full Wikipedia article for every element. Written in Rust.**

![Rust](https://img.shields.io/badge/language-Rust-f74c00) ![License](https://img.shields.io/badge/license-Unlicense-green) ![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS-blue) ![Stay Amazing](https://img.shields.io/badge/Stay-Amazing-important)

Interactive periodic table: all 118 confirmed elements plus the hypothesized 119–126. Move around the category-colored 18-group layout and read each element's structured properties and complete Wikipedia article in the pane below — entirely offline. Built on [Crust](https://github.com/isene/crust), part of the [Fe2O3 suite](https://github.com/isene/fe2o3).

## Features

- **Full table**: 118 confirmed elements, plus hypothesized 119–126 (period 8 and the predicted g-block row)
- **Thirteen color modes** (keys 1-9, `m` for the menu, or Ctrl+←/→ to cycle): category, phase at STP, cosmic origin (Big Bang, dying stars, supernovae, neutron-star mergers …), occurrence, block, electronegativity, melting point, density, phase at an adjustable temperature, first ionization energy, role in biology, stable vs no-stable-isotope, and known-by-year — legend in the header bar
- **The temperature instrument**: in mode 9, `+`/`-` move the temperature (±25 K, or ±250 K with `*`/`_`) and the table melts and boils as you climb. Mercury goes liquid at 234 K, the alkali metals boil away before 1000 K
- **The history instrument**: mode 13 is a year slider. Scrub back and the table empties out; at 1869 you get Mendeleev's 64 elements with the holes at Sc, Ga and Ge that he predicted, and helium flaring as a fresh find. At year 1000 only the nine metals of antiquity are lit
- **Group and period labels** on the table; math markup and reference/link tail sections stripped from the articles
- **Wide-terminal layout**: on terminals ≥151 columns the property table sits beside the periodic table, leaving the pane below for the article
- **Structured data**: mass, density, melt/boil (K and °C), molar heat, group/period/block, shells, electron configuration, electronegativity, electron affinity, ionization energy, appearance, discoverer and year of discovery (Wikidata)
- **Its isotopes** (`i`): hands the element to [isotopes](https://github.com/isene/isotopes), the chart of the nuclides, opened on its most abundant one. Iron lands on Fe-56, at the peak of the binding-energy curve; `q` there comes straight back here
- **Ask Claude** (`c`): a conversation about the element you're looking at, with its data and article as context; follow-ups keep the thread
- **The complete Wikipedia article** for every element, scrollable in the detail pane
- **Offline**: one-time fetch, cached at `~/.elements/elements.json` (~4 MB); the UI never touches the network
- **Scriptable**: `elements tungsten | less` prints plain text when piped
- **Zero idle cost**: event-driven, no timers, no polling
- **Instant**: starts in under 20 ms, cache included

## Install

Download the prebuilt binary from [Releases](https://github.com/isene/elements/releases), or build from source:

```bash
cargo build --release
cp target/release/elements ~/.local/bin/
```

First start fetches the dataset from Wikipedia (about a minute), then everything is local.

## Key Bindings

| Key | Action |
|-----|--------|
| ← →, h/l | Previous / next element by atomic number (walks the whole table, row to row) |
| ↑ ↓, k/j | Up / down within the column |
| < > | Same as ← → |
| 1-9, Ctrl+←/→ | Color mode (see the list above) |
| m | Mode menu, including the modes past the digits |
| + - (* _) | Temperature ±25 K (±250 K) in mode 9; year ±5 (±250) in mode 13 |
| J K, Shift+↓/↑ | Scroll the article one line |
| Space, PgUp/PgDn | Scroll the article one page |
| g G | Top / bottom of the article |
| / | Find an element (name, symbol, or atomic number), or a part of the table (noble gases, d-block, group 17) |
| i | This element's isotopes, in the chart of the nuclides |
| c | Ask Claude about this element (follow-ups keep context) |
| Ctrl-A | A full Claude session about what is on screen, as in every Fe₂O₃ app |
| C | Toggle the Claude conversation view |
| w | Open the element's Wikipedia page in the browser |
| u | Re-fetch all data from Wikipedia |
| ? | Help |
| ESC | Back to the article (quits from the article view) |
| q | Quit |

## CLI

```
elements [ELEMENT] [--find TEXT] [--fetch]
elements --png FILE [--find TEXT] [--size 120x50]
```

- `ELEMENT` starts at (or, when piped, prints) that element — by name, symbol, or atomic number
- `--find TEXT` opens on what `/` finds: an element by name, symbol or number (`H`, `carbon`, `26`), or a part of the table: a category (`noble gases`, `alkali metals`, `lanthanides`), a block (`d-block`) or a group (`group 17`, `halogens`). A part stays lit and the rest of the table dims until you move. With nothing found it opens as usual and says so
- `--png FILE` writes the table as a picture and exits; no terminal needed. The element or the part is lit, and a card in the gap over the transition metals names it. `--size` is the picture in character cells of 10×20 pixels (default `120x50`; `160x45` makes 1600×900, 16:9)
- `--fetch` rebuilds the local dataset

## Data

Structured properties come from the Wikipedia-derived [Periodic-Table-JSON](https://github.com/Bowserinator/Periodic-Table-JSON) dataset; each element also carries its full Wikipedia article via the TextExtracts API. The article texts are CC BY-SA (Wikipedia); the code is public domain.

## License

Public domain (Unlicense). Created by [Geir Isene](https://isene.com).
