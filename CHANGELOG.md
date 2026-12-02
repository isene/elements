# Changelog

## 0.2.0 (2026-12-02)

- `elements --find TEXT` opens on what `/` finds. With nothing found it
  opens as usual and says so.
- `/` and `--find` find a part of the table too: a category
  (`noble gases`, `alkali metals`, `lanthanides`), a block (`d-block`) or
  a group (`group 17`, `halogens`). The part stays lit and the rest of
  the table dims until the selection moves.
- `elements --png FILE [--find TEXT] [--size 160x45]` writes the table as
  a picture and exits, with no terminal: the element or the part lit,
  and a card with its symbol and name in the gap over the transition
  metals.
