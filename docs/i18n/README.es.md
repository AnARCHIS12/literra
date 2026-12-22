# Littéra

<p align="center"><img src="../../docs/assets/logo.svg" alt="Littéra" width="96"></p>

Escribe un texto y obtén una aplicación: Littéra lee un texto literario y abre una verdadera aplicación web.
Sin inteligencia artificial ni servicios externos: el mismo texto da siempre la misma aplicación.

![estado: inicial](../../docs/assets/etat.svg) ![version 0.2.0](../../docs/assets/version.svg) ![AGPL-3.0](../../docs/assets/licence.svg) ![Linux, Rust](../../docs/assets/systeme.svg)

[Esperanto](../../README.md) · [Français](README.fr.md) · [English](README.en.md)

## Inicio rápido

```bash
git clone https://github.com/AnARCHIS12/literra && cd literra && cargo run --release -- ouvrir exemples/bibliotheque.lit
```

Se necesita Rust (cargo) y Linux. El terminal muestra un código para crear la cuenta responsable.

## El texto es el programa

```text
application "La bibliothèque du quartier"

Il y a des livres. Chaque livre a un titre, un auteur
et une couverture.

Tout le monde peut consulter et chercher les livres.
Les membres peuvent emprunter un livre.
Un livre emprunté n'est plus disponible.

L'ambiance est rouge et noire.
```

En la versión 0.2 las frases se escriben en francés. Todos los giros conocidos: [docs/tournures.md](../tournures.md). Una frase no comprendida se cita con su línea y una propuesta.

![La aplicación de la biblioteca del barrio](../../docs/assets/bibliotheque.jpg)

## Funciones

| Función | Estado |
|---|---|
| Listas, fichas con imágenes, búsqueda | lista |
| Cuentas, derechos según el texto | lista |
| Préstamo y devolución | lista |
| Interfaz en EO, FR, EN, ES | lista |
| Pequeño modelo local para frases desconocidas | prevista |
| Textos en EO, EN, ES | prevista |

## Comandos y configuración

```text
littera verifier <teksto.lit>
littera ouvrir <teksto.lit> [--port 8080] [--hote 127.0.0.1] [--domaine <nom>] [--https] [--relais <ip>] [--sans-navigateur]
```

Los datos están en la carpeta `<texto>.donnees/` junto al texto: haz una copia de seguridad. De forma predeterminada solo tu ordenador accede a la aplicación. Con `--hote 0.0.0.0` accede la red local, sin cifrado; para Internet, ponla detrás de un acceso HTTPS. Cualquiera puede crear una cuenta de miembro. Detrás de un relé HTTPS, añade `--relais <su dirección>` para que los límites se apliquen a cada persona por separado.

## Compatibilidad

| Sistema | Estado |
|---|---|
| Linux | probado (Fedora) |
| Windows, macOS | sin probar |

## Estructura

```text
src/                      littera (CLI)
crates/littera-langue/    texto -> descripción de la aplicación
crates/littera-moteur/    servidor, datos, cuentas
ui/                       interfaz web (Vue 3), compilada en ui/dist
exemples/                 textos de ejemplo
docs/                     visión, giros, traducciones
legacy/compilateur-rust/  la primera versión, conservada
```

## Contribuir

Un giro nuevo es la ayuda más útil: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Licencia

AGPL-3.0-or-later. [LICENSE](../../LICENSE)
