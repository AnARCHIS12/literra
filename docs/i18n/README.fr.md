# Littéra

<p align="center"><img src="../../docs/assets/logo.svg" alt="Littéra" width="96"></p>

Écrivez un texte, obtenez une application : Littéra lit un texte littéraire et ouvre une vraie application web.
Sans intelligence artificielle ni service extérieur : le même texte donne toujours la même application.

![état : jeune](../../docs/assets/etat.svg) ![version 0.2.0](../../docs/assets/version.svg) ![AGPL-3.0](../../docs/assets/licence.svg) ![Linux, Rust](../../docs/assets/systeme.svg)

[Esperanto](../../README.md) · [English](README.en.md) · [Español](README.es.md)

## Démarrage rapide

```bash
git clone https://github.com/AnARCHIS12/literra && cd literra && cargo run --release -- ouvrir exemples/bibliotheque.lit
```

Il faut Rust (cargo) et Linux. Le terminal affiche un code pour créer le compte responsable.

## Le texte est le programme

```text
application "La bibliothèque du quartier"

Il y a des livres. Chaque livre a un titre, un auteur
et une couverture.

Tout le monde peut consulter et chercher les livres.
Les membres peuvent emprunter un livre.
Un livre emprunté n'est plus disponible.

L'ambiance est rouge et noire.
```

En version 0.2, les phrases s'écrivent en français. Toutes les tournures connues : [docs/tournures.md](../tournures.md). Une phrase incomprise est citée avec sa ligne et une proposition.

![L'application de la bibliothèque du quartier](../../docs/assets/bibliotheque.jpg)

## Fonctionnalités

| Fonction | État |
|---|---|
| Listes, fiches avec images, recherche | prête |
| Comptes, droits tirés du texte | prête |
| Emprunt et retour | prête |
| Interface en EO, FR, EN, ES | prête |
| Petit modèle local pour les phrases inconnues | prévue |
| Textes en EO, EN, ES | prévue |

## Commandes et configuration

```text
littera verifier <teksto.lit>
littera ouvrir <teksto.lit> [--port 8080] [--hote 127.0.0.1] [--domaine <nom>] [--https] [--relais <ip>] [--sans-navigateur]
```

Les données sont dans le dossier `<texte>.donnees/`, à côté du texte : sauvegardez-le. Par défaut, seul votre ordinateur atteint l'application. Avec `--hote 0.0.0.0`, le réseau local y accède, sans chiffrement ; pour Internet, placez-la derrière un accès HTTPS. Tout le monde peut créer un compte membre. Derrière un relais HTTPS, ajoutez `--relais <son adresse>` pour que les limites s'appliquent à chaque personne séparément.

## Compatibilité

| Système | État |
|---|---|
| Linux | testé (Fedora) |
| Windows, macOS | non testés |

## Arborescence

```text
src/                      littera (CLI)
crates/littera-langue/    texte -> description de l'application
crates/littera-moteur/    serveur, données, comptes
ui/                       interface web (Vue 3), compilée dans ui/dist
exemples/                 textes d'exemple
docs/                     vision, tournures, traductions
legacy/compilateur-rust/  la première version, conservée
```

## Contribuer

Une nouvelle tournure est l'aide la plus utile : [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Licence

AGPL-3.0-or-later. [LICENSE](../../LICENSE)
