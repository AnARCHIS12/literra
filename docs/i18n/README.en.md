# Littéra

<p align="center"><img src="../../docs/assets/logo.svg" alt="Littéra" width="96"></p>

Write a text, get an application: Littéra reads a literary text and opens a real web application.
No artificial intelligence and no outside service: the same text always gives the same application.

![status: early](../../docs/assets/etat.svg) ![version 0.2.0](../../docs/assets/version.svg) ![AGPL-3.0](../../docs/assets/licence.svg) ![Linux, Rust](../../docs/assets/systeme.svg)

[Esperanto](../../README.md) · [Français](README.fr.md) · [Español](README.es.md)

## Quick start

```bash
git clone https://github.com/AnARCHIS12/literra && cd literra && cargo run --release -- ouvrir exemples/bibliotheque.lit
```

You need Rust (cargo) and Linux. The terminal shows a code used to create the manager account.

## The text is the program

```text
application "La bibliothèque du quartier"

Il y a des livres. Chaque livre a un titre, un auteur
et une couverture.

Tout le monde peut consulter et chercher les livres.
Les membres peuvent emprunter un livre.
Un livre emprunté n'est plus disponible.

L'ambiance est rouge et noire.
```

In version 0.2 the sentences are written in French. All known phrasings: [docs/tournures.md](../tournures.md). A sentence that is not understood is quoted with its line number and a suggestion.

![The neighbourhood library application](../../docs/assets/bibliotheque.jpg)

## Features

| Feature | Status |
|---|---|
| Lists, cards with images, search | ready |
| Accounts, rights taken from the text | ready |
| Borrowing and returning | ready |
| Interface in EO, FR, EN, ES | ready |
| Small local model for unknown sentences | planned |
| Texts in EO, EN, ES | planned |

## Commands and configuration

```text
littera verifier <teksto.lit>
littera ouvrir <teksto.lit> [--port 8080] [--hote 127.0.0.1] [--domaine <nom>] [--https] [--relais <ip>] [--sans-navigateur]
```

Data lives in the `<text>.donnees/` folder next to the text: back it up. By default only your computer can reach the application. With `--hote 0.0.0.0` the local network can, without encryption; for the Internet, put it behind HTTPS. Anyone can create a member account. Behind an HTTPS relay, add `--relais <its address>` so that limits apply to each visitor separately.

## Compatibility

| System | Status |
|---|---|
| Linux | tested (Fedora) |
| Windows, macOS | not tested |

## Layout

```text
src/                      littera (CLI)
crates/littera-langue/    text -> application description
crates/littera-moteur/    server, data, accounts
ui/                       web interface (Vue 3), built into ui/dist
exemples/                 example texts
docs/                     vision, phrasings, translations
legacy/compilateur-rust/  the first version, kept
```

## Contributing

A new phrasing is the most useful help: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## License

AGPL-3.0-or-later. [LICENSE](../../LICENSE)
