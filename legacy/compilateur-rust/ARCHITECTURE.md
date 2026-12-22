# Architecture du compilateur Littéra

## Vue d'ensemble

Le compilateur est organisé en couches indépendantes.

    crates/
      littera-lexer
      littera-parser
      littera-ast
      littera-semantics
      littera-types
      littera-ir
      littera-codegen
      littera-runtime
      littera-cli

Le backend ne doit pas connaître la syntaxe littéraire.

## Frontend

### Lexer

Transforme le texte source en tokens avec positions précises.

Il doit conserver :
- fichier ;
- ligne ;
- colonne ;
- span source.

### Parser

Construit l'AST à partir de la grammaire formelle.

Le parser ne doit pas exécuter le programme.

### AST

L'AST représente :
- applications ;
- modules ;
- déclarations ;
- données ;
- fonctions ;
- événements ;
- conditions ;
- répétitions ;
- expressions ;
- appels ;
- routes ;
- composants ;
- tâches asynchrones.

## Analyse sémantique

L'analyse sémantique résout :
- noms ;
- portées ;
- modules ;
- imports ;
- types ;
- conversions ;
- événements ;
- permissions.

## Système de types

Le typage doit être statique par défaut.

Le compilateur refuse les programmes dont le comportement ne peut pas être déterminé conformément aux règles du langage.

## Littéra IR

L'IR est le contrat entre le langage et les backends.

Elle ne doit contenir aucune dépendance obligatoire à Rust.

L'IR représente notamment :
- valeurs ;
- appels ;
- contrôle ;
- allocations ;
- effets ;
- opérations asynchrones ;
- accès réseau ;
- entrées/sorties ;
- composants d'interface.

## Backends

Premières familles :

### Native

Backend natif pour Linux, puis Windows et macOS.

### Web

Backend WebAssembly pour navigateur et serveur compatible WASI.

### Android

Backend dédié permettant de produire une application Android sans demander à l'auteur de connaître Kotlin ou Java.

## Runtime

Le runtime fournit uniquement les services nécessaires à l'exécution.

Il doit être :
- minimal ;
- versionné ;
- testable ;
- portable ;
- sans télémétrie obligatoire.

## Bibliothèque standard

Organisation prévue :

    texte
    collections
    temps
    fichiers
    réseau
    http
    json
    crypto
    processus
    concurrence
    données
    interface
    système

## Outils développeur

La distribution doit fournir :

    littera nouveau
    littera vérifier
    littera compiler
    littera construire
    littera tester
    littera formater
    littera documenter
    littera publier

Un serveur de langage LSP pourra fournir :
- diagnostic ;
- autocomplétion ;
- navigation ;
- renommage ;
- documentation ;
- formatage.

## Principe important

Le compilateur est le produit principal.

Une interface graphique pourra exister plus tard, mais elle ne doit jamais être nécessaire pour écrire ou compiler un programme Littéra.
