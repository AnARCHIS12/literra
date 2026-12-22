# Littéra

<p align="center"><img src="docs/assets/logo.svg" alt="Littéra" width="96"></p>

Verku tekston, ricevu aplikaĵon: Littéra legas literaturecan tekston kaj malfermas veran retaplikaĵon.
Sen artefarita inteligenteco, sen ekstera servo: la sama teksto ĉiam donas la saman aplikaĵon.

![stato: frua](docs/assets/etat.svg) ![version 0.2.0](docs/assets/version.svg) ![AGPL-3.0](docs/assets/licence.svg) ![Linux, Rust](docs/assets/systeme.svg)

[Français](docs/i18n/README.fr.md) · [English](docs/i18n/README.en.md) · [Español](docs/i18n/README.es.md)

## Rapida komenco

```bash
git clone https://github.com/AnARCHIS12/literra && cd literra && cargo run --release -- ouvrir exemples/bibliotheque.lit
```

Bezonata: Rust (cargo) kaj Linukso. La terminalo montras kodon por krei la konton de la respondeculo.

## La teksto estas la programo

```text
application "La bibliothèque du quartier"

Il y a des livres. Chaque livre a un titre, un auteur
et une couverture.

Tout le monde peut consulter et chercher les livres.
Les membres peuvent emprunter un livre.
Un livre emprunté n'est plus disponible.

L'ambiance est rouge et noire.
```

La frazoj de versio 0.2 estas skribataj en la franca. Ĉiuj konataj turnoj: [docs/tournures.md](docs/tournures.md). Nekomprenata frazo estas citata kun sia linio kaj propono.

![La aplikaĵo de la kvartala biblioteko](docs/assets/bibliotheque.jpg)

## Funkcioj

| Funkcio | Stato |
|---|---|
| Listoj, kartoj kun bildoj, serĉo | preta |
| Kontoj, rajtoj laŭ la teksto | preta |
| Pruntado kaj redonado | preta |
| Interfaco en EO, FR, EN, ES | preta |
| Malgranda loka modelo por nekonataj frazoj | planita |
| Tekstoj en EO, EN, ES | planita |

## Komandoj kaj agordo

```text
littera verifier <teksto.lit>
littera ouvrir <teksto.lit> [--port 8080] [--hote 127.0.0.1] [--domaine <nomo>] [--https] [--relais <adreso>] [--sans-navigateur]
```

La datumoj estas en la dosierujo `<teksto>.donnees/` apud la teksto: savkopiu ĝin. Defaŭlte nur via komputilo atingas la aplikaĵon. Kun `--hote 0.0.0.0` la loka reto atingas ĝin, sen ĉifrado; por Interreto, metu ĝin malantaŭ HTTPS-aliron. Ĉiu povas krei membran konton. Malantaŭ HTTPS-relajso, aldonu `--relais <ĝia adreso>`, por ke la limoj validu por ĉiu vizitanto aparte.

## Kongrueco

| Sistemo | Stato |
|---|---|
| Linukso | testita (Fedora) |
| Windows, macOS | ne testitaj |

## Strukturo

```text
src/                      littera (CLI)
crates/littera-langue/    teksto -> priskribo de la aplikaĵo
crates/littera-moteur/    servilo, datumoj, kontoj
ui/                       retinterfaco (Vue 3), kunmetita en ui/dist
exemples/                 ekzemplaj tekstoj
docs/                     vizio, turnoj, tradukoj
legacy/compilateur-rust/  la unua versio, konservita
```

## Kontribui

Nova turno estas la plej utila helpo: [CONTRIBUTING.md](CONTRIBUTING.md).

## Permesilo

AGPL-3.0-or-later. [LICENSE](LICENSE)
